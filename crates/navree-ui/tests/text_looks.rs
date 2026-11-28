//! The looks of `Text`: the mono face with nothing behind it, and the medium weight. What a text
//! that asks for neither draws is held beside them, as it was drawn before they existed, and the
//! sheet they live in draws no ground, border or corner for them.

use navree_ui::{Text, TextVariant, Tone, Uses, View, render};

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
        rule.contains("[data-slot=text][data-strong]{font-weight:500}"),
        "{rule}"
    );
    for chip in ["background", "border", "padding", "font-size"] {
        assert!(!rule.contains(chip), "mono text has no {chip}: {rule}");
    }
}
