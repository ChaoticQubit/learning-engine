use contract::{Day, DayError, MOST_DAYS, Period, PeriodError};
use pinned::{pinned, refusal};

fn day(year: u16, month: u8, day: u8) -> Day {
    Day::new(year, month, day).expect("a real day")
}

#[test]
fn a_day_is_written_as_year_month_day() {
    pinned(day(2024, 2, 29), r#""2024-02-29""#);
    pinned(day(1, 1, 1), r#""0001-01-01""#);
    pinned(day(9999, 12, 31), r#""9999-12-31""#);
    let held = day(2026, 3, 4);
    assert_eq!((held.year(), held.month(), held.day()), (2026, 3, 4));
}

#[test]
fn only_real_days_are_made() {
    let real = [(2024, 2, 29), (2000, 2, 29), (2023, 2, 28), (2023, 4, 30)];
    for (year, month, of_month) in real {
        day(year, month, of_month);
    }
    let unreal = [
        (2023, 2, 29),
        (1900, 2, 29),
        (2024, 2, 30),
        (2023, 4, 31),
        (2023, 1, 32),
        (2023, 1, 0),
        (2023, 0, 1),
        (2023, 13, 1),
        (0, 1, 1),
        (10_000, 1, 1),
    ];
    for (year, month, of_month) in unreal {
        assert_eq!(Day::new(year, month, of_month), Err(DayError::NoSuchDay));
    }
}

#[test]
fn a_day_in_another_form_is_refused() {
    let wrong = [
        "2023-02-29",
        "2023-2-01",
        "2023-02-1",
        "2023/02/01",
        "+023-02-01",
        "2023-+2-01",
        "2023-02-01T00",
        "",
    ];
    for text in wrong {
        refusal::<Day>(&format!("\"{text}\""));
    }
}

#[test]
fn days_stand_in_the_order_of_the_calendar() {
    assert!(day(2023, 12, 31) < day(2024, 1, 1));
    assert!(day(2024, 1, 31) < day(2024, 2, 1));
    assert!(day(2024, 2, 1) < day(2024, 2, 2));
}

#[test]
fn a_period_is_pinned() {
    let period = Period::new(day(2026, 1, 1), day(2026, 1, 7)).expect("a week");
    assert_eq!(
        (period.first(), period.last()),
        (day(2026, 1, 1), day(2026, 1, 7))
    );
    pinned(period, r#"{"first":"2026-01-01","last":"2026-01-07"}"#);
}

#[test]
fn a_period_does_not_end_before_it_starts() {
    let first = day(2026, 1, 2);
    Period::new(first, first).expect("one day");
    assert_eq!(
        Period::new(first, day(2026, 1, 1)),
        Err(PeriodError::Backwards)
    );
    let json = r#"{"first":"2026-01-02","last":"2026-01-01"}"#;
    assert!(refusal::<Period>(json).contains("before"));
}

#[test]
fn a_period_holds_at_most_1100_days_counting_both_ends() {
    assert_eq!(MOST_DAYS, 1100);
    let spans = [
        (day(2023, 1, 1), day(2026, 1, 4), day(2026, 1, 5)),
        (day(2024, 3, 1), day(2027, 3, 5), day(2027, 3, 6)),
        (day(1899, 3, 1), day(1902, 3, 5), day(1902, 3, 6)),
    ];
    for (first, longest, too_long) in spans {
        Period::new(first, longest).expect("1100 days");
        assert_eq!(Period::new(first, too_long), Err(PeriodError::TooLong));
    }
    let json = r#"{"first":"2023-01-01","last":"2026-01-05"}"#;
    assert!(refusal::<Period>(json).contains("1100"));
    refusal::<Period>(r#"{"first":"2023-01-01","last":"2023-01-02","more":1}"#);
}
