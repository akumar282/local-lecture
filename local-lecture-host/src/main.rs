mod tests;
mod message_types;
mod session_status;
mod types;

use crate::message_types::MessageType;
use crate::types::session::Session;
use serde_json;
use serde_json::Value;
use std::collections::HashMap;
use std::io;
use std::io::{Read, Write};
use std::str::from_utf8;
use crate::types::message::SerializedMessages;

fn main() {
    let mut current_sessions: HashMap<String, Session> = HashMap::new();

    // session to last sent message map
    let mut last_messages: HashMap<Session, String> = HashMap::new();

    let mut stdin = io::stdin();
    let raw_json_result = handle_input(&mut stdin);

    let raw_json = match raw_json_result {
        Ok(data) => data,
        Err(_) => panic!("Issue with decoding message")
    };

    let message_type = raw_json["type"].to_string();

    match message_type.parse::<MessageType>().unwrap() {
        // based on message type
        MessageType::Init => {
            // start new session, track and listen for more
            // take recording_id from message
            // init new session with id
            // inside of session struct create directory
            // write metadata files and folder structure and update session data
            // send ack message tied to session back to extension
            // append message to last sent struct in map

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

fn handle_output(response: &mut SerializedMessages, write_to: &mut dyn Write) {
    let json_of_struct = serde_json::to_string(response);

    if json_of_struct.is_err() {
        panic!("Response struct to JSON issue")
    }

    let json_to_utf8 = json_of_struct.unwrap();

    let mut buffer = vec![0u8];
    buffer.extend(json_to_utf8.as_bytes());

    let buff_size = buffer.len().to_ne_bytes();
    buffer.splice(0..0, buff_size);

    let res = write_to.write_all(buffer.as_slice());

    if res.is_err() {
        panic!("Error writing to std out")
    }

}
