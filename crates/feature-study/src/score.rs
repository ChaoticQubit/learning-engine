use contract::{BookId, BookScore, QuestionState, Scope, Timestamp};
use gateway_store::Question;
use schedule::{ScheduleError, Score, ScoreItem};

use crate::asked::Asked;
use crate::error::StudyError;
use crate::study::Study;

/// How one question stands. A question that cannot be read has no chance.
#[derive(Default)]
struct Standing {
    chance: Option<f64>,
    is_due: bool,
    is_unreadable: bool,
}

impl Study {
    /// The score of the active and suspended questions of `book`, each with
    /// the same weight. An unknown book has no questions here.
    pub async fn score(
        &self,
        scope: &Scope,
        now: Timestamp,
        book: BookId,
    ) -> Result<BookScore, StudyError> {
        let mut standings = Vec::new();
        for question in self.store.questions(scope, book).await? {
            use QuestionState::{Active, Suspended};
            if matches!(question.state, Active | Suspended) {
                standings.push(self.standing(scope, now, question).await?);
            }
        }
        total(&standings)
    }

    async fn standing(
        &self,
        scope: &Scope,
        now: Timestamp,
        question: Question,
    ) -> Result<Standing, StudyError> {
        let answers = self.store.answers(scope, question.id).await?;
        let Ok(asked) = Asked::new(question, answers) else {
            return Ok(Standing {
                is_unreadable: true,
                ..Standing::default()
            });
        };
        let last = asked.answers.len().checked_sub(1);
        let recall = last.map(|position| asked.recall(&self.schedule, position));
        let recall = recall.transpose()?.flatten();
        Ok(Standing {
            chance: recall.map(|recall| self.schedule.chance_in_a_month(&recall, now)),
            is_due: asked.is_active() && recall.is_none_or(|r| r.memory().due() <= now),
            is_unreadable: false,
        })
    }
}

fn total(standings: &[Standing]) -> Result<BookScore, StudyError> {
    let items = standings.iter().map(|standing| ScoreItem {
        weight: 1.0,
        chance: standing.chance,
    });
    let score = Score::of(items).map_err(|_| ScheduleError::Model)?;
    let count = |is_one: fn(&Standing) -> bool| {
        let found = standings.iter().filter(|standing| is_one(standing)).count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    Ok(BookScore {
        points: score.map(|score| whole(score.points())),
        coverage: score.map(|score| whole(100.0 * score.coverage())),
        questions: count(|_| true),
        answered: count(|standing| standing.chance.is_some()),
        due: count(|standing| standing.is_due),
        unreadable: count(|standing| standing.is_unreadable),
    })
}

/// Rounds a number from 0 to 100, but gives 0 and 100 only for exactly those.
fn whole(value: f64) -> u8 {
    if value <= 0.0 {
        0
    } else if value >= 100.0 {
        100
    } else {
        value.round().clamp(1.0, 99.0) as u8
    }
}
