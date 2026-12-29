use contract::PageIndex;
use gateway_pdf::{LONGEST_LABEL, PdfError};

use crate::empty_pages::book;
use crate::pdf_file::open;

/// The most ranges and nodes of the label tree that are read.
const MOST_RANGES: usize = 5_000;
const MOST_NODES: usize = 20_000;

/// The labels of a book of `pages` whose catalog points to the first of
/// `objects`, which are numbered after the pages.
fn labels(pages: usize, objects: &[String]) -> Vec<Option<String>> {
    let catalog = format!("/PageLabels {} 0 R", 3 + pages);
    let pdf = book(&vec![""; pages], &catalog, objects);
    let document = open(pdf).expect("a document");
    let pages = 0..document.page_count();
    pages
        .map(|at| document.label(PageIndex::new(at)).expect("a label"))
        .collect()
}

/// The labels of `pages` pages with these pairs of first page and style.
fn numbered(pages: usize, nums: &str) -> Vec<String> {
    let made = labels(pages, &[format!("<< /Nums [{nums}] >>")]);
    made.into_iter()
        .map(|label| label.unwrap_or_default())
        .collect()
}

#[test]
fn pages_are_numbered_in_the_style_of_their_range() {
    let cases = [
        ("0 << /S /r >> 3 << /S /D >>", "i ii iii 1 2"),
        ("0 << /S /D /St 8 /P (A-) >>", "A-8 A-9 A-10 A-11 A-12"),
        ("0 << /S /R /St 1999 >>", "MCMXCIX MM MMI MMII MMIII"),
        ("0 << /S /r /St 44 >>", "xliv xlv xlvi xlvii xlviii"),
        ("0 << /S /A /St 26 >>", "Z AA BB CC DD"),
        ("0 << /S /a /St 51 >>", "yy zz aaa bbb ccc"),
        ("0 << /P (Cover) >>", "Cover Cover Cover Cover Cover"),
        ("0 << /S /Q /P (x) >> 4 << /S /D >>", "x x x x 1"),
        ("3 << /S /D >> 0 << /S /r >>", "i ii iii 1 2"),
    ];

    for (nums, expected) in cases {
        assert_eq!(numbered(5, nums).join(" "), expected, "{nums}");
    }
}

#[test]
fn a_page_without_a_label_has_none() {
    let cases = [
        "<< /Nums [2 << /S /D >>] >>",
        "<< /Nums [0 << >> 2 << /S /D >>] >>",
    ];

    for object in cases {
        let made = labels(3, &[object.to_owned()]);

        assert_eq!(made, [None, None, Some("1".to_owned())], "{object}");
    }
}

#[test]
fn a_file_without_labels_gives_none() {
    let plain = open(book(&["", ""], "", &[])).expect("a document");
    assert_eq!(plain.label(PageIndex::new(1)), Ok(None));
    for object in ["(no tree)", "<< >>", "<< /Nums 7 >>"] {
        assert_eq!(labels(2, &[object.to_owned()]), [None, None], "{object}");
    }
}

#[test]
fn a_page_that_is_not_there_is_an_error() {
    let document = open(book(&[""], "", &[])).expect("a document");

    let page = PageIndex::new(1);

    let missing = PdfError::NoSuchPage { page, count: 1 };
    assert_eq!(document.label(page), Err(missing));
}

#[test]
fn a_tree_of_nodes_is_read_and_what_is_broken_in_it_is_left_out() {
    let objects = [
        "<< /Kids [7 0 R 99 0 R (x) << /Nums [0 << /S /r >>] >> 8 0 R] >>",
        "<< /Nums [(one) << /S /A >> 1 (none) -1 << /S /A >> 2 9 0 R 3] >>",
        "<< /Nums 8 >>",
        "<< /S /D >>",
    ];

    let made = labels(3, &objects.map(str::to_owned));

    let made: Vec<_> = made.iter().map(Option::as_deref).collect();
    assert_eq!(made, [Some("i"), Some("ii"), Some("1")]);
}

#[test]
fn a_loop_in_the_tree_ends() {
    let objects = [
        "<< /Kids [4 0 R 5 0 R] >>".to_owned(),
        "<< /Kids [4 0 R 5 0 R] /Nums [0 << /S /D >>] >>".to_owned(),
    ];

    assert_eq!(labels(1, &objects), [Some("1".to_owned())]);
}

#[test]
fn a_start_value_out_of_reason_is_no_overflow() {
    let huge = "99999999999999999999999";
    let styles = ["/S /R", "/S /a", "/S /D /P (abcdefghijklmnopqrstuvwxyz)"];

    for style in styles {
        let made = numbered(2, &format!("0 << {style} /St {huge} >>"));

        let lengths: Vec<usize> = made.iter().map(|label| label.chars().count()).collect();
        assert_eq!(lengths, [LONGEST_LABEL; 2], "{style}");
    }
    for wrong in ["0", "-7", "(x)"] {
        let made = numbered(2, &format!("0 << /S /D /St {wrong} >>"));

        assert_eq!(made, ["1", "2"], "{wrong}");
    }
}

#[test]
fn a_prefix_is_read_as_text_without_control_characters_and_cut() {
    let cases = [
        ("(a\\nb \\000c )", "ab c ".to_owned()),
        ("<FEFF 00E9 0007 202E 002D>", "é-".to_owned()),
        (
            "(abcdefghijklmnopqrstuvwxyz0123456789)",
            "abcdefghijklmnopqrstuvwxyz012345".to_owned(),
        ),
    ];

    for (prefix, expected) in cases {
        let made = numbered(1, &format!("0 << /P {prefix} >>"));

        assert_eq!(made, [expected], "{prefix}");
    }
}

#[test]
fn only_the_first_4096_bytes_of_a_prefix_are_read() {
    let unseen = "\\007".repeat(4095);

    let made = numbered(1, &format!("0 << /P ({unseen}ab) >>"));

    assert_eq!(made, ["a"]);
}

#[test]
fn ranges_over_the_limit_are_not_read() {
    let pages = MOST_RANGES + 2;
    let ranges: Vec<String> = (0..pages)
        .map(|at| format!("{at} << /P ({at}) >>"))
        .collect();

    let made = numbered(pages, &ranges.join(" "));

    let last = (MOST_RANGES - 1).to_string();
    assert_eq!(made[MOST_RANGES - 1..], [last.clone(), last.clone(), last]);
}

#[test]
fn nodes_over_the_limit_are_not_read() {
    let kids: Vec<String> = (0..MOST_NODES)
        .map(|at| format!("{} 0 R", 7 + at))
        .collect();
    let mut objects = vec![format!("<< /Kids [{}] >>", kids.join(" "))];
    objects.resize(1 + MOST_NODES, "<< >>".to_owned());
    let leaf = |page: u32, name: &str| format!("<< /Nums [{page} << /P ({name}) >>] >>");
    objects[1] = leaf(0, "first");
    objects[MOST_NODES - 1] = leaf(1, "last");
    objects[MOST_NODES] = leaf(2, "over");

    let made = labels(3, &objects);

    let made: Vec<_> = made.iter().map(Option::as_deref).collect();
    assert_eq!(made, [Some("first"), Some("last"), Some("last")]);
}
