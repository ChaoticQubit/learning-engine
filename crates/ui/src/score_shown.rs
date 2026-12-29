use contract::BookScore;

use crate::error::BackendError;
use crate::refusal::refusal;

/// What stands under one book about how well it is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreShown {
    Waiting,
    NoQuestions,
    Known(ScoreWords),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreWords {
    pub points: String,
    /// The same number as a share of the book that stays for a month.
    pub lasts: String,
    pub answered: String,
    pub due: String,
    pub unreadable: Option<String>,
}

/// `answer` is `None` until the program has answered.
pub fn score_shown(answer: Option<&Result<BookScore, BackendError>>) -> ScoreShown {
    match answer {
        None => ScoreShown::Waiting,
        Some(Err(why)) => ScoreShown::Failed(format!("The score cannot be read. {}", refusal(why))),
        Some(Ok(score)) => match score.points {
            None => ScoreShown::NoQuestions,
            Some(points) => ScoreShown::Known(words(points, score)),
        },
    }
}

fn words(points: u8, score: &BookScore) -> ScoreWords {
    let questions = match score.questions {
        1 => "question",
        _ => "questions",
    };
    ScoreWords {
        points: format!("{points} out of 100"),
        lasts: format!("{points}% will last a month"),
        answered: format!(
            "{} of {} {questions} answered",
            score.answered, score.questions
        ),
        due: match score.due {
            0 => "Nothing due now".to_owned(),
            due => format!("{due} due now"),
        },
        unreadable: (score.unreadable > 0).then(|| format!("{} cannot be read", score.unreadable)),
    }
}
