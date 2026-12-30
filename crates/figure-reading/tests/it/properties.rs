use figure_reading::{Drawing, DrawingReading, Graph, GraphReading};
use serde_json::{Value, json};

const ROUNDS: u64 = 600;
const NAMES: [[&str; 2]; 4] = [
    ["Pump", "pump"],
    ["Tank", "TANK"],
    ["Valve (top)", "valve top"],
    ["Sink", "Sink"],
];
const HEADS: [&str; 3] = ["to", "both", "none"];
const PLACES: [&str; 4] = ["1950", "1960", "1970", "1980"];

/// The same numbers on every run for one seed.
pub(crate) struct Numbers(pub(crate) u64);

impl Numbers {
    pub(crate) fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005) + 1;
        usize::try_from(self.0 >> 33).unwrap_or(0) % most
    }

    pub(crate) fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }

    fn name(&mut self) -> &'static str {
        NAMES[self.below(NAMES.len())][self.below(2)]
    }
}

/// Each part is listed once or twice or not at all, in either spelling.
fn drawing(numbers: &mut Numbers) -> String {
    let mut parts = Vec::new();
    for spellings in NAMES {
        for _ in 0..[0, 1, 1, 1, 1, 1, 1, 2][numbers.below(8)] {
            let name = spellings[numbers.below(2)];
            parts.push(json!({"name": name, "inside": numbers.name()}));
        }
    }
    let arrows: Vec<Value> = (0..numbers.below(12))
        .map(|_| {
            let (from, to) = (numbers.name(), numbers.name());
            json!({"from": from, "to": to, "heads": numbers.pick(&HEADS)})
        })
        .collect();
    json!({"parts": parts, "arrows": arrows}).to_string()
}

fn graph(numbers: &mut Numbers) -> String {
    let series: Vec<Value> = (0..numbers.below(5))
        .map(|_| {
            let points: Vec<Value> = (0..numbers.below(5))
                .map(|_| json!({"at": numbers.pick(&PLACES), "value": numbers.below(9)}))
                .collect();
            let panel = numbers.pick(&["Left", "Right"]);
            json!({"panel": panel, "name": numbers.name(), "points": points})
        })
        .collect();
    json!({"series": series}).to_string()
}

fn lines(first: &str, second: &str) -> Option<Drawing> {
    let first = DrawingReading::read(first).ok()?;
    Drawing::agreed(first, DrawingReading::read(second).ok()?).ok()
}

fn values(first: &str, second: &str) -> Option<Graph> {
    let first = GraphReading::read(first).ok()?;
    Graph::agreed(first, GraphReading::read(second).ok()?).ok()
}

/// A name as two spellings of it are compared.
fn plain(name: &str) -> String {
    name.to_lowercase().replace([' ', '(', ')'], "")
}

/// The names of a line, as they are compared and in no order.
fn ends(a: &str, b: &str) -> [String; 2] {
    let mut ends = [plain(a), plain(b)];
    ends.sort();
    ends
}

fn written(reply: &str) -> Vec<[String; 2]> {
    let reply: Value = serde_json::from_str(reply).unwrap_or_default();
    let arrows = reply["arrows"].as_array().cloned().unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    arrows
        .iter()
        .map(|arrow| ends(&text(&arrow["from"]), &text(&arrow["to"])))
        .collect()
}

#[test]
fn swapping_the_readings_gives_the_same_agreement() {
    for seed in 0..ROUNDS {
        let mut numbers = Numbers(seed);
        let (first, second) = (drawing(&mut numbers), drawing(&mut numbers));
        assert_eq!(
            lines(&first, &second),
            lines(&second, &first),
            "seed {seed}"
        );
        let (first, second) = (graph(&mut numbers), graph(&mut numbers));
        assert_eq!(
            values(&first, &second),
            values(&second, &first),
            "seed {seed}"
        );
    }
}

#[test]
fn a_reading_agrees_with_itself_wholly() {
    let mut held = [0, 0];
    for seed in 0..ROUNDS {
        let mut numbers = Numbers(seed);
        let one = drawing(&mut numbers);
        if let Some(agreed) = lines(&one, &one) {
            assert_eq!(agreed.share().agreed, agreed.share().of, "seed {seed}");
            held[0] += 1;
        }
        let one = graph(&mut numbers);
        if let Some(agreed) = values(&one, &one) {
            assert_eq!(agreed.share().agreed, agreed.share().of, "seed {seed}");
            held[1] += 1;
        }
    }
    assert!(held.iter().all(|&held| held > 100), "{held:?}");
}

#[test]
fn an_agreed_line_is_in_both_readings() {
    let mut checked = 0;
    for seed in 0..ROUNDS {
        let mut numbers = Numbers(seed);
        let (first, second) = (drawing(&mut numbers), drawing(&mut numbers));
        let Some(agreed) = lines(&first, &second) else {
            continue;
        };
        let name = |at: usize| agreed.parts()[at].name.as_str();
        for line in agreed.lines() {
            let line = ends(name(line.from), name(line.to));
            assert!(written(&first).contains(&line), "seed {seed}: {line:?}");
            assert!(written(&second).contains(&line), "seed {seed}: {line:?}");
            checked += 1;
        }
    }
    assert!(checked > 50, "{checked}");
}

/// Each value of a reply with its series and place.
fn points(reply: &str) -> Vec<(String, String, f64)> {
    let reply: Value = serde_json::from_str(reply).unwrap_or_default();
    let series = reply["series"].as_array().cloned().unwrap_or_default();
    let of = |one: &Value| {
        let name = plain(one["name"].as_str().unwrap_or_default());
        let points = one["points"].as_array().cloned().unwrap_or_default();
        points.into_iter().filter_map(move |point| {
            let place = point["at"].as_str()?.to_owned();
            Some((name.clone(), place, point["value"].as_f64()?))
        })
    };
    series.iter().flat_map(of).collect()
}

/// Each agreed value with its series, its place and its two readings.
fn agreed_points(graph: &Graph) -> Vec<(String, String, [f64; 2])> {
    let series = graph.panels().iter().flat_map(|panel| {
        let one = panel.series().iter();
        one.map(move |one| (one, panel.places()))
    });
    let points = series.flat_map(|(one, places)| {
        let values = one.values.iter().zip(places);
        values.filter_map(move |(value, place)| {
            let half = (*value)?.spread() / 2.0;
            let ends = [(*value)?.middle() - half, (*value)?.middle() + half];
            Some((plain(&one.name), place.clone(), ends))
        })
    });
    points.collect()
}

#[test]
fn an_agreed_value_is_read_in_both_readings() {
    let mut checked = 0;
    for seed in 0..ROUNDS {
        let mut numbers = Numbers(seed);
        let (first, second) = (graph(&mut numbers), graph(&mut numbers));
        let Some(agreed) = values(&first, &second) else {
            continue;
        };
        let both = [points(&first), points(&second)];
        for (name, place, ends) in agreed_points(&agreed) {
            let read = |reply: usize, end: usize| {
                both[reply].contains(&(name.clone(), place.clone(), ends[end]))
            };
            let straight = read(0, 0) && read(1, 1);
            let crossed = read(0, 1) && read(1, 0);
            assert!(straight || crossed, "seed {seed}: {name} {place}");
            checked += 1;
        }
    }
    assert!(checked > 50, "{checked}");
}
