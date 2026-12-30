use crate::area::Area;
use crate::book::Book;
use crate::captions::Caption;
use crate::choose::{Sides, choose, offers};
use crate::grow::Offer;
use crate::layout::Layout;
use crate::reading::text_of;
use crate::sheet::Sheet;
use crate::turn::Turn;
use crate::work::Work;

/// A page read one way, with the frames each of its captions could name.
struct View {
    /// How the page was turned for it, and the page as it lies then.
    turned: Option<(Turn, Sheet)>,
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
        let view = |turned, layout: Layout| View {
            turned,
            offers: offers(&layout, work),
            layout,
        };
        let mut views = vec![view(None, Layout::new(sheet, book, work)?)];
        let plain = Book::plain(book.body);
        for turn in Turn::of(sheet) {
            let turned = turn.sheet(sheet);
            let layout = Layout::new(&turned, &plain, work)?;
            views.push(view(Some((turn, turned)), layout));
        }
        Some(Self {
            size: sheet.size,
            views,
        })
    }

    pub(crate) fn captions(&self) -> impl Iterator<Item = &Caption> {
        self.views.iter().flat_map(|view| &view.layout.captions)
    }

    /// The text of the page, apart for each way it is read. `out` says for each
    /// of `captions` whether it is left out of the text.
    pub(crate) fn texts(&self, sheet: &Sheet, book: &Book, out: &[bool]) -> Vec<String> {
        let plain = Book::plain(book.body);
        let mut out = out.iter();
        let texts = self.views.iter().map(|view| {
            let captions = view.layout.captions.iter().zip(out.by_ref());
            let areas = captions.filter_map(|(caption, &out)| out.then_some(caption.area));
            let areas: Vec<Area> = areas.collect();
            match &view.turned {
                Some((_, turned)) => text_of(turned, &plain, &areas),
                None => text_of(sheet, book, &areas),
            }
        });
        texts.collect()
    }

    pub(crate) fn upright(&self) -> Option<&Layout> {
        self.views.first().map(|view| &view.layout)
    }

    /// The frames for one choice of sides. `caption` counts through `captions`.
    pub(crate) fn choose(&self, sides: Sides, work: &Work) -> Vec<Chosen> {
        let mut chosen: Vec<Chosen> = Vec::new();
        let mut before = 0;
        for view in &self.views {
            let held = chosen.iter().map(|one| match &view.turned {
                Some((turn, _)) => turn.area(one.frame, self.size),
                None => one.frame,
            });
            let held: Vec<Area> = held.collect();
            let taken = choose(&view.layout, &view.offers, sides, &held, work);
            chosen.extend(taken.into_iter().map(|one| Chosen {
                caption: before + one.caption,
                frame: match &view.turned {
                    Some((turn, _)) => turn.back(one.frame, self.size),
                    None => one.frame,
                },
                above: one.side == crate::band::Side::Above,
            }));
            before += view.layout.captions.len();
        }
        chosen
    }
}
