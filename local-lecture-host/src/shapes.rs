use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

pub(crate) struct HttpRequest {
    pub method: String,
    pub headers: HashMap<String, String>,
    pub path: String,
    pub protocol: String,
    pub body: Option<String>,
}

impl Display for HttpRequest {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {:?} {} {} {} {:?}",
            self.protocol, self.headers, self.method, self.protocol, self.path, self.body
        )
    }
}

impl HttpRequest {
    pub fn new() -> Self {
        Self {
            method: "".to_string(),
            headers: HashMap::new(),
            path: "".to_string(),
            protocol: "".to_string(),
            body: None,
        }
    }

    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.insert(key, value);
    }

    pub fn remove_header(&mut self, key: String) {
        self.headers.remove(&key);
    }

    pub fn get_header(&mut self, key: &String) -> Option<&String> {
        return self.headers.get(key);
    }
}
