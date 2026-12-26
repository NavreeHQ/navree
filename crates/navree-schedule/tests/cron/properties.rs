//! Properties of the parser and the next-run search.

use navree_datetime::{Span, Timestamp};
use navree_schedule::{CronExpression, MAX_EXPRESSION_LEN};
use navree_time::Tz;
use proptest::prelude::*;

const ZONES: &[&str] = &[
    "UTC",
    "Asia/Kolkata",
    "America/New_York",
    "Europe/London",
    "Australia/Lord_Howe",
    "America/St_Johns",
    "Pacific/Auckland",
];

fn zone() -> impl Strategy<Value = Tz> {
    prop::sample::select(ZONES).prop_map(|name| name.parse::<Tz>().unwrap())
}

/// Seconds since the epoch between 2020 and 2040.
fn start() -> impl Strategy<Value = Timestamp> {
    (1_577_836_800_i64..2_208_988_800).prop_map(|s| Timestamp::from_secs(s).unwrap())
}

fn numeric(min: u32, max: u32) -> impl Strategy<Value = String> {
    prop_oneof![
        Just("*".to_owned()),
        (1..=max).prop_map(|step| format!("*/{step}")),
        (min..=max).prop_map(|v| v.to_string()),
        (min..=max, min..=max).prop_map(|(a, b)| format!("{}-{}", a.min(b), a.max(b))),
        (min..=max, min..=max, 1_u32..10).prop_map(|(a, b, step)| format!(
            "{}-{}/{step}",
            a.min(b),
            a.max(b)
        )),
        prop::collection::vec(min..=max, 1..5).prop_map(|values| {
            values
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",")
        }),
    ]
}

fn day_of_month() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => numeric(1, 31),
        1 => Just("L".to_owned()),
        1 => Just("LW".to_owned()),
        1 => (1_u32..=31).prop_map(|d| format!("{d}W")),
        1 => Just("?".to_owned()),
    ]
}

fn month() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => numeric(1, 12),
        1 => prop::sample::select(&["JAN", "feb-APR", "JUL,dec", "MAR-MAY/2"][..]).prop_map(str::to_owned),
    ]
}

fn day_of_week() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => numeric(0, 7),
        1 => (0_u32..=7).prop_map(|d| format!("{d}L")),
        1 => (0_u32..=7, 1_u32..=5).prop_map(|(d, n)| format!("{d}#{n}")),
        1 => prop::sample::select(&["MON-FRI", "sat,sun", "FRI#L", "SUN-TUE", "?", "FRI-SUN"][..]).prop_map(str::to_owned),
        1 => numeric(0, 7).prop_map(|f| format!("+{f}")),
    ]
}

