use crate::message_types::MessageType;

pub struct Message {
    message_type: MessageType,
    recording_id: String,
    data: String,
}