use contract::{Code, ErrorBody};
use ui::{BackendError, Sending, after_sending, sent_words};

fn answered(code: Code, message: &str) -> BackendError {
    BackendError::Answered(ErrorBody {
        code,
        message: message.to_owned(),
    })
}

#[test]
fn how_much_has_arrived_is_said_in_megabytes() {
    assert_eq!(sent_words(0, 84_000_000), "0 of 84 MB sent");
    assert_eq!(sent_words(12_400_000, 84_000_000), "12 of 84 MB sent");
    assert_eq!(sent_words(200_000, 700_000), "0.2 of 0.7 MB sent");
}

#[test]
fn a_video_that_arrived_leaves_nothing_to_say() {
    assert_eq!(after_sending(Ok(())), None);
}

#[test]
fn a_broken_connection_can_be_sent_again() {
    let told = after_sending(Err(BackendError::NotThere));
    assert_eq!(told, Some(Sending::Broken));
}

#[test]
fn a_refusal_says_why_in_words_about_a_video() {
    let said = |why| match after_sending(Err(why)) {
        Some(Sending::Refused(said)) => said,
        other => panic!("{other:?}"),
    };
    let large = said(answered(Code::TooLarge, "the video is too large"));
    assert_eq!(large, "This video is too large. It may have up to 900 MB.");
    let kind = said(answered(Code::WrongContentType, "no"));
    assert_eq!(kind, "This is not an MP4 or MOV video.");
    let other = said(answered(Code::Unavailable, "ffmpeg is not installed"));
    assert_eq!(other, "Ffmpeg is not installed.");
}
