use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Value {
    value: String,
    time: Option<Instant>,
}

#[derive(Clone)]
pub struct FlashDb {
    entries: Arc<Mutex<HashMap<String, Value>>>,
    aof: Arc<Mutex<File>>,
}

impl FlashDb {
    pub fn new() -> Self {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open("flashdb.aof")
            .unwrap();

        let entries = Arc::new(Mutex::new(HashMap::new()));
        let aof = Arc::new(Mutex::new(file));

        let db = FlashDb { entries, aof };
        db.load_from_disk();
        db
    }

    pub fn set(&self, key: String, value: String, ttl: Option<Duration>) {
        let time = match ttl {
            Some(ttl) => Some(Instant::now() + ttl),
            None => None,
        };
        if let Ok(mut map) = self.entries.lock() {
            map.insert(key.clone(), Value { value: value.clone(), time });
            if let Ok(mut file) = self.aof.lock() {
                if let Some(t) = ttl {
                    let _ = writeln!(file, "SETEX {} {} {}", key, value, t.as_secs());
                } else {
                    let _ = writeln!(file, "SET {} {}", key, value);
                }
                let _ = file.flush();
            }
        } else {
            eprintln!("Unable to lock entries, possible poisoned lock");
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        if let Ok(mut map) = self.entries.lock() {
            if let Some(value_struct) = map.get(key) {
                if let Some(expiry_time) = value_struct.time {
                    if Instant::now() > expiry_time {
                        map.remove(key);
                        return None;
                    }
                }
                Some(value_struct.value.clone())
            } else {
                None
            }
        } else {
            eprintln!("Unable to lock entries, possible poisoned lock");
            None
        }
    }

    pub fn delete(&self, key: &str) -> bool {
        if let Ok(mut map) = self.entries.lock() {
            let removed = map.remove(key).is_some();
            if removed {
                if let Ok(mut file) = self.aof.lock() {
                    let _ = writeln!(file, "DEL {}", key);
                    let _ = file.flush();
                }
            }
            removed
        } else {
            eprintln!("Unable to lock entries, possible poisoned lock");
            false
        }
    }

    pub fn flush(&self) {
        if let Ok(mut map) = self.entries.lock() {
            map.clear();
        }

        if let Ok(mut file) = self.aof.lock() {
            // 1. Wipe out the old file completely
            let _ = OpenOptions::new().write(true).truncate(true).open("flashdb.aof");

            // 2. Re-open with append rules so future commands save correctly!
            if let Ok(fresh_append_file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open("flashdb.aof")
            {
                *file = fresh_append_file;
                println!("Database completely cleared");
            }
        }
    } // <-- Cleared out the stray bracket here!

    fn load_from_disk(&self) {
        let file = OpenOptions::new().read(true).open("flashdb.aof");

        let file = match file {
            Ok(f) => f,
            Err(_) => return,
        };

        let reader = BufReader::new(file);
        println!("Replaying database history from flashdb.aof");

        for line in reader.lines() {
            if let Ok(cmd_str) = line {
                let trimmed = cmd_str.trim();
                if trimmed.is_empty() { continue; }
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.is_empty() { continue; }

                let mut map = self.entries.lock().unwrap();
                match parts[0] {
                    "SET" if parts.len() >= 3 => {
                        map.insert(parts[1].to_string(), Value {
                            value: parts[2].to_string(),
                            time: None,
                        });
                    }
                    "SETEX" if parts.len() >= 4 => {
                        if let Ok(secs) = parts[3].parse::<u64>() {
                            map.insert(parts[1].to_string(), Value {
                                value: parts[2].to_string(),
                                time: Some(Instant::now() + Duration::from_secs(secs)),
                            });
                        }
                    }
                    "DEL" if parts.len() >= 2 => {
                        map.remove(parts[1]);
                    }
                    _ => {}
                }
            }
        }
        println!("Database loaded");
    }
}