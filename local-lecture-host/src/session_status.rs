use std::str::FromStr;
use pub_fields::pub_fields;

#[derive(PartialEq, Eq, Hash, Clone)]
#[derive(serde::Serialize)]
pub enum SessionStatus {
    Init,
    InProgress,
    Completed,
    Failed,
    Invalid,
}

impl SessionStatus {
    pub fn to_str(&self) -> &'static str {
        match self {
            SessionStatus::InProgress => "in_progress",
            SessionStatus::Init => "init",
            SessionStatus::Completed => "completed",
            SessionStatus::Failed => "failed",
            SessionStatus::Invalid => "invalid"
        }
    }
}

impl FromStr for SessionStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "init" => Ok(SessionStatus::Init),
            "in_progress" => Ok(SessionStatus::InProgress),
            "completed" => Ok(SessionStatus::Completed),
            "failed" => Ok(SessionStatus::Failed),
            _ => Err(())
        }
    }
}