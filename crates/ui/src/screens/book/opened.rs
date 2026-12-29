use std::collections::BTreeSet;

use dioxus::prelude::*;

use crate::book::outline::Outline;

/// Which sections of the tree are open, and the one opened last.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Opened {
    pub(crate) open: Signal<BTreeSet<usize>>,
    pub(crate) last: Signal<Option<usize>>,
}

impl Opened {
    /// Closing a section leaves the one above it as the last one opened.
    pub(crate) fn flip(mut self, outline: &Outline, at: usize) {
        let closed = self.open.write().remove(&at);
        if !closed {
            self.open.write().insert(at);
            self.last.set(Some(at));
            return;
        }
        let mut above = outline.parent(at);
        while let Some(section) = above.filter(|section| !self.open.peek().contains(section)) {
            above = outline.parent(section);
        }
        self.last.set(above);
    }
}
