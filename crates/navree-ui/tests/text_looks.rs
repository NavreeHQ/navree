//! The looks of `Text`: the mono face with nothing behind it, and the medium weight. What a text
//! that asks for neither draws is held beside them, as it was drawn before they existed, and the
//! sheet they live in draws no ground, border or corner for them.

use navree_ui::{Text, TextStep, TextVariant, Tone, Uses, View, render};

fn html(text: Text) -> String {
    render(&text.into())
}

fn uses(text: Text) -> Uses {
    View::new("x").body(text).uses()
}

#[test]
fn a_text_that_asks_for_neither_look_is_drawn_as_before_and_links_no_sheet() {
    for (text, markup) in [
        (Text::new("Seats"), r#"<p data-slot="text">Seats</p>"#),
        (
            Text::muted("Seats"),
            r#"<p data-slot="text" data-variant="muted">Seats</p>"#,
        ),
        (
            Text::new("Seats").inline(),
            r#"<span data-slot="text">Seats</span>"#,
        ),
        (
            Text::new("Seats").variant(TextVariant::Code).inline(),
            r#"<span data-slot="text" data-variant="code">Seats</span>"#,
        ),
        (
            Text::new("Seats").inline().tone(Tone::Danger),
            r#"<span data-slot="text" data-tone="danger">Seats</span>"#,
        ),
        (
            Text::code("Seats"),
            r#"<code data-slot="code">Seats</code>"#,
        ),
    ] {
        assert_eq!(html(text.clone()), markup);
        assert!(!uses(text).has(Uses::LOOKS), "{markup}");
    }
}

#[test]
fn mono_text_is_a_flag_of_the_text_and_links_the_looks_sheet() {
    let id = Text::new("lease_01HZ").inline().mono();
    assert_eq!(
        html(id.clone()),
        r#"<span data-slot="text" data-mono>lease_01HZ</span>"#
    );
    assert!(uses(id).has(Uses::LOOKS));
    // It composes with every other option and the markup reads in the order they were given.
    assert_eq!(
        html(
            Text::muted("₹1,416")
                .inline()
                .mono()
                .strong()
                .tone(Tone::Success)
        ),
        r#"<span data-slot="text" data-variant="muted" data-mono data-strong data-tone="success">₹1,416</span>"#
    );
    // A paragraph can be mono too: the tag is the text's own.
    assert_eq!(
        html(Text::new("lease_01HZ").mono()),
        r#"<p data-slot="text" data-mono>lease_01HZ</p>"#
    );
}

#[test]
fn strong_text_is_a_flag_of_the_text_and_links_the_looks_sheet() {
    let name = Text::new("Hyderabad 1").inline().strong();
    assert_eq!(
        html(name.clone()),
        r#"<span data-slot="text" data-strong>Hyderabad 1</span>"#
    );
    assert!(uses(name).has(Uses::LOOKS));
}

/// The rules the flags read: the face and the weight, and nothing that makes a chip.
#[test]
fn the_sheet_gives_mono_text_a_face_and_no_ground() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css");
    let sheet = std::fs::read_to_string(path)
        .expect("the looks sheet")
        .replace("\r\n", "\n");
    let rule = sheet
        .lines()
        .find(|line| line.starts_with("[data-slot=text][data-mono]{"))
        .expect("the rule of the text's flags");
    assert!(
        rule.starts_with("[data-slot=text][data-mono]{font-family:var(--font-mono)}"),
        "{rule}"
    );
    assert!(
        rule.contains("[data-slot=text][data-strong]{font-weight:var(--text-strong-weight,500)}"),
        "{rule}"
    );
    for chip in ["background", "border", "padding", "font-size"] {
        assert!(!rule.contains(chip), "mono text has no {chip}: {rule}");
    }
}

#[test]
fn a_text_set_in_a_step_names_it_and_links_the_looks_sheet() {
    for (step, name) in [
        (TextStep::Body, "body"),
        (TextStep::Label, "label"),
        (TextStep::Small, "small"),
        (TextStep::Caption, "caption"),
        (TextStep::CardTitle, "card-title"),
        (TextStep::ItemTitle, "item-title"),
        (TextStep::ItemDescription, "item-description"),
    ] {
        let text = Text::new("Seats").step(step);
        assert_eq!(
            html(text.clone()),
            format!(r#"<p data-slot="text" data-step="{name}">Seats</p>"#)
        );
        assert!(uses(text).has(Uses::LOOKS), "{name}");
    }
    // It keeps its look and composes with the other options.
    assert_eq!(
        html(
            Text::muted("No notes yet")
                .inline()
                .step(TextStep::Caption)
                .strong()
        ),
        r#"<span data-slot="text" data-variant="muted" data-step="caption" data-strong>No notes yet</span>"#
    );
}

#[test]
fn each_step_reads_the_themes_type_with_the_toolkits_own_behind_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css");
    let sheet = std::fs::read_to_string(path)
        .expect("the looks sheet")
        .replace("\r\n", "\n");
    for rule in [
        "[data-slot=text][data-step=body]{font-size:var(--text-body-size,14px);font-weight:var(--text-body-weight,400);line-height:var(--text-body-line,1.5);",
        "[data-slot=text][data-step=label]{font-size:var(--text-label-size,13px);font-weight:var(--text-label-weight,500);line-height:var(--text-label-line,1.25);",
        "[data-slot=text][data-step=small]{font-size:var(--text-small-size,13px);",
        "[data-slot=text][data-step=caption]{font-size:var(--text-caption-size,12px);font-weight:var(--text-caption-weight);line-height:var(--text-caption-line,1.33);",
        "[data-slot=text][data-step=card-title]{font-size:var(--text-card-title-size,14px);font-weight:var(--text-card-title-weight,600);",
        "[data-slot=text][data-step=item-title]{font-size:var(--text-item-title-size);font-weight:var(--text-item-title-weight,500);",
        "[data-slot=text][data-step=item-description]{font-size:var(--text-item-description-size,13px);",
    ] {
        assert!(sheet.contains(rule), "{rule}");
    }
    // The steps come before strong text's weight, so strong keeps its weight over a step's.
    let step = sheet.find("[data-slot=text][data-step=body]").unwrap();
    let strong = sheet.find("[data-slot=text][data-strong]{").unwrap();
    assert!(step < strong);
}
