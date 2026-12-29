use std::collections::BTreeSet;

use contract::{Section, SectionRole};

/// The table of contents of a book as a tree. A section is named by its place
/// in the list the program gave, which is also its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    sections: Vec<Section>,
    parents: Vec<Option<usize>>,
    /// The shown sections below each one; the last entry holds the top.
    children: Vec<Vec<usize>>,
}

/// One row of the tree as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub at: usize,
    pub depth: u8,
}

impl Outline {
    pub fn new(sections: Vec<Section>) -> Self {
        let parents = parents(&sections);
        let mut children = vec![Vec::new(); sections.len() + 1];
        for (at, section) in sections.iter().enumerate() {
            debug_assert_eq!(section.number as usize, at, "a number is its place");
            if shown(section) {
                let above = parents[at].unwrap_or(sections.len());
                children[above].push(at);
            }
        }
        Self {
            sections,
            parents,
            children,
        }
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    pub fn section(&self, at: usize) -> Option<&Section> {
        self.sections.get(at)
    }

    pub fn parent(&self, at: usize) -> Option<usize> {
        self.parents.get(at).copied().flatten()
    }

    /// The sections shown below `at`, or at the top.
    pub fn children(&self, at: Option<usize>) -> &[usize] {
        let at = at.unwrap_or(self.sections.len());
        self.children.get(at).map_or(&[], Vec::as_slice)
    }

    /// The sections with questions to stand on a trail: those at the top, or
    /// those inside a single one that wraps the book and is no chapter.
    pub fn stops(&self) -> Vec<usize> {
        let mut stops = self.practised(None);
        while let &[only] = stops.as_slice() {
            if self.kind(only) == "chapter" {
                break;
            }
            let below = self.practised(Some(only));
            if below.is_empty() {
                break;
            }
            stops = below;
        }
        stops
    }

    fn practised(&self, at: Option<usize>) -> Vec<usize> {
        let held = |at: &usize| self.sections[*at].questions > 0;
        self.children(at).iter().copied().filter(held).collect()
    }

    /// What the section is called to the learner.
    pub fn kind(&self, at: usize) -> &'static str {
        match self.section(at).map(|section| section.role) {
            Some(SectionRole::Chapter) => "chapter",
            Some(SectionRole::Part) => "part",
            _ => "section",
        }
    }

    /// The page that reading starts on when `open` is the section opened last.
    /// The first page stands for the place where the book was left.
    pub fn reading(&self, open: Option<usize>) -> u32 {
        let section = open.and_then(|at| self.section(at));
        section.map_or(0, |section| section.start.page.get())
    }

    /// The rows to draw when the sections in `open` are open.
    pub fn visible(&self, open: &BTreeSet<usize>) -> Vec<Line> {
        let mut lines = Vec::new();
        self.walk(None, 0, open, &mut lines);
        lines
    }

    fn walk(&self, at: Option<usize>, depth: u8, open: &BTreeSet<usize>, lines: &mut Vec<Line>) {
        for &child in self.children(at) {
            lines.push(Line { at: child, depth });
            if open.contains(&child) {
                self.walk(Some(child), depth.saturating_add(1), open, lines);
            }
        }
    }
}

/// Front and back matter stay out of sight unless they hold questions.
fn shown(section: &Section) -> bool {
    let matter = matches!(
        section.role,
        SectionRole::FrontMatter | SectionRole::BackMatter
    );
    !matter || section.questions > 0
}

/// The nearest earlier section of a lower level is the parent.
fn parents(sections: &[Section]) -> Vec<Option<usize>> {
    let mut above: Vec<usize> = Vec::new();
    let mut parents = Vec::with_capacity(sections.len());
    for (at, section) in sections.iter().enumerate() {
        while let Some(&last) = above.last() {
            if sections[last].level < section.level {
                break;
            }
            above.pop();
        }
        parents.push(above.last().copied());
        above.push(at);
    }
    parents
}
