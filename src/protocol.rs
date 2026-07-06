pub enum Command{
    Get { key: String },
    Set { key: String, value: String },
    Setex { key: String, value: String, ttl: u64 },
    Del { key: String },
    Ping,
    Flush,
}

pub fn parse_command(input: &str) -> Result<Command, String>{
    let mut parts = input.split_whitespace();
    let instruction = parts
        .next()
        .ok_or("Empty command")?
        .to_uppercase();
    match instruction.as_str() {
        "PING" => Ok(Command::Ping),
        "FLUSH" => Ok(Command::Flush),
        "GET" => {
            let key = parts
                .next()
                .ok_or("Missing key")?
                .to_string();
            Ok(Command::Get { key })
        }
        "SET" => {
            let key = parts
                .next()
                .ok_or("Missing key")?
                .to_string();
            let value = parts
                .next()
                .ok_or("Missing value")?
                .to_string();
            Ok(Command::Set { key, value })
        }
        "SETEX" => {
            let key = parts.next()
                .ok_or("Missing key")?
                .to_string();
            let value = parts
                .next()
                .ok_or("Missing value")?
                .to_string();
            let ttl = parts
                .next()
                .ok_or("Missing TTL")?
                .parse::<u64>()
                .map_err(|_| "TTL must be a valid number")?;
            Ok(Command::Setex { key, value , ttl })
        }
        "DEL" => {
            let key = parts
                .next()
                .ok_or("Missing key")?
                .to_string();
            Ok(Command::Del { key })
        }
        _ => Err(format!("Unknown instruction: {}", instruction))
    }
}