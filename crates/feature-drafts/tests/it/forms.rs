use contract::{ChoiceContent, ClozeContent, Content, QuestionKind, TypedContent};
use feature_drafts::{Form, open_forms};

use QuestionKind::{Blank, Choice, Typed};

const EVERY_KIND: [QuestionKind; 3] = [Typed, Blank, Choice];

fn made(counts: &[(Form, usize)]) -> Vec<Form> {
    let each = counts.iter();
    each.flat_map(|&(form, count)| std::iter::repeat_n(form, count))
        .collect()
}

#[test]
fn every_form_is_open_for_a_book_without_questions() {
    let all = [
        Form::Choice,
        Form::Truth,
        Form::Gap,
        Form::Short,
        Form::Words,
    ];
    assert_eq!(open_forms(&EVERY_KIND, &[]), all);
}

#[test]
fn a_form_with_more_than_three_in_ten_is_closed() {
    let questions = made(&[(Form::Choice, 4), (Form::Short, 3), (Form::Words, 3)]);
    let open = [Form::Truth, Form::Gap, Form::Short, Form::Words];
    assert_eq!(open_forms(&EVERY_KIND, &questions), open);
}

#[test]
fn one_question_alone_closes_nothing() {
    let open = open_forms(&EVERY_KIND, &[Form::Choice]);
    assert_eq!(open.len(), 5);
}

#[test]
fn some_form_stays_open_however_the_book_looks() {
    let questions = made(&[(Form::Choice, 5), (Form::Truth, 5)]);
    let open = [Form::Gap, Form::Short, Form::Words];
    assert_eq!(open_forms(&EVERY_KIND, &questions), open);
}

#[test]
fn kinds_chosen_by_hand_win_over_the_shares() {
    let questions = made(&[(Form::Choice, 9), (Form::Truth, 9)]);
    let cases = [
        (&[Choice][..], &[Form::Choice, Form::Truth][..]),
        (&[Blank], &[Form::Gap]),
        (&[Typed], &[Form::Short, Form::Words]),
        (&[Choice, Blank], &[Form::Choice, Form::Truth, Form::Gap]),
    ];
    for (kinds, forms) in cases {
        assert_eq!(open_forms(kinds, &questions), forms, "{kinds:?}");
    }
}

fn typed(answer: &str) -> Content {
    Content::Typed(TypedContent {
        prompt: "What?".into(),
        accepted: vec![answer.into()],
        wrong: Vec::new(),
    })
}

fn choice(options: &[&str]) -> Content {
    Content::Choice(ChoiceContent {
        prompt: "Which?".into(),
        options: options.iter().map(|&option| option.into()).collect(),
        right: 0,
    })
}

#[test]
fn a_stored_question_tells_its_form() {
    let gap = Content::Cloze(ClozeContent {
        before: "A ".into(),
        after: ".".into(),
        accepted: vec!["gap".into()],
        wrong: Vec::new(),
    });
    let cases = [
        (choice(&["True", "False"]), Form::Truth),
        (choice(&["False", "True"]), Form::Truth),
        (choice(&["Law", "War"]), Form::Choice),
        (gap, Form::Gap),
        (typed("the fly wheel of society"), Form::Words),
        (typed("the enormous fly wheel"), Form::Short),
    ];
    for (content, form) in cases {
        assert_eq!(Form::of(&content), form, "{content:?}");
    }
}
