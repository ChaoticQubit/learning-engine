use contract::{Day, DayError, MOST_OFFSET_MINUTES, OffsetError, Timestamp, UtcOffset};
use pinned::{pinned, refusal};

const DAY: i64 = 86_400_000;
const LEAP_DAY: i64 = 1_709_164_800_000;
const FIRST_MOMENT: i64 = -62_135_596_800_000;
const LAST_MOMENT: i64 = 253_402_300_799_999;

fn day(year: u16, month: u8, day: u8) -> Day {
    Day::new(year, month, day).expect("a real day")
}

fn of(millis: i64, minutes: i16) -> Result<Day, DayError> {
    let offset = UtcOffset::new(minutes).expect("a fair offset");
    Day::of(Timestamp::from_millis(millis), offset)
}

#[test]
fn the_day_turns_at_the_learners_midnight() {
    assert_eq!(of(0, 0), Ok(day(1970, 1, 1)));
    assert_eq!(of(-1, 0), Ok(day(1969, 12, 31)));
    assert_eq!(of(DAY - 1, 0), Ok(day(1970, 1, 1)));
    assert_eq!(of(DAY, 0), Ok(day(1970, 1, 2)));
    let before_midnight = DAY - 90 * 60_000 - 1;
    assert_eq!(of(before_midnight, 90), Ok(day(1970, 1, 1)));
    assert_eq!(of(before_midnight + 1, 90), Ok(day(1970, 1, 2)));
}

#[test]
fn a_negative_offset_keeps_the_day_before() {
    assert_eq!(of(0, -1), Ok(day(1969, 12, 31)));
    assert_eq!(of(300 * 60_000 - 1, -300), Ok(day(1969, 12, 31)));
    assert_eq!(of(300 * 60_000, -300), Ok(day(1970, 1, 1)));
}

#[test]
fn a_leap_day_is_a_day() {
    assert_eq!(of(LEAP_DAY, 0), Ok(day(2024, 2, 29)));
    assert_eq!(of(LEAP_DAY - 1, 0), Ok(day(2024, 2, 28)));
    assert_eq!(of(LEAP_DAY + DAY, 0), Ok(day(2024, 3, 1)));
    assert_eq!(of(951_868_800_000 - 1, 0), Ok(day(2000, 2, 29)));
}

#[test]
fn every_moment_of_the_calendar_has_a_day() {
    let mut millis = FIRST_MOMENT;
    let mut last = of(millis, 0).expect("the first day");
    while millis + DAY <= LAST_MOMENT {
        millis += DAY;
        let next = of(millis, 0).expect("a day of the calendar");
        assert!(next > last, "{next:?} follows {last:?}");
        last = next;
    }
    assert_eq!(last, day(9999, 12, 31));
}

#[test]
fn a_moment_outside_the_calendar_has_no_day() {
    assert_eq!(of(FIRST_MOMENT, 0), Ok(day(1, 1, 1)));
    assert_eq!(of(FIRST_MOMENT, -1), Err(DayError::NoSuchDay));
    assert_eq!(of(FIRST_MOMENT - 1, 0), Err(DayError::NoSuchDay));
    assert_eq!(of(LAST_MOMENT, 0), Ok(day(9999, 12, 31)));
    assert_eq!(of(LAST_MOMENT, 1), Err(DayError::NoSuchDay));
    assert_eq!(of(LAST_MOMENT + 1, 0), Err(DayError::NoSuchDay));
    for millis in [i64::MIN, i64::MAX] {
        for minutes in [-MOST_OFFSET_MINUTES, MOST_OFFSET_MINUTES] {
            assert_eq!(of(millis, minutes), Err(DayError::NoSuchDay));
        }
    }
}

#[test]
fn an_offset_is_at_most_fourteen_hours() {
    for minutes in [-840, 0, 330, 840] {
        assert_eq!(UtcOffset::new(minutes).map(UtcOffset::minutes), Ok(minutes));
    }
    for minutes in [-841, 841, i16::MIN, i16::MAX] {
        assert_eq!(UtcOffset::new(minutes), Err(OffsetError::TooFar));
    }
    pinned(UtcOffset::new(-300).expect("fair"), "-300");
    assert!(refusal::<UtcOffset>("841").contains("840"));
}

#[test]
fn a_day_knows_its_weekday() {
    assert_eq!(day(1, 1, 1).weekday(), 0);
    assert_eq!(day(1970, 1, 1).weekday(), 3);
    assert_eq!(day(2024, 2, 29).weekday(), 3);
    assert_eq!(day(2024, 3, 3).weekday(), 6);
    assert_eq!(day(2024, 3, 4).weekday(), 0);
}

#[test]
fn a_day_has_a_day_before_it() {
    assert_eq!(day(2024, 3, 1).previous(), Some(day(2024, 2, 29)));
    assert_eq!(day(2025, 1, 1).previous(), Some(day(2024, 12, 31)));
    assert_eq!(day(1, 1, 2).previous(), Some(day(1, 1, 1)));
    assert_eq!(day(1, 1, 1).previous(), None);
}
