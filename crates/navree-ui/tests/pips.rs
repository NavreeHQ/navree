//! Pips (`Pips`): marks lit out of a few, the count in words, a link on the marks and a node
//! after the count, from the record parts' sheet.

use navree_ui::assets;
use navree_ui::{Button, ButtonVariant, Pips, Uses, View, icons, render};

fn sheet() -> String {
    String::from_utf8(
        assets::get("record-parts")
            .expect("the record parts sheet")
            .bytes
            .to_vec(),
    )
    .expect("a stylesheet is text")
}

#[test]
fn pips_light_as_many_marks_as_they_are_given_and_say_the_count_in_words() {
    let pips = Pips::new(3, 5, "3 of 5");
    let html = render(&pips.clone().into());
    assert!(
        html.starts_with(
            r#"<div data-slot="pips"><span data-slot="pips-meter" aria-hidden="true">"#
        ),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"<svg data-slot="icon""#).count(),
        5,
        "{html}"
    );
    assert_eq!(html.matches(" data-lit>").count(), 3, "{html}");
    assert!(
        html.contains(r#"<span data-slot="pips-count">3 of 5</span>"#),
        "{html}"
    );
    let view = View::new("Lead").body(pips);
    assert!(view.uses().has(Uses::RECORD_PARTS));
    assert!(!view.uses().has(Uses::CORE), "no script");
}

#[test]
fn linked_pips_are_named_by_their_count_which_a_screen_reader_hears_once() {
    let html = render(
        &Pips::new(2, 3, "2 of 3 walk-ins")
            .icon(icons::STAR)
            .href("/leads/241/walk-ins")
            .end(Button::new("Record walk-in").variant(ButtonVariant::Link))
            .into(),
    );
    assert!(
        html.contains(
            r#"<a data-slot="pips-meter" href="/leads/241/walk-ins" aria-label="2 of 3 walk-ins">"#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="pips-count" aria-hidden="true">2 of 3 walk-ins</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="pips-end"><button"#),
        "{html}"
    );
    assert!(!html.contains("pips-meter\" aria-hidden"), "{html}");
}

#[test]
fn no_more_than_twelve_marks_are_drawn_and_none_lit_past_the_last() {
    let html = render(&Pips::new(40, 40, "40").into());
    assert_eq!(html.matches(r#"<svg data-slot="icon""#).count(), 12);
    let none = render(&Pips::new(0, 4, "None yet").into());
    assert!(!none.contains("data-lit"), "{none}");
}

#[test]
fn the_sheet_reads_the_pips_size_and_colours_from_the_theme() {
    let css = sheet();
    for read in [
        "var(--pip,14px)",
        "var(--pip-empty,var(--fg-3))",
        "var(--pip-lit,var(--tone-orange-dot,",
        "[data-slot=pips-count]",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
