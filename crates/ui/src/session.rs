use contract::{
    AnswerId, Ask, Code, Grade, Help, Judgement, QuestionId, Reply, StudyCard, StudyCards,
    Timestamp, Verdict,
};

use crate::error::BackendError;
use crate::event::{Event, Given};
use crate::outgoing::Outgoing;

/// What is being sent, and the verdict it answers if that was `Unsure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub outgoing: Outgoing,
    pub unsure: Option<Verdict>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    Asking,
    Sending(Pending),
    Failed(Pending, BackendError),
    /// Waiting for the learner's own judgement.
    Unsure(Verdict),
    Shown(Verdict),
    Done,
}

/// How one card ended. `grade` is `None` for a card that does not count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub question: QuestionId,
    pub grade: Option<Grade>,
    pub due: Option<Timestamp>,
}

/// One round of studying.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    cards: Vec<StudyCard>,
    left_out: u32,
    outcomes: Vec<Outcome>,
    phase: Phase,
}

impl Session {
    pub fn new(cards: StudyCards) -> Self {
        let mut session = Self {
            cards: cards.cards,
            left_out: cards.left_out,
            outcomes: Vec::new(),
            phase: Phase::Asking,
        };
        session.phase = session.next_phase();
        session
    }

    /// The state after `event`. An event that does not fit changes nothing.
    #[must_use]
    pub fn step(mut self, event: Event) -> Self {
        match event {
            Event::Next | Event::Skip => self.leave(&event),
            other => {
                if let Some(phase) = self.after(other) {
                    self.phase = phase;
                }
            }
        }
        self
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The card being asked, or `None` when the session is over.
    pub fn card(&self) -> Option<&StudyCard> {
        self.cards.get(self.outcomes.len())
    }

    /// What has to be sent now. Send it when a step makes this `Some`.
    pub fn outgoing(&self) -> Option<&Outgoing> {
        match &self.phase {
            Phase::Sending(pending) => Some(&pending.outgoing),
            _ => None,
        }
    }

    pub fn outcomes(&self) -> &[Outcome] {
        &self.outcomes
    }

    pub fn total(&self) -> usize {
        self.cards.len()
    }

    pub fn left_out(&self) -> u32 {
        self.left_out
    }

    /// How many finished cards ended with `grade`.
    pub fn count(&self, grade: Option<Grade>) -> usize {
        let ended = self.outcomes.iter();
        ended.filter(|outcome| outcome.grade == grade).count()
    }

    fn next_phase(&self) -> Phase {
        debug_assert!(
            self.outcomes.len() <= self.cards.len(),
            "a card ended twice"
        );
        match self.card() {
            Some(_) => Phase::Asking,
            None => Phase::Done,
        }
    }

    fn leave(&mut self, event: &Event) {
        let ended = match (&self.phase, event) {
            (Phase::Shown(verdict), Event::Next) => (Some(verdict.grade), verdict.due),
            (Phase::Unsure(_) | Phase::Failed(..), Event::Skip) => (None, None),
            _ => return,
        };
        let Some(question) = self.card().map(|card| card.question) else {
            return;
        };
        self.outcomes.push(Outcome {
            question,
            grade: ended.0,
            due: ended.1,
        });
        self.phase = self.next_phase();
    }

    fn after(&self, event: Event) -> Option<Phase> {
        match (&self.phase, event) {
            (
                Phase::Asking,
                Event::Reply {
                    id,
                    given,
                    help,
                    taken_ms,
                },
            ) => self.replying(id, given, (help, taken_ms)),
            (Phase::Unsure(verdict), Event::Judge { id, knew, taken_ms }) => {
                let question = self.card()?.question;
                let said = Judgement {
                    id,
                    question,
                    knew,
                    taken_ms,
                };
                Some(Phase::Sending(Pending {
                    outgoing: Outgoing::Judgement(said),
                    unsure: Some(verdict.clone()),
                }))
            }
            (Phase::Sending(pending), Event::Answered { id, result }) => {
                (pending.outgoing.id() == id).then(|| answered(pending, result))
            }
            (Phase::Failed(pending, _), Event::Retry) => Some(Phase::Sending(pending.clone())),
            (Phase::Failed(pending, why), Event::Amend) if was_not_saved(why) => {
                Some(pending.unsure.clone().map_or(Phase::Asking, Phase::Unsure))
            }
            _ => None,
        }
    }

    fn replying(&self, id: AnswerId, given: Given, (help, taken_ms): (Help, u32)) -> Option<Phase> {
        let card = self.card()?;
        let reply = Reply {
            id,
            question: card.question,
            text: reply_text(&card.ask, given)?,
            help,
            taken_ms,
        };
        Some(Phase::Sending(Pending {
            outgoing: Outgoing::Reply(reply),
            unsure: None,
        }))
    }
}

/// The reply as the program reads it; `None` if it does not fit the question.
/// A choice is sent as the index of its option, "I do not know" as blank.
fn reply_text(ask: &Ask, given: Given) -> Option<String> {
    match (ask, given) {
        (_, Given::Unknown) => Some(String::new()),
        (Ask::Choice { options, .. }, Given::Option(index)) => {
            (index < options.len()).then(|| index.to_string())
        }
        (Ask::Choice { .. }, Given::Text(_)) | (_, Given::Option(_)) => None,
        (_, Given::Text(text)) => (!text.trim().is_empty()).then_some(text),
    }
}

fn answered(pending: &Pending, result: Result<Verdict, BackendError>) -> Phase {
    match result {
        Ok(verdict) if verdict.grade == Grade::Unsure => Phase::Unsure(verdict),
        Ok(verdict) => Phase::Shown(verdict),
        Err(why) => Phase::Failed(pending.clone(), why),
    }
}

/// Whether the program said so clearly that it kept nothing.
fn was_not_saved(why: &BackendError) -> bool {
    let BackendError::Answered(body) = why else {
        return false;
    };
    matches!(
        body.code,
        Code::NotFound
            | Code::Refused
            | Code::TooLarge
            | Code::BadRequest
            | Code::WrongContentType
            | Code::NotAllowed
    )
}
