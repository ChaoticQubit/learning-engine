use contract::{Content, TypedContent};
use feature_drafts::{Book, Draft, Drafts, Hand, Thrown};
use gateway_model::ModelError;
use serde_json::json;
use testkit::ScriptedModel;

use crate::scripted::{PASSAGE, Said, faultless, good, material, quote, reply, said, typed, wish};

/// What one wish for one question threw out, without repeats in a row.
#[derive(Default)]
struct Noting(Vec<Thrown>);

impl Hand for Noting {
    fn hand(&mut self, _draft: Draft) {}

    fn thrown(&mut self, why: Thrown) {
        self.0.push(why);
    }
}

async fn thrown(replies: Vec<Said>, held: &[Content]) -> Vec<Thrown> {
    let empty = || reply(&[]);
    let replies = replies.into_iter().chain([empty(), empty()]);
    let model = std::sync::Arc::new(ScriptedModel::saying(replies));
    let drafts = Drafts::new(model, std::sync::Arc::new(|| true));
    let mut to = Noting::default();
    let material = material(&quote(PASSAGE));
    let book = Book { questions: held };
    let done = drafts.write(&material, wish(1), book, &mut to).await;
    done.expect("the model answers");
    to.0.dedup();
    to.0
}

#[tokio::test]
async fn a_reply_with_no_question_says_that_none_was_proposed() {
    assert_eq!(thrown(vec![reply(&[])], &[]).await, [Thrown::NoneProposed]);
}

#[tokio::test]
async fn an_unusable_reply_says_in_which_way() {
    let cases = [
        (Err(ModelError::Refused), Thrown::Declined),
        (Err(ModelError::CutOff), Thrown::CutOff),
        (Err(ModelError::BadReply), Thrown::BadReply),
        (Ok("{}".to_owned()), Thrown::BadReply),
    ];
    for (first, why) in cases {
        let all = thrown(vec![first], &[]).await;
        assert_eq!(all, [why, Thrown::NoneProposed]);
    }
}

#[tokio::test]
async fn a_dropped_question_names_the_check_that_dropped_it() {
    let mut unproven = good();
    unproven["proof"] = json!("habit is the engine of society");
    let all = thrown(vec![reply(&[unproven])], &[]).await;
    assert_eq!(all, [Thrown::ProofMissing, Thrown::NoneProposed]);
}

#[tokio::test]
async fn each_later_check_names_itself() {
    let held = Content::Typed(TypedContent {
        prompt: "What does James call the fly-wheel of society?".into(),
        accepted: vec!["Habit".into()],
        wrong: Vec::new(),
    });
    let all = thrown(vec![reply(&[good()])], &[held]).await;
    assert_eq!(all, [Thrown::Known, Thrown::NoneProposed]);
    let faulted = said(json!({"why": "", "fault": "vague"}));
    let all = thrown(vec![reply(&[good()]), faulted], &[]).await;
    assert_eq!(all, [Thrown::SecondLook, Thrown::NoneProposed]);
    let other = said(json!({"why": "", "answer": "a brake", "stated": "no"}));
    let second = typed("Whom does habit keep within ordinance?", "All of us");
    let all = thrown(vec![reply(&[second]), faultless(), other], &[]).await;
    assert_eq!(all, [Thrown::KeyDisagrees, Thrown::NoneProposed]);
}

#[test]
fn every_check_is_said_in_fixed_words_and_the_furthest_ranks_highest() {
    assert!(Thrown::NoneProposed < Thrown::BadReply);
    assert!(Thrown::BadReply < Thrown::ProofMissing);
    assert!(Thrown::ProofMissing < Thrown::SecondLook);
    assert!(Thrown::SecondLook < Thrown::KeyDisagrees);
    assert!(Thrown::KeyDisagrees < Thrown::NotQuotable);
    assert_eq!(
        Thrown::SecondLook.words(),
        "the second look did not pass it"
    );
}
