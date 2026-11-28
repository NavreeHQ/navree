use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use chrono::DurationRound;

pub struct Row {
    pub seen: DateTime<Utc>,
}

/// An instant known to be one: its UTC day, and its quarter hour.
pub fn utc_day(at: DateTime<Utc>) -> NaiveDate {
    at.date_naive()
}

pub fn quarter_hour(at: DateTime<Utc>) -> DateTime<Utc> {
    at.duration_trunc(TimeDelta::minutes(15)).unwrap()
}

/// A value the codemod cannot tell the zone of: the day it means is the author's to choose.
pub fn day_of(row: &Row) -> NaiveDate {
    row.seen.date_naive()
}

pub fn returned_day() -> NaiveDate {
    local_start().date_naive()
}

fn local_start() -> DateTime<Utc> {
    Utc::now()
}

/// Rounding to the nearest span has no counterpart: it keeps a note.
pub fn nearest(at: DateTime<Utc>) -> DateTime<Utc> {
    at.duration_round(TimeDelta::hours(1)).unwrap()
}
