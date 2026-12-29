use contract::{ChoiceContent, ClozeContent, Content, TypedContent};
use ui::{Draft, Kind, words_of};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| (*word).to_owned()).collect()
}

fn typed(kind: Kind, prompt: &str, answer: &str, others: &str) -> Draft {
    let mut draft = Draft::new("Habit is the fly-wheel.");
    draft.kind = kind;
    draft.prompt = prompt.to_owned();
    draft.answer = answer.to_owned();
    draft.others = others.to_owned();
    draft
}

#[test]
fn a_question_and_its_answers_are_trimmed_and_blank_lines_left_out() {
    let draft = typed(Kind::Typed, " What? ", " a wheel ", "the wheel\n\n  ");
    let expected = Content::Typed(TypedContent {
        prompt: "What?".to_owned(),
        accepted: words(&["a wheel", "the wheel"]),
        wrong: Vec::new(),
    });
    assert_eq!(draft.content(0), Ok(expected));
}

#[test]
fn a_blanked_word_keeps_its_punctuation_in_the_sentence() {
    let mut draft = Draft::new("Habit is the fly-wheel.");
    draft.kind = Kind::Cloze;
    assert_eq!(words_of(&draft.text).len(), 4);
    assert!(draft.content(0).is_err());

    draft.pick(3);
    let expected = Content::Cloze(ClozeContent {
        before: "Habit is the ".to_owned(),
        after: ".".to_owned(),
        accepted: words(&["fly-wheel"]),
        wrong: Vec::new(),
    });
    assert_eq!(draft.content(0), Ok(expected));
}

#[test]
fn a_gap_needs_something_around_it() {
    let mut draft = Draft::new("Habit");
    draft.kind = Kind::Cloze;
    draft.pick(0);
    assert!(draft.content(0).is_err());
}

#[test]
fn the_right_option_stands_where_the_seed_puts_it() {
    let draft = typed(Kind::Choice, "Which?", "right", "one\ntwo");
    for seed in 0..6 {
        let Ok(Content::Choice(choice)) = draft.content(seed) else {
            panic!("a choice");
        };
        assert_eq!(choice.right, seed % 3);
        assert_eq!(choice.options[choice.right], "right");
        assert_eq!(choice.options.len(), 3);
    }
}

#[test]
fn what_is_missing_or_doubled_is_said() {
    for (kind, prompt, answer, others) in [
        (Kind::Typed, "", "a", ""),
        (Kind::Typed, "q", " ", ""),
        (Kind::Choice, "q", "a", ""),
        (Kind::Choice, "q", "a", "a"),
        (Kind::Choice, "q", "a", "1\n2\n3\n4\n5\n6\n7\n8"),
        (Kind::Choice, "", "a", "b"),
    ] {
        let draft = typed(kind, prompt, answer, others);
        assert!(
            draft.content(0).is_err(),
            "{prompt:?} {answer:?} {others:?}"
        );
    }
}

#[test]
fn an_edit_starts_from_what_is_saved_and_gives_it_back() {
    let saved = [
        Content::Typed(TypedContent {
            prompt: "What?".to_owned(),
            accepted: words(&["a", "b"]),
            wrong: words(&["c"]),
        }),
        Content::Cloze(ClozeContent {
            before: "The (".to_owned(),
            after: ") is here, the end.".to_owned(),
            accepted: words(&["wheel"]),
            wrong: words(&["cart"]),
        }),
        Content::Choice(ChoiceContent {
            prompt: "Which?".to_owned(),
            options: words(&["x", "y", "z"]),
            right: 1,
        }),
    ];
    for content in saved {
        assert_eq!(Draft::from_content(&content).content(2), Ok(content));
    }
}

#[test]
fn a_blanked_phrase_stays_whole_until_another_word_is_picked() {
    let saved = Content::Cloze(ClozeContent {
        before: "Habit is the ".to_owned(),
        after: " of society.".to_owned(),
        accepted: words(&["enormous fly-wheel"]),
        wrong: Vec::new(),
    });
    let mut draft = Draft::from_content(&saved);
    assert_eq!(draft.content(0), Ok(saved));
    let blanked: Vec<bool> = (0..7).map(|word| draft.blanks(word)).collect();
    assert_eq!(blanked, [false, false, false, true, true, false, false]);

    draft.pick(3);
    assert!(draft.blanks(3) && !draft.blanks(4));
    draft.pick(4);
    assert!(draft.blanks(4) && !draft.blanks(3));
    let Ok(Content::Cloze(changed)) = draft.content(0) else {
        panic!("not a cloze");
    };
    assert_eq!(changed.accepted, words(&["fly-wheel"]));
}

#[test]
fn a_proposal_without_a_gap_can_still_be_blanked_in_its_passage() {
    let typed = Content::Typed(TypedContent {
        prompt: "What?".to_owned(),
        accepted: words(&["a wheel"]),
        wrong: Vec::new(),
    });
    let draft = Draft::from_proposal(&typed, "Habit is the fly-wheel.");
    assert_eq!(words_of(&draft.text).len(), 4);
    assert_eq!(draft.content(0), Ok(typed));
}
