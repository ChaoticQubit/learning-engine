use gateway_pdf::{Mark, MarkKind};

use crate::area::Area;
use crate::blocks::blocks;
use crate::book::Book;
use crate::captions::{Caption, captions};
use crate::islands::islands;
use crate::lines::Line;
use crate::rows::Rows;
use crate::rules::{tables, without_underlines};
use crate::running::text_of;
use crate::sheet::Sheet;
use crate::words::Kind;
use crate::work::Work;

/// Above this share of running text an island is a box around a paragraph, not
/// a drawing with words in it.
const TEXT_BOX: f32 = 0.5;

/// What of one kind of figure a page holds.
pub(crate) struct Parts {
    pub(crate) islands: Vec<Area>,
    /// Running text that no frame may take in.
    pub(crate) text: Rows,
}

/// A page sorted into what a frame may take and what stops it.
pub(crate) struct Layout {
    pub(crate) size: (f32, f32),
    pub(crate) scan: bool,
    pub(crate) captions: Vec<Caption>,
    pub(crate) labels: Vec<Area>,
    pub(crate) running: Rows,
    pub(crate) figures: Parts,
    pub(crate) tables: Parts,
}

impl Layout {
    pub(crate) fn parts(&self, kind: Kind) -> &Parts {
        match kind {
            Kind::Figure => &self.figures,
            Kind::Table => &self.tables,
        }
    }

    /// `None` if the page has too many captions to have figures.
    pub(crate) fn new(sheet: &Sheet, book: &Book, work: &Work) -> Option<Self> {
        let own: Vec<Line> = sheet
            .lines
            .iter()
            .filter(|line| !book.is_furniture(line, sheet.size))
            .cloned()
            .collect();
        let blocks = blocks(&own);
        let mut marks = sheet.marks.clone();
        marks.retain(|mark| !book.is_decoration(mark, sheet.size));
        let rules: Vec<Area> = marks.iter().filter_map(rule).collect();
        let captions = captions(&own, &blocks, &rules, book.body)?;
        let marks = without_underlines(marks, &own, work);
        let areas: Vec<Area> = marks.iter().map(|mark| Area::of(&mark.frame)).collect();
        let named: Vec<Area> = captions.iter().map(|caption| caption.area).collect();
        let tables = tables(&rules, &named, &own, work);
        let captioned = captioned(&captions, own.len());
        let (running, labels) = text_of(&own, &blocks, &captioned, book.body);
        let drawn = islands(&areas, sheet.size);
        let ruled: Vec<Area> = areas.iter().copied().chain(tables).collect();
        let ruled = islands(&ruled, sheet.size);
        Some(Self {
            size: sheet.size,
            scan: sheet.scan,
            captions,
            labels,
            running: Rows::new(running.iter().copied()),
            figures: parted(drawn, &running, TEXT_BOX, work),
            tables: parted(ruled, &running, f32::INFINITY, work),
        })
    }
}

fn captioned(captions: &[Caption], lines: usize) -> Vec<bool> {
    let mut captioned = vec![false; lines];
    for &at in captions.iter().flat_map(|caption| &caption.lines) {
        captioned[at] = true;
    }
    captioned
}

fn rule(mark: &Mark) -> Option<Area> {
    let area = Area::of(&mark.frame);
    let thin = area.height() < 3.0 && area.width() > 30.0;
    (thin && mark.kind != MarkKind::Picture).then_some(area)
}

/// Text inside an island belongs to the drawing, unless the island is mostly
/// text.
fn parted(islands: Vec<Area>, running: &[Area], most_text: f32, work: &Work) -> Parts {
    let rows = Rows::new(running.iter().copied());
    let mut drawn = vec![false; running.len()];
    for island in &islands {
        let near = rows.within(island.top - 1.0, island.bottom + 1.0, work);
        let inside = near.iter().filter(|(line, _)| line.share_in(island) > 0.9);
        let filled: f32 = inside.clone().map(|(line, _)| line.size()).sum();
        if filled < most_text * island.size() {
            inside.for_each(|&(_, at)| drawn[at] = true);
        }
    }
    let text = running.iter().zip(drawn);
    let text = Rows::new(text.filter(|(_, drawn)| !drawn).map(|(area, _)| *area));
    Parts { islands, text }
}
