use contract::{
    BookId, CharRange, ChoiceContent, Code, Content, DraftQuestions, ErrorBody, NewQuestion,
    PageIndex, QuestionId, Quote,
};
use ui::{About, BackendError, Proposing, Round, shown};
use uuid::Uuid;

use crate::intent::content as typed;
use crate::listing::gap;

fn passage(text: &str) -> Quote {
    Quote {
        page: PageIndex::new(0),
        range: CharRange::new(0, 5).expect("a range"),
        text: text.to_owned(),
        boxes: Vec::new(),
    }
}

fn id(number: u128) -> QuestionId {
    QuestionId::from_uuid(Uuid::from_u128(number))
}

fn asked(content: Content) -> NewQuestion {
    NewQuestion {
        id: id(1),
        book: BookId::from_uuid(Uuid::from_u128(9)),
        content,
        quotes: vec![passage("first")],
    }
}

fn drafts(numbers: &[u128]) -> Result<DraftQuestions, BackendError> {
    let question = |&number: &u128| NewQuestion {
        id: id(number),
        ..asked(typed("What?"))
    };
    Ok(DraftQuestions {
        questions: numbers.iter().map(question).collect(),
    })
}

fn said(code: Code, message: &str) -> BackendError {
    BackendError::Answered(ErrorBody {
        code,
        message: message.to_owned(),
    })
}

fn offered(numbers: &[u128]) -> Proposing {
    let mut proposing = Proposing::default();
    let ticket = proposing.ask(About::Page).expect("not waiting");
    proposing.reply(ticket, drafts(numbers));
    proposing
}

#[test]
fn the_reply_brings_the_proposals_of_the_wait_it_was_asked_in() {
    let mut proposing = Proposing::default();
    let ticket = proposing.ask(About::Page).unwrap();

    assert_eq!(proposing.round, Round::Waiting(About::Page));
    assert!(proposing.ask(About::Picked).is_none());

    proposing.reply(ticket, drafts(&[1, 2]));
    assert_eq!(proposing.proposals().len(), 2);
}

#[test]
fn the_wait_says_what_the_questions_are_about() {
    let said = |about| {
        let mut proposing = Proposing::default();
        proposing.ask(about).unwrap();
        proposing.status()
    };
    let wait = "This can take a minute or two.";
    let page = format!("The AI is writing questions about this page. {wait}");
    let picked = format!("The AI is writing questions about the picked words. {wait}");

    assert_eq!(said(About::Page), page);
    assert_eq!(said(About::Picked), picked);
}

#[test]
fn a_reply_to_a_wait_given_up_changes_nothing() {
    let mut proposing = Proposing::default();
    let old = proposing.ask(About::Page).unwrap();
    proposing.stop();
    assert!(matches!(proposing.round, Round::Idle));
    proposing.reply(old, drafts(&[1]));
    assert!(proposing.proposals().is_empty());

    let new = proposing.ask(About::Picked).unwrap();
    proposing.reply(old, drafts(&[1]));
    assert!(matches!(proposing.round, Round::Waiting(_)));
    proposing.reply(new, drafts(&[]));
    assert!(matches!(proposing.round, Round::NoneFound));
}

#[test]
fn what_went_wrong_is_said_in_words() {
    let failures = [
        (
            said(Code::NoModel, "the model is not installed"),
            "The model is not installed.",
        ),
        (
            said(Code::Unavailable, "the model took too long"),
            "The model took too long.",
        ),
        (
            BackendError::NotThere,
            "The program is not running. Start it, then try again.",
        ),
    ];
    for (why, words) in failures {
        let mut proposing = Proposing::default();
        let ticket = proposing.ask(About::Page).unwrap();
        proposing.reply(ticket, Err(why));
        assert!(matches!(&proposing.round, Round::Failed(said) if said == words));
    }
}

#[test]
fn each_state_has_its_line() {
    let mut proposing = Proposing::default();
    assert_eq!(proposing.status(), "");
    let ticket = proposing.ask(About::Page).unwrap();
    assert_eq!(
        proposing.status(),
        "The AI is writing questions about this page. This can take a minute or two."
    );
    proposing.reply(ticket, drafts(&[]));
    assert_eq!(
        proposing.status(),
        "The AI found no good question here. Try again, or pick other words."
    );
    assert_eq!(offered(&[1]).status(), "1 question proposed.");
    assert_eq!(offered(&[1, 2]).status(), "2 questions proposed.");
}

#[test]
fn a_keep_that_failed_sends_the_very_same_question_again() {
    let mut proposing = offered(&[1]);
    let sent = proposing.keep(id(1)).unwrap();
    assert!(proposing.keep(id(1)).is_none());
    proposing.remove(id(1));
    assert_eq!(proposing.proposals().len(), 1);

    proposing.not_kept(id(1), &BackendError::NotThere);
    assert!(proposing.proposals()[0].failed.is_some());

    assert_eq!(proposing.keep(id(1)), Some(sent));
    assert!(proposing.proposals()[0].failed.is_none());
}

#[test]
fn a_kept_proposal_shows_what_was_kept_and_is_not_sent_again() {
    let mut proposing = offered(&[1]);
    proposing.kept(id(1), typed("Changed?"));

    let proposal = &proposing.proposals()[0];
    assert!(proposal.kept);
    assert_eq!(proposal.question.content, typed("Changed?"));
    assert!(proposing.keep(id(1)).is_none());
}

#[test]
fn removing_the_last_proposal_leaves_nothing() {
    let mut proposing = offered(&[1, 2]);
    proposing.remove(id(1));
    assert_eq!(proposing.proposals().len(), 1);
    proposing.remove(id(2));
    assert!(matches!(proposing.round, Round::Idle));
}

#[test]
fn a_proposal_shows_its_question_its_answer_and_the_wrong_options() {
    assert_eq!(shown(&asked(typed("What?"))).answer, "a");

    let cloze = shown(&asked(gap()));
    assert_eq!(
        (cloze.question.as_str(), cloze.answer.as_str()),
        ("The ____ turns.", "wheel")
    );

    let choice = shown(&asked(Content::Choice(ChoiceContent {
        prompt: "Which?".to_owned(),
        options: vec!["x".to_owned(), "y".to_owned(), "z".to_owned()],
        right: 1,
    })));
    assert_eq!(choice.answer, "y");
    assert_eq!(choice.wrong, ["x", "z"]);
}

#[test]
fn each_proposal_shows_its_own_quote() {
    let first = asked(typed("One?"));
    let second = NewQuestion {
        quotes: vec![passage("second"), passage("third")],
        ..asked(typed("Two?"))
    };

    assert_eq!(shown(&first).quoted, ["first"]);
    assert_eq!(shown(&second).quoted, ["second", "third"]);
}

#[test]
fn a_new_wish_waits_for_a_change_or_a_keep_under_way() {
    let mut proposing = offered(&[1]);
    proposing.change(id(1), true);
    assert_eq!(
        proposing.held(),
        Some("Finish the change you started first.")
    );
    assert!(proposing.ask(About::Picked).is_none());
    assert_eq!(proposing.proposals().len(), 1);

    proposing.change(id(1), false);
    proposing.keep(id(1));
    assert_eq!(proposing.held(), Some("Wait until the question is kept."));
    assert!(proposing.ask(About::Picked).is_none());

    proposing.not_kept(id(1), &BackendError::NotThere);
    assert_eq!(proposing.held(), None);
    assert!(proposing.ask(About::Picked).is_some());
}
