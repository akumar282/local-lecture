use crate::message_types::MessageType;
use pub_fields::pub_fields;

/* Incoming message type */
#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct Message {
    message_type: MessageType,
    recording_id: String,
    data: String,
}

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct SegmentAck {
    recording_id: String,
    segment_id: String,
    resend: bool
}

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct InitAck {
    recording_id: String,
    init: bool
}

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct TerminateAck {
    recording_id: String,
    terminate: bool
}

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct IsAliveMessage {
    r_u_alive_question: Option<bool>,
    recording_id: String
}

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
pub enum SerializedMessages {
    SerSegAck(SegmentAck),
    SerTerAck(TerminateAck),
    SerIsAlive(IsAliveMessage),
    SerInitAck(InitAck)
}

