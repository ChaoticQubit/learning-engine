use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use contract::{PieceId, Scope, Topic};
use gateway_search::{
    Batch, Filled, Hit, Piece, Query, SearchError, SearchIndex, Sought, Source, Why, words,
};

use crate::fold::folded;

/// One way an engine can be wrong, to show that a check notices it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    OneScopeForAll,
    KeepsBothOfAnId,
    KeepsRemovedIds,
    KeepsRemovedTopics,
    KeepsForgotten,
    OrderOfArrival,
    FindsEverything,
    RanksFromZero,
    FewerWordsFirst,
    IgnoresFilters,
    ExactLetters,
    AsciiOnly,
    ObeysCommands,
    FailsOnNoWord,
    KeepsTheFirstNote,
    OneScopeForNotes,
    KeepsRemovedSources,
    RemovesEveryKindOfASource,
    KeepsNotesOfRemoved,
    ForgetsTopicsOfHits,
}

/// The smallest engine that is right, kept in memory.
#[derive(Default)]
pub struct MemorySearch {
    pieces: Mutex<Vec<(Scope, Piece)>>,
    filled: Mutex<Vec<(Scope, Filled)>>,
    fault: Option<Fault>,
}

impl MemorySearch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn broken(fault: Fault) -> Self {
        Self {
            fault: Some(fault),
            ..Self::default()
        }
    }

    fn has(&self, fault: Fault) -> bool {
        self.fault == Some(fault)
    }

    fn lock(&self) -> MutexGuard<'_, Vec<(Scope, Piece)>> {
        self.pieces.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn notes(&self) -> MutexGuard<'_, Vec<(Scope, Filled)>> {
        self.filled.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn drop_notes(&self, scope: &Scope, gone: impl Fn(&Source) -> bool) {
        if !self.has(Fault::KeepsNotesOfRemoved) {
            self.notes()
                .retain(|(owner, note)| !(owner == scope && gone(&note.source)));
        }
    }

    fn inside(&self, owner: &Scope, scope: &Scope) -> bool {
        owner == scope || self.has(Fault::OneScopeForAll)
    }

    fn discard(&self, scope: &Scope, gone: impl Fn(&Piece) -> bool) {
        self.lock()
            .retain(|(owner, piece)| !(self.inside(owner, scope) && gone(piece)));
    }

    fn keys(&self, text: &str) -> HashSet<String> {
        let mut words = words(text);
        if self.has(Fault::AsciiOnly) {
            words.retain(|word| word.is_ascii());
        }
        if self.has(Fault::ExactLetters) {
            return words.into_iter().collect();
        }
        words.iter().map(|word| folded(word)).collect()
    }

    fn narrowed(&self, piece: &Piece, sought: &Sought) -> bool {
        if self.has(Fault::IgnoresFilters) {
            return true;
        }
        let of_a_kind = sought.kinds.is_empty() || sought.kinds.contains(&piece.kind);
        of_a_kind && sought.topics.iter().all(|t| piece.topics.contains(t))
    }

    /// Each fitting piece with the count of the searched words it holds.
    fn counted(&self, scope: &Scope, sought: &Sought) -> Vec<(usize, PieceId)> {
        let asked = self.keys(&sought.text);
        let pieces = self.lock();
        let fitting = pieces
            .iter()
            .filter(|(owner, piece)| self.inside(owner, scope) && self.narrowed(piece, sought));
        let counted = fitting.map(|(_, piece)| {
            let held = self.keys(&piece.text);
            (asked.intersection(&held).count(), piece.id)
        });
        let all = self.has(Fault::FindsEverything);
        counted.filter(|(count, _)| all || *count > 0).collect()
    }

    fn order(&self, counted: &mut [(usize, PieceId)]) {
        if self.has(Fault::OrderOfArrival) {
            counted.sort_by_key(|(count, _)| Reverse(*count));
        } else if self.has(Fault::FewerWordsFirst) {
            counted.sort();
        } else {
            counted.sort_by_key(|(count, id)| (Reverse(*count), *id));
        }
    }

    fn hit(&self, scope: &Scope, id: PieceId, rank: u32) -> Hit {
        let pieces = self.lock();
        let mine = |(owner, piece): &&(Scope, Piece)| self.inside(owner, scope) && piece.id == id;
        let (_, piece) = pieces.iter().find(mine).expect("a counted piece is kept");
        let mut topics = piece.topics.clone();
        if self.has(Fault::ForgetsTopicsOfHits) {
            topics.clear();
        }
        Hit {
            id,
            rank,
            why: Why::Words,
            kind: piece.kind.clone(),
            topics,
        }
    }

    fn refused(&self, text: &str) -> bool {
        let command = text.contains(['"', '*', '(', '^', '[', ':', '-']);
        (self.has(Fault::ObeysCommands) && command)
            || (self.has(Fault::FailsOnNoWord) && words(text).is_empty())
    }
}

