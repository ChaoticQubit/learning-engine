use std::path::Path;

use gate::{PageReader, ReadError, Word};
use reader_program::answer;
use wire::{PROTOCOL, Reply};

struct Refusing;

impl PageReader for Refusing {
    fn read(&self, _path: &Path) -> Result<Vec<Word>, ReadError> {
        Err(ReadError::Unreadable("no".into()))
    }
}

#[test]
fn a_request_gets_a_response_with_its_id() {
    let response = answer(&Refusing, br#"{"version":1,"id":7,"path":"p"}"#);

    assert_eq!((response.version, response.id), (PROTOCOL, 7));
    assert_eq!(response.reply, Reply::Failed("no".into()));
}

#[test]
fn another_protocol_version_is_refused_without_reading() {
    let response = answer(&Refusing, br#"{"version":2,"id":7,"path":"p"}"#);

    assert_eq!(
        response.reply,
        Reply::Failed("protocol 2 is not spoken".into())
    );
}

#[test]
fn a_line_that_is_no_request_gets_id_zero() {
    assert_eq!(answer(&Refusing, b"hello").id, 0);
}
