//! TagChips (`TagChips`): a record's tags tinted in their tones, and a chip that opens a form to
//! add one with no script.

use navree_ui::assets;
use navree_ui::{Button, TagChips, Tone, Uses, View, render};

#[test]
fn tags_are_a_named_list_of_chips_in_their_tones() {
    let tags = TagChips::new("Tags")
        .tag("IELTS 7+", Tone::named("blue"))
        .tag("Scholarship", Tone::named("pink"))
        .tag("Walk-in", Tone::Neutral);
    let view = View::new("Lead").body(tags.clone());
    let html = render(&tags.into());
    assert!(view.uses().has(Uses::SIDE_PARTS));
    assert!(!view.uses().has(Uses::CORE), "no script");
    assert!(html.starts_with(r#"<ul data-slot="tag-chips" aria-label="Tags"><li><span data-slot="tag-chip" data-tone="blue">IELTS 7+</span></li>"#), "{html}");
    assert!(
        html.contains(r#"<span data-slot="tag-chip" data-tone="gray">Walk-in</span>"#),
        "{html}"
    );
    assert!(!html.contains("details"), "{html}");
}

#[test]
fn the_add_chip_opens_its_form_under_the_chips_in_a_details_element() {
    let html = render(
        &TagChips::new("Tags")
            .tag("IELTS 7+", Tone::named("blue"))
            .add("Add tag", Button::primary("Add").submit())
            .into(),
    );
    assert!(
        html.contains(r#"<li data-slot="tag-chips-more"><details data-slot="tag-chips-add"><summary data-slot="tag-chip" data-tone="blue" data-add>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"Add tag</summary><div data-slot="tag-chips-form"><button"#),
        "{html}"
    );
}

#[test]
fn the_sheet_tints_each_tag_and_reads_its_height_and_corner_from_the_theme() {
    let css = String::from_utf8(assets::get("side-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--tag-h,1.25rem)",
        "var(--radius-tag,var(--radius-badge,var(--radius)))",
        "var(--tone-fg,var(--tone-ink,var(--tone)))",
        "var(--text-tag-size,var(--text-badge-size,12px))",
    ] {
        assert!(css.contains(read), "{read}");
    }
}

#[test]
fn a_tag_sits_on_the_middle_of_the_line_it_is_set_in() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/side-parts.css");
    let css = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let rule = css
        .lines()
        .find(|line| line.starts_with("[data-slot=tag-chip]{"))
        .expect("the tag chip's rule");
    assert!(rule.contains("vertical-align:middle"), "{rule}");
}
