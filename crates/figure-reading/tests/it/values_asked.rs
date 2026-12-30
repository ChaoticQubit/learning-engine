use std::collections::BTreeSet;

use figure_reading::{Graph, GraphKind, GraphProof, GraphQuestion, Panel};
use serde_json::{Value, json};

use crate::values::{questions, said, twice};

const ROUNDS: u64 = 1500;
const NAMES: [&str; 4] = ["Rail", "Road", "Sea", "Air"];

struct Numbers(u64);

impl Numbers {
    fn below(&mut self, most: u32) -> u32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005) + 1;
        u32::try_from(self.0 >> 33).unwrap_or(0) % most
    }
}

#[derive(Clone)]
struct Curve {
    panel: &'static str,
    name: &'static str,
    points: Vec<(u32, f64, f64)>,
}

/// One panel, or every fourth time two, each with two to four series over up
/// to eight places, some points missing and some read a little differently the
/// second time.
fn curves(numbers: &mut Numbers) -> Vec<Curve> {
    let panels = if numbers.below(4) == 0 { 2 } else { 1 };
    let titles = ["p", "q"].into_iter().take(panels);
    titles.flat_map(|title| panel(numbers, title)).collect()
}

fn panel(numbers: &mut Numbers, title: &'static str) -> Vec<Curve> {
    let (series, places) = (2 + numbers.below(3), 4 + numbers.below(5));
    let names = NAMES.iter().take(series as usize);
    let curve = |name| {
        let points = (0..places).filter_map(|at| {
            let value = f64::from(numbers.below(100)) - 20.0;
            let off = [0.0, 0.0, 0.0, 1.0, 9.0][numbers.below(5) as usize];
            (numbers.below(12) > 0).then_some((at, value, value + off))
        });
        let points = points.collect();
        Curve {
            panel: title,
            name,
            points,
        }
    };
    names.copied().map(curve).collect()
}

fn reply(curves: &[Curve], second: bool) -> String {
    let series: Vec<Value> = curves
        .iter()
        .map(|curve| {
            let points: Vec<Value> = curve
                .points
                .iter()
                .map(|&(at, first, again)| {
                    let value = if second { again } else { first };
                    json!({"at": format!("y{at}"), "value": value})
                })
                .collect();
            json!({"panel": curve.panel, "name": curve.name, "points": points})
        })
        .collect();
    json!({"series": series}).to_string()
}

fn graph(curves: &[Curve]) -> Graph {
    twice(&reply(curves, false), &reply(curves, true))
}

fn every(mut each: impl FnMut(u64, &[Curve], &Graph, Vec<GraphQuestion>)) {
    let mut kinds = Vec::new();
    for seed in 0..ROUNDS {
        let curves = curves(&mut Numbers(seed));
        let graph = graph(&curves);
        let asked = questions(&graph, seed);
        kinds.extend(asked.iter().map(|one| one.kind));
        each(seed, &curves, &graph, asked);
    }
    for kind in [
        GraphKind::Against,
        GraphKind::Turned,
        GraphKind::Both,
        GraphKind::Furthest,
    ] {
        let seen = kinds.iter().filter(|&&one| one == kind).count();
        assert!(seen > 20, "{kind:?} asked {seen} times only");
    }
}

/// The panel that the question names, or the only one.
fn asked_panel<'a>(graph: &'a Graph, question: &GraphQuestion) -> &'a Panel {
    let GraphProof { panel, .. } = &question.proof;
    let found = graph.panels().iter().find(|one| one.title() == panel);
    found.unwrap_or_else(|| panic!("no panel {panel}"))
}

/// The values of the graph, moved by what `nudge` gives for each.
struct Table<'a> {
    panel: &'a Panel,
    moved: Vec<Vec<Option<f64>>>,
}

impl<'a> Table<'a> {
    fn new(panel: &'a Panel, mut nudge: impl FnMut() -> f64) -> Self {
        let moved = panel.series().iter().map(|one| {
            let values = one.values.iter();
            values
                .map(|value| Some(value.as_ref()?.middle() + nudge()))
                .collect()
        });
        Self {
            panel,
            moved: moved.collect(),
        }
    }

    fn at(&self, name: &str, place: &str) -> Option<f64> {
        let series = self
            .panel
            .series()
            .iter()
            .position(|one| one.name == name)?;
        let place = self.panel.places().iter().position(|one| one == place)?;
        self.moved[series][place]
    }

    fn furthest(&self, series: &[String], here: &str) -> bool {
        let gap = |place: &str| {
            let pair = self.at(&series[0], place).zip(self.at(&series[1], place));
            pair.map(|(a, b)| (a - b).abs())
        };
        let others = self.panel.places().iter().filter(|other| *other != here);
        let mine = gap(here);
        others
            .filter_map(|other| gap(other))
            .all(|other| Some(other) < mine)
    }

