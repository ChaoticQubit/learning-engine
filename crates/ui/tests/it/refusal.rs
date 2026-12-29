use contract::{Code, ErrorBody};
use ui::{BackendError, refusal};

fn said(code: Code) -> String {
    refusal(&BackendError::Answered(ErrorBody {
        code,
        message: "the program's words".to_owned(),
    }))
}

#[test]
fn a_refused_file_is_explained_in_plain_words() {
    assert!(said(Code::TooLarge).contains("too large"));
    assert!(said(Code::Locked).contains("password"));
    assert!(said(Code::BadFile).contains("damaged"));
    assert!(said(Code::NotReadable).contains("could not be read"));
    assert!(said(Code::WrongContentType).contains("PDF"));
}

#[test]
fn a_book_that_is_too_large_is_told_both_limits() {
    let said = said(Code::TooLarge);
    assert!(
        said.contains("500 MB") && said.contains("5000 pages"),
        "{said}"
    );
}

#[test]
fn any_other_answer_keeps_what_the_program_said() {
    assert_eq!(said(Code::Internal), "The program's words.");
}

#[test]
fn a_silent_program_is_said_not_to_be_running() {
    assert_eq!(
        refusal(&BackendError::NotThere),
        "The program is not running. Start it, then try again."
    );
}

#[test]
fn a_book_that_takes_too_long_is_said_in_the_program_s_words() {
    let why = BackendError::Answered(ErrorBody {
        code: Code::Refused,
        message: "reading this book takes too long".to_owned(),
    });

    assert_eq!(refusal(&why), "Reading this book takes too long.");
}
