use figure_reading::{Drawing, DrawingReading, Language};
use serde_json::Value;

use crate::asked_properties::holds_in_every_world;
use crate::values::said;

const SAVED: [(&str, &str); 6] = [
    ("sp800207-2", include_str!("../fixtures/sp800207-2.json")),
    ("sp800207-4", include_str!("../fixtures/sp800207-4.json")),
    ("sp800207-11", include_str!("../fixtures/sp800207-11.json")),
    ("sp800207-12", include_str!("../fixtures/sp800207-12.json")),
    ("sp80034-4-2", include_str!("../fixtures/sp80034-4-2.json")),
    ("sp80061-4-1", include_str!("../fixtures/sp80061-4-1.json")),
];

fn drawn(saved: &str) -> Option<Drawing> {
    let replies: [Value; 2] = serde_json::from_str(saved).ok()?;
    let [first, second] = replies.map(|reply| DrawingReading::read(&reply.to_string()).ok());
    Drawing::agreed(first?, second?).ok()
}

/// Every question of a figure with its options by name and its right answer,
/// in the order asked.
fn asked(name: &str) -> Vec<String> {
    let saved = SAVED.iter().find(|one| one.0 == name);
    let drawing = saved.and_then(|one| drawn(one.1));
    let questions = drawing.map_or_else(Vec::new, |drawing| {
        let questions = drawing.questions(Language::English, 0);
        for one in &questions {
            assert!(drawing.check(one));
            holds_in_every_world(&drawing, one);
        }
        questions
    });
    questions.iter().map(said).collect()
}

#[test]
fn asks_about_the_life_cycle() {
    let rows = [
        r#"“Categorize” fails. Following the arrows from “Assess”, which of these can no longer be reached? ["Authorize", "Implement", "Monitor", "Prepare"] = Implement"#,
        r#"“Prepare” fails. Following the arrows from “Assess”, which of these can still be reached? ["Categorize", "Implement", "Monitor", "Select"] = Monitor"#,
    ];
    assert_eq!(asked("sp800207-12"), rows);
}

#[test]
fn asks_about_the_call_tree() {
    let rows = [
        r#"“Database Recovery Team Leader” fails. Following the lines from “App Server Administrator”, which of these can no longer be reached? ["Database Analyst", "Help Desk Technician", "Junior Systems Engineer", "Network O/S Administrator"] = Database Analyst"#,
        r#"“Contingency Planning Coordinator” fails. Following the lines from “App Server Administrator”, which of these can still be reached? ["DBMS Administrator", "Database Analyst", "E-Mail System Administrator", "Help Desk Technician"] = E-Mail System Administrator"#,
        r#"Following the lines from “App Server Administrator” to “E-Mail System Administrator”, which of these is on every way? ["DBMS Administrator", "Database Analyst", "Help Desk Technician", "Server Recovery Team Leader"] = Server Recovery Team Leader"#,
    ];
    assert_eq!(asked("sp80034-4-2"), rows);
}

/// Two lines, a star, or no drawing that both readings agree on.
#[test]
fn asks_nothing_where_there_is_too_little_to_follow() {
    for name in ["sp800207-2", "sp800207-4", "sp800207-11", "sp80061-4-1"] {
        assert_eq!(asked(name), Vec::<String>::new(), "{name}");
    }
}
