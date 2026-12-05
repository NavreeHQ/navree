//! A card's count (`Card::count`): how much of it is filled in, beside its action in its header.

use navree_ui::{Button, ButtonVariant, Card, Size, icons, render};

#[test]
fn the_count_stands_before_the_action_in_the_cards_header() {
    let html = render(
        &Card::titled("Personal details")
            .count("9 of 10")
            .action(
                Button::icon_only(icons::PENCIL, "Edit personal details")
                    .variant(ButtonVariant::Ghost)
                    .size(Size::Xs),
            )
            .into(),
    );
    assert!(
        html.contains(
            r#"<div data-slot="card-action"><span data-slot="card-count">9 of 10</span><button"#
        ),
        "{html}"
    );
}

#[test]
fn a_count_alone_still_draws_the_header() {
    let html = render(&Card::new().count("Editing").body("Form").into());
    assert!(html.contains(r#"<div data-slot="card-header"><div data-slot="card-action"><span data-slot="card-count">Editing</span></div></div>"#), "{html}");
}

#[test]
fn a_card_with_no_count_is_drawn_as_it_was() {
    let html = render(&Card::titled("Tags").action(Button::new("Add")).into());
    assert!(!html.contains("card-count"), "{html}");
}

#[test]
fn the_toolkits_sheet_sets_the_count_in_the_caption_step() {
    let css =
        String::from_utf8(navree_ui::assets::get("navree-ui").unwrap().bytes.to_vec()).unwrap();
    assert!(css.contains("[data-slot=card-count]{"), "the count's rule");
    assert!(css.contains("var(--text-caption-size,12px)"));
}
