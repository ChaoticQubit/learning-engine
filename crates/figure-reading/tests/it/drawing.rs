use figure_reading::Drawing;
use serde_json::json;

use crate::{apart, drawing, lines, reading, reply};

const PARTS: [&str; 4] = ["Pump", "Tank", "Valve", "Sink"];

#[test]
fn keeps_the_line_that_both_readings_hold() {
    let first = reply(&PARTS, &[("Pump", "Tank", "to"), ("Tank", "Valve", "to")]);
    let second = reply(&PARTS, &[("Pump", "Tank", "to"), ("Valve", "Sink", "to")]);
    let agreed = drawing(&first, &second);
    assert_eq!(lines(&agreed), ["Pump -> Tank"]);
    let names: Vec<&str> = agreed
        .parts()
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    assert_eq!(names, ["Pump", "Tank"]);
    assert_eq!((agreed.share().agreed, agreed.share().of), (1, 3));
}

#[test]
fn takes_one_name_written_two_ways_for_one_part() {
    let first = reply(
        &["Policy\nEngine", "Sink (left)"],
        &[("Policy\nEngine", "Sink (left)", "to")],
    );
    let second = reply(
        &["policy engine", "Sink, left"],
        &[("policy  engine", "Sink, left", "to")],
    );
    assert_eq!(
        lines(&drawing(&first, &second)),
        ["Policy Engine -> Sink (left)"]
    );
}

#[test]
fn keeps_an_added_place_as_part_of_the_name() {
    let first = reply(&["Box (top)", "Sink"], &[("Box (top)", "Sink", "to")]);
    let second = reply(&["Box (bottom)", "Sink"], &[("Box (bottom)", "Sink", "to")]);
    assert!(Drawing::agreed(reading(&first), reading(&second)).is_err());
}

#[test]
fn tells_a_plus_from_the_name_without_it() {
    let first = reply(&["Former", "Former++"], &[("Former", "Former++", "to")]);
    assert_eq!(lines(&drawing(&first, &first)), ["Former -> Former++"]);
}

#[test]
fn takes_two_parts_of_one_name_for_one_and_says_so() {
    let parts = ["Lead", "Technician", "Technician"];
    let one = reply(&parts, &[("Lead", "Technician", "to")]);
    let agreed = drawing(&one, &one);
    let twice: Vec<bool> = agreed.parts().iter().map(|part| part.twice).collect();
    assert_eq!(twice, [false, true]);
}

#[test]
fn drops_a_line_with_heads_the_other_way_round() {
    let first = reply(&PARTS, &[("Pump", "Tank", "to"), ("Tank", "Valve", "to")]);
    let second = reply(&PARTS, &[("Tank", "Pump", "to"), ("Tank", "Valve", "both")]);
    assert!(Drawing::agreed(reading(&first), reading(&second)).is_err());
}

#[test]
fn drops_a_line_with_a_head_that_only_one_reading_saw() {
    let first = reply(
        &PARTS,
        &[("Tank", "Pump", "none"), ("Tank", "Valve", "none")],
    );
    let second = reply(&PARTS, &[("Pump", "Tank", "to"), ("Valve", "Tank", "none")]);
    assert_eq!(lines(&drawing(&first, &second)), ["Tank -- Valve"]);
}

#[test]
fn takes_an_arrow_beside_a_plain_line_for_no_sure_way() {
    let mixed = reply(
        &PARTS,
        &[
            ("Pump", "Tank", "to"),
            ("Tank", "Pump", "none"),
            ("Tank", "Valve", "to"),
        ],
    );
    let arrow = reply(&PARTS, &[("Pump", "Tank", "to"), ("Tank", "Valve", "to")]);
    let one = drawing(&mixed, &arrow);
    assert_eq!(lines(&one), ["Tank -> Valve"]);
    assert_eq!(one.possible().len(), 1);
    let both = drawing(&mixed, &mixed);
    assert_eq!(lines(&both), ["Pump -- Tank", "Tank -> Valve"]);
}

#[test]
fn takes_two_arrows_against_each_other_for_both_ways() {
    let two = reply(&PARTS, &[("Pump", "Tank", "to"), ("Tank", "Pump", "to")]);
    assert_eq!(lines(&drawing(&two, &two)), ["Pump <-> Tank"]);
}

#[test]
fn keeps_inside_only_between_parts_that_lines_end_at() {
    let held = |inner: &str, outer: &str| json!({"name": inner, "inside": outer});
    let parts = [
        held("Pump", "Hall"),
        held("Tank", "Hall"),
        held("Valve", "Sink"),
        held("Hall", ""),
    ];
    let arrows =
        [("Pump", "Hall", "none"), ("Tank", "Valve", "to")].map(|line| crate::arrow(&line));
    let one = json!({"parts": parts, "arrows": arrows}).to_string();
    let agreed = drawing(&one, &one);
    let name = |at: usize| agreed.parts()[at].name.as_str();
    let inside: Vec<(&str, &str)> = agreed
        .inside()
        .iter()
        .map(|held| (name(held.inner), name(held.outer)))
        .collect();
    assert_eq!(inside, [("Pump", "Hall"), ("Tank", "Hall")]);
}

#[test]
fn says_that_an_empty_reading_agrees_with_nothing() {
    let empty = reply(&[], &[]);
    let full = reply(&PARTS, &[("Pump", "Tank", "to")]);
    let agreed = Drawing::agreed(reading(&empty), reading(&full));
    assert_eq!(apart(agreed), (0, 1));
}
