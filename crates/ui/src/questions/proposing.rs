use contract::{Content, NewQuestion, QuestionId};

use crate::error::BackendError;
use crate::questions::offer::About;
use crate::questions::proposal::Proposal;
use crate::refusal::refusal;

/// Where the last wish for questions stands. What came of it is held beside
/// this, so that a question can be kept while more are written.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Round {
    #[default]
    Idle,
    Writing(About),
    Done,
    NoneFound,
    Failed(String),
}

/// The questions the AI is asked for. A question counts only for the wait it
/// was asked in, so that one given up never lands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proposing {
    ticket: u32,
    pub round: Round,
    proposals: Vec<Proposal>,
    arrived: usize,
}

impl Proposing {
    /// Starts to wait, and gives the ticket what comes has to bring. `None`
    /// while it waits already, or while a proposal is held.
    pub fn ask(&mut self, about: About) -> Option<u32> {
        if matches!(self.round, Round::Writing(_)) || self.held().is_some() {
            return None;
        }
        self.ticket += 1;
        self.round = Round::Writing(about);
        self.proposals.clear();
        self.arrived = 0;
        Some(self.ticket)
    }

    pub fn came(&mut self, ticket: u32, question: NewQuestion) {
        if self.waits_for(ticket) {
            self.arrived += 1;
            self.proposals.push(Proposal::new(question));
        }
    }

    /// What a screen reader is told of the newest question, once each.
    pub fn announcement(&self) -> String {
        match self.arrived {
            0 => String::new(),
            number => format!("Question {number} is ready."),
        }
    }

    /// The words on the button that asks: after a wish that broke off with
    /// questions there, they say it is the same wish again.
    pub fn button(&self, about: About) -> &'static str {
        match self.round {
            Round::Failed(_) if !self.proposals.is_empty() => "Try again",
            _ => about.button(),
        }
    }

    pub fn ended(&mut self, ticket: u32, reply: Result<(), BackendError>) {
        if !self.waits_for(ticket) {
            return;
        }
        self.round = match reply {
            Err(BackendError::NotThere) if !self.proposals.is_empty() => {
                Round::Failed("The writing broke off.".to_owned())
            }
            Err(why) => Round::Failed(refusal(&why)),
            Ok(()) if self.arrived == 0 => Round::NoneFound,
            Ok(()) if self.proposals.is_empty() => Round::Idle,
            Ok(()) => Round::Done,
        };
    }

    pub fn stop(&mut self) {
        if matches!(self.round, Round::Writing(_)) {
            self.round = if self.proposals.is_empty() {
                Round::Idle
            } else {
                Round::Done
            };
        }
    }

    fn waits_for(&self, ticket: u32) -> bool {
        ticket == self.ticket && matches!(self.round, Round::Writing(_))
    }

    /// Why nothing new can be asked for yet: a new reply would take away
    /// what is being changed or kept.
    pub fn held(&self) -> Option<&'static str> {
        let proposals = self.proposals();
        if proposals.iter().any(|proposal| proposal.changing) {
            return Some("Finish the change you started first.");
        }
        let keeping = proposals.iter().any(|proposal| proposal.keeping);
        keeping.then_some("Wait until the question is kept.")
    }

    pub fn change(&mut self, id: QuestionId, changing: bool) {
        if let Some(proposal) = self.open(id) {
            proposal.changing = changing;
        }
    }

    pub fn status(&self) -> String {
        match &self.round {
            Round::Idle | Round::Done | Round::Failed(_) => String::new(),
            Round::Writing(_) if !self.proposals.is_empty() => {
                "More questions are coming.".to_owned()
            }
            Round::Writing(about) => {
                let what = match about {
                    About::Page => "this page",
                    About::Picked => "the picked words",
                };
                format!("The AI is writing questions about {what}. This can take a minute or two.")
            }
            Round::NoneFound => {
                "The AI found no good question here. Try again, or pick other words.".to_owned()
            }
        }
    }

    pub fn proposals(&self) -> &[Proposal] {
        &self.proposals
    }

    /// What to send to keep a proposal: the same each time, so that a lost
    /// reply never doubles it.
    pub fn keep(&mut self, id: QuestionId) -> Option<NewQuestion> {
        let proposal = self.open(id)?;
        proposal.keeping = true;
        proposal.failed = None;
        Some(proposal.question.clone())
    }

    pub fn kept(&mut self, id: QuestionId, content: Content) {
        if let Some(proposal) = self.find(id) {
            proposal.question.content = content;
            proposal.keeping = false;
            proposal.kept = true;
            proposal.changing = false;
            proposal.failed = None;
        }
    }

    pub fn not_kept(&mut self, id: QuestionId, why: &BackendError) {
        if let Some(proposal) = self.find(id) {
            proposal.keeping = false;
            proposal.failed = Some(refusal(why));
        }
    }

    /// Takes a proposal out of sight. Nothing of it was saved.
    pub fn remove(&mut self, id: QuestionId) {
        if self.open(id).is_none() {
            return;
        }
        self.proposals.retain(|proposal| proposal.question.id != id);
        if self.proposals.is_empty() && !matches!(self.round, Round::Writing(_)) {
            self.round = Round::Idle;
        }
    }

    fn find(&mut self, id: QuestionId) -> Option<&mut Proposal> {
        let mut proposals = self.proposals.iter_mut();
        proposals.find(|found| found.question.id == id)
    }

    /// A proposal that is neither kept nor on its way.
    fn open(&mut self, id: QuestionId) -> Option<&mut Proposal> {
        self.find(id)
            .filter(|proposal| !proposal.keeping && !proposal.kept)
    }
}
