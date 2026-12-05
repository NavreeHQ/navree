//! Posting buttons (`Button::post`): any button posts through the page's one post form and
//! keeps its look, a disabled one posts nothing, and a page draws the post form once.

use navree_ui::{Button, ButtonVariant, Size, View, icons, render};

#[test]
fn a_posting_button_is_a_submit_button_naming_the_post_form_and_keeps_its_look() {
    let html = render(
        &Button::primary("Mark done")
            .size(Size::Sm)
            .icon(icons::CHECK)
            .post("/leads/241/tasks/7/done")
            .into(),
    );
    assert!(
        html.starts_with(concat!(
            r#"<button data-slot="button" data-variant="primary" data-size="sm" type="submit" "#,
            r#"form="ui-post" formaction="/leads/241/tasks/7/done" formmethod="post""#
        )),
        "{html}"
    );
    assert!(html.contains(r#"data-slot="icon""#), "{html}");
    assert!(html.ends_with("Mark done</button>"), "{html}");
    assert!(!html.contains("href"), "{html}");
}

#[test]
fn posting_drops_a_link_and_a_later_link_drops_the_post() {
    let posts = render(
        &Button::new("Send receipt")
            .href("/payments/9/receipt")
            .post("/payments/9/receipt")
            .into(),
    );
    assert!(posts.starts_with("<button "), "{posts}");
    assert!(posts.contains(r#"formmethod="post""#), "{posts}");

    let links = render(
        &Button::new("Open")
            .post("/payments/9/receipt")
            .href("/payments/9")
            .into(),
    );
    assert!(
        links.starts_with(r#"<a data-slot="button" href="/payments/9">"#),
        "{links}"
    );
    assert!(!links.contains("formaction"), "{links}");
}

#[test]
fn a_disabled_posting_button_posts_nothing_and_a_bad_action_is_dropped() {
    let disabled = render(
        &Button::new("Send payment link")
            .post("/payments/9/link")
            .disabled(true)
            .into(),
    );
    assert!(disabled.contains(r#"type="submit" disabled"#), "{disabled}");
    assert!(!disabled.contains("formaction"), "{disabled}");
    assert!(!disabled.contains("ui-post"), "{disabled}");

    let bad = render(&Button::new("Go").post("javascript:alert(1)").into());
    assert!(bad.contains(r##"formaction="#""##), "{bad}");
}

#[test]
fn a_page_with_posting_buttons_draws_one_post_form() {
    let html = View::new("Lead")
        .body((
            Button::new("Record walk-in").post("/leads/241/walk-ins"),
            Button::new("Mark done")
                .variant(ButtonVariant::Link)
                .post("/leads/241/tasks/7/done"),
        ))
        .to_html();
    assert_eq!(html.matches(r#"<form id="ui-post""#).count(), 1, "{html}");
    assert_eq!(html.matches(r#"form="ui-post""#).count(), 2, "{html}");
}
