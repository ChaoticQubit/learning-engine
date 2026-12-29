use contract::{Content, DraftQuestions, NewQuestion, QuestionId};

use crate::error::BackendError;
use crate::questions::offer::About;
use crate::questions::proposal::Proposal;
use crate::refusal::refusal;

/// Where the last wish for questions stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Round {
    #[default]
    Idle,
    Waiting(About),
    NoneFound,
    Failed(String),
    Offered(Vec<Proposal>),
}

/// The questions the AI is asked for. A reply counts only for the wait it was
/// asked in, so that one given up never lands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proposing {
    ticket: u32,
    pub round: Round,
}

impl Proposing {
    /// Starts to wait, and gives the ticket the reply has to bring. `None`
    /// while it waits already, or while a proposal is held.
    pub fn ask(&mut self, about: About) -> Option<u32> {
        if matches!(self.round, Round::Waiting(_)) || self.held().is_some() {
            return None;
        }
        self.ticket += 1;
        self.round = Round::Waiting(about);
        Some(self.ticket)
    }

    pub fn reply(&mut self, ticket: u32, reply: Result<DraftQuestions, BackendError>) {
        if ticket != self.ticket || !matches!(self.round, Round::Waiting(_)) {
            return;
        }
        self.round = match reply {
            Err(why) => Round::Failed(refusal(&why)),
            Ok(drafts) if drafts.questions.is_empty() => Round::NoneFound,
            Ok(drafts) => Round::Offered(drafts.questions.into_iter().map(Proposal::new).collect()),
        };
    }

    pub fn stop(&mut self) {
        if matches!(self.round, Round::Waiting(_)) {
            self.round = Round::Idle;
        }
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
            Round::Idle | Round::Failed(_) => String::new(),
            Round::Waiting(about) => {
                let what = match about {
                    About::Page => "this page",
                    About::Picked => "the picked words",
                };
                format!("The AI is writing questions about {what}. This can take a minute or two.")
            }
            Round::NoneFound => {
                "The AI found no good question here. Try again, or pick other words.".to_owned()
            }
            Round::Offered(proposals) if proposals.len() == 1 => "1 question proposed.".to_owned(),
            Round::Offered(proposals) => format!("{} questions proposed.", proposals.len()),
        }
    }

    pub fn proposals(&self) -> &[Proposal] {
        match &self.round {
            Round::Offered(proposals) => proposals,
            _ => &[],
        }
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
        if let Round::Offered(proposals) = &mut self.round {
            proposals.retain(|proposal| proposal.question.id != id);
            if proposals.is_empty() {
                self.round = Round::Idle;
            }
        }
    }

    fn find(&mut self, id: QuestionId) -> Option<&mut Proposal> {
        let Round::Offered(proposals) = &mut self.round else {
            return None;
        };
        proposals.iter_mut().find(|found| found.question.id == id)
    }

    /// A proposal that is neither kept nor on its way.
    fn open(&mut self, id: QuestionId) -> Option<&mut Proposal> {
        self.find(id)
            .filter(|proposal| !proposal.keeping && !proposal.kept)
    }
}
