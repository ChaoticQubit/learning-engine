use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use contract::{Card, FactId, Measure, Scope, Table, Timestamp};
use gateway_analytics::{Analytics, AnalyticsError, CardRefused, Fact};

use crate::{measures, pass};

/// The facts of one learner, in the order they happened.
#[derive(Default)]
struct Learner {
    moments: HashMap<FactId, Timestamp>,
    facts: BTreeMap<(Timestamp, FactId), Fact>,
}

impl Learner {
    fn hold(&mut self, fact: &Fact) {
        if let Some(earlier) = self.moments.insert(fact.id(), fact.at()) {
            self.facts.remove(&(earlier, fact.id()));
        }
        self.facts.insert((fact.at(), fact.id()), fact.clone());
    }
}

/// The engine that keeps the facts of each learner in memory on this computer.
#[derive(Default)]
pub struct LocalAnalytics {
    learners: Mutex<BTreeMap<Scope, Learner>>,
}

impl LocalAnalytics {
    fn learners(&self) -> MutexGuard<'_, BTreeMap<Scope, Learner>> {
        self.learners.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl Analytics for LocalAnalytics {
    async fn take(&self, facts: &[Fact]) -> Result<(), AnalyticsError> {
        let mut learners = self.learners();
        for fact in facts {
            learners.entry(fact.scope()).or_default().hold(fact);
        }
        Ok(())
    }

    async fn forget(&self, scope: &Scope) -> Result<(), AnalyticsError> {
        self.learners().remove(scope);
        Ok(())
    }

    fn catalogue(&self) -> Vec<Measure> {
        measures::catalogue()
    }

    async fn ask(
        &self,
        scope: &Scope,
        cards: &[Card],
    ) -> Result<Vec<Result<Table, CardRefused>>, AnalyticsError> {
        let learners = self.learners();
        let held = learners.get(scope).into_iter();
        Ok(pass::answers(
            cards,
            held.flat_map(|learner| learner.facts.values()),
        ))
    }
}
