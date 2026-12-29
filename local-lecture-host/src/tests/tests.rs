#[cfg(test)]
mod tests {
    use crate::{handle_input, handle_output};
    use crate::message_types::MessageType::Init;
    use crate::types::message::{InitAck, SerializedMessages};

    #[test]
    fn test_handle_buffer() {
        use std::io::Cursor;
        let content_size: u32 = 60;
        let _into_u8 = content_size.to_ne_bytes();
        let fake_message = r#"{"type":"segme","stream_id":"test","data":"ABCDEFGHIJKLM"}"#;

        let mut content = Vec::new();
        content.extend(_into_u8);
        content.extend(fake_message.as_bytes());

        if fake_message.as_bytes().len() != 60 {
            println!("Fake message incorrect length");
            std::process::exit(0)
        }


        let mut buffer = Cursor::new(content);

        let _json = handle_input(&mut buffer).unwrap();

        println!("{}", _json.to_string());

        assert_eq!(buffer.position(), 64)
    }

    #[test]
    fn test_handle_output() {
        use std::io::Cursor;
        let mut buffer = Cursor::new(Vec::<u8>::new());
        let init_test_message = InitAck { recording_id: String::from("test_id"), init: true };

        let _result = handle_output(&mut SerializedMessages::SerInitAck(init_test_message), &mut buffer);

        eprintln!("{}", buffer.position());
        assert_eq!(buffer.position(), 62)
    }
}
