//! A labelled line: its label and quieter words, its name for assistive technology, the sheet
//! it links, and that the plain lines draw as they did.

use navree_ui::{Separator, Uses, View, render};

#[test]
fn a_labelled_line_writes_its_label_and_meta_and_is_named_by_both() {
    assert_eq!(
        render(&Separator::labelled("Pinned").meta("1").into()),
        concat!(
            r#"<div data-slot="separator" data-variant="label" role="separator" aria-label="Pinned, 1">"#,
            r#"<span data-slot="separator-label">Pinned <span data-slot="separator-meta">· 1</span></span></div>"#,
        )
    );
    assert_eq!(
        render(&Separator::labelled("Earlier").into()),
        r#"<div data-slot="separator" data-variant="label" role="separator" aria-label="Earlier"><span data-slot="separator-label">Earlier</span></div>"#
    );
    let html = render(&Separator::labelled("<Today>").meta("A & B").into());
    assert!(
        html.contains(r#"aria-label="&lt;Today&gt;, A &amp; B""#),
        "{html}"
    );
}

#[test]
fn the_plain_lines_are_unchanged_and_ignore_meta() {
    assert_eq!(
        render(&Separator::horizontal().meta("ignored").into()),
        r#"<hr data-slot="separator">"#
    );
    assert_eq!(
        render(&Separator::vertical().into()),
        r#"<div data-slot="separator" role="separator" aria-orientation="vertical"></div>"#
    );
    let plain = View::new("Plain").body(Separator::horizontal());
    assert!(!plain.uses().has(Uses::ACTIVITY_CARDS));
}

#[test]
fn a_labelled_line_links_the_activity_sheet_which_reads_the_theme() {
    let page = View::new("Lead").body(Separator::labelled("Today"));
    assert!(page.uses().has(Uses::ACTIVITY_CARDS));
    let css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/activity-cards.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=separator][data-variant=label]",
        "--divider-gap,8px",
        "--divider-fg,var(--fg-2)",
        "--divider-line,var(--line)",
        "--text-divider-size,12px",
        "--text-divider-weight,700",
        "--text-divider-line,16px",
    ] {
        assert!(css.contains(needle), "missing `{needle}`");
    }
}
