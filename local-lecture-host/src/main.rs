mod shapes;

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use shapes::HttpRequest;


fn main() {
    let port = "8080";
    let address = format!("127.0.0.1:{}", {port});
    let listener = TcpListener::bind(address).unwrap();

    match listener.accept() {
        Ok((stream, _address)) => {
            handle_connection(stream);
        }
        Err(e) => println!("{e:?}")
    }
}

fn handle_connection(stream: TcpStream) -> HttpRequest {
    let request = parse_request(&stream);
    println!("{request}");
    request
}

fn parse_request(stream: &TcpStream) -> HttpRequest {
    let mut request_body = HttpRequest::new();

    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).unwrap_or_default();
    let request_line_parts: Vec<&str> = request_line.split(" ").collect();

    if (request_line_parts.len() != 3) {
        return request_body;
    }

    let method;
    let path;
    let protocol;

    match *request_line_parts.as_slice() {
        [_method, _path, _protocol] => {
            method = _method;
            path = _path;
            protocol = _protocol;
        },
        _ => return request_body

    }

    request_body.method = String::from(method);
    request_body.path = String::from(path);
    request_body.protocol = String::from(protocol);

    let mut current_line= String::from("");
    reader.read_line(&mut current_line).unwrap_or_default();

    let mut headers: HashMap<String, String> = HashMap::new();

    let mut last_read_line: Option<&mut String>;

    while (!current_line.is_empty()) {
        if let Some((key, val)) = current_line.trim().split_once(": ") {
            headers.insert(key.to_string(), val.to_string());
        }

        current_line.clear();
        reader.read_line(&mut current_line).unwrap_or_default();

    }

    request_body.headers = headers;


    request_body
}
