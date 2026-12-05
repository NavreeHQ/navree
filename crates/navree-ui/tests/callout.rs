//! Callout (`Callout`): one thing put forward on a record, in a tint of its tone, with its icon
//! in a filled circle, its words and its buttons.

use navree_ui::assets;
use navree_ui::{Button, Callout, Tone, Uses, View, icons, render};

fn next_step() -> Callout {
    Callout::new("Call Navdeep about the Conestoga offer")
        .kicker("Next best action")
        .body("The offer expires on 12 Dec; he has not replied to two emails.")
        .actions((
            Button::primary("Log call").post("/leads/241/calls"),
            Button::new("Snooze"),
        ))
}

#[test]
fn a_callout_is_a_named_section_in_its_tone_with_its_icon_words_and_buttons() {
    let view = View::new("Lead").body(next_step());
    let html = view.to_html();
    assert!(view.uses().has(Uses::SIDE_PARTS));
    assert!(
        html.contains(r#"<section data-slot="callout" data-tone="orange" aria-label="Call Navdeep about the Conestoga offer"><span data-slot="callout-icon" aria-hidden="true">"#),
        "{html}"
    );
    let kicker = html
        .find(r#"<span data-slot="callout-kicker">Next best action</span>"#)
        .expect("the kicker");
    let title = html
        .find(r#"<p data-slot="callout-title">Call Navdeep about the Conestoga offer</p>"#)
        .expect("the title");
    let body = html
        .find(r#"<p data-slot="callout-body">"#)
        .expect("the body");
    let actions = html
        .find(r#"<div data-slot="callout-actions">"#)
        .expect("the actions");
    assert!(kicker < title && title < body && body < actions, "{html}");
    assert!(html.contains(r#"formaction="/leads/241/calls""#), "{html}");
}

#[test]
fn a_callout_takes_another_tone_and_icon_and_neutral_draws_it_grey() {
    let html = render(
        &Callout::new("Visa lodged")
            .tone(Tone::Success)
            .icon(icons::CHECK)
            .into(),
    );
    assert!(html.contains(r#"data-tone="success""#), "{html}");
    let grey = render(&Callout::new("Nothing due").tone(Tone::Neutral).into());
    assert!(grey.contains(r#"data-tone="gray""#), "{grey}");
    assert!(
        !grey.contains("callout-kicker")
            && !grey.contains("callout-body")
            && !grey.contains("callout-actions"),
        "{grey}"
    );
}

#[test]
fn the_sheet_tints_the_callout_in_its_tone_and_reads_its_sizes_from_the_theme() {
    let css = String::from_utf8(assets::get("side-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--tone-fill,color-mix(in oklab,var(--tone) 22%,transparent))",
        "var(--callout-icon,2rem)",
        "var(--tone-dot,var(--tone))",
        "var(--text-callout-title-size,14px)",
        "@media(max-width:639.98px){",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
