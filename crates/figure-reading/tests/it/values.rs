use figure_reading::{Graph, GraphKind, GraphQuestion, GraphReading, Language, Question};
use serde_json::{Value, json};

pub(crate) type Curve<'a> = (&'a str, &'a str, &'a [Option<f64>]);

pub(crate) const PLACES: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

pub(crate) fn reply(curves: &[Curve]) -> String {
    let series: Vec<Value> = curves.iter().map(curve).collect();
    json!({"series": series}).to_string()
}

fn curve((panel, name, values): &Curve) -> Value {
    let points = PLACES.iter().zip(*values);
    let points: Vec<Value> = points
        .filter_map(|(at, value)| value.map(|value| json!({"at": at, "value": value})))
        .collect();
    json!({"panel": panel, "name": name, "colour": "", "points": points})
}

pub(crate) fn twice(first: &str, second: &str) -> Graph {
    let read = |reply| GraphReading::read(reply).map_err(|refusal| refusal.to_string());
    match (read(first), read(second)) {
        (Ok(first), Ok(second)) => match Graph::agreed(first, second) {
            Ok(graph) => graph,
            Err(apart) => panic!("apart: {apart:?}"),
        },
        _ => panic!("refused"),
    }
}

pub(crate) fn graph(curves: &[Curve]) -> Graph {
    let reply = reply(curves);
    twice(&reply, &reply)
}

pub(crate) fn said<Kind, Proof>(question: &Question<Kind, Proof>) -> String {
    let mut options = question.options.clone();
    let right = options[question.right].clone();
    options.sort();
    format!("{} {options:?} = {right}", question.wording)
}

pub(crate) fn questions(graph: &Graph, seed: u64) -> Vec<GraphQuestion> {
    graph.questions(Language::English, seed)
}

pub(crate) fn all(graph: &Graph) -> Vec<String> {
    questions(graph, 0).iter().map(said).collect()
}

fn full(values: [f64; 8]) -> [Option<f64>; 8] {
    values.map(Some)
}

/// "Rail" is above "Road" everywhere but at the fifth place, where "Road"
/// jumps over it, and "Sea" swings up and down.
pub(crate) fn crossing() -> [[Option<f64>; 8]; 3] {
    [
        full([10.0, 20.0, 30.0, 40.0, 90.0, 55.0, 60.0, 65.0]),
        full([50.0, 58.0, 66.0, 74.0, 45.0, 80.0, 90.0, 99.0]),
        full([30.0, 80.0, 5.0, 95.0, 70.0, 20.0, 75.0, 40.0]),
    ]
}

pub(crate) fn three([road, rail, sea]: &[[Option<f64>; 8]; 3]) -> Graph {
    graph(&[("t", "Rail", rail), ("t", "Road", road), ("t", "Sea", sea)])
}

fn two(first: [f64; 8], second: [f64; 8]) -> Graph {
    graph(&[("t", "A", &full(first)), ("t", "B", &full(second))])
}

fn kinds(graph: &Graph) -> Vec<GraphKind> {
    questions(graph, 0).iter().map(|one| one.kind).collect()
}

#[test]
fn asks_each_kind_once_of_three_crossing_series() {
    assert_eq!(
        all(&three(&crossing())),
        [
            r#"In which of these stretches did "Sea" fall although "Rail" rose? ["1 to 2", "2 to 3", "3 to 4", "6 to 7"] = 2 to 3"#,
            r#""Rail" is above "Road" nearly everywhere. At which of these is it the other way round? ["4", "5", "6", "7"] = 5"#,
            r#"At which of these is "Road" above "Sea" but below "Rail"? ["1", "2", "3", "5"] = 3"#,
            r#"At which of these are "Road" and "Sea" furthest apart? ["2", "3", "4", "6"] = 2"#,
        ]
    );
}

