use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;
use flash_db::protocol::parse_command;
use flash_db::protocol::Command;
use flash_db::storage::FlashDb;


fn main() {
    let db = FlashDb::new();
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("Listening on {}", listener.local_addr().unwrap());

    for stream in listener.incoming() {
        match stream{
            Ok(stream) => {
                println!("New connection: {}", stream.peer_addr().unwrap());
                let db_clone = db.clone();
                thread::spawn(move || {
                    handle_client(stream, db_clone);
                });
            }
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, db: FlashDb) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();

    while reader.read_line(&mut line).unwrap() > 0 {
        let trimmed = line.trim();
        if trimmed.is_empty(){
            line.clear();
            continue;
        }

        match parse_command(trimmed){
            Ok(command) => {
                match command{
                    Command::Get{key} => {
                        match db.get(&key){
                            Some(val ) => {
                                let _ = stream.write_all(format!("{}\n", val).as_bytes());
                            }
                            None =>{
                                let _ = stream.write_all(b"ERR: Key not found or expired\n");
                            }
                        }
                    }
                    Command::Set{key, value} => {
                        db.set(key, value, None);
                        let _ = stream.write_all(b"OK\n");
                    }
                    Command::Setex { key, value , ttl} => {
                        db.set(key, value, Some(Duration::from_secs(ttl)));
                        let _ = stream.write_all(b"OK\n");
                    }
                    Command::Del{key} => {
                        if db.delete(&key){
                            let _ = stream.write_all(b"DELETED\n");
                        } else {
                            let _ = stream.write_all(b"ERR: Key not found");
                        }
                    }
                }
            }
            Err(err_msg) => {
                let _ = stream.write_all(format!("ERR: {}\n", err_msg).as_bytes());            }
        }
    }
    line.clear();
}