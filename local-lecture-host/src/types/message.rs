use crate::message_types::MessageType;

pub struct Message {
    message_type: MessageType,
    recording_id: String,
    data: String,
}

#[derive(serde::Serialize)]
pub struct SegmentAck {
    recording_id: String,
    segment_id: String,
    resend: bool
}

#[derive(serde::Serialize)]
pub struct InitAck {
    recording_id: String,
    init: bool
}

#[derive(serde::Serialize)]
pub struct TerminateAck {
    recording_id: String,
    terminate: bool
}

#[derive(serde::Serialize)]
pub struct IsAliveMessage {
    r_u_alive_question: Option<bool>,
    recording_id: String
}

#[derive(serde::Serialize)]
enum SerializedMessages {
    SerSegAck(SegmentAck),
    SerTerAck(TerminateAck),
    SerIsAlive(IsAliveMessage),
    SerInitAck(InitAck)
}

