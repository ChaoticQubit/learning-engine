use gateway_pdf::{MOST_ENTRIES, MOST_LEVELS};

use crate::empty_pages::book;
use crate::outline_file::{PLAIN, good, item, lines, listed, outline};

const DEST: &str = "/Dest [4 0 R /Fit]";

/// The names of the name tree this many are read of, and its nodes.
const MOST_NAMES: usize = 200_000;
const MOST_NODES: usize = 20_000;

#[test]
fn a_loop_ends() {
    let cases = [
        vec![format!("<< /Title (a) {DEST} /Next 7 0 R >>")],
        vec![format!("<< /Title (a) {DEST} /First 7 0 R >>")],
        vec![format!("<< /Title (a) {DEST} /First 6 0 R /Next 6 0 R >>")],
        vec![
            format!("<< /Title (a) {DEST} /Next 8 0 R >>"),
            "<< /Next 7 0 R /First 7 0 R >>".to_owned(),
        ],
    ];

    for (row, items) in cases.into_iter().enumerate() {
        let mut objects = vec!["<< /First 7 0 R >>".to_owned()];
        objects.extend(items);

        let made = outline(book(&PLAIN, "/Outlines 6 0 R", &objects));

        let kept = lines(&made);
        assert_eq!(
            kept.iter().filter(|line| line.0 == "a").count(),
            1,
            "row {row}"
        );
    }
}

#[test]
fn a_loop_in_the_name_tree_ends() {
    let extra = [
        "<< /Kids [6 0 R 7 0 R] >>".to_owned(),
        "<< /Kids [6 0 R 7 0 R] /Names [(n) [4 0 R /Fit]] >>".to_owned(),
    ];
    let items = [item("a", "/Dest (n)"), item("b", "/Dest (other)")];

    let made = outline(listed("/Names << /Dests 6 0 R >>", &extra, &items));

    assert_eq!(lines(&made), [("a", 0, 1)]);
}

#[test]
fn what_is_too_deep_is_cut_and_the_rest_is_given() {
    let chain = 100_000;
    let mut objects = vec!["<< /First 7 0 R >>".to_owned()];
    objects.push(format!("<< /Title (0) {DEST} /First 9 0 R /Next 8 0 R >>"));
    objects.push(format!("<< /Title (next) {DEST} >>"));
    for at in 1..chain {
        let first = format!("/First {} 0 R", 9 + at);
        objects.push(format!("<< /Title ({at}) {DEST} {first} >>"));
    }

    let made = outline(book(&PLAIN, "/Outlines 6 0 R", &objects));

    let levels: Vec<u8> = made.entries().iter().map(|entry| entry.level()).collect();
    let mut expected: Vec<u8> = (0..MOST_LEVELS).collect();
    expected.push(0);
    assert_eq!(levels, expected);
    assert_eq!(
        made.entries().last().map(|entry| entry.title()),
        Some("next")
    );
}

#[test]
fn entries_over_the_limit_are_cut() {
    let items: Vec<String> = (0..MOST_ENTRIES + 10)
        .map(|at| good(&at.to_string()))
        .collect();

    let made = outline(listed("", &[], &items));

    assert_eq!(made.entries().len(), MOST_ENTRIES);
    let last = made.entries().last().map(|entry| entry.title());
    assert_eq!(last, Some((MOST_ENTRIES - 1).to_string().as_str()));
}

#[test]
fn entries_that_are_left_out_count_towards_the_limit() {
    let mut items = vec![item("bad", ""); MOST_ENTRIES - 1];
    items.push(good("last read"));
    items.push(good("over"));

    let made = outline(listed("", &[], &items));

    assert_eq!(lines(&made), [("last read", 0, 1)]);
}

#[test]
fn names_over_the_limit_are_not_found() {
    let filler = "(x) 0 ".repeat(MOST_NAMES - 2);
    let names = format!("<< /Names [(first) 7 0 R {filler}(last) 7 0 R (over) 7 0 R] >>");
    let extra = [names, "[4 0 R /Fit]".to_owned()];
    let items = ["first", "last", "over"].map(|name| item(name, &format!("/Dest ({name})")));

    let made = outline(listed("/Names << /Dests 6 0 R >>", &extra, &items));

    assert_eq!(lines(&made), [("first", 0, 1), ("last", 0, 1)]);
}

#[test]
fn nodes_of_the_name_tree_over_the_limit_are_not_read() {
    let leaves = MOST_NODES;
    let kids: Vec<String> = (0..leaves).map(|at| format!("{} 0 R", 7 + at)).collect();
    let mut extra = vec![format!("<< /Kids [{}] >>", kids.join(" "))];
    extra.extend((0..leaves).map(|at| format!("<< /Names [(n{at}) [4 0 R /Fit]] >>")));
    let read = [0, leaves - 2, leaves - 1];
    let items = read.map(|at| item(&at.to_string(), &format!("/Dest (n{at})")));

    let made = outline(listed("/Names << /Dests 6 0 R >>", &extra, &items));

    let found: Vec<&str> = lines(&made).iter().map(|line| line.0).collect();
    assert_eq!(found, ["0", (leaves - 2).to_string().as_str()]);
}
