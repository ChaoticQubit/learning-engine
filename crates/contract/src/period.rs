use std::fmt;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::time::{Timestamp, UtcOffset};

/// The most days a period holds, its first and last day both counted.
pub const MOST_DAYS: u32 = 1100;

const LAST_YEAR: u16 = 9999;
const LAST_NUMBER: u32 = days_before(LAST_YEAR + 1);
const EPOCH_NUMBER: i64 = days_before(1970) as i64 + 1;
const MILLIS_OF_MINUTE: i64 = 60_000;
const MILLIS_OF_DAY: i64 = 1_440 * MILLIS_OF_MINUTE;

/// Why a day was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayError {
    NoSuchDay,
}

impl fmt::Display for DayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a day of the calendar written as year-month-day")
    }
}

impl std::error::Error for DayError {}

/// Why a period was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodError {
    Backwards,
    TooLong,
}

impl fmt::Display for PeriodError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Backwards => f.write_str("the last day is before the first"),
            Self::TooLong => write!(f, "a period is longer than {MOST_DAYS} days"),
        }
    }
}

impl std::error::Error for PeriodError {}

/// A day of the learner's calendar, with no time of day and no time zone,
/// written `2024-02-29`. Years run from 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Day {
    year: u16,
    month: u8,
    day: u8,
}

impl Day {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DayError> {
        let real = (1..=LAST_YEAR).contains(&year)
            && (1..=12).contains(&month)
            && (1..=month_length(year, month)).contains(&day);
        if !real {
            return Err(DayError::NoSuchDay);
        }
        Ok(Self { year, month, day })
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// The day the learner's clock showed at `at`.
    pub fn of(at: Timestamp, offset: UtcOffset) -> Result<Self, DayError> {
        let shift = i64::from(offset.minutes()) * MILLIS_OF_MINUTE;
        let local = at.as_millis().saturating_add(shift);
        Self::numbered(local.div_euclid(MILLIS_OF_DAY) + EPOCH_NUMBER)
    }

    /// The day of the week, from 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        ((self.number() - 1) % 7) as u8
    }

    /// The day before this one, if the calendar has one.
    pub fn previous(self) -> Option<Self> {
        Self::numbered(i64::from(self.number()) - 1).ok()
    }

    /// The place of this day in the count that starts with 0001-01-01 as 1.
    fn number(self) -> u32 {
        let months: u32 = (1..self.month)
            .map(|month| u32::from(month_length(self.year, month)))
            .sum();
        days_before(self.year) + months + u32::from(self.day)
    }

    /// The day at this place in the count of [`Day::number`].
    fn numbered(number: i64) -> Result<Self, DayError> {
        let number = u32::try_from(number)
            .ok()
            .filter(|number| (1..=LAST_NUMBER).contains(number))
            .ok_or(DayError::NoSuchDay)?;
        let mut year = u16::try_from(number / 366 + 1).map_err(|_| DayError::NoSuchDay)?;
        while days_before(year + 1) < number {
            year += 1;
        }
        let mut left = number - days_before(year);
        let mut month = 1;
        while left > u32::from(month_length(year, month)) {
            left -= u32::from(month_length(year, month));
            month += 1;
        }
        let day = u8::try_from(left).map_err(|_| DayError::NoSuchDay)?;
        Self::new(year, month, day)
    }
}

/// The days of the years before `year`, counted from year 1.
const fn days_before(year: u16) -> u32 {
    let past = year as u32 - 1;
    past * 365 + past / 4 - past / 100 + past / 400
}

fn month_length(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl TryFrom<String> for Day {
    type Error = DayError;

    fn try_from(text: String) -> Result<Self, DayError> {
        let formed = text.len() == 10
            && text.bytes().enumerate().all(|(at, byte)| match at {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        if !formed {
            return Err(DayError::NoSuchDay);
        }
        let part =
            |range: Range<usize>| text[range].parse::<u16>().map_err(|_| DayError::NoSuchDay);
        let small = |range| u8::try_from(part(range)?).map_err(|_| DayError::NoSuchDay);
        Self::new(part(0..4)?, small(5..7)?, small(8..10)?)
    }
}

impl From<Day> for String {
    fn from(day: Day) -> Self {
        format!("{:04}-{:02}-{:02}", day.year, day.month, day.day)
    }
}

/// The learner's days from `first` to `last`, both counted: at least one and at
/// most [`MOST_DAYS`]. The screen sends it, as only it knows what today is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "UncheckedPeriod")]
pub struct Period {
    first: Day,
    last: Day,
}

impl Period {
    pub fn new(first: Day, last: Day) -> Result<Self, PeriodError> {
        if last < first {
            return Err(PeriodError::Backwards);
        }
        if last.number() - first.number() >= MOST_DAYS {
            return Err(PeriodError::TooLong);
        }
        Ok(Self { first, last })
    }

    pub fn first(self) -> Day {
        self.first
    }

    pub fn last(self) -> Day {
        self.last
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UncheckedPeriod {
    first: Day,
    last: Day,
}

impl TryFrom<UncheckedPeriod> for Period {
    type Error = PeriodError;

    fn try_from(raw: UncheckedPeriod) -> Result<Self, PeriodError> {
        Self::new(raw.first, raw.last)
    }
}
