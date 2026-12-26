mod shapes;
mod tests;
mod message_types;
mod session_status;

use serde_json;
use serde_json::Value;
use std::fs;
use std::io;
use std::io::Read;
use std::str::from_utf8;
use crate::message_types::MessageType;

fn main() {
    let mut stdin = io::stdin();
    let raw_json_result = handle_input(&mut stdin);

    let raw_json = match raw_json_result {
        Ok(data) => data,
        Err(e) => panic!("Issue with decoding message")
    };

    let message_type = raw_json["type"].to_string();

    match message_type.parse::<MessageType>().unwrap() {
        // based on message type
        MessageType::Init => {
            // start new session, track and listen for more
        }
        MessageType::Segment => {
            // parse and reconstruct stream
        }
        MessageType::Terminate => {
            // end session and perform cleanup
        }
    }
}

fn handle_input(input: &mut dyn Read) -> Result<Value, Box<dyn std::error::Error>> {
    let mut buffer = [0u8; 4];
    let _ = input.read_exact(&mut buffer);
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
