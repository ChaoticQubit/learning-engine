use contract::{Code, ErrorBody};
use pinned::pinned;
use serde::Deserialize;
use serde::de::value::{self, StrDeserializer};

#[test]
fn every_code_is_written_in_kebab_case() {
    let codes = [
        (Code::NotFound, r#""not-found""#),
        (Code::Refused, r#""refused""#),
        (Code::TooLarge, r#""too-large""#),
        (Code::BadFile, r#""bad-file""#),
        (Code::Locked, r#""locked""#),
        (Code::NotReadable, r#""not-readable""#),
        (Code::Unavailable, r#""unavailable""#),
        (Code::Internal, r#""internal""#),
        (Code::BadRequest, r#""bad-request""#),
        (Code::WrongContentType, r#""wrong-content-type""#),
        (Code::NotAllowed, r#""not-allowed""#),
        (Code::NoModel, r#""no-model""#),
        (Code::OutOfDate, r#""out-of-date""#),
        (Code::Unknown, r#""unknown""#),
    ];
    for (code, word) in codes {
        pinned(code, word);
    }
}

#[test]
fn an_error_body_is_a_code_and_a_sentence() {
    let body = ErrorBody {
        code: Code::NotFound,
        message: "not found".into(),
    };
    pinned(body, r#"{"code":"not-found","message":"not found"}"#);
}

#[test]
fn a_code_of_a_newer_app_still_parses() {
    let word = StrDeserializer::<value::Error>::new("out-of-ink");
    assert_eq!(Code::deserialize(word), Ok(Code::Unknown));
}
