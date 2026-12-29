use gateway_pdf::Outline;

use crate::empty_pages::book;
use crate::outline_file::{PLAIN, good, item, lines, listed, outline};

/// Each entry as where it starts, to three decimals.
fn spots(outline: &Outline) -> Vec<(Option<f64>, Option<f64>)> {
    let round = |part: f64| (part * 1000.0).round() / 1000.0;
    let entries = outline.entries().iter();
    let spot = entries.map(|entry| entry.spot());
    spot.map(|spot| {
        let across = spot.and_then(|spot| spot.across()).map(round);
        let down = spot.and_then(|spot| spot.down()).map(round);
        (across, down)
    })
    .collect()
}

#[test]
fn each_kind_of_destination_says_its_page_and_spot() {
    let kinds = [
        ("/XYZ 50 75 0", (Some(0.25), Some(0.25))),
        ("/XYZ null 75 null", (None, Some(0.25))),
        ("/XYZ 50 null 0", (Some(0.25), None)),
        ("/XYZ null null 0", (None, None)),
        ("/XYZ -5 900 0", (Some(0.0), Some(0.0))),
        ("/FitH 75", (None, Some(0.25))),
        ("/FitBH 75", (None, Some(0.25))),
        ("/FitH", (None, None)),
        ("/FitV 20", (Some(0.1), None)),
        ("/FitBV 20", (Some(0.1), None)),
        ("/FitR 20 10 100 80", (Some(0.1), Some(0.2))),
        ("/Fit", (None, None)),
        ("/FitB", (None, None)),
    ];
    let items: Vec<String> = kinds
        .iter()
        .map(|(kind, _)| item("a", &format!("/Dest [5 0 R {kind}]")))
        .collect();

    let outline = outline(listed("", &[], &items));

    assert_eq!(lines(&outline), vec![("a", 0, 2); kinds.len()]);
    let expected: Vec<_> = kinds.iter().map(|&(_, spot)| spot).collect();
    assert_eq!(spots(&outline), expected);
}

#[test]
fn a_spot_is_on_the_page_as_it_is_shown() {
    let pages = [
        "/Rotate 90",
        "/Rotate 180",
        "/CropBox [100 0 200 100]",
        "/Rotate 270",
    ];
    let dests = [
        "3 0 R /XYZ 50 75 0",
        "3 0 R /FitH 75",
        "3 0 R /FitV 50",
        "4 0 R /XYZ 50 75 0",
        "5 0 R /XYZ 150 75 0",
        "6 0 R /XYZ 50 75 0",
    ];
    let mut objects = vec!["<< /First 8 0 R >>".to_owned()];
    for (at, dest) in dests.iter().enumerate() {
        let next = if at + 1 < dests.len() {
            format!("/Next {} 0 R", 9 + at)
        } else {
            String::new()
        };
        objects.push(format!("<< /Title (a) /Dest [{dest}] {next} >>"));
    }

    let outline = outline(book(&pages, "/Outlines 7 0 R", &objects));

    let expected = [
        (Some(0.75), Some(0.25)),
        (Some(0.75), None),
        (None, Some(0.25)),
        (Some(0.75), Some(0.75)),
        (Some(0.5), Some(0.25)),
        (Some(0.25), Some(0.75)),
    ];
    assert_eq!(spots(&outline), expected);
}

#[test]
fn a_destination_comes_directly_by_an_action_or_by_a_name() {
    let extra = [
        "[5 0 R /FitH 75]".to_owned(),
        "<< /Old [4 0 R /Fit] /Boxed << /D [5 0 R /Fit] >> /Far 6 0 R >>".to_owned(),
        "<< /Kids [9 0 R 10 0 R] >>".to_owned(),
        "<< /Limits [(a) (b)] /Names [(plain) [3 0 R /Fit] (ref) 6 0 R] >>".to_owned(),
        "<< /Names [(boxed) << /D [4 0 R /Fit] >> <FEFF0078> [5 0 R /Fit]] >>".to_owned(),
    ];
    let cases = [
        ("direct", "/Dest [3 0 R /Fit]", 0),
        ("indirect", "/Dest 6 0 R", 2),
        ("action", "/A << /S /GoTo /D [4 0 R /Fit] >>", 1),
        ("name", "/Dest /Old", 1),
        ("boxed name", "/Dest /Boxed", 2),
        ("far name", "/Dest /Far", 2),
        ("action name", "/A << /S /GoTo /D /Old >>", 1),
        ("string", "/Dest (plain)", 0),
        ("string to a ref", "/Dest (ref)", 2),
        ("boxed string", "/A << /S /GoTo /D (boxed) >>", 1),
        ("bytes", "/Dest <FEFF0078>", 2),
        (
            "both",
            "/Dest [3 0 R /Fit] /A << /S /GoTo /D [4 0 R /Fit] >>",
            0,
        ),
    ];
    let items: Vec<String> = cases
        .iter()
        .map(|(title, dest, _)| item(title, dest))
        .collect();

    let catalog = "/Dests 7 0 R /Names << /Dests 8 0 R >>";
    let outline = outline(listed(catalog, &extra, &items));

    let expected: Vec<_> = cases
        .iter()
        .map(|&(title, _, page)| (title, 0, page))
        .collect();
    assert_eq!(lines(&outline), expected);
}

#[test]
fn a_file_without_an_outline_gives_an_empty_one() {
    let cases = [
        ("", ""),
        ("/Outlines 6 0 R", "<< /Type /Outlines /Count 0 >>"),
        ("/Outlines 6 0 R", "(no dictionary)"),
        ("/Outlines 99 0 R", "<< >>"),
        ("/Outlines 6 0 R", "<< /First 99 0 R >>"),
    ];

    for (catalog, object) in cases {
        let made = outline(book(&PLAIN, catalog, &[object.to_owned()]));

        assert_eq!(made, Outline::default(), "{catalog} {object}");
    }
}

#[test]
fn a_broken_entry_is_left_out_and_the_rest_is_given() {
    let broken = [
        "/Dest [99 0 R /Fit]",
        "/Dest [2 0 R /Fit]",
        "/Dest [1 /Fit]",
        "/Dest []",
        "/Dest 12",
        "/Dest /Missing",
        "/Dest (missing)",
        "/A << /S /URI /URI (x) >>",
        "/A << /S /GoToR /F (b.pdf) /D [4 0 R /Fit] >>",
        "",
    ];
    let mut items: Vec<String> = broken.iter().map(|more| item("bad", more)).collect();
    items.insert(0, good("first"));
    items.push("/Dest [4 0 R /Fit]".to_owned());
    items.push(good(" \\t "));
    items.push(good("last"));

    let outline = outline(listed("", &[], &items));

    assert_eq!(lines(&outline), [("first", 0, 1), ("last", 0, 1)]);
}

#[test]
fn the_children_of_a_left_out_entry_move_up() {
    let dest = "/Dest [4 0 R /Fit]";
    let objects = [
        "<< /First 7 0 R >>".to_owned(),
        "<< /Title (part) /First 8 0 R /Next 11 0 R >>".to_owned(),
        format!("<< /Title (chapter) {dest} /First 9 0 R >>"),
        "<< /Title (gone) /First 10 0 R >>".to_owned(),
        format!("<< /Title (deeper) {dest} >>"),
        format!("<< /Title (after) {dest} >>"),
    ];

    let outline = outline(book(&PLAIN, "/Outlines 6 0 R", &objects));

    assert_eq!(
        lines(&outline),
        [("chapter", 0, 1), ("deeper", 1, 1), ("after", 0, 1)]
    );
}
