use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LONGEST: Duration = Duration::from_secs(60 * 60);
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The wait a `retry-after` header asks for, in seconds or as a date, and never
/// more than an hour. A date in the past is no wait.
pub(crate) fn wait(value: &str, now: SystemTime) -> Option<Duration> {
    let in_seconds = !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit());
    let wait = if in_seconds {
        Duration::from_secs(value.parse().unwrap_or(u64::MAX))
    } else {
        let now = now.duration_since(UNIX_EPOCH).ok()?;
        since_1970(value)?.saturating_sub(now)
    };
    Some(wait.min(LONGEST))
}

/// Reads `Sun, 06 Nov 1994 08:49:37 GMT`, the one date form still in use.
fn since_1970(date: &str) -> Option<Duration> {
    let parts: Vec<&str> = date.split_ascii_whitespace().collect();
    let [_, day, month, year, clock, "GMT"] = parts.as_slice() else {
        return None;
    };
    let month = MONTHS.iter().position(|name| name == month)?;
    let day = number(day, 1..=31)?;
    let days = days_since_1970(number(year, 1970..=9999)?, month as u64 + 1, day);
    let seconds = days * 86_400 + seconds_of_day(clock)?;
    Some(Duration::from_secs(seconds))
}

fn seconds_of_day(clock: &str) -> Option<u64> {
    let parts: Vec<&str> = clock.split(':').collect();
    let [hour, minute, second] = parts.as_slice() else {
        return None;
    };
    let hour = number(hour, 0..=23)?;
    let minute = number(minute, 0..=59)?;
    Some(hour * 3600 + minute * 60 + number(second, 0..=60)?)
}

fn number(text: &str, allowed: std::ops::RangeInclusive<u64>) -> Option<u64> {
    text.parse().ok().filter(|value| allowed.contains(value))
}

/// Counts in years that start in March, so that a leap day is the last one.
fn days_since_1970(year: u64, month: u64, day: u64) -> u64 {
    let year = if month <= 2 { year - 1 } else { year };
    let (era, year_of_era) = (year / 400, year % 400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let leap_days = year_of_era / 4 - year_of_era / 100;
    era * 146_097 + year_of_era * 365 + leap_days + day_of_year - 719_468
}
