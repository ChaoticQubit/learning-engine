//! Pages of public documents of the US government. `examples/fixture.rs`
//! writes the pages. The numbers expected are those of the trial's list made by
//! eye, the frames those of its finder, but for one that was drawn and looked
//! at again because it held a heading.

use contract::{PageIndex, PageSize};
use figures::{Figure, Found, Kind, Survey};
use gateway_pdf::{Baseline, Frame, Letter, Mark, MarkKind, Marked, PageMarks};
use serde_json::Value;

use crate::hand::frame;

pub(crate) const BOOKS: [(&str, &str); 7] = [
    ("airmf", include_str!("../fixtures/airmf.json")),
    ("naca", include_str!("../fixtures/naca.json")),
    ("sp80034", include_str!("../fixtures/sp80034.json")),
    ("sp80053b", include_str!("../fixtures/sp80053b.json")),
    ("sp80061", include_str!("../fixtures/sp80061.json")),
    ("sp800207", include_str!("../fixtures/sp800207.json")),
    ("usgs1441", include_str!("../fixtures/usgs1441.json")),
];
const EXPECTED: &str = include_str!("../fixtures/expected.tsv");
const NEAR: f32 = 1.5;

fn number(value: &Value) -> f32 {
    value.as_f64().expect("a number") as f32
}

fn tenths(value: &Value) -> f32 {
    number(value) / 10.0
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

fn texts(value: &Value) -> Vec<String> {
    match value.as_str() {
        Some(text) => text.chars().map(String::from).collect(),
        None => list(value)
            .iter()
            .map(|text| text.as_str().expect("a text").to_owned())
            .collect(),
    }
}

/// A frame cut to the page, as the reader of PDFs gives it.
fn cut((width, height): (f32, f32), one: (f32, f32), other: (f32, f32)) -> Frame {
    let across = |at: f32| at.clamp(0.0, width);
    let down = |at: f32| at.clamp(0.0, height);
    frame(
        across(one.0.min(other.0)),
        down(one.1.min(other.1)),
        across(one.0.max(other.0)),
        down(one.1.max(other.1)),
    )
}

fn run(size_of_page: (f32, f32), run: &Value, letters: &mut Vec<Letter>) {
    let [place, along, sides, text, advances, gaps] = list(run) else {
        panic!("a run has six parts");
    };
    let (x, y, size) = (tenths(&place[0]), tenths(&place[1]), tenths(&place[2]));
    let along = (number(&along[0]), number(&along[1]));
    let (one, other) = (tenths(&sides[0]), tenths(&sides[1]));
    let mut reached = 0.0;
    for (at, (text, advance)) in texts(text).into_iter().zip(list(advances)).enumerate() {
        let gap = list(gaps).iter().find(|gap| gap[0] == at);
        reached += gap.map_or(0.0, |gap| tenths(&gap[1]));
        let advance = tenths(advance);
        let start = (x + along.0 * reached, y + along.1 * reached);
        reached += advance;
        let end = (x + along.0 * reached, y + along.1 * reached);
        let from = (start.0 - along.1 * one, start.1 + along.0 * one);
        let to = (end.0 - along.1 * other, end.1 + along.0 * other);
        letters.push(Letter {
            text,
            frame: cut(size_of_page, from, to),
            size,
            baseline: Baseline {
                start,
                along,
                advance,
            },
        });
    }
}

fn mark(value: &Value) -> Mark {
    let kind = [MarkKind::Picture, MarkKind::Stroke, MarkKind::Fill];
    let side = |at: usize| tenths(&value[at]);
    Mark {
        kind: kind[number(&value[0]) as usize],
        frame: frame(side(1), side(2), side(3), side(4)),
    }
}

fn page(value: &Value) -> (PageIndex, PageMarks) {
    let size = PageSize {
        width: number(&value["size"][0]),
        height: number(&value["size"][1]),
    };
    let mut letters = Vec::new();
    for one in list(&value["runs"]) {
        run((size.width, size.height), one, &mut letters);
    }
    let marks = list(&value["marks"]).iter().map(mark).collect();
    let marked = Marked::new(size, letters, marks).expect("a page that can be read");
    let number = value["page"].as_u64().expect("a number") as u32;
    (PageIndex::new(number - 1), PageMarks::Read(marked))
}

pub(crate) fn pages(json: &str) -> Vec<(PageIndex, PageMarks)> {
    let value: Value = serde_json::from_str(json).expect("JSON");
    list(&value).iter().map(page).collect()
}

fn found(json: &str) -> Found {
    let pages = pages(json);
    let mut survey = Survey::new();
    for (_, marks) in &pages {
        survey.page(marks);
    }
    let mut finder = survey.finder();
    for (at, marks) in &pages {
        finder.page(*at, marks);
    }
    finder.finish()
}

fn name(figure: &Figure) -> String {
    let kind = match figure.kind {
        Kind::Figure => "F",
        Kind::Table => "T",
    };
    format!("{}\t{kind}\t{}", figure.page.get() + 1, figure.label)
}

fn agrees(figure: &Figure, expected: &[&str]) -> bool {
    let frame = figure.frame;
    let sides = [frame.left(), frame.top(), frame.right(), frame.bottom()];
    let near = sides.iter().zip(&expected[..4]).all(|(side, expected)| {
        let expected: f32 = expected.parse().expect("a number");
        (side - expected).abs() <= NEAR
    });
    near && figure.caption == expected[4]
}

#[test]
fn public_pages_give_the_same_captions_and_frames_as_before() {
    for (book, json) in BOOKS {
        let found = found(json);
        let expected: Vec<Vec<&str>> = EXPECTED
            .lines()
            .map(|line| line.split('\t').collect())
            .filter(|fields: &Vec<&str>| fields[0] == book)
            .collect();
        let names: Vec<String> = found.figures.iter().map(name).collect();
        let wanted: Vec<String> = expected.iter().map(|one| one[1..4].join("\t")).collect();
        assert_eq!(names, wanted, "{book}");
        for (figure, fields) in found.figures.iter().zip(&expected) {
            assert!(agrees(figure, &fields[4..]), "{book} {figure:?} {fields:?}");
        }
    }
}
