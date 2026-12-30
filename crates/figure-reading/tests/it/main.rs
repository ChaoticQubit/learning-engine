mod asked;
mod asked_properties;
mod asked_public;
mod cover;
mod drawing;
mod graph;
mod halves;
mod properties;
mod public;
mod replies;
mod unsure;
mod values;
mod values_asked;

use figure_reading::{Apart, Drawing, DrawingReading, Way};
use serde_json::{Value, json};

type Line<'a> = (&'a str, &'a str, &'a str);

fn reply(parts: &[&str], lines: &[Line]) -> String {
    let parts: Vec<Value> = parts
        .iter()
        .map(|name| json!({"name": name, "inside": ""}))
        .collect();
    let arrows: Vec<Value> = lines.iter().map(arrow).collect();
    json!({"parts": parts, "arrows": arrows}).to_string()
}

fn arrow((from, to, heads): &Line) -> Value {
    json!({"from": from, "to": to, "heads": heads, "says": ""})
}

fn reading(reply: &str) -> DrawingReading {
    match DrawingReading::read(reply) {
        Ok(reading) => reading,
        Err(refusal) => panic!("refused: {refusal}"),
    }
}

fn drawing(first: &str, second: &str) -> Drawing {
    match Drawing::agreed(reading(first), reading(second)) {
        Ok(drawing) => drawing,
        Err(apart) => panic!("apart: {apart:?}"),
    }
}

fn lines(drawing: &Drawing) -> Vec<String> {
    let name = |at: usize| drawing.parts()[at].name.as_str();
    let mark = |way| match way {
        Way::One => "->",
        Way::Both => "<->",
        Way::Unmarked => "--",
    };
    drawing
        .lines()
        .iter()
        .map(|line| format!("{} {} {}", name(line.from), mark(line.way), name(line.to)))
        .collect()
}

fn apart<T>(agreed: Result<T, Apart>) -> (usize, usize) {
    match agreed {
        Ok(_) => panic!("agreed"),
        Err(apart) => (apart.share.agreed, apart.share.of),
    }
}
