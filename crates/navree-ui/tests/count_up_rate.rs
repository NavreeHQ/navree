//! A figure that counts on at a steady rate from the value the page was written with: its markup,
//! that a figure that asks for none is the markup it was, and that a stat holds one.

use navree_ui::charts::{CountUp, Motion};
use navree_ui::{Node, Stat, Uses, measure, render};

#[test]
fn a_figure_with_a_rate_carries_it_and_its_places_and_still_reads_as_written() {
    let html = render(
        &CountUp::new(4820, "$4,820.00")
            .per_second(0.0123)
            .places(2)
            .into(),
    );
    assert!(html.contains(r#"data-to="4820""#), "{html}");
    assert!(html.contains(r#"data-rate="0.0123""#), "{html}");
    assert!(html.contains(r#"data-places="2""#), "{html}");
    // What a reader with no script, or who asks for less motion, sees: the value as written.
    assert!(html.ends_with(">$4,820.00</span>"), "{html}");
    let uses = measure(&Node::from(CountUp::new(4820, "$4,820.00").per_second(1.0))).uses;
    assert!(uses.has(Uses::COUNT_UP));
}

#[test]
fn a_figure_with_no_rate_is_the_markup_it_was() {
    let plain = render(&CountUp::new(87, "87").into());
    assert!(
        !plain.contains("data-rate") && !plain.contains("data-places"),
        "{plain}"
    );
    // A rate that is no rate is none, and the places mean nothing without one.
    for rate in [0.0, f64::NAN, f64::INFINITY] {
        let html = render(&CountUp::new(87, "87").per_second(rate).places(2).into());
        assert_eq!(html, plain, "{rate}");
    }
    assert_eq!(render(&CountUp::new(87, "87").places(2).into()), plain);
}

#[test]
fn a_figure_with_motion_off_is_the_number_alone() {
    let html = render(
        &CountUp::new(4820, "$4,820.00")
            .per_second(0.0123)
            .motion(Motion::none())
            .into(),
    );
    assert_eq!(html, r#"<span data-slot="count-up">$4,820.00</span>"#);
}

#[test]
fn a_rate_is_written_to_six_places_and_places_stop_at_six() {
    let html = render(
        &CountUp::new(1, "1")
            .per_second(0.1234567891)
            .places(9)
            .into(),
    );
    assert!(html.contains(r#"data-rate="0.123457""#), "{html}");
    assert!(html.contains(r#"data-places="6""#), "{html}");
    let negative = render(&CountUp::new(100, "100").per_second(-2.5).into());
    assert!(negative.contains(r#"data-rate="-2.5""#), "{negative}");
}

#[test]
fn a_stat_holds_one_as_its_figure() {
    let html = render(
        &Stat::new(
            "Balance",
            CountUp::new(4820, "$4,820.00").per_second(0.0123).places(2),
        )
        .into(),
    );
    assert!(
        html.contains(r#"<span data-slot="stat-value"><span data-slot="count-up""#),
        "{html}"
    );
    assert!(html.contains("$4,820.00"), "{html}");
}
