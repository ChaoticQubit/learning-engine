use figure_reading::{Apart, Drawing, DrawingReading, Graph, GraphReading};
use serde_json::Value;

use crate::values::all;

fn pair(saved: &str) -> [String; 2] {
    let replies: Result<[Value; 2], _> = serde_json::from_str(saved);
    match replies {
        Ok(replies) => replies.map(|reply| reply.to_string()),
        Err(error) => panic!("fixture: {error}"),
    }
}

fn drawn(saved: &str) -> Result<Drawing, Apart> {
    let [first, second] = pair(saved).map(|reply| DrawingReading::read(&reply));
    match (first, second) {
        (Ok(first), Ok(second)) => Drawing::agreed(first, second),
        _ => panic!("a saved reading is refused"),
    }
}

fn plotted(saved: &str) -> Result<Graph, Apart> {
    let [first, second] = pair(saved).map(|reply| GraphReading::read(&reply));
    match (first, second) {
        (Ok(first), Ok(second)) => Graph::agreed(first, second),
        _ => panic!("a saved reading is refused"),
    }
}

fn kept(saved: &str) -> (usize, usize, usize) {
    match drawn(saved) {
        Ok(drawing) => {
            let share = drawing.share();
            (drawing.lines().len(), share.of, drawing.inside().len())
        }
        Err(apart) => (0, apart.share.of, 0),
    }
}

/// The counts of lines are those that the trial's own rule gives for these
/// readings. Its union was larger where a reading named a part it did not list.
#[test]
fn keeps_the_lines_that_the_trial_kept() {
    let saved = [
        (include_str!("../fixtures/sp800207-2.json"), (2, 16, 0)),
        (include_str!("../fixtures/sp800207-4.json"), (5, 6, 1)),
        (include_str!("../fixtures/sp800207-11.json"), (0, 5, 0)),
        (include_str!("../fixtures/sp800207-12.json"), (11, 11, 0)),
        (include_str!("../fixtures/sp80034-4-2.json"), (17, 17, 0)),
        (include_str!("../fixtures/sp80061-4-1.json"), (0, 4, 0)),
    ];
    for (at, (reply, expected)) in saved.into_iter().enumerate() {
        assert_eq!(kept(reply), expected, "fixture {at}");
    }
}

#[test]
fn says_which_parts_of_an_organisation_stand_twice() {
    let Ok(drawing) = drawn(include_str!("../fixtures/sp80034-4-2.json")) else {
        panic!("apart");
    };
    let twice = drawing.parts().iter().filter(|part| part.twice);
    let twice: Vec<&str> = twice.map(|part| part.name.as_str()).collect();
    assert_eq!(
        twice,
        [
            "Desktop Support Technician",
            "Server Support Technician",
            "Telecom Technician",
        ]
    );
}

type Held = Vec<(String, usize, usize)>;

fn held(graph: &Graph) -> Vec<Held> {
    let panels = graph.panels().iter().map(|panel| {
        let series = panel.series().iter().map(|one| {
            let values = one.values.iter().flatten().count();
            (one.name.clone(), values, panel.steps().len())
        });
        series.collect()
    });
    panels.collect()
}

fn each(names: &[&str], values: usize, steps: usize) -> Held {
    let series = names.iter().map(|name| ((*name).to_owned(), values, steps));
    series.collect()
}

#[test]
fn keeps_the_values_of_the_water_figures() {
    let Ok(water) = plotted(include_str!("../fixtures/usgs1441-15.json")) else {
        panic!("apart");
    };
    let use_of = each(&["Groundwater", "Surface water", "Total"], 14, 13);
    assert_eq!(held(&water), [use_of, each(&["Population"], 14, 13)]);
    assert_eq!((water.share().agreed, water.share().of), (56, 56));
}

/// The two readings call the line of the right axis by two names, so neither
/// this crate nor the trial keeps it.
#[test]
fn leaves_out_a_series_that_is_named_in_two_ways() {
    let Ok(water) = plotted(include_str!("../fixtures/usgs1441-16.json")) else {
        panic!("apart");
    };
    let names = [
        "Irrigation",
        "Other (aquaculture, industrial, and mining)",
        "Public supply",
        "Rural domestic and livestock",
        "Thermoelectric power",
    ];
    assert_eq!(held(&water), [each(&names, 14, 13)]);
    assert_eq!((water.share().agreed, water.share().of), (70, 98));
}

#[test]
fn gives_a_low_share_for_a_sketch_without_numbers() {
    let Ok(sketch) = plotted(include_str!("../fixtures/sp80034-3-3.json")) else {
        panic!("apart");
    };
    assert_eq!((sketch.share().agreed, sketch.share().of), (1, 24));
}

fn questions_of(saved: &str) -> Vec<String> {
    let Ok(graph) = plotted(saved) else {
        panic!("apart");
    };
    all(&graph)
}

/// The use of water by kind has no stretch with a clear fall against a clear
/// rise: groundwater gains 7 from 2010 to 2015, under a twentieth of the axis.
#[test]
fn asks_nothing_of_the_water_by_source_or_of_the_sketch() {
    let saved = [
        include_str!("../fixtures/usgs1441-15.json"),
        include_str!("../fixtures/sp80034-3-3.json"),
    ];
    for replies in saved {
        assert_eq!(questions_of(replies), Vec::<String>::new());
    }
}

/// "Rural domestic and livestock" is lowest at every place, so no question
/// asks which series is above it: that half would decide nothing.
#[test]
fn asks_these_questions_of_the_water_by_use() {
    assert_eq!(
        questions_of(include_str!("../fixtures/usgs1441-16.json")),
        [
            r#"At which of these are "Irrigation" and "Thermoelectric power" furthest apart? ["1975", "1980", "1995", "2005"] = 2005"#,
        ]
    );
}