fn expression() -> impl Strategy<Value = String> {
    prop_oneof![
        8 => (numeric(0, 59), numeric(0, 23), day_of_month(), month(), day_of_week())
            .prop_map(|(m, h, dom, mon, dow)| format!("{m} {h} {dom} {mon} {dow}")),
        1 => prop::sample::select(&["@hourly", "@daily", "@weekly", "@monthly", "@yearly", "@annually"][..])
            .prop_map(str::to_owned),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Parsing never panics, whatever the input.
    #[test]
    fn parsing_arbitrary_text_never_panics(text in any::<String>()) {
        let _ = CronExpression::parse(&text);
    }

    /// Text made of the characters cron uses gets further than random text.
    #[test]
    fn parsing_cron_like_text_never_panics(text in "[0-9*/,?#LWl@a-zA-Z+ \t-]{0,300}") {
        let _ = CronExpression::parse(&text);
    }

    /// Anything accepted is accepted again as printed, and the search
    /// terminates (with a run or with none) for every start.
    #[test]
    fn accepted_text_roundtrips_and_searches_terminate(
        text in "[0-9*/,?#LWa-zA-Z@+ -]{0,60}",
        start in start(),
        zone in zone(),
    ) {
        if let Ok(cron) = CronExpression::parse(&text) {
            prop_assert_eq!(CronExpression::parse(&cron.to_string()).unwrap(), cron.clone());
            let _ = cron.next_after(start, &zone);
        }
    }

    /// Every generated expression parses; every run is strictly after the
    /// start, on a whole minute, and due; and no due minute is skipped.
    #[test]
    fn runs_are_due_and_strictly_after_the_start(
        text in expression(),
        start in start(),
        zone in zone(),
    ) {
        let cron = CronExpression::parse(&text).unwrap();
        prop_assert_eq!(CronExpression::parse(&cron.to_string()).unwrap(), cron.clone());
        let mut cursor = start;
        for _ in 0..3 {
            let Some(run) = cron.next_after(cursor, &zone) else {
                break;
            };
            prop_assert!(run > cursor, "{} is not after {}", run, cursor);
            prop_assert_eq!(run.as_secs() % 60, 0);
            prop_assert!(cron.is_due(run, &zone), "{} in {} is not due at {}", text, zone, run);
            // Nothing due in between, when the gap is short enough to scan.
            if run - cursor <= Span::days(3) {
                let mut minute = Timestamp::from_secs(cursor.as_secs().div_euclid(60) * 60 + 60).unwrap();
                while minute < run {
                    prop_assert!(!cron.is_due(minute, &zone), "{} in {}: {} is due before {}", text, zone, minute, run);
                    minute += Span::minutes(1);
                }
            }
            cursor = run;
        }
    }
}

#[test]
fn the_search_is_bounded() {
    let utc: Tz = "UTC".parse().unwrap();
    let began = std::time::Instant::now();
    for text in [
        "0 0 30 2 *",
        "0 0 31 4,6,9,11 *",
        "59 23 31 2,4,6,9,11 +*",
        "0 0 29 2 +MON",
        "0 0 W * *",
    ] {
        if let Ok(cron) = CronExpression::parse(text) {
            let start = Timestamp::from_secs(1_800_000_000).unwrap();
            let _ = cron.next_after(start, &utc);
        }
    }
    assert!(
        began.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
    assert!(CronExpression::parse(&"1,".repeat(MAX_EXPRESSION_LEN)).is_err());
}

/// The search looks 400 years ahead once, not again after every clock change
/// and every time that turns out to be in the past.
#[test]
fn a_time_that_only_falls_into_a_gap_ends_the_search() {
    // The clocks in London go forward at 01:00 on the last Sunday of March,
    // so 01:00 to 01:59 on a fifth Sunday of March never happens.
    let london: Tz = "Europe/London".parse().unwrap();
    let cron = CronExpression::parse("* 1 * 3 0#5").unwrap();
    let start = Timestamp::from_secs(1_800_000_000).unwrap();
    let began = std::time::Instant::now();
    assert_eq!(cron.next_after(start, &london), None);
    assert!(
        began.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
}

/// Starts within three hours of a clock change, in zones that have them.
fn near_a_clock_change() -> impl Strategy<Value = (Tz, Timestamp)> {
    const CHANGES: &[(&str, i64)] = &[
        ("America/New_York", 1_772_953_200),    // 2026-03-08T07:00:00Z
        ("America/New_York", 1_793_512_800),    // 2026-11-01T06:00:00Z
        ("Europe/London", 1_774_746_000),       // 2026-03-29T01:00:00Z
        ("Europe/London", 1_792_890_000),       // 2026-10-25T01:00:00Z
        ("Australia/Lord_Howe", 1_791_127_800), // 2026-10-04T15:30:00Z
        ("Australia/Lord_Howe", 1_775_314_800), // 2026-04-04T15:00:00Z
        ("America/St_Johns", 1_772_953_200),
    ];
    (prop::sample::select(CHANGES), -3 * 3600_i64..3 * 3600).prop_map(|((zone, change), delta)| {
        (
            zone.parse::<Tz>().unwrap(),
            Timestamp::from_secs(change + delta).unwrap(),
        )
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Around clock changes, `next_after` finds exactly the minutes
    /// `is_due` accepts, for wildcard and fixed-time expressions alike.
    #[test]
    fn next_after_and_is_due_agree_across_clock_changes(
        text in expression(),
        (zone, start) in near_a_clock_change(),
    ) {
        let cron = CronExpression::parse(&text).unwrap();
        let end = start + Span::hours(6);
        let mut found = Vec::new();
        let mut cursor = start;
        while let Some(run) = cron.next_after(cursor, &zone) {
            if run >= end {
                break;
            }
            found.push(run);
            cursor = run;
        }
        let mut due = Vec::new();
        let mut tick = Timestamp::from_secs(start.as_secs().div_euclid(60) * 60 + 60).unwrap();
        while tick < end {
            if cron.is_due(tick, &zone) {
                due.push(tick);
            }
            tick += Span::minutes(1);
        }
        prop_assert_eq!(found, due, "{} in {}", text, zone);
    }
}
