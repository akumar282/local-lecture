use std::str::FromStr;

#[derive(serde::Serialize)]
#[derive(PartialEq, Eq, Hash)]
pub enum MessageType {
    Segment,
    Init,
    Terminate,
    Garbage
}

impl MessageType {
    pub fn to_str(&self) -> &'static str {
        match self {
            MessageType::Segment => "segment",
            MessageType::Init => "init",
            MessageType::Terminate => "terminate",
            MessageType::Garbage => "garbage"
        }
    }
}

impl FromStr for MessageType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "segment" => Ok(MessageType::Segment),
            "init" => Ok(MessageType::Init),
            "terminate" => Ok(MessageType::Terminate),
            "garbage" => Ok(MessageType::Garbage),
            _ => Err(())
        }
    }
}