#[async_trait]
impl SearchIndex for MemorySearch {
    async fn put(&self, scope: &Scope, batch: &Batch) -> Result<(), SearchError> {
        for piece in batch.pieces() {
            if !self.has(Fault::KeepsBothOfAnId) {
                self.discard(scope, |old| old.id == piece.id);
            }
            self.lock().push((*scope, piece.clone()));
        }
        Ok(())
    }

    async fn remove(&self, scope: &Scope, id: PieceId) -> Result<(), SearchError> {
        if !self.has(Fault::KeepsRemovedIds) {
            self.discard(scope, |piece| piece.id == id);
        }
        Ok(())
    }

    async fn remove_topic(&self, scope: &Scope, topic: &Topic) -> Result<(), SearchError> {
        if !self.has(Fault::KeepsRemovedTopics) {
            self.discard(scope, |piece| piece.topics.contains(topic));
        }
        self.drop_notes(scope, |source| &source.about == topic);
        Ok(())
    }

    async fn forget(&self, scope: &Scope) -> Result<(), SearchError> {
        if !self.has(Fault::KeepsForgotten) {
            self.discard(scope, |_| true);
        }
        self.drop_notes(scope, |_| true);
        Ok(())
    }

    async fn remove_source(&self, scope: &Scope, source: &Source) -> Result<(), SearchError> {
        if !self.has(Fault::KeepsRemovedSources) {
            let any = self.has(Fault::RemovesEveryKindOfASource);
            self.discard(scope, |piece| {
                (any || piece.kind == source.kind) && piece.topics.contains(&source.about)
            });
        }
        self.drop_notes(scope, |noted| noted == source);
        Ok(())
    }

    async fn note_filled(&self, scope: &Scope, filled: &Filled) -> Result<(), SearchError> {
        let mut notes = self.notes();
        let same = |(owner, old): &(Scope, Filled)| owner == scope && old.source == filled.source;
        if !(self.has(Fault::KeepsTheFirstNote) && notes.iter().any(same)) {
            notes.retain(|note| !same(note));
            notes.push((*scope, filled.clone()));
        }
        Ok(())
    }

    async fn filled(&self, scope: &Scope) -> Result<Vec<Filled>, SearchError> {
        let all = self.has(Fault::OneScopeForNotes);
        let notes = self.notes();
        let mine = notes.iter().filter(|(owner, _)| all || owner == scope);
        Ok(mine.map(|(_, note)| note.clone()).collect())
    }

    async fn find(&self, scope: &Scope, query: &Query) -> Result<Vec<Hit>, SearchError> {
        let sought = query.sought();
        if self.refused(&sought.text) {
            return Err(SearchError::Unavailable("syntax".to_owned()));
        }
        let mut counted = self.counted(scope, sought);
        self.order(&mut counted);
        let first = u32::from(!self.has(Fault::RanksFromZero));
        let best = counted.into_iter().take(sought.most);
        let hits = (first..).zip(best);
        Ok(hits
            .map(|(rank, (_, id))| self.hit(scope, id, rank))
            .collect())
    }
}
