use navree::datetime::{Date, Span, Timestamp};

pub struct Row {
    pub seen: Timestamp,
}

/// An instant known to be one: its UTC day, and its quarter hour.
pub fn utc_day(at: Timestamp) -> Date {
    at.date_time_utc().date()
}

pub fn quarter_hour(at: Timestamp) -> Timestamp {
    at.trunc(Span::minutes(15)).unwrap()
}

/// A value the codemod cannot tell the zone of: the day it means is the author's to choose.
pub fn day_of(row: &Row) -> Date {
    // navree upgrade: date_naive() was the local date of a zoned value and the UTC day of an instant: use Zoned::date() for the local day or Timestamp::date_time_utc().date() for the UTC day
    row.seen.date_naive()
}

pub fn returned_day() -> Date {
    // navree upgrade: date_naive() was the local date of a zoned value and the UTC day of an instant: use Zoned::date() for the local day or Timestamp::date_time_utc().date() for the UTC day
    local_start().date_naive()
}

fn local_start() -> Timestamp {
    Timestamp::now()
}

/// Rounding to the nearest span has no counterpart: it keeps a note.
pub fn nearest(at: Timestamp) -> Timestamp {
    // navree upgrade: cut an instant with Timestamp::trunc(span) or Timestamp::ceil(span), a wall clock with DateTime::trunc_hour() or trunc_minute(), or use Timestamp::trunc_micros()
    at.duration_round(Span::hours(1)).unwrap()
}
