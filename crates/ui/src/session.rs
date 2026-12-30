use contract::{
    AnswerId, Ask, Grade, Help, Judgement, Reply, Ruling, StudyCard, StudyCards, Verdict,
};

use crate::error::BackendError;
use crate::event::{Event, Given};
use crate::outgoing::Outgoing;
use crate::pending::{Back, Pending, answered, reply_text, was_not_saved};
use crate::phase::{Outcome, Phase};

/// One round of studying.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    cards: Vec<StudyCard>,
    left_out: u32,
    outcomes: Vec<Outcome>,
    phase: Phase,
    /// The last reply of the card being asked.
    said: Option<Reply>,
    /// The option marked for the card being asked, not yet sent or sent last.
    picked: Option<usize>,
    /// The verdict shown is the learner's own judgement.
    judged: bool,
}

impl Session {
    pub fn new(cards: StudyCards) -> Self {
        let mut session = Self {
            cards: cards.cards,
            left_out: cards.left_out,
            outcomes: Vec::new(),
            phase: Phase::Asking,
            said: None,
            picked: None,
            judged: false,
        };
        session.phase = session.next_phase();
        session
    }

    /// The state after `event`. An event that does not fit changes nothing.
    #[must_use]
    pub fn step(mut self, event: Event) -> Self {
        match event {
            Event::Next | Event::Skip => self.leave(&event),
            Event::Pick(index) => self.pick(index),
            other => self.go(other),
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

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    /// The words the learner gave for the card being asked, if any.
    pub fn said(&self) -> Option<&str> {
        let reply = self.said.as_ref()?;
        let text = match &self.card()?.ask {
            Ask::Choice { options, .. } => options.get(reply.text.parse::<usize>().ok()?)?,
            Ask::Cloze { .. } | Ask::Typed { .. } => &reply.text,
        };
        (!text.is_empty()).then_some(text.as_str())
    }

    /// Whether the learner may say "I was right": the AI did not find the whole
    /// answer, or the program marked words of their own as wrong, without help.
    pub fn can_overrule(&self) -> bool {
        let Some(verdict) = self.unjudged() else {
            return false;
        };
        if let Some(reading) = &verdict.reading {
            return reading.ruling != Ruling::Right;
        }
        let own_words = self
            .card()
            .is_some_and(|card| !matches!(card.ask, Ask::Choice { .. }));
        let unaided = self
            .said
            .as_ref()
            .is_some_and(|reply| reply.help == Help::None);
        verdict.grade == Grade::Again && own_words && unaided && self.said().is_some()
    }

    /// Whether the learner may say "I was wrong": the AI found the answer, or a
    /// part of it.
    pub fn can_concede(&self) -> bool {
        let reading = self.unjudged().and_then(|verdict| verdict.reading.as_ref());
        reading.is_some_and(|reading| reading.ruling != Ruling::Wrong)
    }

    /// The verdict shown, unless it is the learner's own judgement.
    fn unjudged(&self) -> Option<&Verdict> {
        match &self.phase {
            Phase::Shown(verdict) if !self.judged => Some(verdict),
            _ => None,
        }
    }

    /// Whether what failed can be taken back.
    pub fn can_amend(&self) -> bool {
        match &self.phase {
            Phase::Failed(pending, why) => {
                matches!(pending.back, Some(Back::Shown(_)))
                    || matches!(pending.outgoing, Outgoing::Ruling { .. })
                    || was_not_saved(why)
            }
            _ => false,
        }
    }

    /// The finished cards, each with how it ended.
    pub fn results(&self) -> impl Iterator<Item = (&StudyCard, &Outcome)> {
        self.cards.iter().zip(&self.outcomes)
    }

    pub fn left_out(&self) -> u32 {
        self.left_out
    }

    /// How many finished cards ended with `grade`.
    pub fn count(&self, grade: Option<Grade>) -> usize {
        let ended = self.outcomes.iter();
        ended.filter(|outcome| outcome.grade == grade).count()
    }

    /// How many finished cards were guessed right.
    pub fn guessed(&self) -> usize {
        self.outcomes
            .iter()
            .filter(|outcome| outcome.guessed)
            .count()
    }

    /// How many finished cards count as forgotten and were not guessed right.
    pub fn not_right(&self) -> usize {
        let forgotten = self.count(Some(Grade::Again));
        forgotten - self.guessed()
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
        let verdict = match (&self.phase, event) {
            (Phase::Shown(verdict), Event::Next) => Some(verdict),
            (Phase::Unsure(_) | Phase::Failed(..), Event::Skip) => None,
            _ => return,
        };
        let Some(question) = self.card().map(|card| card.question) else {
            return;
        };
        self.outcomes.push(Outcome::of(question, verdict));
        self.said = None;
        self.picked = None;
        self.judged = false;
        self.phase = self.next_phase();
    }

    fn pick(&mut self, index: usize) {
        let asked = self.card().filter(|_| self.phase == Phase::Asking);
        if asked.is_some_and(|card| reply_text(&card.ask, Given::Option(index)).is_some()) {
            self.picked = Some(index);
        }
    }

    fn go(&mut self, event: Event) {
        let replies = matches!(event, Event::Reply { .. });
        let Some(phase) = self.after(event) else {
            return;
        };
        match (&self.phase, &phase) {
            (Phase::Sending(sent), Phase::Shown(_)) => {
                self.judged |= matches!(sent.outgoing, Outgoing::Judgement(_));
            }
            (
                _,
                Phase::Sending(Pending {
                    outgoing: Outgoing::Reply(reply),
                    ..
                }),
            ) if replies => {
                self.said = Some(reply.clone());
            }
            _ => {}
        }
        self.phase = phase;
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
                let back = Back::Unsure(verdict.clone());
                self.judging(id, (knew, taken_ms), back)
            }
            (Phase::Shown(verdict), Event::Overrule { id, taken_ms }) => {
                let back = Back::Shown(verdict.clone());
                let may = self.can_overrule();
                may.then(|| self.judging(id, (true, taken_ms), back))?
            }
            (Phase::Shown(verdict), Event::Concede { id, taken_ms }) => {
                let back = Back::Shown(verdict.clone());
                let may = self.can_concede();
                may.then(|| self.judging(id, (false, taken_ms), back))?
            }
            (Phase::Sending(pending), Event::Answered { id, result }) => {
                (pending.outgoing.id() == id).then(|| self.after_sending(pending, result))
            }
            (Phase::Failed(pending, _), Event::Retry) => Some(Phase::Sending(pending.clone())),
            (Phase::Failed(pending, _), Event::Amend) if self.can_amend() => {
                Some(match pending.back.clone() {
                    None => Phase::Asking,
                    Some(Back::Unsure(verdict)) => Phase::Unsure(verdict),
                    Some(Back::Shown(verdict)) => Phase::Shown(verdict),
                })
            }
            _ => None,
        }
    }

    /// A typed reply the program cannot tell goes on to the AI, once saved.
    fn after_sending(&self, sent: &Pending, result: Result<Verdict, BackendError>) -> Phase {
        let phase = answered(sent, result);
        let Phase::Unsure(verdict) = &phase else {
            return phase;
        };
        let typed = self
            .card()
            .filter(|card| matches!(card.ask, Ask::Typed { .. }));
        match (&sent.outgoing, typed) {
            (Outgoing::Reply(reply), Some(card)) => Phase::Sending(Pending {
                outgoing: Outgoing::Ruling {
                    question: card.question,
                    answer: reply.id,
                },
                back: Some(Back::Unsure(verdict.clone())),
            }),
            _ => phase,
        }
    }

    fn judging(&self, id: AnswerId, (knew, taken_ms): (bool, u32), back: Back) -> Option<Phase> {
        let said = Judgement {
            id,
            question: self.card()?.question,
            answer: self.said.as_ref()?.id,
            knew,
            taken_ms,
        };
        Some(Phase::Sending(Pending {
            outgoing: Outgoing::Judgement(said),
            back: Some(back),
        }))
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
            back: None,
        }))
    }
}
