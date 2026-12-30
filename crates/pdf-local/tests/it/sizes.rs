use contract::{LongestSide, PageSize};

use crate::pdf_file::{FIRST, Page, document, open, page};

fn size(width: f32, height: f32) -> PageSize {
    PageSize { width, height }
}

#[test]
fn every_page_tells_its_size_as_it_is_shown() {
    let turned = Page {
        more: "/Rotate 90",
        ..page("0 0 200 100", "")
    };
    let cut = Page {
        more: "/CropBox [60 0 200 100]",
        ..page("0 0 200 100", "")
    };
    let pages = [page("0 0 200 100", ""), turned, cut];
    let shown = open(document(&pages, "")).expect("the sample opens");

    let sizes = shown.sizes().expect("the sizes");

    assert_eq!(
        sizes,
        [size(200.0, 100.0), size(100.0, 200.0), size(140.0, 100.0)]
    );
    let side = LongestSide::new(400).expect("a side");
    let drawn = shown.picture(FIRST, side).expect("a picture");
    assert_eq!((drawn.width(), drawn.height()), (400, 200));
}
