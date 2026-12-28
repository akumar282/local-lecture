use crate::session_status::SessionStatus;
use std::fs;
use std::fs::File;
use std::path::Path;
use uuid::Uuid;

pub struct Session {
    session_id: Uuid,
    session_status: SessionStatus,
    session_began: String,
    destination: String,
    recording_id: String,
    custom_title: String
}

impl Session {
    pub fn new(recording_id: String, custom_title: Option<String>) -> Self {
        Self {
            session_id: Uuid::now_v7(),
            session_status: SessionStatus::Init,
            session_began: "".to_string(),
            destination: "".to_string(),
            recording_id,
            custom_title: custom_title.unwrap_or(String::from("PanoptoRecording"))
        }
    }

    pub fn init_session(&mut self) {
        let path_name_final = Path::new("/")
            .join(&self.custom_title).join("/")
            .join(&self.recording_id);

        self.destination = path_name_final.clone().into_string().unwrap();



        let directory_create = fs::create_dir_all(path_name_final.join("/segments"));

        if directory_create.is_err() {
            panic!("Error creating directory")
        }

        let mut metadata_file = File::create_new(path_name_final.join("metadata.json"));

        if metadata_file.is_err() {
            panic!("Error creating metadata.json")
        }
        
    }
}