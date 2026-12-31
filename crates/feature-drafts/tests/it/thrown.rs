use contract::{Content, QuestionKind, Wanted};
use feature_drafts::{Book, Draft, Drafts, Hand, Thrown};
use gateway_model::ModelError;
use serde_json::json;
use testkit::ScriptedModel;

use crate::scripted::{
    PASSAGE, Said, faultless, good, held, material, quote, reply, said, typed, wish,
};

/// What one wish for one question threw out, and the held questions it was
/// told that one repeats.
#[derive(Default)]
struct Noting {
    thrown: Vec<Thrown>,
    repeated: Vec<Vec<usize>>,
}

impl Hand for Noting {
    fn hand(&mut self, _draft: Draft) {}

    fn thrown(&mut self, why: Thrown) {
        self.thrown.push(why);
    }

    fn repeated(&mut self, held: &[usize]) {
        self.repeated.push(held.to_vec());
    }
}

async fn noted(replies: Vec<Said>, held: &[Content], wanted: Wanted) -> Noting {
    let empty = || reply(&[]);
    let replies = replies.into_iter().chain([empty(), empty()]);
    let model = std::sync::Arc::new(ScriptedModel::saying(replies));
    let drafts = Drafts::new(model, std::sync::Arc::new(|| true));
    let mut to = Noting::default();
    let material = material(&quote(PASSAGE));
    let book = Book { questions: held };
    let done = drafts.write(&material, wanted, book, &mut to).await;
    done.expect("the model answers");
    to
}

/// What was thrown out, without repeats in a row.
async fn thrown(replies: Vec<Said>, held: &[Content]) -> Vec<Thrown> {
    let mut all = noted(replies, held, wish(1)).await.thrown;
    all.dedup();
    all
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
    let held = held("What does James call the fly-wheel of society?", "Habit");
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

#[tokio::test]
async fn a_repeat_names_every_held_question_it_repeats() {
    let held = [
        held("What slows a turning wheel?", "A brake"),
        held("What does James call the fly-wheel of society?", "Habit"),
        held("What keeps the fisherman at sea through winter?", "Habit"),
    ];
    let typed_only = Wanted::new(vec![QuestionKind::Typed], 1).expect("a fair wish");
    let to = noted(vec![reply(&[good()])], &held, typed_only).await;
    assert_eq!(to.repeated, [vec![1, 2]]);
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
