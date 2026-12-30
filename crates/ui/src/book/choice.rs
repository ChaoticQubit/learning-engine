use contract::{BookId, Chosen, StudyScope};
use serde::{Deserialize, Serialize};

use crate::book::outline::Outline;

/// Whether a row is ticked, and whether only a part below it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Off,
    Partly,
    On,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Picked {
    chosen: Chosen,
    title: String,
}

/// What the learner ticked. Only the highest ticked rows are held: what is
/// below a held one is ticked with it, which is also how it is sent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice(Vec<Picked>);

impl Choice {
    /// The questions of the marks of one book.
    pub fn of_marks(book: BookId, title: &str) -> Self {
        let chosen = Chosen {
            book,
            section: None,
            marked: true,
        };
        Self(vec![Picked {
            chosen,
            title: title.to_owned(),
        }])
    }

    pub fn scope(&self) -> StudyScope {
        StudyScope(self.0.iter().map(|picked| picked.chosen).collect())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The books anything is ticked in.
    pub fn books(&self) -> Vec<BookId> {
        let mut books = Vec::new();
        for picked in &self.0 {
            if !books.contains(&picked.chosen.book) {
                books.push(picked.chosen.book);
            }
        }
        books
    }

    /// What was chosen, in a few words.
    pub fn words(&self) -> String {
        match self.0.as_slice() {
            [] => String::new(),
            [one] => one.title.clone(),
            [one, two] => format!("{} and {}", one.title, two.title),
            [one, more @ ..] => format!("{} and {} more", one.title, more.len()),
        }
    }

    pub fn book_tick(&self, book: BookId) -> Tick {
        let mut held = self.0.iter().filter(|picked| picked.chosen.book == book);
        match held.next() {
            None => Tick::Off,
            Some(picked) if picked.chosen.section.is_none() => Tick::On,
            Some(_) => Tick::Partly,
        }
    }

    pub fn tick(&self, book: BookId, outline: &Outline, at: usize) -> Tick {
        if self.cover(book, outline, at).is_some() {
            return Tick::On;
        }
        let below = self.sections_of(book).any(|held| under(outline, held, at));
        if below { Tick::Partly } else { Tick::Off }
    }

    pub fn toggle_book(&mut self, book: BookId, title: &str) {
        let was = self.book_tick(book);
        self.untick_book(book);
        if was != Tick::On {
            self.add(book, None, title);
        }
    }

    /// Lets go of the book and of every section of it.
    pub fn untick_book(&mut self, book: BookId) {
        self.0.retain(|picked| picked.chosen.book != book);
    }

    /// A section without questions cannot be practised, so it is not ticked.
    /// One that was ticked while it had some is let go.
    pub fn toggle(&mut self, book: BookId, outline: &Outline, at: usize) {
        let Some(section) = outline.section(at) else {
            return;
        };
        if section.questions == 0 {
            let number = Some(section.number);
            let held = |chosen: Chosen| chosen.book == book && chosen.section == number;
            return self.0.retain(|picked| !held(picked.chosen));
        }
        if let Some(cover) = self.cover(book, outline, at) {
            return self.split(book, outline, cover, at);
        }
        let was_below = |picked: &Picked| {
            let held = picked.chosen.section.map(|number| number as usize);
            picked.chosen.book == book && held.is_some_and(|held| under(outline, held, at))
        };
        self.0.retain(|picked| !was_below(picked));
        self.add(book, Some(section.number), &section.title);
    }

    /// The held row that ticks `at`: the book, the section or one above it.
    fn cover(&self, book: BookId, outline: &Outline, at: usize) -> Option<Chosen> {
        let held = self.0.iter().map(|picked| picked.chosen);
        held.filter(|chosen| chosen.book == book).find(|chosen| {
            chosen.section.is_none_or(|number| {
                let number = number as usize;
                number == at || under(outline, at, number)
            })
        })
    }

    /// Takes the tick from `at` alone: what else `cover` ticked is held by
    /// itself from now on.
    fn split(&mut self, book: BookId, outline: &Outline, cover: Chosen, at: usize) {
        self.0.retain(|picked| picked.chosen != cover);
        let top = cover.section.map(|number| number as usize);
        let mut step = Some(at);
        while let Some(on_path) = step.filter(|&on_path| Some(on_path) != top) {
            let above = outline.parent(on_path);
            self.add_beside(book, outline, above, on_path);
            step = above;
        }
        self.0.sort_by_key(|picked| picked.chosen.section);
    }

    /// Holds each section below `above` that can be practised, `not` left out.
    fn add_beside(&mut self, book: BookId, outline: &Outline, above: Option<usize>, not: usize) {
        for &beside in outline.children(above) {
            let section = outline.section(beside);
            let practised = section.filter(|section| beside != not && section.questions > 0);
            if let Some(section) = practised {
                self.add(book, Some(section.number), &section.title);
            }
        }
    }

    /// The numbers of the sections held in `book`.
    pub fn sections_of(&self, book: BookId) -> impl Iterator<Item = usize> {
        let held = self
            .0
            .iter()
            .filter(move |picked| picked.chosen.book == book);
        held.filter_map(|picked| picked.chosen.section.map(|number| number as usize))
    }

    fn add(&mut self, book: BookId, section: Option<u32>, title: &str) {
        self.0.push(Picked {
            chosen: Chosen {
                book,
                section,
                marked: false,
            },
            title: title.to_owned(),
        });
    }

    /// The text a choice is kept as between screens.
    pub fn kept(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn read(kept: &str) -> Self {
        serde_json::from_str(kept).unwrap_or_default()
    }
}

/// Whether section `below` stands somewhere below section `above`.
fn under(outline: &Outline, below: usize, above: usize) -> bool {
    let mut step = outline.parent(below);
    while let Some(parent) = step {
        if parent == above {
            return true;
        }
        step = outline.parent(parent);
    }
    false
}
