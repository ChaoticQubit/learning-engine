use std::collections::BTreeSet;

use contract::{Mark, MarkQuestions, MarkQuestionsState, MarkState, QuestionCard, QuestionState};

use crate::videos::told::counted;

/// The questions of a book that are asked and whose passage is on a page with
/// a kept mark.
pub fn from_marks(cards: &[QuestionCard], marks: &[Mark]) -> Vec<QuestionCard> {
    let kept = marks.iter().filter(|mark| mark.state == MarkState::Kept);
    let pages: BTreeSet<u32> = kept.map(|mark| mark.page.get()).collect();
    let ours = |card: &&QuestionCard| {
        let page = card.quotes.first().map(|quote| quote.page.get());
        card.state == QuestionState::Active && page.is_some_and(|page| pages.contains(&page))
    };
    cards.iter().filter(ours).cloned().collect()
}

pub fn writing_title(asked: &MarkQuestions) -> String {
    let title = match asked.state {
        MarkQuestionsState::Waiting => "Waiting to write",
        MarkQuestionsState::Writing => {
            return format!("Writing questions for {}", counted(asked.marks, "mark"));
        }
        MarkQuestionsState::Stopped => "Stopped",
        MarkQuestionsState::Failed => "The questions could not be written",
        MarkQuestionsState::Done | MarkQuestionsState::Idle if asked.questions > 0 => {
            return format!("{} from your marks", counted(asked.questions, "question"));
        }
        MarkQuestionsState::Done | MarkQuestionsState::Idle => "No question came of your marks",
    };
    title.to_owned()
}

/// How far the writing is, once there is something to count.
pub fn written_so_far(asked: &MarkQuestions) -> Option<String> {
    let done = (asked.marks_done > 0)
        .then(|| format!("{} of {} marks done", asked.marks_done, asked.marks))?;
    let questions = match asked.questions {
        0 => String::new(),
        many => format!(", {}", counted(many, "question")),
    };
    Some(format!("{done}{questions}"))
}
