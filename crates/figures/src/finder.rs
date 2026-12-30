use std::num::NonZeroU32;

use contract::PageIndex;
use gateway_pdf::{Frame, PageMarks};

use crate::area::Area;
use crate::band::Side;
use crate::book::Book;
use crate::choose::Sides;
use crate::found::{Figure, Found, Loose};
use crate::gathered::Gathered;
use crate::limits::{LEAST_SIDE, MOST_FIGURES, MOST_LOOSE};
use crate::loose::{outside, pictures};
use crate::reading::text_of;
use crate::sheet::Sheet;
use crate::views::Views;
use crate::words::Kind;
use crate::work::Work;

/// Raised when the finder finds other figures than before, so that books are
/// searched again.
pub const FINDER_VERSION: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

/// A caption with the frame it gets and the side that frame stands on.
struct Placed {
    caption: usize,
    frame: Frame,
    side: Side,
}

/// A page with its frames for every side the book might turn out to use.
struct Pending {
    page: PageIndex,
    size: (f32, f32),
    captions: Vec<(Kind, String, String)>,
    choices: Vec<(Sides, Vec<Placed>)>,
    pictures: Vec<Area>,
}

/// The second pass over a book. Sides of captions are only known at the end, so
/// each page keeps what it would answer for each of them.
pub struct Finder {
    book: Book,
    pages: Vec<Pending>,
    captions: usize,
    pictures: usize,
    gathered: Gathered,
}

const EITHER: [Option<Side>; 3] = [None, Some(Side::Above), Some(Side::Below)];

/// The sides that can change the answer of a page, the undecided ones first.
fn variants(captions: &[(Kind, String, String)]) -> Vec<Sides> {
    let of = |kind: Kind| {
        let has = captions.iter().any(|caption| caption.0 == kind);
        &EITHER[..if has { EITHER.len() } else { 1 }]
    };
    let tables = of(Kind::Table);
    of(Kind::Figure)
        .iter()
        .flat_map(|&figures| tables.iter().map(move |&tables| Sides { figures, tables }))
        .collect()
}

/// The frame cut to the page. `None` if too little of it is left.
fn framed(area: &Area, (width, height): (f32, f32)) -> Option<Frame> {
    let (left, top) = (area.left.max(0.0), area.top.max(0.0));
    let (right, bottom) = (area.right.min(width), area.bottom.min(height));
    let large = right - left >= LEAST_SIDE && bottom - top >= LEAST_SIDE;
    large
        .then(|| Frame::new(left, top, right, bottom))
        .flatten()
}

impl Finder {
    pub(crate) fn new(book: Book) -> Self {
        Self {
            book,
            pages: Vec::new(),
            captions: 0,
            pictures: 0,
            gathered: Gathered::default(),
        }
    }

    /// A page that was not read, or holds too much, has no figures, and that
    /// is what `false` says.
    pub fn page(&mut self, page: PageIndex, marks: &PageMarks) -> bool {
        let PageMarks::Read(marked) = marks else {
            return false;
        };
        let work = Work::new();
        let sheet = Sheet::new(marked);
        let Some(views) = Views::new(&sheet, &self.book, &work) else {
            return false;
        };
        let mut pending = pending(page, &sheet, &views, &work);
        let captions = captions_of_figures(&views, &pending);
        self.gathered
            .page(page, &text_of(&sheet, &self.book, &captions));
        pending.pictures.truncate(MOST_LOOSE - self.pictures);
        if work.ran_out() {
            return false;
        }
        if pending.captions.is_empty() && pending.pictures.is_empty() {
            return true;
        }
        if self.captions >= MOST_FIGURES {
            return false;
        }
        self.captions += pending.captions.len();
        self.pictures += pending.pictures.len();
        self.pages.push(pending);
        true
    }

    pub fn finish(mut self) -> Found {
        let sides = learned(&self.pages);
        self.pages.sort_by_key(|pending| pending.page);
        let mut found = Found::default();
        for pending in self.pages {
            answer(pending, sides, &mut found);
        }
        found.figures.truncate(MOST_FIGURES);
        self.gathered.tell(&mut found.figures);
        found
    }
}