    /// Which of the two halves of an option the bare numbers make true.
    fn halves(&self, question: &GraphQuestion, option: usize) -> [bool; 2] {
        let GraphProof { series, places, .. } = &question.proof;
        let value = |series_at: usize, place: usize| {
            let value = self.at(&series[series_at], &places[option][place]);
            value.unwrap_or_else(|| panic!("a missing value is offered"))
        };
        match question.kind {
            GraphKind::Against => [value(0, 1) < value(0, 0), value(1, 1) > value(1, 0)],
            _ => [value(0, 0) > value(1, 0), value(2, 0) > value(0, 0)],
        }
    }

    /// The options that the bare numbers make true, worked out without the
    /// rules of the maker.
    fn true_options(&self, question: &GraphQuestion) -> Vec<usize> {
        let GraphProof { series, places, .. } = &question.proof;
        let holds = |places: &Vec<String>| {
            let value = |series_at: usize, place: usize| {
                let value = self.at(&series[series_at], &places[place]);
                value.unwrap_or_else(|| panic!("a missing value is offered"))
            };
            match question.kind {
                GraphKind::Against => value(0, 1) < value(0, 0) && value(1, 1) > value(1, 0),
                GraphKind::Both => value(0, 0) > value(1, 0) && value(2, 0) > value(0, 0),
                GraphKind::Turned => value(1, 0) > value(0, 0),
                GraphKind::Furthest => self.furthest(series, &places[0]),
            }
        };
        let numbered = places.iter().enumerate();
        numbered
            .filter_map(|(at, places)| holds(places).then_some(at))
            .collect()
    }
}

/// A twentieth of the width of the axis, worked out from the values alone.
fn twentieth(panel: &Panel) -> f64 {
    let values = panel
        .series()
        .iter()
        .flat_map(|one| one.values.iter().flatten());
    let middles: Vec<f64> = values.map(|value| value.middle()).collect();
    let high = middles.iter().copied().fold(f64::MIN, f64::max);
    let low = middles.iter().copied().fold(f64::MAX, f64::min);
    (high - low) / 20.0
}

#[test]
fn exactly_one_option_is_true_by_the_bare_numbers() {
    every(|seed, _, graph, asked| {
        for question in asked {
            let table = Table::new(asked_panel(graph, &question), || 0.0);
            assert_eq!(
                table.true_options(&question),
                [question.right],
                "seed {seed}"
            );
        }
    });
}

#[test]
fn moving_every_value_by_less_than_the_margin_changes_no_right_answer() {
    every(|seed, _, graph, asked| {
        let mut numbers = Numbers(seed + 7);
        for question in asked {
            let panel = asked_panel(graph, &question);
            let most = twentieth(panel) / 4.0 * 0.99;
            let nudge = || most * (f64::from(numbers.below(3)) - 1.0);
            let table = Table::new(panel, nudge);
            assert_eq!(
                table.true_options(&question),
                [question.right],
                "seed {seed}"
            );
        }
    });
}

#[test]
fn offers_wrong_options_that_one_half_alone_rules_out() {
    every(|seed, _, graph, asked| {
        for question in asked {
            if !matches!(question.kind, GraphKind::Against | GraphKind::Both) {
                continue;
            }
            let table = Table::new(asked_panel(graph, &question), || 0.0);
            let options = 0..question.options.len();
            let halves: Vec<_> = options.map(|at| table.halves(&question, at)).collect();
            let [first, second] = [[false, true], [true, false]].map(|one| halves.contains(&one));
            let enough = match question.kind {
                GraphKind::Both => first && second,
                _ => first || second,
            };
            assert!(enough, "seed {seed}: {question:?}");
        }
    });
}

#[test]
fn asks_the_same_of_series_in_another_order() {
    every(|seed, curves, _, asked| {
        let mut turned = curves.to_vec();
        turned.reverse();
        let again = questions(&graph(&turned), seed);
        let plain: Vec<String> = asked.iter().map(said).collect();
        assert_eq!(
            again.iter().map(said).collect::<Vec<_>>(),
            plain,
            "seed {seed}"
        );
    });
}

#[test]
fn asks_few_questions_of_one_figure_and_no_two_alike() {
    every(|seed, _, _, asked| {
        assert!(asked.len() <= 4, "seed {seed}");
        let wordings: BTreeSet<&String> = asked.iter().map(|one| &one.wording).collect();
        assert_eq!(wordings.len(), asked.len(), "seed {seed}");
    });
}

#[test]
fn offers_no_two_places_that_read_the_same() {
    let series = |name: &str, values: [f64; 5]| {
        let places = ["may", "May", "b", "c", "d"].iter().zip(values);
        let points: Vec<Value> = places
            .map(|(at, value)| json!({"at": at, "value": value}))
            .collect();
        json!({"panel": "p", "name": name, "points": points})
    };
    let first = series("A", [20.0, 21.0, 90.0, 5.0, 6.0]);
    let second = series("B", [0.0; 5]);
    let reply = json!({"series": [first, second]}).to_string();
    let asked = questions(&twice(&reply, &reply), 0);
    assert!(!asked.is_empty());
    for question in asked {
        let read = question.options.iter().map(|one| one.to_lowercase());
        assert_eq!(read.collect::<BTreeSet<_>>().len(), question.options.len());
    }
}
