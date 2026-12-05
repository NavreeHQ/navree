//! Radial (`Radial`): a ring that fills to a percentage, the figure inside it, drawn with no
//! chart script.

use navree_ui::assets;
use navree_ui::{Radial, Size, Tone, Uses, View, render};

#[test]
fn a_radial_is_a_progress_bar_with_its_figure_inside() {
    let radial = Radial::new(86, "Profile complete").tone(Tone::Success);
    let view = View::new("Lead").body(radial.clone());
    let html = render(&radial.into());
    assert!(view.uses().has(Uses::SIDE_PARTS));
    assert!(!view.uses().has(Uses::CHARTS), "no chart runtime");
    assert!(
        html.contains(r#"role="progressbar" aria-label="Profile complete""#),
        "{html}"
    );
    assert!(
        html.contains(r#"aria-valuenow="86""#)
            && html.contains(r#"aria-valuemin="0""#)
            && html.contains(r#"aria-valuemax="100""#),
        "{html}"
    );
    assert!(html.contains(r#"data-tone="success""#), "{html}");
    assert!(html.contains(r#"stroke-dasharray="86 100""#), "{html}");
    assert!(
        html.contains(r#"<span data-slot="radial-value">86%</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<svg viewBox="0 0 36 36" aria-hidden="true">"#),
        "{html}"
    );
}

#[test]
fn a_radial_holds_its_value_between_none_and_all_and_takes_a_size() {
    let full = render(&Radial::new(140, "Paid").size(Size::Lg).into());
    assert!(full.contains(r#"aria-valuenow="100""#), "{full}");
    assert!(full.contains(r#"data-size="lg""#), "{full}");
    let empty = render(&Radial::new(0, "Paid").into());
    assert!(empty.contains("data-empty"), "{empty}");
    assert!(
        !empty.contains("data-tone"),
        "the accent without a tone: {empty}"
    );
}

#[test]
fn the_sheet_draws_the_ring_in_its_tone_on_a_track() {
    let css = String::from_utf8(assets::get("side-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "[data-slot=radial-track]",
        "var(--success-mark,var(--tone-success-dot,var(--success)))",
        "var(--text-radial-size,12px)",
        "rotate(-90deg)",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
