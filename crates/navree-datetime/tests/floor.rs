//! Cutting an instant down to a whole number of spans since the epoch, and a wall clock to the
//! hour or the minute: before the epoch, on an edge, with nanoseconds, at the ends of the range,
//! and for a span that cannot be a step.

use navree_datetime::{Date, DateTime, ErrorKind, Span, Time, Timestamp};

fn at(secs: i64) -> Timestamp {
    Timestamp::from_secs(secs).expect("an instant in the range")
}

fn instant(secs: i64, nanos: u32) -> Timestamp {
    Timestamp::from_secs_nanos(secs, nanos).expect("an instant in the range")
}

#[test]
fn an_instant_is_cut_down_to_a_minute_a_quarter_hour_and_an_hour_since_the_epoch() {
    let t = Timestamp::utc(2026, 11, 28, 17, 37, 42).expect("an instant");
    assert_eq!(
        t.trunc(Span::minutes(1)).unwrap(),
        Timestamp::utc(2026, 11, 28, 17, 37, 0).unwrap()
    );
    assert_eq!(
        t.trunc(Span::minutes(15)).unwrap(),
        Timestamp::utc(2026, 11, 28, 17, 30, 0).unwrap()
    );
    assert_eq!(
        t.trunc(Span::hours(1)).unwrap(),
        Timestamp::utc(2026, 11, 28, 17, 0, 0).unwrap()
    );
    assert_eq!(
        t.trunc(Span::days(1)).unwrap(),
        Timestamp::utc(2026, 11, 28, 0, 0, 0).unwrap()
    );
    // What the code did by hand before: the second count floored to a multiple of n.
    for n in [1_i64, 7, 60, 900, 3_600, 86_400] {
        for secs in [
            -1_000_003_i64,
            -3_600,
            -1,
            0,
            1,
            59,
            60,
            3_599,
            1_790_000_123,
        ] {
            let by_hand = Timestamp::from_secs(secs.div_euclid(n) * n).unwrap();
            assert_eq!(
                at(secs).trunc(Span::seconds(n)).unwrap(),
                by_hand,
                "{secs} by {n}"
            );
        }
    }
}

#[test]
fn an_instant_before_the_epoch_is_cut_down_not_toward_it() {
    assert_eq!(at(-1).trunc(Span::minutes(1)).unwrap(), at(-60));
    assert_eq!(at(-60).trunc(Span::minutes(1)).unwrap(), at(-60));
    assert_eq!(at(-61).trunc(Span::minutes(1)).unwrap(), at(-120));
    // A quarter of a second before the epoch is second -1 and 750,000,000 nanoseconds.
    assert_eq!(
        instant(-1, 750_000_000).trunc(Span::seconds(1)).unwrap(),
        at(-1)
    );
    assert_eq!(
        instant(-1, 750_000_000).trunc(Span::millis(500)).unwrap(),
        instant(-1, 500_000_000)
    );
}

#[test]
fn an_instant_on_an_edge_stays_and_one_past_it_goes_to_the_next_for_the_ceiling() {
    assert_eq!(at(120).trunc(Span::minutes(1)).unwrap(), at(120));
    assert_eq!(at(120).ceil(Span::minutes(1)).unwrap(), at(120));
    assert_eq!(at(121).ceil(Span::minutes(1)).unwrap(), at(180));
    assert_eq!(instant(120, 1).ceil(Span::minutes(1)).unwrap(), at(180));
    assert_eq!(at(-1).ceil(Span::minutes(1)).unwrap(), at(0));
    assert_eq!(at(-61).ceil(Span::minutes(1)).unwrap(), at(-60));
    assert_eq!(
        instant(5, 400_000_000).trunc(Span::seconds(1)).unwrap(),
        at(5)
    );
    assert_eq!(
        instant(5, 400_000_000).ceil(Span::seconds(1)).unwrap(),
        at(6)
    );
    // A span shorter than a second cuts the nanoseconds.
    assert_eq!(
        instant(5, 123_456_789).trunc(Span::micros(1)).unwrap(),
        instant(5, 123_456_000)
    );
}

#[test]
fn a_span_that_cannot_be_a_step_is_refused() {
    for span in [
        Span::ZERO,
        Span::seconds(-60),
        Span::millis(-1),
        Span::nanos(-1),
    ] {
        let error = at(0).trunc(span).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Invalid, "{span:?}");
        assert_eq!(
            at(0).ceil(span).unwrap_err().kind(),
            ErrorKind::Invalid,
            "{span:?}"
        );
    }
}

#[test]
fn an_instant_cut_past_the_end_of_the_range_is_out_of_range() {
    // The last instant has nanoseconds after its last second: its ceiling to a second is past the end.
    assert_eq!(
        Timestamp::MAX.ceil(Span::seconds(1)).unwrap_err().kind(),
        ErrorKind::OutOfRange
    );
    assert_eq!(
        Timestamp::MAX
            .trunc(Span::seconds(1))
            .unwrap()
            .subsec_nanos(),
        0
    );
    // Cutting the first instant down to a day goes before it unless it is on a day's edge.
    let first = Timestamp::MIN.trunc(Span::days(1));
    assert!(first.is_ok() || first.unwrap_err().kind() == ErrorKind::OutOfRange);
}

#[test]
fn a_wall_clock_is_cut_down_to_the_hour_or_the_minute() {
    let day = Date::new(2026, 11, 28).expect("a day");
    let t = DateTime::new(day, Time::new(17, 37, 42).expect("a time"));
    assert_eq!(
        t.trunc_hour(),
        DateTime::new(day, Time::new(17, 0, 0).unwrap())
    );
    assert_eq!(
        t.trunc_minute(),
        DateTime::new(day, Time::new(17, 37, 0).unwrap())
    );
    // The day stays, whatever the hour, and an edge stays.
    let edge = DateTime::new(day, Time::new(0, 0, 0).unwrap());
    assert_eq!(edge.trunc_hour(), edge);
    assert_eq!(edge.trunc_minute(), edge);
    let late = DateTime::new(day, Time::new(23, 59, 59).unwrap());
    assert_eq!(late.trunc_hour().date(), day);
}
