use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::net::TcpListener;
use std::time::Duration;
use flash_db::protocol::parse_command;
use flash_db::protocol::Command;
use flash_db::storage::FlashDb;

#[tokio::main]
async fn main() {
    let db = FlashDb::new();
    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();
    println!("Listening on {}", listener.local_addr().unwrap());

    loop{
        let (stream, addr) = listener.accept().await.unwrap();
        println!("Accepted connection from {}", addr);
        let db_clone = db.clone();
        tokio::spawn(async move {
            handle_client(stream, db_clone).await
        });
    }
}

async fn handle_client(mut stream: TcpStream, db: FlashDb) {
    let (reader, mut writer) = stream.split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    while let Ok(bytes_read) = buf_reader.read_line(&mut line).await {
        if bytes_read == 0 {
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        match parse_command(trimmed){
            Ok(command) => {
                match command {
                    Command::Get { key } => {
                        match db.get(&key){
                            Some(val) => {
                                let _ = writer.write_all(format!("{}\n", val).as_bytes()).await;
                            }
                            None => {
                                let _ = writer.write_all(b"ERR: Key not found\n").await;
                            }
                        }
                    }
                    Command::Set { key, value } => {
                        db.set(key, value, None);
                        let _ = writer.write_all(b"OK\n").await;
                    }
                    Command::Setex { key, value, ttl} => {
                        db.set(key, value, Some(Duration::from_secs(ttl)));
                        let _ = writer.write_all(b"OK\n").await;
                    }
                    Command::Del { key} => {
                        if db.delete(&key) {
                            let _ = writer.write_all(b"OK\n").await;
                        } else {
                            let _ = writer.write_all(b"ERR: Key not found\n").await;
                        }
                    }
                    Command::Ping => {
                        let _ = writer.write_all(b"PONG\n").await;
                    }
                    Command::Flush => {
                        db.flush();
                        let _ = writer.write_all(b"OK\n").await;
                    }
                }
            }
            Err(err_msg) => {
                let _ = writer.write_all(format!("ERR: {}\n", err_msg).as_bytes()).await;
            }
        }
        line.clear();
    }
}