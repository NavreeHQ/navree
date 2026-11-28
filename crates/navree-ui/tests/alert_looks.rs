//! The looks of `Alert`: the info tone, no icon, a tint of the tone and the title and the words on
//! one line. What an alert that asks for none of them draws is held beside them, as it was drawn
//! before they existed.

use navree_ui::{Alert, AlertTone, Button, Uses, View, icons, render};

fn html(alert: Alert) -> String {
    render(&alert.into())
}

fn uses(alert: Alert) -> Uses {
    View::new("x").body(alert).uses()
}

#[test]
fn an_alert_that_asks_for_none_of_the_looks_is_drawn_as_before_and_links_no_sheet() {
    for (tone, role, data_tone) in [
        (AlertTone::Neutral, "status", ""),
        (AlertTone::Success, "status", r#" data-tone="success""#),
        (AlertTone::Warning, "alert", r#" data-tone="warning""#),
        (AlertTone::Danger, "alert", r#" data-tone="danger""#),
    ] {
        let alert = Alert::new(tone).title("Saved").body("Nothing else to do.");
        let out = html(alert.clone());
        assert!(
            out.starts_with(&format!(
                r#"<div data-slot="alert" role="{role}"{data_tone}><svg"#
            )),
            "{out}"
        );
        assert!(out.ends_with(r#"<div data-slot="alert-title">Saved</div><div data-slot="alert-description">Nothing else to do.</div></div>"#), "{out}");
        assert!(!uses(alert).has(Uses::LOOKS), "{out}");
    }
}

#[test]
fn an_info_alert_is_a_status_in_the_info_tone_with_the_info_icon() {
    let alert = Alert::new(AlertTone::Info).title("Cards are charged at the end of the month");
    let out = html(alert.clone());
    assert!(
        out.starts_with(r#"<div data-slot="alert" role="status" data-tone="info"><svg"#),
        "{out}"
    );
    assert!(uses(alert).has(Uses::LOOKS));
    // The neutral alert keeps its icon and its colours.
    let neutral = html(Alert::new(AlertTone::Neutral).title("Cards"));
    assert!(!neutral.contains("data-tone"), "{neutral}");
}

#[test]
fn an_alert_with_no_icon_writes_none_and_says_so() {
    let alert = Alert::new(AlertTone::Danger)
        .without_icon()
        .title("Blocked");
    let out = html(alert.clone());
    assert_eq!(
        out,
        r#"<div data-slot="alert" role="alert" data-tone="danger" data-no-icon><div data-slot="alert-title">Blocked</div></div>"#
    );
    assert!(uses(alert).has(Uses::LOOKS));
    // An icon given after is an icon: the last word is the app's.
    let back = html(
        Alert::new(AlertTone::Danger)
            .without_icon()
            .icon(icons::INFO)
            .title("Blocked"),
    );
    assert!(back.contains("<svg"), "{back}");
}

#[test]
fn a_tinted_alert_names_its_look_and_keeps_its_tone() {
    for (tone, name) in [
        (AlertTone::Neutral, ""),
        (AlertTone::Info, "info"),
        (AlertTone::Success, "success"),
        (AlertTone::Warning, "warning"),
        (AlertTone::Danger, "danger"),
    ] {
        let alert = Alert::new(tone).tinted().title("You keep it");
        let out = html(alert.clone());
        assert!(out.contains(r#" data-variant="tinted""#), "{name}: {out}");
        assert_eq!(
            out.contains(&format!(r#"data-tone="{name}""#)),
            !name.is_empty(),
            "{out}"
        );
        assert!(uses(alert).has(Uses::LOOKS), "{name}");
    }
}

#[test]
fn an_inline_alert_keeps_its_parts_in_their_order_and_names_its_layout() {
    let alert = Alert::new(AlertTone::Warning)
        .inline()
        .title("Two nodes are down.")
        .body("Rentals on them are paused.")
        .actions(Button::new("Open").href("/nodes"));
    let out = html(alert.clone());
    assert!(out.contains(" data-inline"), "{out}");
    let at = |text: &str| out.find(text).unwrap_or_else(|| panic!("{text}: {out}"));
    assert!(
        at(r#"data-slot="alert-title""#) < at(r#"data-slot="alert-description""#)
            && at(r#"data-slot="alert-description""#) < at(r#"data-slot="alert-actions""#),
        "{out}"
    );
    assert!(uses(alert).has(Uses::LOOKS));
}

/// The rules of each look are keyed on what the alert says, and the tint is the pair a tone's
/// badge draws, the tone toward the text on a thin tint of itself, which every theme is checked
/// for.
#[test]
fn the_sheet_draws_the_tint_as_a_badge_draws_its_tone() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css");
    let sheet = std::fs::read_to_string(path)
        .expect("the looks sheet")
        .replace("\r\n", "\n");
    let tinted = sheet
        .split("[data-slot=alert][data-variant=tinted]{")
        .nth(1)
        .expect("the tinted rule")
        .split("\n}")
        .next()
        .expect("its end");
    assert!(
        tinted.contains("background:color-mix(in srgb,var(--tone) 13%,var(--ink-1))"),
        "{tinted}"
    );
    assert!(
        tinted.contains("color:color-mix(in oklab,var(--tone) 78%,var(--fg))"),
        "{tinted}"
    );
    for tone in ["success", "amber", "danger", "info"] {
        assert!(tinted.contains(&format!("--tone:var(--{tone})")), "{tone}");
    }
}
