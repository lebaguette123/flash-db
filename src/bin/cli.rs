use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty(){
        println!("ERR: No command provided. Usage: flash_db-cli");
        return;
    }

    let command = args.join(" ");
    match TcpStream::connect("127.0.0.1:7878"){
        Ok(mut stream) => {
            let _ = writeln!(stream, "{}", command);
            let _ = stream.flush();

            let mut reader = BufReader::new(&stream);
            let mut response = String::new();

            if let Ok(_) = reader.read_line(&mut response){
                print!("-> {}", response);
            }
        }
        Err(_) => {
            println!("ERR: Could not connect to server");
        }
    }
}