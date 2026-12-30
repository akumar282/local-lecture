use std::str::FromStr;

#[derive(serde::Serialize)]
#[derive(PartialEq, Eq, Hash)]
pub enum MessageType {
    Segment,
    Init,
    Terminate
}

impl MessageType {
    pub fn to_str(&self) -> &'static str {
        match self {
            MessageType::Segment => "segment",
            MessageType::Init => "init",
            MessageType::Terminate => "terminate"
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
            _ => Err(())
        }
    }
}