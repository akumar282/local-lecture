use pub_fields::pub_fields;

#[derive(serde::Serialize)]
#[pub_fields]
pub struct Recording {
    recording_id: String,
    session_id: String,
    destination: String
}