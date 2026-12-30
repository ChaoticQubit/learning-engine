use contract::{Card, Day, Measure, Period, Shape, Unit};
use gateway_analytics::{CardRefused, Fact, MOST_CARDS, measure_for};

use crate::{label, parts};

fn days(first: u8, last: u8) -> Period {
    let day = |of_month| Day::new(2024, 2, of_month).expect("real");
    Period::new(day(first), day(last)).expect("fair")
}

fn card(measure: &str, splits: &[&str], period: Period) -> Card {
    let splits = splits.iter().copied().map(label).collect();
    Card::new(label(measure), splits, period, Vec::new()).expect("fair")
}

#[test]
fn a_fact_is_within_the_days_of_a_period_and_both_ends_count() {
    let fact = Fact::new(parts()).expect("fair");
    for (first, last, held) in [
        (29, 29, true),
        (28, 29, true),
        (28, 28, false),
        (1, 27, false),
    ] {
        assert_eq!(fact.within(days(first, last)), held, "{first}..{last}");
    }
}

fn catalogue() -> Vec<Measure> {
    let measure = |id| Measure {
        id: label(id),
        unit: Unit::Count,
        splits: vec![label("day"), label("book")],
        shapes: vec![Shape::Bars],
    };
    vec![measure("questions"), measure("answers")]
}

fn found(place: usize, measure: &str, splits: &[&str]) -> Result<String, CardRefused> {
    let card = card(measure, splits, days(1, 29));
    measure_for(&catalogue(), place, &card).map(|measure| measure.id.as_str().to_owned())
}

#[test]
fn a_card_is_answered_by_its_measure() {
    assert_eq!(found(0, "answers", &[]), Ok("answers".to_owned()));
    assert_eq!(
        found(MOST_CARDS - 1, "questions", &["book", "day"]),
        Ok("questions".to_owned())
    );
}

#[test]
fn a_card_that_does_not_fit_is_refused() {
    let refused = [
        (0, "time", &[][..], CardRefused::UnknownMeasure),
        (0, "questions", &["hour"], CardRefused::UnknownSplit),
        (0, "questions", &["day", "day"], CardRefused::RepeatedSplit),
        (MOST_CARDS, "questions", &[], CardRefused::TooManyCards),
    ];
    for (place, measure, splits, why) in refused {
        assert_eq!(found(place, measure, splits), Err(why), "{why}");
    }
}
