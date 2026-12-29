use contract::Timestamp;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// When a question comes again, said from `now` in milliseconds. Parts of a
/// unit count as one.
pub fn when(due: Option<Timestamp>, now: i64) -> String {
    let Some(due) = due else {
        return "not scheduled".to_owned();
    };
    let away = due.as_millis().saturating_sub(now);
    if away <= 0 {
        return "due now".to_owned();
    }
    let (unit, name) = match away {
        a if a <= HOUR - MINUTE => (MINUTE, "minute"),
        a if a <= DAY - HOUR => (HOUR, "hour"),
        _ => (DAY, "day"),
    };
    let count = away.saturating_add(unit - 1) / unit;
    let plural = if count == 1 { "" } else { "s" };
    format!("in {count} {name}{plural}")
}
