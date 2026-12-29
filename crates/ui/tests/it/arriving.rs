use contract::Code;
use ui::{About, BackendError, Proposing, Round};

use crate::proposing::{id, question, said};

fn writing(numbers: &[u128]) -> (Proposing, u32) {
    let mut proposing = Proposing::default();
    let ticket = proposing.ask(About::Page).expect("not writing");
    for &number in numbers {
        proposing.came(ticket, question(number));
    }
    (proposing, ticket)
}

fn shown(proposing: &Proposing) -> Vec<u128> {
    let number = |id: contract::QuestionId| id.uuid().as_u128();
    let proposals = proposing.proposals().iter();
    proposals.map(|one| number(one.question.id)).collect()
}

#[test]
fn a_question_is_there_and_can_be_kept_while_more_are_written() {
    let (mut proposing, ticket) = writing(&[1]);

    assert!(proposing.round == Round::Writing(About::Page));
    assert!(proposing.keep(id(1)).is_some());
    proposing.came(ticket, question(2));
    assert_eq!(shown(&proposing), [1, 2]);
    assert!(proposing.proposals()[0].keeping);
}

#[test]
fn the_wait_says_one_quiet_line_once_a_question_is_there() {
    let (proposing, _) = writing(&[1]);
    assert_eq!(proposing.status(), "More questions are coming.");
}

#[test]
fn each_question_that_comes_is_said_once() {
    let (mut proposing, ticket) = writing(&[]);
    assert_eq!(proposing.announcement(), "");
    proposing.came(ticket, question(1));
    assert_eq!(proposing.announcement(), "Question 1 is ready.");
    proposing.came(ticket, question(2));
    assert_eq!(proposing.announcement(), "Question 2 is ready.");

    proposing.remove(id(1));
    proposing.ended(ticket, Ok(()));
    assert_eq!(proposing.announcement(), "Question 2 is ready.");

    proposing.ask(About::Page).expect("not writing");
    assert_eq!(proposing.announcement(), "");
}

#[test]
fn stopping_keeps_what_came_and_takes_nothing_more() {
    let (mut proposing, ticket) = writing(&[1]);
    proposing.stop();
    proposing.came(ticket, question(2));
    proposing.ended(ticket, Err(BackendError::NotThere));

    assert_eq!(shown(&proposing), [1]);
    assert_eq!(proposing.round, Round::Done);
}

#[test]
fn stopping_before_the_first_question_leaves_nothing() {
    let (mut proposing, _) = writing(&[]);
    proposing.stop();
    assert_eq!(proposing.round, Round::Idle);
}

#[test]
fn an_error_after_some_questions_keeps_them_and_offers_another_try() {
    let (mut proposing, ticket) = writing(&[1]);
    let why = said(Code::Unavailable, "the model took too long");
    proposing.ended(ticket, Err(why));

    assert_eq!(shown(&proposing), [1]);
    assert!(matches!(&proposing.round, Round::Failed(said) if said == "The model took too long."));
    assert_eq!(proposing.button(About::Page), "Try again");
    assert!(proposing.keep(id(1)).is_some());
}

#[test]
fn an_error_before_the_first_question_offers_the_same_wish() {
    let (mut proposing, ticket) = writing(&[]);
    proposing.ended(ticket, Err(BackendError::NotThere));
    assert_eq!(
        proposing.button(About::Page),
        "Make questions from this page"
    );
}

#[test]
fn removing_the_only_question_does_not_end_the_wait() {
    let (mut proposing, ticket) = writing(&[1]);
    proposing.remove(id(1));
    assert_eq!(proposing.round, Round::Writing(About::Page));
    proposing.came(ticket, question(2));
    assert_eq!(shown(&proposing), [2]);
}

#[test]
fn an_end_after_every_question_was_removed_is_not_a_search_without_result() {
    let (mut proposing, ticket) = writing(&[1]);
    proposing.remove(id(1));
    proposing.ended(ticket, Ok(()));
    assert_eq!(proposing.round, Round::Idle);
}

#[test]
fn a_new_wish_takes_the_questions_of_the_last_one_away() {
    let (mut proposing, ticket) = writing(&[1]);
    proposing.ended(ticket, Err(BackendError::NotThere));
    proposing.ask(About::Page).expect("not writing");
    assert!(proposing.proposals().is_empty());
}

#[test]
fn a_question_of_a_wish_given_up_never_lands() {
    let (mut proposing, old) = writing(&[]);
    proposing.stop();
    proposing.ask(About::Picked).expect("not writing");
    proposing.came(old, question(1));
    assert!(proposing.proposals().is_empty());
}

#[test]
fn an_answer_that_breaks_off_after_some_questions_says_so_in_one_sentence() {
    let (mut proposing, ticket) = writing(&[1]);
    proposing.ended(ticket, Err(BackendError::NotThere));

    assert_eq!(
        proposing.round,
        Round::Failed("The writing broke off.".to_owned())
    );
}
