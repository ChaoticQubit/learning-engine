use std::collections::BTreeSet;

use contract::{Place, QuestionState, Section, Timestamp};
use gateway_store::{PlacedQuestion, Span, StoredSection};

/// The sections of a book in reading order, each with where it ends and how
/// many of `questions` stand in it or below it. A question stands in one
/// section of each level at most: the last that starts at or before it.
pub fn section_list(
    sections: Vec<StoredSection>,
    questions: &[PlacedQuestion],
    now: Timestamp,
) -> Vec<Section> {
    let tree = Tree::of(&sections);
    let mut counts = vec![(0_u32, 0_u32); sections.len()];
    for question in questions {
        let (Some(place), Some(due)) = (question.place, is_due(question, now)) else {
            continue;
        };
        for at in tree.holding(&sections, place) {
            counts[at].0 += 1;
            counts[at].1 += u32::from(due);
        }
    }
    let ends = ends(&sections, &tree);
    let made = sections.into_iter().zip(ends).zip(counts);
    let numbered = (0_u32..).zip(made);
    numbered
        .map(|(number, ((section, end), (questions, due)))| Section {
            number,
            title: section.title,
            level: section.level,
            role: section.role,
            start: section.start,
            end,
            questions,
            due,
        })
        .collect()
}

/// The places that count in any of the sections `chosen` names by their place
/// in the list, in order and apart. `None` when a number is past the list.
pub fn section_spans(sections: &[StoredSection], chosen: &[u32]) -> Option<Vec<Span>> {
    let chosen: BTreeSet<usize> = chosen.iter().map(|&number| number as usize).collect();
    if chosen.last().is_some_and(|&last| last >= sections.len()) {
        return None;
    }
    let tree = Tree::of(sections);
    let mut starts: Vec<Place> = sections.iter().map(|section| section.start).collect();
    starts.sort_unstable();
    starts.dedup();
    let mut spans: Vec<Span> = Vec::new();
    for (at, &from) in starts.iter().enumerate() {
        let holding = tree.holding(sections, from);
        if !holding.iter().any(|number| chosen.contains(number)) {
            continue;
        }
        let to = starts.get(at + 1).copied();
        match spans.last_mut() {
            Some(last) if last.to == Some(from) => last.to = to,
            _ => spans.push(Span { from, to }),
        }
    }
    Some(spans)
}

/// `None` for a question that is not counted. Counted and due are those of
/// the score of a book.
fn is_due(question: &PlacedQuestion, now: Timestamp) -> Option<bool> {
    match question.state {
        QuestionState::Active => Some(question.due.is_none_or(|due| due <= now)),
        QuestionState::Suspended => Some(false),
        QuestionState::Draft | QuestionState::Rejected => None,
    }
}

/// Which entries are right below which, by their levels.
struct Tree {
    parents: Vec<Option<usize>>,
    top: Vec<usize>,
    below: Vec<Vec<usize>>,
}

impl Tree {
    fn of(sections: &[StoredSection]) -> Self {
        let mut tree = Self {
            parents: Vec::new(),
            top: Vec::new(),
            below: vec![Vec::new(); sections.len()],
        };
        let mut above: Vec<usize> = Vec::new();
        for (at, section) in sections.iter().enumerate() {
            above.retain(|&other| sections[other].level < section.level);
            let parent = above.last().copied();
            match parent {
                Some(parent) => tree.below[parent].push(at),
                None => tree.top.push(at),
            }
            tree.parents.push(parent);
            above.push(at);
        }
        tree
    }

    /// The entries that hold `place`, from the top down.
    fn holding(&self, sections: &[StoredSection], place: Place) -> Vec<usize> {
        let mut found: Vec<usize> = Vec::new();
        let mut among = &self.top;
        loop {
            let floor = found.last().map(|&at| sections[at].start);
            let starts_well = |&&at: &&usize| {
                let start = sections[at].start;
                start <= place && floor.is_none_or(|floor| start >= floor)
            };
            let best = among.iter().filter(starts_well);
            let Some(&at) = best.max_by_key(|&&at| (sections[at].start, at)) else {
                return found;
            };
            found.push(at);
            among = &self.below[at];
        }
    }
}

/// Where each section ends: at the nearest start after its own among those of
/// its level or above, and not after the end of the one it is in.
fn ends(sections: &[StoredSection], tree: &Tree) -> Vec<Option<Place>> {
    let deepest = sections.iter().map(|section| section.level).max();
    let starts: Vec<Vec<Place>> = (0..=deepest.unwrap_or(0))
        .map(|level| {
            let same_or_above = sections.iter().filter(|section| section.level <= level);
            let mut starts: Vec<Place> = same_or_above.map(|section| section.start).collect();
            starts.sort_unstable();
            starts
        })
        .collect();
    let mut ends: Vec<Option<Place>> = Vec::new();
    for (section, parent) in sections.iter().zip(&tree.parents) {
        let level = &starts[usize::from(section.level)];
        let after = level.partition_point(|start| *start <= section.start);
        let next = level.get(after).copied();
        let above = parent
            .and_then(|at| ends[at])
            .filter(|end| *end > section.start);
        ends.push(next.into_iter().chain(above).min());
    }
    ends
}
