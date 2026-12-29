use std::error::Error;

use contract::Timestamp;
use schedule::{Schedule, Score, ScoreError, ScoreItem};

use crate::{DAY, GOOD, chance, recalled};

const TOLERANCE: f64 = 1e-9;

fn item(weight: f64, chance: Option<f64>) -> ScoreItem {
    ScoreItem { weight, chance }
}

fn scored(items: &[ScoreItem]) -> Score {
    Score::of(items.iter().copied())
        .expect("the items are accepted")
        .expect("there is an item")
}

fn assert_points(items: &[ScoreItem], points: f64) {
    let actual = scored(items).points();
    assert!(
        (actual - points).abs() <= TOLERANCE,
        "{actual} for {items:?}"
    );
}

fn assert_coverage(items: &[ScoreItem], coverage: f64) {
    let actual = scored(items).coverage();
    assert!(
        (actual - coverage).abs() <= TOLERANCE,
        "{actual} for {items:?}"
    );
}

#[test]
fn unanswered_items_count_as_zero_and_lower_the_coverage() {
    let mut items = vec![item(1.0, Some(0.8)); 30];
    items.extend([item(1.0, None); 10]);
    assert_points(&items, 60.0);
    assert_coverage(&items, 0.75);
}

#[test]
fn a_heavier_item_counts_more() {
    assert_points(&[item(3.0, Some(1.0)), item(1.0, Some(0.0))], 75.0);
    assert_points(&[item(1.0, Some(1.0)), item(3.0, Some(0.0))], 25.0);
    assert_coverage(&[item(3.0, Some(1.0)), item(1.0, None)], 0.5);
}

#[test]
fn the_ends_of_the_scale_are_exact() {
    for (chance, points, coverage) in [(None, 0.0, 0.0), (Some(1.0), 100.0, 1.0)] {
        let items = [item(0.3, chance), item(7.0, chance), item(0.1, chance)];
        assert_points(&items, points);
        assert_coverage(&items, coverage);
        assert!(scored(&items).points() <= 100.0);
    }
}

#[test]
fn no_items_give_no_score() {
    assert_eq!(Score::of([]), Ok(None));
}

#[test]
fn a_bad_item_is_refused_with_its_position() {
    let bad_weights = [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let bad_chances = [-0.1, 1.1, f64::NAN, f64::INFINITY];
    let weights = bad_weights.map(|weight| {
        let error = ScoreError::Weight { position: 2 };
        (item(weight, None), error)
    });
    let chances = bad_chances.map(|chance| {
        let error = ScoreError::Chance { position: 2 };
        (item(1.0, Some(chance)), error)
    });
    for (bad, error) in weights.into_iter().chain(chances) {
        let good = item(1.0, Some(0.5));
        assert_eq!(Score::of([good, good, bad, bad]), Err(error), "{bad:?}");
        let shown: &dyn Error = &error;
        assert!(shown.to_string().contains('2'), "{shown}");
    }
}

#[test]
fn the_weight_is_checked_before_the_chance() {
    let error = ScoreError::Weight { position: 0 };
    assert_eq!(Score::of([item(0.0, Some(2.0))]), Err(error));
}

#[test]
fn the_largest_and_smallest_weights_do_not_break_the_sums() {
    for weight in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
        let items = [item(weight, Some(1.0)), item(weight, Some(0.5))];
        assert_points(&items, 75.0);
    }
    let apart = [
        item(f64::from_bits(1), Some(0.0)),
        item(f64::MAX, Some(1.0)),
    ];
    assert_points(&apart, 100.0);
}

#[test]
fn the_order_of_the_items_does_not_matter() {
    let mut items: Vec<_> = (1..=100)
        .map(|n| item(f64::from(n * n) / 7.0, Some(f64::from(n) / 101.0)))
        .collect();
    let forward = scored(&items);
    items.reverse();
    assert_points(&items, forward.points());
    items.rotate_left(37);
    assert_points(&items, forward.points());
}

#[test]
fn the_chance_in_a_month_is_the_chance_thirty_days_later() {
    let recall = recalled(&[(GOOD, 0)]);
    let in_a_month = |now| Schedule::new().chance_in_a_month(&recall, Timestamp::from_millis(now));
    assert_eq!(in_a_month(5 * DAY), chance(&recall, 35 * DAY));
    assert_eq!(in_a_month(i64::MAX - DAY), chance(&recall, i64::MAX));
    assert_eq!(in_a_month(i64::MIN), chance(&recall, 0));
}

#[test]
fn real_reviews_lead_to_a_score() {
    let now = Timestamp::from_millis(10 * DAY);
    let schedule = Schedule::new();
    let answered = recalled(&[(GOOD, 0), (GOOD, 5 * DAY)]);
    let chance = schedule.chance_in_a_month(&answered, now);
    assert!(chance > 0.0 && chance < 1.0, "{chance}");
    let score = scored(&[item(1.0, Some(chance)), item(1.0, None)]);
    assert!((score.points() - 50.0 * chance).abs() <= TOLERANCE);
    assert!((score.coverage() - 0.5).abs() <= TOLERANCE);
}