/// Where the captions stand that are not text: all of a number that got no
/// frame, and of a framed number only the one with the frame, as a line that
/// starts like it is a sentence about it.
fn captions_of_figures(views: &Views, pending: &Pending) -> Vec<Area> {
    let placed = pending.choices.first().map(|(_, placed)| placed.as_slice());
    let placed: Vec<usize> = placed
        .unwrap_or_default()
        .iter()
        .map(|one| one.caption)
        .collect();
    let named = |at: usize| &pending.captions[at];
    let framed = |at: usize| {
        let same = |&other: &usize| named(other).0 == named(at).0 && named(other).1 == named(at).1;
        placed.iter().any(same)
    };
    let captions = views.captions().zip(0..);
    let kept = captions.filter(|&(_, at)| placed.contains(&at) || !framed(at));
    kept.map(|(caption, _)| caption.area).collect()
}

fn pending(page: PageIndex, sheet: &Sheet, views: &Views, work: &Work) -> Pending {
    let captions: Vec<(Kind, String, String)> = views
        .captions()
        .map(|one| (one.kind, one.label.clone(), one.text.clone()))
        .collect();
    let choices = variants(&captions).into_iter().map(|sides| {
        let chosen = views.choose(sides, work).into_iter();
        let placed = chosen.filter_map(|one| {
            framed(&one.frame, sheet.size).map(|frame| Placed {
                caption: one.caption,
                frame,
                side: if one.above { Side::Above } else { Side::Below },
            })
        });
        (sides, placed.collect())
    });
    let upright = views.upright();
    Pending {
        page,
        size: sheet.size,
        choices: choices.collect(),
        pictures: upright
            .map(|layout| pictures(layout, work))
            .unwrap_or_default(),
        captions,
    }
}

/// The side most frames stand on where none is preferred.
fn learned(pages: &[Pending]) -> Sides {
    let usual = |kind: Kind| {
        let undecided = pages.iter().filter_map(|page| {
            let (_, placed) = page.choices.first()?;
            Some(
                placed
                    .iter()
                    .filter(move |one| page.captions[one.caption].0 == kind),
            )
        });
        let (mut above, mut below) = (0_usize, 0_usize);
        for one in undecided.flatten() {
            match one.side {
                Side::Above => above += 1,
                Side::Below => below += 1,
            }
        }
        let side = if above > below {
            Side::Above
        } else {
            Side::Below
        };
        (above != below).then_some(side)
    };
    Sides {
        figures: usual(Kind::Figure),
        tables: usual(Kind::Table),
    }
}

/// The figures of a page, from the top.
fn from_the_top(
    page: PageIndex,
    placed: Vec<Placed>,
    captions: &[(Kind, String, String)],
) -> Vec<Figure> {
    let one = |placed: Placed| {
        let (kind, label, caption) = captions[placed.caption].clone();
        Figure {
            page,
            frame: placed.frame,
            kind,
            label,
            caption,
            mentions: Vec::new(),
            around: String::new(),
        }
    };
    let mut figures: Vec<Figure> = placed.into_iter().map(one).collect();
    figures.sort_by(|a, b| {
        let (a, b) = (a.frame, b.frame);
        a.top()
            .total_cmp(&b.top())
            .then(a.left().total_cmp(&b.left()))
    });
    figures
}

/// Adds what a page holds for the sides of the book.
fn answer(pending: Pending, sides: Sides, found: &mut Found) {
    let Pending {
        page,
        size,
        captions,
        choices,
        pictures,
    } = pending;
    let has = |kind| captions.iter().any(|caption| caption.0 == kind);
    let wanted = Sides {
        figures: sides.figures.filter(|_| has(Kind::Figure)),
        tables: sides.tables.filter(|_| has(Kind::Table)),
    };
    let chosen = choices.into_iter().find(|(sides, _)| *sides == wanted);
    let placed = chosen.map(|(_, placed)| placed).unwrap_or_default();
    let figures = from_the_top(page, placed, &captions);
    let frames: Vec<Area> = figures
        .iter()
        .map(|figure| Area::of(&figure.frame))
        .collect();
    let apart = pictures.iter().filter(|picture| outside(picture, &frames));
    let apart = apart.filter_map(|picture| framed(picture, size));
    found.loose.extend(apart.map(|frame| Loose { page, frame }));
    found.figures.extend(figures);
}
