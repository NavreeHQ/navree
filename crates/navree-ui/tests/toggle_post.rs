//! Posting toggle buttons (`ToggleButton::post`): a button that posts through the page's one
//! post form, its CSRF field, the pressed state, and that pages without one are unchanged.

use http::HeaderMap;
use navree_ui::{Button, Shell, Size, ToggleButton, Uses, View, el, icons, render};

/// A session-shaped token (40 base62 characters): only such a token is masked on the page.
const SESSION_TOKEN: &str = "0123456789abcdefghijABCDEFGHIJ0123456789";

#[test]
fn toggle_button_is_a_ghost_submit_button_naming_the_post_form() {
    let html = render(
        &ToggleButton::post("/contacts/42/star", true)
            .icon(icons::STAR)
            .label("Starred")
            .size(Size::Sm)
            .into(),
    );
    assert!(
        html.starts_with(
            r#"<button data-slot="button" data-variant="ghost" data-size="sm" data-toggle type="submit" form="ui-post" formaction="/contacts/42/star" formmethod="post" aria-pressed="true""#
        ),
        "{html}"
    );
    assert!(html.contains(r#"data-slot="icon""#), "{html}");
    assert!(html.ends_with("Starred</button>"), "{html}");
    assert!(!html.contains("<form"), "{html}");

    let unpressed = render(
        &ToggleButton::post("/contacts/42/star", false)
            .label("Star")
            .into(),
    );
    assert!(unpressed.contains(r#"aria-pressed="false""#), "{unpressed}");
    assert!(!unpressed.contains("data-size"), "{unpressed}");
}

#[test]
fn the_page_draws_one_post_form_with_the_masked_token() {
    let html = View::new("Contact")
        .csrf(SESSION_TOKEN)
        .body((
            ToggleButton::post("/contacts/42/pin", true)
                .icon(icons::PIN)
                .label("Pinned"),
            ToggleButton::post("/contacts/42/star", false).label("Star"),
        ))
        .to_html();
    assert_eq!(html.matches(r#"<form id="ui-post""#).count(), 1, "{html}");
    assert_eq!(html.matches(r#"name="_csrf""#).count(), 1, "{html}");
    assert!(
        !html.contains(SESSION_TOKEN),
        "a session token is masked: {html}"
    );

    // An app shell request with an XSRF cookie gives the page's post form its token.
    let mut headers = HeaderMap::new();
    headers.insert(
        "cookie",
        format!("XSRF-TOKEN={SESSION_TOKEN}").parse().unwrap(),
    );
    let shell_html = Shell::new("Kesar")
        .for_request("/contacts/42", &headers)
        .page("Ananya Sharma")
        .actions(
            ToggleButton::post("/contacts/42/star", false)
                .icon(icons::STAR)
                .label("Star"),
        )
        .to_view()
        .to_html();
    let form_at = shell_html
        .find(r#"<form id="ui-post""#)
        .expect("the post form");
    let form = &shell_html[form_at..];
    let form = &form[..form.find("</form>").unwrap()];
    assert!(
        form.contains(r#"<input type="hidden" name="_csrf" value=""#),
        "{form}"
    );
    assert!(shell_html.contains(r#"form="ui-post" formaction="/contacts/42/star""#));
}

#[test]
fn a_toggle_inside_another_form_does_not_nest_forms() {
    let html = View::new("Edit contact")
        .body(
            el("form")
                .attr("method", "post")
                .attr("action", "/contacts/42")
                .child(ToggleButton::post("/contacts/42/star", true).label("Starred")),
        )
        .to_html();
    let inside = &html[html.find("<form").unwrap()..];
    let inside = &inside[..inside.find("</form>").unwrap()];
    assert_eq!(inside.matches("<form").count(), 1, "{html}");
    assert!(inside.contains(r#"form="ui-post""#), "{html}");
}

#[test]
fn toggle_button_sanitizes_its_action_and_disabled_posts_nothing() {
    let bad = render(
        &ToggleButton::post("javascript:alert(1)", false)
            .label("Pin")
            .into(),
    );
    assert!(bad.contains(r##"formaction="#""##), "{bad}");

    let disabled = render(
        &ToggleButton::post("/contacts/42/pin", false)
            .label("Pin")
            .disabled(true)
            .into(),
    );
    assert!(disabled.contains(" disabled"), "{disabled}");
    assert!(!disabled.contains("formaction"), "{disabled}");
}

#[test]
fn pages_without_a_toggle_render_unchanged() {
    let plain = View::new("Plain").body(Button::ghost("Edit"));
    assert!(!plain.uses().has(Uses::LOOKS));
    assert!(!plain.uses().has(Uses::CORE));
    let html = plain.to_html();
    assert!(!html.contains("data-toggle"), "{html}");
    assert!(!html.contains(r#"<form id="ui-post""#), "{html}");
}
