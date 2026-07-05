use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type DbStore = Arc<Mutex<HashMap<String, Value>>>;
pub struct Value{
    value: String,
    time: Option<Instant>,
}

#[derive(Clone)]
pub struct FlashDb {
    entries: DbStore,
}
impl FlashDb{
    pub fn new() -> Self{
        let map = HashMap::new();
        let entries = Arc::new(Mutex::new(map));
        FlashDb{entries}
    }
    pub fn set(&self, key: String, value: String, ttl: Option<Duration>){
        let time = match ttl{
            Some(ttl) => Some(Instant::now() + ttl),
            None => None
        };
        if let Ok(mut map) = self.entries.lock() {
            map.insert(key, Value { value, time });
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
            map.remove(key).is_some()
        } else {
            eprintln!("Unable to lock entries, possible poisoned lock");
            false
        }
    }
}