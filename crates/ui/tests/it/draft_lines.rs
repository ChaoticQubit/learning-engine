use contract::{BookId, Code, DraftLine, ErrorBody, NewQuestion, PageIndex, QuestionId, Quote};
use ui::{BackendError, DraftLines, MOST_LINE};
use uuid::Uuid;

use crate::intent::content;

fn question(number: u128) -> NewQuestion {
    let text = "Die Mühle dreht sich, 水車.".to_owned();
    NewQuestion {
        id: QuestionId::from_uuid(Uuid::from_u128(number)),
        book: BookId::from_uuid(Uuid::from_u128(9)),
        content: content("Wäre das so?"),
        quotes: vec![Quote {
            page: PageIndex::new(0),
            range: contract::CharRange::new(0, 5).expect("a range"),
            text,
            boxes: Vec::new(),
        }],
    }
}

fn line(said: &DraftLine) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(said).expect("a line");
    bytes.push(b'\n');
    bytes
}

fn asked(number: u128) -> Vec<u8> {
    line(&DraftLine::Question(question(number)))
}

fn end(made: u8) -> Vec<u8> {
    line(&DraftLine::End { made })
}

type Read = (Vec<NewQuestion>, Result<bool, BackendError>);

fn read(lines: &mut DraftLines, pieces: &[&[u8]]) -> Read {
    let mut came = Vec::new();
    let mut ended = Ok(false);
    for piece in pieces {
        ended = lines.read(piece, &mut |question| came.push(question));
        if ended.is_err() {
            break;
        }
    }
    (came, ended)
}

#[test]
fn a_line_cut_at_any_byte_is_read_the_same() {
    let answer = [asked(1), asked(2), end(2)].concat();
    for at in 0..=answer.len() {
        let mut lines = DraftLines::new(2);
        let (came, ended) = read(&mut lines, &[&answer[..at], &answer[at..]]);
        assert_eq!(came, [question(1), question(2)], "cut at {at}");
        assert_eq!(ended, Ok(true), "cut at {at}");
        assert_eq!(lines.closed(), Ok(()));
    }
}

#[test]
fn a_question_is_handed_over_before_the_next_line_is_there() {
    let mut lines = DraftLines::new(2);
    let (came, ended) = read(&mut lines, &[&asked(1)]);
    assert_eq!(came, [question(1)]);
    assert_eq!(ended, Ok(false));
}

#[test]
fn a_line_that_is_not_understood_and_a_repeated_question_are_passed_over() {
    let unknown = b"{\"notice\":\"later\"}\n".to_vec();
    let answer = [unknown, asked(1), asked(1), asked(2), end(2)].concat();
    let (came, ended) = read(&mut DraftLines::new(2), &[&answer]);
    assert_eq!(came, [question(1), question(2)]);
    assert_eq!(ended, Ok(true));
}

#[test]
fn an_end_without_a_question_is_a_full_answer() {
    let mut lines = DraftLines::new(3);
    let (came, ended) = read(&mut lines, &[&end(0)]);
    assert!(came.is_empty());
    assert_eq!(ended, Ok(true));
    assert_eq!(lines.closed(), Ok(()));
}

#[test]
fn an_answer_that_breaks_off_is_no_answer() {
    let mut lines = DraftLines::new(2);
    let half = asked(2);
    let (came, _) = read(&mut lines, &[&asked(1), &half[..half.len() / 2]]);
    assert_eq!(came, [question(1)]);
    assert_eq!(lines.closed(), Err(BackendError::NotThere));
}

#[test]
fn an_error_in_the_middle_keeps_what_came_before_it() {
    let why = ErrorBody {
        code: Code::Unavailable,
        message: "the model took too long".to_owned(),
    };
    let answer = [asked(1), line(&DraftLine::Error(why.clone())), asked(2)].concat();
    let (came, ended) = read(&mut DraftLines::new(2), &[&answer]);
    assert_eq!(came, [question(1)]);
    assert_eq!(ended, Err(BackendError::Answered(why)));
}

#[test]
fn a_line_too_long_is_not_held() {
    let endless = vec![b'x'; MOST_LINE];
    let mut lines = DraftLines::new(1);
    assert_eq!(read(&mut lines, &[&endless]).1, Ok(false));
    assert!(matches!(
        read(&mut lines, &[b"x"]).1,
        Err(BackendError::Answered(body)) if body.code == Code::Unknown
    ));
}

#[test]
fn more_questions_than_asked_for_are_not_taken() {
    let answer = [asked(1), asked(2)].concat();
    let (came, ended) = read(&mut DraftLines::new(1), &[&answer]);
    assert_eq!(came, [question(1)]);
    assert!(ended.is_err());
}
