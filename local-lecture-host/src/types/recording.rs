use pub_fields::pub_fields;

#[derive(PartialEq, Eq, Hash)]
#[derive(serde::Serialize)]
#[pub_fields]
pub struct Recording {
    recording_id: String,
    session_id: String,
    destination: String
}