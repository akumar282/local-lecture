mod tests;
mod message_types;
mod session_status;
mod types;
mod utils;

use crate::message_types::MessageType;
use crate::types::session::Session;
use crate::utils::handle_input;
use std::collections::HashMap;
use std::io;
use crate::types::message::InitAck;

fn main() {
    let mut current_sessions: HashMap<String, Session> = HashMap::new();

    // session to last sent message map
    let last_messages: HashMap<Session, String> = HashMap::new();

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
            let recording_id = raw_json
                .get("recording_id")
                .and_then(|v| v.as_str())
                .unwrap()
                .to_owned();

            let mut new_rec_session = Session::new(recording_id.clone(), None);
            let session_create = new_rec_session.init_session();

            let mut ack_init;

            if session_create.is_err() {
                ack_init = InitAck { recording_id: recording_id.clone(), init: false };
            } else {
                ack_init = InitAck { recording_id: recording_id.clone(), init: true };
                current_sessions.insert(recording_id, new_rec_session);
            }


        }
        MessageType::Segment => {
            // parse and reconstruct stream
        }
        MessageType::Terminate => {
            // end session and perform cleanup
        }
    }
}