#[test]
fn asks_nothing_of_what_cannot_be_compared() {
    let flat = [5.0; 8];
    let apart = full([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    let lone = [Some(9.0), None, None, None, None, None, None, None];
    let other = [None, Some(1.0), None, None, None, None, None, None];
    let asked = [
        graph(&[("t", "A", &apart)]),
        two(flat, flat),
        graph(&[("Left", "A", &apart), ("Right", "B", &apart)]),
        graph(&[("x", "A", &lone), ("y", "B", &other)]),
    ];
    for (at, graph) in asked.iter().enumerate() {
        assert_eq!(all(graph), Vec::<String>::new(), "graph {at}");
    }
}

#[test]
fn gives_no_question_on_a_near_tie() {
    let level = [10.0; 8];
    let near = [30.0, 30.5, 90.0, 30.2, 30.1, 30.3, 89.0, 30.0];
    assert!(!kinds(&two(near, level)).contains(&GraphKind::Furthest));
    let clear = [30.0, 30.5, 90.0, 30.2, 30.1, 30.3, 50.0, 30.0];
    assert!(kinds(&two(clear, level)).contains(&GraphKind::Furthest));
}

#[test]
fn takes_the_difference_of_the_readings_as_a_margin() {
    let curves = crossing();
    let unsure = curves.map(|curve| curve.map(|value| value.map(|value| value + 30.0)));
    let [road, rail, sea] = &curves;
    let [high_road, _, _] = &unsure;
    let first = reply(&[("t", "Rail", rail), ("t", "Road", road), ("t", "Sea", sea)]);
    let second = reply(&[
        ("t", "Rail", rail),
        ("t", "Road", high_road),
        ("t", "Sea", sea),
    ]);
    let doubtful = twice(&first, &second);
    assert!(all(&doubtful).iter().all(|one| !one.contains("\"Road\"")));
}

#[test]
fn asks_of_negative_values_and_names_the_panel_among_two() {
    let [road, rail, sea] = crossing().map(|curve| curve.map(|value| value.map(|v| v - 500.0)));
    let below = graph(&[
        ("Cold", "Rail", &rail),
        ("Cold", "Road", &road),
        ("Warm", "Rail", &sea),
    ]);
    let asked = all(&below);
    assert!(!asked.is_empty());
    for one in asked {
        assert!(one.starts_with(r#"Look at the panel "Cold". "#), "{one}");
    }
}

#[test]
fn asks_where_one_is_between_two_others() {
    let top = full([50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0]);
    let mid = full([70.0, 30.0, 70.0, 10.0, 80.0, 10.0, 30.0, 70.0]);
    let low = full([20.0, 40.0, 20.0, 40.0, 20.0, 40.0, 20.0, 20.0]);
    let graph = graph(&[("t", "Mid", &mid), ("t", "Low", &low), ("t", "Top", &top)]);
    let asked = questions(&graph, 0);
    let between = asked.iter().find(|one| one.kind == GraphKind::Both);
    let Some(between) = between else {
        panic!("{asked:?}");
    };
    assert!(between.wording.starts_with("At which of these is "));
    assert_eq!(between.options.len(), 4);
}

#[test]
fn keeps_the_answer_under_every_order_of_options() {
    let graph = three(&crossing());
    let plain = all(&graph);
    let mut orders = Vec::new();
    for seed in 0..8 {
        let asked = questions(&graph, seed);
        assert_eq!(asked.iter().map(said).collect::<Vec<_>>(), plain);
        orders.push(asked[0].options.clone());
    }
    orders.dedup();
    assert!(orders.len() > 1);
}

#[test]
fn finds_that_a_stored_question_no_longer_follows() {
    let graph = three(&crossing());
    let mut moved = crossing();
    for curve in &mut moved {
        curve.rotate_left(1);
    }
    let changed = three(&moved);
    for question in questions(&graph, 0) {
        assert!(graph.check(&question));
        assert!(!changed.check(&question), "{}", question.wording);
        let mut wrong = question.clone();
        wrong.right = (wrong.right + 1) % wrong.options.len();
        assert!(!graph.check(&wrong));
        let mut reworded = question.clone();
        reworded.wording.push('?');
        assert!(!graph.check(&reworded));
    }
}

#[test]
#[should_panic(expected = "a question does not follow from the graph")]
fn refuses_to_pass_on_a_question_that_does_not_follow() {
    let graph = three(&crossing());
    let mut question = questions(&graph, 0).remove(0);
    question.right = (question.right + 1) % question.options.len();
    graph.must_follow(&question);
}

#[test]
fn offers_no_place_where_a_value_is_missing() {
    let mut holed = crossing();
    holed[1][4] = None;
    let asked = questions(&three(&holed), 0);
    let of_rail = asked.iter().filter(|one| one.wording.contains("\"Rail\""));
    let offered: Vec<&String> = of_rail.flat_map(|one| &one.options).collect();
    assert!(!offered.is_empty());
    assert!(
        offered.iter().all(|option| !option.contains('5')),
        "{offered:?}"
    );
}

#[test]
fn takes_the_margin_from_the_whole_axis_when_values_lie_far_apart() {
    let [road, rail, _] = crossing();
    let far = full([9000.0; 8]);
    let graph = graph(&[
        ("t", "Road", &road),
        ("t", "Rail", &rail),
        ("t", "Far", &far),
    ]);
    let asked = all(&graph);
    let movements = |one: &&String| one.contains("fall although") || one.contains("other way");
    assert_eq!(asked.iter().filter(movements).count(), 0, "{asked:?}");
}

#[test]
fn asks_of_two_series_that_cross() {
    let [road, rail, _] = crossing();
    let graph = graph(&[("t", "Road", &road), ("t", "Rail", &rail)]);
    assert_eq!(
        kinds(&graph),
        [GraphKind::Against, GraphKind::Turned, GraphKind::Furthest]
    );
}

/// Each entry of one point names a panel, which the agreement does not keep.
#[test]
fn compares_nothing_among_entries_of_one_point_each() {
    let entry = |panel: &str, name: &str, at: &str, value: u32| json!({"panel": panel, "name": name, "points": [{"at": at, "value": value}]});
    let entries: Vec<Value> = [("1", 10), ("2", 50), ("3", 90), ("4", 20)]
        .iter()
        .flat_map(|&(at, value)| [entry("Left", "A", at, value), entry("Right", "B", at, 0)])
        .collect();
    let reply = json!({"series": entries}).to_string();
    assert_eq!(all(&twice(&reply, &reply)), Vec::<String>::new());
}

#[test]
fn finds_a_question_again_after_the_panel_is_titled_anew() {
    let [road, rail, _] = crossing();
    let titled = |title| graph(&[(title, "Road", &road), (title, "Rail", &rail)]);
    for question in questions(&titled("Use"), 0) {
        assert!(titled("Water use").check(&question), "{}", question.wording);
    }
}
