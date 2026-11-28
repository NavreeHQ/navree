//! A form drawn as one line, and the marketing feature and call-to-action blocks on the inverse
//! surface. Each is a flag; a block or form that does not ask for it is the markup it was.

use navree_ui::form::FormView;
use navree_ui::marketing::{CtaBand, Feature};
use navree_ui::{Form, Node, Validate, View, render};
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate, Form)]
struct Subscribe {
    /// Email
    #[validate(email)]
    #[form(widget = email)]
    email: String,
    /// Name
    #[validate(skip)]
    #[serde(default)]
    name: String,
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

fn page(body: Node) -> String {
    View::new("x").body(body).to_html()
}

#[test]
fn an_inline_form_marks_its_form_and_links_the_looks_sheet() {
    let plain = render(&FormView::<Subscribe>::new().submit("Subscribe").into());
    let inline = render(
        &FormView::<Subscribe>::new()
            .submit("Subscribe")
            .inline()
            .into(),
    );
    assert!(!plain.contains("data-inline"), "{plain}");
    assert!(inline.contains(r#" data-inline"#), "{inline}");
    assert_eq!(inline.replace(" data-inline", ""), plain);
    assert!(!page(FormView::<Subscribe>::new().into()).contains("/looks-"));
    assert!(page(FormView::<Subscribe>::new().inline().into()).contains("/looks-"));
}

#[test]
fn the_sheet_lays_an_inline_forms_fields_and_buttons_in_a_row() {
    let sheet = source("styles/39-looks.css");
    for rule in [
        "[data-slot=form][data-inline]{display:flex;flex-direction:row;flex-wrap:wrap;align-items:flex-end;gap:.75rem;",
        "& > :is([data-slot=form-grid],[data-slot=form-stack]){display:contents}",
        "& [data-slot=field]{flex:1 1 9rem;min-width:0}",
        "& > [data-slot=form-actions]{display:flex;gap:.5rem;flex:none}",
    ] {
        assert!(sheet.contains(rule), "{rule}");
    }
}

#[test]
fn a_feature_and_a_band_can_be_on_the_inverse_surface_and_are_the_markup_they_were_otherwise() {
    let feature = |inverse: bool| {
        let feature = Feature::new("Fast", "Pages in a blink.");
        render(&(if inverse { feature.inverse() } else { feature }).into())
    };
    assert!(!feature(false).contains("data-inverse"));
    assert_eq!(feature(true).replace(" data-inverse", ""), feature(false));
    assert!(feature(true).starts_with(r#"<li data-slot="feature" data-inverse>"#));

    let band = |inverse: bool| {
        let band = CtaBand::new("cta", "Start today.").lead("It takes a minute.");
        render(&(if inverse { band.inverse() } else { band }).into())
    };
    assert!(!band(false).contains("data-inverse"));
    assert_eq!(band(true).replace(" data-inverse", ""), band(false));
    assert!(
        band(true).contains(r#"<div data-slot="cta-band-panel" data-inverse"#),
        "{}",
        band(true)
    );
}

#[test]
fn the_marketing_sheet_paints_both_with_tokens_the_inverse_surface_flips() {
    let sheet = source("styles/extra/marketing.css");
    // The tile and the panel read the surface's tokens on their own element, so a flag is all
    // that the inverse surface needs of them.
    assert!(sheet.contains("[data-slot=feature]{display:flex;flex-direction:column;gap:.625rem;min-width:0;padding:1.5rem;border:1px solid var(--line);border-radius:var(--radius-lg);background:var(--ink-1)"));
    assert!(sheet.contains("border:1px solid var(--line-2);border-radius:calc(var(--radius-lg) + .375rem);background:var(--ink-1);text-align:center}"));
}
