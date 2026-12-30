use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;

use gateway_pdf::PageMarks;

use crate::area::Area;
use crate::book::{Book, LineKey, Place, line_key, near_edge, place};
use crate::finder::Finder;
use crate::sheet::Sheet;

/// The most things seen at the edges that are remembered for a book.
const MOST_KEPT: usize = 100_000;
const MOST_SIZES: usize = 4_000;
const BODY_WITHOUT_TEXT: f32 = 10.0;

/// The first pass over a book: it learns the size of running text and what
/// stands on many pages. Feed it all pages, then feed them to its finder.
#[derive(Default)]
pub struct Survey {
    /// Letters of lines of five words or more, by their size in quarter points.
    sizes: BTreeMap<i32, usize>,
    lines: HashMap<LineKey, u32>,
    marks: HashMap<Place, u32>,
}

fn count<K: Hash + Eq>(seen: &mut HashMap<K, u32>, key: K) {
    let room = seen.len() < MOST_KEPT;
    match seen.get_mut(&key) {
        Some(count) => *count = count.saturating_add(1),
        None if room => {
            seen.insert(key, 1);
        }
        None => {}
    }
}

impl Survey {
    pub fn new() -> Self {
        Self::default()
    }

    /// A page that was not read adds nothing.
    pub fn page(&mut self, page: &PageMarks) {
        let PageMarks::Read(marked) = page else {
            return;
        };
        let sheet = Sheet::new(marked);
        let mut heads = BTreeSet::new();
        for line in &sheet.lines {
            if line.words >= 5 {
                self.size(line.size, line.text.chars().count());
            }
            if near_edge(&line.area, sheet.size) {
                heads.insert(line_key(line));
            }
        }
        for key in heads {
            count(&mut self.lines, key);
        }
        let areas = sheet.marks.iter().map(|mark| Area::of(&mark.frame));
        let edge = areas.filter(|area| near_edge(area, sheet.size));
        let places: BTreeSet<Place> = edge.map(|area| place(&area)).collect();
        for key in places {
            count(&mut self.marks, key);
        }
    }

    fn size(&mut self, size: f32, letters: usize) {
        let key = (size * 4.0).round() as i32;
        if self.sizes.len() < MOST_SIZES || self.sizes.contains_key(&key) {
            *self.sizes.entry(key).or_default() += letters;
        }
    }

    pub fn finder(self) -> Finder {
        let common = self.sizes.iter().max_by_key(|&(_, letters)| letters);
        let body = common.map_or(BODY_WITHOUT_TEXT, |(&size, _)| size as f32 / 4.0);
        Finder::new(Book {
            body,
            repeated_lines: self.lines,
            repeated_marks: self.marks,
        })
    }
}
