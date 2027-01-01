use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::str::from_utf8;
use serde_json::Value;
use crate::types::message::SerializedMessages;

pub fn home_or_curr() -> PathBuf {
    let home_dir = std::env::home_dir();

    if home_dir.is_none() {
        eprintln!("No home directory specified");
        let curr_dir = std::env::current_dir();
        if curr_dir.is_err() {
            eprintln!("Failed to get current directory")
        }
        curr_dir.unwrap();
    }

    home_dir.unwrap()
}

pub fn handle_input(input: &mut dyn Read) -> Result<Value, Box<dyn std::error::Error>> {
    let mut buffer = [0u8; 4];
    let _res = input.read_exact(&mut buffer);
    match _res {
        Ok(_) => {
            let convert: u32 = u32::from_ne_bytes(buffer);

            if convert > 0 {
                let size = usize::try_from(convert)?;
                let mut payload_buffer = vec![0u8; size];
                input.read_exact(&mut payload_buffer)?;
                let decoded_buffer = from_utf8(&payload_buffer);
                serde_json::from_str(decoded_buffer?).map_err(Into::into)
            } else {
                Ok(Value::Null)
            }
        }
        Err(_e) if _e.kind() == ErrorKind::UnexpectedEof => {
            Ok(serde_json::json!({"type":"garbage"}))
        }
        _ => {
            Err(Box::from("Uncaught Error"))
        }
    }
}

pub fn handle_output(response: &mut SerializedMessages, write_to: &mut dyn Write) {
    let json_of_struct = serde_json::to_string(response);

    if json_of_struct.is_err() {
        panic!("Response struct to JSON issue")
    }

    let json_to_utf8 = json_of_struct.unwrap();

    let mut buffer = vec![0u8];
    buffer.extend(json_to_utf8.as_bytes());

    let buff_size = buffer.len().to_ne_bytes();

    let to_u32: [u8; 4] = buff_size[..4].try_into().unwrap();
    buffer.splice(0..0, to_u32);

    let res = write_to.write_all(buffer.as_slice());

    if res.is_err() {
        panic!("Error writing to std out")
    }
}