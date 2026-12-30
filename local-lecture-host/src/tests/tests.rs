#[cfg(test)]
mod tests {
    use crate::utils::handle_input;
    use crate::types::message::{InitAck, SerializedMessages};
    use crate::types::session::Session;
    use crate::utils::handle_output;

    #[test]
    fn test_handle_buffer() {
        use std::io::Cursor;
        let content_size: u32 = 60;
        let _into_u8 = content_size.to_ne_bytes();
        let fake_message = r#"{"type":"segment","stream_id":"test","data":"ABCDEFGHIJKLM"}"#;

        let mut content = Vec::new();
        content.extend(_into_u8);
        content.extend(fake_message.as_bytes());

        if fake_message.as_bytes().len() != 60 {
            eprintln!("Fake message incorrect length");
            std::process::exit(0)
        }


        let mut buffer = Cursor::new(content);

        let _json = handle_input(&mut buffer).unwrap();

        eprintln!("{}", _json.to_string());

        assert_eq!(buffer.position(), 64)
    }

    #[test]
    fn test_handle_output() {
        use std::io::Cursor;
        let mut buffer = Cursor::new(Vec::<u8>::new());
        let init_test_message = InitAck { recording_id: String::from("test_id"), init: true };

        let _result = handle_output(&mut SerializedMessages::SerInitAck(init_test_message), &mut buffer);

        eprintln!("{}", buffer.position());
        assert_eq!(buffer.position(), 58)
    }

    #[test]
    #[ignore]
    fn init_session_test() {
        let mut test_session = Session::new(String::from("test_id"), Option::from(String::from("CSEP_552")));

        test_session.init_session();

        assert_eq!(test_session.destination, "/Users/abhi/LocalLectures/CSEP_552/test_id")


    }
}
