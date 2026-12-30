use contract::{Day, Period};
use gateway_analytics::Fact;

use super::Key;

const MILLIS_OF_HOUR: i64 = 3_600_000;

/// The Monday of the week of `day`, if the calendar has one.
pub(super) fn monday(day: Day) -> Option<Day> {
    (0..day.weekday()).try_fold(day, |day, _| day.previous())
}

/// The first day of the month of `day`.
pub(super) fn first_of_month(day: Day) -> Option<Day> {
    Day::new(day.year(), day.month(), 1).ok()
}

/// The Monday of the fact's week, or the first day of the period if the week
/// began before it.
pub(super) fn week(fact: &Fact, period: Period) -> Option<Key<'_>> {
    Some(Key::Day(monday(fact.day())?.max(period.first())))
}

/// The first day of the fact's month, or of the period if that is later.
pub(super) fn month(fact: &Fact, period: Period) -> Option<Key<'_>> {
    Some(Key::Day(first_of_month(fact.day())?.max(period.first())))
}

pub(super) fn day(fact: &Fact, _: Period) -> Option<Key<'_>> {
    Some(Key::Day(fact.day()))
}

pub(super) fn is_weekday(number: i64) -> bool {
    (0..7).contains(&number)
}

pub(super) fn is_hour(number: i64) -> bool {
    (0..24).contains(&number)
}

/// From 0 for Monday to 6 for Sunday.
pub(super) fn weekday(fact: &Fact, _: Period) -> Option<Key<'_>> {
    Some(Key::Number(fact.day().weekday().into()))
}

/// The hour the learner's clock showed, from 0 to 23.
pub(super) fn hour(fact: &Fact, _: Period) -> Option<Key<'_>> {
    let shift = i64::from(fact.offset().minutes()) * 60_000;
    let shown = fact.at().as_millis() + shift;
    Some(Key::Number(
        shown.rem_euclid(24 * MILLIS_OF_HOUR) / MILLIS_OF_HOUR,
    ))
}
