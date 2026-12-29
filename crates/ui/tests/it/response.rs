use contract::{Code, ErrorBody};
use ui::{BackendError, check, parse};

fn answered(result: Result<(), BackendError>) -> ErrorBody {
    match result {
        Err(BackendError::Answered(body)) => body,
        other => panic!("not an answer of the program: {other:?}"),
    }
}

#[test]
fn success_without_a_body_is_success() {
    assert_eq!(check(204, b""), Ok(()));
    assert_eq!(check(200, b"[]"), Ok(()));
}

#[test]
fn a_refusal_keeps_its_code_and_message() {
    let body = br#"{"code":"too-large","message":"the file is too large"}"#;
    let refusal = answered(check(413, body));
    assert_eq!(refusal.code, Code::TooLarge);
    assert_eq!(refusal.message, "the file is too large");
}

#[test]
fn a_refusal_that_cannot_be_read_is_still_an_answer() {
    let refusal = answered(check(502, b"<html>"));
    assert_eq!(refusal.code, Code::Unknown);
    assert_eq!(refusal.message, "the program answered with status 502");
}

#[test]
fn a_body_is_read_as_what_was_asked_for() {
    assert_eq!(parse::<Vec<u32>>(b"[1,2]"), Ok(vec![1, 2]));
    let unreadable = answered(parse::<u32>(b"<html>").map(drop));
    assert_eq!(unreadable.code, Code::Unknown);
    assert_eq!(
        unreadable.message,
        "the answer of the program cannot be read"
    );
}
