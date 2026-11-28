//! A meter in a card that already has a title: pill ends, a segment of a soft shade of its colour,
//! and no title or "Show table" switch of its own with the table kept for assistive technology.
//! What a meter that asks for none of them draws is held beside them.

use navree_ui::Tone;
use navree_ui::charts::{Ink, Meter, Segment, TableMode};
use navree_ui::render;

fn html(meter: Meter) -> String {
    render(&meter.into())
}

fn phases() -> Meter {
    Meter::new("Node phases")
        .segment(Segment::new("Leased", 5).ink(Ink::tone(Tone::Success)))
        .segment(Segment::new("Ready", 1).ink(Ink::tone(Tone::Success).soft()))
        .segment(Segment::new("Maintenance", 1).ink(Ink::slot(4)))
}

#[test]
fn a_soft_segment_and_its_key_say_so_and_the_others_do_not() {
    let out = html(phases());
    // The soft segment's rect and its key, and the others as they were.
    assert!(
        out.contains(r#"<rect data-slot="seg" x="71.429%" width="14.286%" y="0" height="24" data-tone="success" data-mix="soft"></rect>"#),
        "{out}"
    );
    assert!(
        out.contains(r#"<span data-slot="chart-key" data-key="block" data-tone="success" data-mix="soft" aria-hidden="true"></span>"#),
        "{out}"
    );
    assert!(
        out.contains(r#"<rect data-slot="seg" x="0%" width="71.429%" y="0" height="24" data-tone="success"></rect>"#),
        "{out}"
    );
    // A meter with no soft ink writes none.
    let plain = html(
        Meter::new("Node phases")
            .segment(Segment::new("Leased", 5).ink(Ink::tone(Tone::Success)))
            .segment(Segment::new("Maintenance", 1).ink(Ink::slot(4))),
    );
    assert!(!plain.contains("data-mix"), "{plain}");
}

#[test]
fn the_sheet_draws_a_soft_segment_and_its_key_as_a_mix_with_the_surface() {
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/chart-linear.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    assert!(
        sheet.contains("[data-slot=seg][data-mix=soft]:not([fill]){fill:color-mix(in oklab,var(--c) 50%,var(--surface,var(--ink-0)))}"),
        "the segment"
    );
    assert!(
        sheet.contains("[data-slot=chart-key][data-mix=soft]{background:color-mix(in oklab,var(--c) 50%,var(--surface,var(--ink-0)))}"),
        "the key"
    );
    // A segment with a gradient of its own keeps it: the rule does not reach one with a fill.
    assert!(sheet.contains(":not([fill])"));
}

#[test]
fn pill_ends_and_no_title_or_switch_are_the_meters_own_options() {
    let pill = html(phases().pill().height(12));
    assert!(
        pill.contains(r#"data-slot="seg-bar""#) && pill.contains("data-pill"),
        "{pill}"
    );
    assert!(pill.contains(r#"height="12""#), "{pill}");
    let quiet = html(phases().hide_title().table(TableMode::ScreenReader));
    assert!(
        !quiet.contains("chart-table-switch") && !quiet.contains("Show table"),
        "{quiet}"
    );
    assert!(
        quiet.contains(r#"data-slot="chart-header" data-sr="""#),
        "{quiet}"
    );
    // The table is still there for a reader who cannot see the bar.
    assert!(
        quiet.contains("<table>") && quiet.contains("Maintenance"),
        "{quiet}"
    );
    // Without them the meter keeps its title and its switch.
    let plain = html(phases());
    assert!(plain.contains("Show table"), "{plain}");
    assert!(!plain.contains("data-pill"), "{plain}");
}
