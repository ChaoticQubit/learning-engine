use crate::area::Area;
use crate::book::Book;
use crate::captions::Caption;
use crate::choose::{Sides, choose, offers};
use crate::grow::Offer;
use crate::layout::Layout;
use crate::sheet::Sheet;
use crate::turn::Turn;
use crate::work::Work;

/// A page read one way, with the frames each of its captions could name.
struct View {
    turn: Option<Turn>,
    layout: Layout,
    offers: Vec<Offer>,
}

/// A page read upright and, if captions run up or down it, turned as well.
pub(crate) struct Views {
    size: (f32, f32),
    views: Vec<View>,
}

/// A frame for a caption, both of the page as it lies.
pub(crate) struct Chosen {
    pub(crate) caption: usize,
    pub(crate) frame: Area,
    pub(crate) above: bool,
}

impl Views {
    /// `None` if the page has too many captions to have figures.
    pub(crate) fn new(sheet: &Sheet, book: &Book, work: &Work) -> Option<Self> {
        let view = |turn, layout: Layout| View {
            turn,
            offers: offers(&layout, work),
            layout,
        };
        let mut views = vec![view(None, Layout::new(sheet, book, work)?)];
        let plain = Book::plain(book.body);
        for turn in Turn::of(sheet) {
            let layout = Layout::new(&turn.sheet(sheet), &plain, work)?;
            views.push(view(Some(turn), layout));
        }
        Some(Self {
            size: sheet.size,
            views,
        })
    }

    pub(crate) fn captions(&self) -> impl Iterator<Item = &Caption> {
        self.views.iter().flat_map(|view| &view.layout.captions)
    }

    pub(crate) fn upright(&self) -> Option<&Layout> {
        self.views.first().map(|view| &view.layout)
    }

    /// The frames for one choice of sides. `caption` counts through `captions`.
    pub(crate) fn choose(&self, sides: Sides, work: &Work) -> Vec<Chosen> {
        let mut chosen: Vec<Chosen> = Vec::new();
        let mut before = 0;
        for view in &self.views {
            let held = chosen.iter().map(|one| match view.turn {
                Some(turn) => turn.area(one.frame, self.size),
                None => one.frame,
            });
            let held: Vec<Area> = held.collect();
            let taken = choose(&view.layout, &view.offers, sides, &held, work);
            chosen.extend(taken.into_iter().map(|one| Chosen {
                caption: before + one.caption,
                frame: match view.turn {
                    Some(turn) => turn.back(one.frame, self.size),
                    None => one.frame,
                },
                above: one.side == crate::band::Side::Above,
            }));
            before += view.layout.captions.len();
        }
        chosen
    }
}
