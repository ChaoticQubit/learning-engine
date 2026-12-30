use std::sync::Arc;

use serde_json::json;
use testkit::ScriptedModel;

use feature_drafts::{Book, Drafts};

use crate::scripted::{faultless, material, quote, reply, said, wish};

const NOTES: &str = "Notes on the body name adduction, afferent, sulfate, nitrate, ileum, perineal, right, to the heart, one, 70, DNA, heart, sodium, links, Adduktion, Co, क and the left half.";

/// The question, its key and the answer the check gives without seeing it.
type Pair = (&'static str, &'static str, &'static str);

const PLAIN: &str = "Which word do the notes give?";

const OTHER: [Pair; 26] = [
    (PLAIN, "adduction", "Abduction"),
    (PLAIN, "afferent", "efferent"),
    (PLAIN, "sulfate", "sulfite"),
    (PLAIN, "nitrate", "nitrite"),
    (PLAIN, "ileum", "ilium"),
    (PLAIN, "perineal", "peroneal"),
    (PLAIN, "right", "The left, not the right"),
    (PLAIN, "to the heart", "Not to the heart"),
    (PLAIN, "adduction", "It is abduction, not adduction"),
    (PLAIN, "one", "one hundred"),
    (PLAIN, "70", "70 to 80 a minute"),
    (PLAIN, "70", "about 70"),
    (PLAIN, "Co", "CO"),
    (PLAIN, "क", "क्"),
    (
        "How many of the hundred senators vote first?",
        "one",
        "one hundred",
    ),
    ("What is the dose in adults?", "70", "70 in adults"),
    (
        "Which movement is not the same as the other?",
        "adduction",
        "not adduction",
    ),
    (
        "Which movement is it that isn't outward?",
        "adduction",
        "It isn't adduction",
    ),
    (
        "Which goes with potassium in the cell?",
        "sodium",
        "sodium and potassium",
    ),
    (
        "Which of the two is the other side of abduction?",
        "adduction",
        "adduction abduction",
    ),
    (
        "What does the heart receive blood from?",
        "right",
        "from the right",
    ),
    (
        "Where is the blood of the lungs sent?",
        "to the heart",
        "lungs to the heart",
    ),
    (
        "Welche Bewegung ist nicht die Abduktion?",
        "Adduktion",
        "nicht Adduktion",
    ),
    (
        "Welche Bewegung ist in keinem Gelenk?",
        "Adduktion",
        "Adduktion in keinem Gelenk",
    ),
    ("Welke kant is niet rechts?", "links", "links of rechts"),
    ("Which half is it?", "the left half", "the right half"),
];

const SAME: [Pair; 9] = [
    (
        "Through what does the heart send blood?",
        "right",
        "Via the right",
    ),
    (PLAIN, "adduction", "Adduction."),
    ("What is short for deoxyribose nucleic acid?", "DNA", "dna"),
    (PLAIN, "to the heart", "To the heart"),
    (PLAIN, "70", "70."),
    (PLAIN, "heart", "The heart"),
    (PLAIN, "adduction", "It is adduction"),
    (
        "Which half of the heart sends blood to the body?",
        "the left half",
        "the left half of the heart",
    ),
    (PLAIN, "right", "\"right\""),
];

async fn kept(kind: &str, question: &str, key: &str, theirs: &str) -> bool {
    let question = json!({
        "proof": "Notes on the body",
        "kind": kind,
        "question": question,
        "answer": key,
        "wrong": [],
    });
    let answer = json!({"why": "", "answer": theirs, "stated": "yes"});
    let empty = || reply(&[]);
    let replies = [
        reply(&[question]),
        faultless(),
        said(answer),
        empty(),
        empty(),
    ];
    let model = Arc::new(ScriptedModel::saying(replies));
    let drafts = Drafts::new(model, Arc::new(|| true));
    let mut made = Vec::new();
    let material = material(&quote(NOTES));
    let book = Book { questions: &[] };
    let done = drafts.propose(&material, wish(1), book, &mut made).await;
    done.expect("the model answers");
    !made.is_empty()
}

/// The pairs that are kept as `expected` says they must not be.
async fn astray(pairs: &[Pair], expected: bool) -> Vec<String> {
    let mut astray = Vec::new();
    for &(question, key, theirs) in pairs {
        let gap = format!("{question} It is ___.");
        for (kind, question) in [("short", question), ("blank", gap.as_str())] {
            if kept(kind, question, key, theirs).await != expected {
                astray.push(format!("{kind} {question} {key} / {theirs}"));
            }
        }
    }
    astray
}

#[tokio::test]
async fn a_blind_answer_that_says_another_thing_drops_the_question() {
    assert_eq!(astray(&OTHER, false).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_blind_answer_that_says_the_key_keeps_the_question() {
    assert_eq!(astray(&SAME, true).await, Vec::<String>::new());
}
