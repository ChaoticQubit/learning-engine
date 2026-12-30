use figure_reading::{Graph, GraphKind, GraphQuestion};

use crate::values::{graph, questions, three};

const TOP: [f64; 8] = [50.0; 8];
const MID: [f64; 8] = [70.0, 30.0, 70.0, 10.0, 80.0, 10.0, 30.0, 70.0];
const LOW: [f64; 8] = [20.0, 40.0, 20.0, 40.0, 20.0, 40.0, 20.0, 20.0];

fn between(mid: [f64; 8], low: [f64; 8], top: [f64; 8]) -> Graph {
    let [mid, low, top] = [mid, low, top].map(|values| values.map(Some));
    graph(&[("t", "Mid", &mid), ("t", "Low", &low), ("t", "Top", &top)])
}

fn of_kind(graph: &Graph, kind: GraphKind) -> Vec<GraphQuestion> {
    let asked = questions(graph, 0).into_iter();
    asked.filter(|one| one.kind == kind).collect()
}

/// "Mid" is above "Low" everywhere, so only its being below "Top" decides.
#[test]
fn asks_no_place_between_two_where_one_half_holds_everywhere() {
    let everywhere = between(MID, [0.0; 8], TOP);
    assert_eq!(of_kind(&everywhere, GraphKind::Both), []);
}

#[test]
fn asks_a_fall_against_a_rise_only_where_some_stretch_has_one_of_the_two() {
    let a = [10.0, 40.0, 10.0, 40.0, 70.0, 100.0, 130.0, 160.0].map(Some);
    let b = [160.0, 130.0, 160.0, 130.0, 100.0, 70.0, 40.0, 10.0].map(Some);
    let mirrored = graph(&[("t", "A", &a), ("t", "B", &b)]);
    assert_eq!(of_kind(&mirrored, GraphKind::Against), []);
}

#[test]
fn finds_that_a_stored_question_no_longer_needs_both_halves() {
    let asked = of_kind(&between(MID, LOW, TOP), GraphKind::Both);
    let Some(stored) = asked.first() else {
        panic!("not asked");
    };
    let mut top = TOP;
    [top[1], top[3], top[5]] = [0.0; 3];
    let wording = r#"At which of these is "Mid" above "Low" but below "Top"?"#;
    assert_eq!(stored.wording, wording);
    assert!(between(MID, LOW, TOP).check(stored));
    assert!(!between(MID, LOW, top).check(stored), "{stored:?}");
    let [road, rail, sea] = crate::values::crossing();
    assert!(!three(&[road, rail, sea]).check(stored));
}
