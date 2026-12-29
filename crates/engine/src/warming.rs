use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use contract::{Ask, Scope, StudyCards};
use feature_judge::Judge;

/// Has the judge loaded while a learner is at questions it may be asked
/// about. A clone shares what it knows.
#[derive(Clone, Default)]
pub(crate) struct Warming {
    at_work: Arc<Mutex<HashSet<Scope>>>,
    loading: Arc<AtomicBool>,
}

impl Warming {
    /// The learner was given `cards` to study.
    pub(crate) fn opened(&self, scope: Scope, cards: &StudyCards, judge: Option<&Judge>) {
        let in_own_words = |ask: &Ask| matches!(ask, Ask::Typed { .. });
        let may_ask = cards.cards.iter().any(|card| in_own_words(&card.ask));
        let mut at_work = self.at_work.lock().unwrap_or_else(PoisonError::into_inner);
        if may_ask {
            at_work.insert(scope);
        } else {
            at_work.remove(&scope);
        }
        drop(at_work);
        self.keep(scope, judge);
    }

    /// Loads the judge, or keeps it loaded, without anyone waiting for it. A
    /// failure is left for the ruling itself to report.
    pub(crate) fn keep(&self, scope: Scope, judge: Option<&Judge>) {
        let at_work = self.at_work.lock().unwrap_or_else(PoisonError::into_inner);
        let wanted = at_work.contains(&scope);
        drop(at_work);
        let Some(judge) = judge.filter(|_| wanted) else {
            return;
        };
        if self.loading.swap(true, Ordering::SeqCst) {
            return;
        }
        let (judge, loading) = (judge.clone(), self.loading.clone());
        tokio::spawn(async move {
            _ = judge.load().await;
            loading.store(false, Ordering::SeqCst);
        });
    }
}
