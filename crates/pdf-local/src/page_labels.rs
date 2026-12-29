use gateway_pdf::LONGEST_LABEL;
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Dict, MaybeRef, Name, Number, Object, String as PdfString};

use crate::numeral::numeral;
use crate::pdf_tree::pairs;
use crate::text_string::text_string;

/// The most ranges of pages that are read.
const MOST_RANGES: usize = 5_000;

/// The pages from `first` on, up to the next range, and how they are numbered.
struct Range {
    first: u32,
    prefix: String,
    style: Vec<u8>,
    start: u64,
}

/// How a file numbers its pages, in the order of the pages.
pub(crate) struct PageLabels(Vec<Range>);

impl PageLabels {
    pub(crate) fn read(pdf: &Pdf) -> Self {
        let mut ranges = Vec::new();
        let catalog = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id());
        let tree = catalog.and_then(|catalog| catalog.get::<Dict<'_>>(b"PageLabels"));
        if let Some(tree) = tree {
            pairs(pdf, tree, b"Nums", MOST_RANGES, |first, style| {
                ranges.extend(range(pdf, first, style));
            });
        }
        ranges.sort_by_key(|range| range.first);
        ranges.dedup_by_key(|range| range.first);
        Self(ranges)
    }

    /// `None` for a page before the first range, and for one whose range gives
    /// it neither prefix nor number.
    pub(crate) fn of(&self, page: u32) -> Option<String> {
        let after = self.0.partition_point(|range| range.first <= page);
        let range = &self.0[after.checked_sub(1)?];
        let number = range.start.saturating_add(u64::from(page - range.first));
        let number = numeral(&range.style, number);
        let label: String = range.prefix.chars().chain(number.chars()).collect();
        let label: String = label.chars().take(LONGEST_LABEL).collect();
        (!label.is_empty()).then_some(label)
    }
}

/// `None` when the key is no page or the value no dictionary.
fn range<'a>(
    pdf: &'a Pdf,
    first: MaybeRef<Object<'a>>,
    style: MaybeRef<Object<'a>>,
) -> Option<Range> {
    let MaybeRef::NotRef(Object::Number(first)) = first else {
        return None;
    };
    let style = match style {
        MaybeRef::Ref(at) => pdf.xref().get::<Dict<'a>>(at.into())?,
        MaybeRef::NotRef(style) => style.into_dict()?,
    };
    let prefix = style.get::<PdfString<'a>>(b"P");
    let prefix = prefix.map(|prefix| text_string(&prefix));
    let prefix = prefix.unwrap_or_default();
    let start = style.get::<Number>(b"St").map_or(1, |start| start.as_i64());
    Some(Range {
        first: u32::try_from(first.as_i64()).ok()?,
        prefix: prefix
            .chars()
            .filter(|letter| !letter.is_control())
            .collect(),
        style: style
            .get::<Name<'a>>(b"S")
            .map_or_else(Vec::new, |name| name.to_vec()),
        start: u64::try_from(start)
            .ok()
            .filter(|&start| start > 0)
            .unwrap_or(1),
    })
}
