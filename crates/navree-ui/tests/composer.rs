//! The composer: its frame and kinds, a locked kind, a form drawn in its look with the foot's
//! attach, mention, pin, hint and submit, the module and sheet a page links, and the sheet's
//! theme parameters.

use navree_ui::form::FormView;
use navree_ui::{
    Button, Composer, ComposerFoot, ComposerKind, Form, Size, Uses, Validate, View, assets, icons,
    render,
};
use serde::Deserialize;

#[derive(Deserialize, Validate, Form)]
struct NewCall {
    #[form(widget = textarea)]
    #[validate(length(min = 1))]
    summary: String,
    #[validate(skip)]
    outcome: String,
    #[form(widget = switch)]
    #[validate(skip)]
    pinned: bool,
}

fn sheet() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/composer.css"),
    )
    .unwrap()
    .replace("\r\n", "\n")
}

fn form() -> FormView<NewCall> {
    FormView::<NewCall>::new()
        .post("/leads/7/calls")
        .submit("Save call")
        .with_values(vec![("pinned".to_owned(), "on".to_owned())])
}

#[test]
fn the_frame_draws_its_kinds_the_current_one_a_locked_one_and_the_end() {
    let html = render(
        &Composer::new("Add to the activity")
            .kind(ComposerKind::new("Note", icons::NOTEBOOK_PEN, "?add=note").current(true))
            .kind(ComposerKind::new("Call log", icons::PHONE, "?add=call"))
            .kind(ComposerKind::new("Email", icons::MAIL, "?add=email").locked(true))
            .end(
                Button::ghost("Templates")
                    .size(Size::Xs)
                    .icon(icons::FILE_TEXT),
            )
            .form("the form")
            .into(),
    );
    assert!(
        html.starts_with(r#"<section data-slot="composer" aria-label="Add to the activity"><div data-slot="composer-kinds"><a data-slot="composer-kind" href="?add=note" aria-current="true"><svg"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<a data-slot="composer-kind" href="?add=call"><svg"#),
        "{html}"
    );
    // A locked kind links nowhere and shows a lock after its label.
    let locked = &html[html.find(r#"aria-disabled="true""#).unwrap()..];
    assert!(
        html.contains(r#"<a data-slot="composer-kind" role="link" aria-disabled="true"><svg"#),
        "{html}"
    );
    assert!(
        locked.contains(r#"Email<span data-slot="composer-kind-lock"><svg"#),
        "{html}"
    );
    assert!(
        !locked[..locked.find("</a>").unwrap()].contains("href"),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="composer-kinds-end"><button data-slot="button" data-variant="ghost" data-size="xs" type="button">"#),
        "{html}"
    );
    assert!(html.ends_with("</span></div>the form</section>"), "{html}");
}

#[test]
fn a_form_in_the_composers_look_draws_its_text_row_and_foot() {
    let foot = ComposerFoot::new()
        .attach("Attach a file", "?add=call&attach=1")
        .mention("Mention a colleague")
        .pin("pinned", "Pin")
        .hint(vec!["Ctrl", "Enter"], "to save");
    let html = render(&form().composer(foot).into());

    assert!(html.contains(r#"data-ui-form data-composer"#), "{html}");
    // The text first, then the other fields in a row; the pinned switch is not among them.
    let text = html.find(r#"<div data-slot="composer-text">"#).unwrap();
    let row = html.find(r#"<div data-slot="composer-row">"#).unwrap();
    let foot_at = html.find(r#"<div data-slot="composer-foot">"#).unwrap();
    assert!(text < row && row < foot_at, "{html}");
    assert!(html[text..row].contains(r#"name="summary""#), "{html}");
    assert!(html[row..foot_at].contains(r#"name="outcome""#), "{html}");
    assert!(!html[..foot_at].contains(r#"name="pinned""#), "{html}");
    assert!(!html.contains(r#"data-slot="switch""#), "{html}");

    let foot = &html[foot_at..];
    assert!(
        foot.starts_with(r#"<div data-slot="composer-foot"><a data-slot="button" data-icon-only data-variant="ghost" data-size="xs" aria-label="Attach a file" href="?add=call&amp;attach=1">"#),
        "{foot}"
    );
    assert!(
        foot.contains(r#"<span data-script-only><button data-slot="button" data-icon-only data-composer-mention="" data-variant="ghost" data-size="xs" aria-label="Mention a colleague" type="button">"#),
        "{foot}"
    );
    // The switch posts as a checkbox in the pin toggle, on as the value says.
    assert!(
        foot.contains(r#"<label data-slot="toggle" data-composer-pin="" data-size="xs"><input type="checkbox" name="pinned" checked><svg"#),
        "{foot}"
    );
    // A space keeps the hint and the submit button at the end, the hint shown or not.
    assert!(
        foot.contains(r#"</svg>Pin</label><span data-slot="composer-foot-space"></span><span data-script-only>"#),
        "{foot}"
    );
    assert!(
        foot.contains(concat!(
            r#"<span data-script-only><span data-slot="composer-hint" data-hint="keyboard">"#,
            r#"<kbd data-slot="kbd">Ctrl</kbd><span data-slot="composer-hint-sep" aria-hidden="true">+</span>"#,
            r#"<kbd data-slot="kbd">Enter</kbd><span data-slot="composer-hint-text">to save</span></span></span>"#,
        )),
        "{foot}"
    );
    // The submit button ends the foot, small with a check; there is no actions row.
    assert!(
        foot.contains(
            r#"<button data-slot="button" data-variant="primary" data-size="sm" type="submit"><svg"#
        ),
        "{foot}"
    );
    assert!(foot.ends_with("Save call</button></div></form>"), "{foot}");
    assert!(!html.contains(r#"data-slot="form-actions""#), "{html}");
}

#[test]
fn a_composer_foot_takes_the_apps_own_button_or_none_and_draws_no_cancel_link() {
    let own = render(
        &form()
            .cancel("Cancel", "/leads/7")
            .submit_button(Button::primary("Log it").size(Size::Xs))
            .composer(ComposerFoot::new())
            .into(),
    );
    assert!(
        own.contains(r#"data-size="xs" type="submit">Log it</button></div></form>"#),
        "{own}"
    );
    assert!(!own.contains("Cancel"), "{own}");
    // With no pin, the switch is a field of the row as any other.
    assert!(own.contains(r#"data-slot="switch""#), "{own}");
    let none = render(
        &form()
            .without_actions()
            .composer(ComposerFoot::new())
            .into(),
    );
    assert!(
        none.ends_with(
            r#"<div data-slot="composer-foot"><span data-slot="composer-foot-space"></span></div></form>"#
        ),
        "{none}"
    );
    // An unset pin field draws the toggle off.
    let off = render(
        &FormView::<NewCall>::new()
            .composer(ComposerFoot::new().pin("pinned", "Pin"))
            .into(),
    );
    assert!(
        off.contains(r#"<input type="checkbox" name="pinned"><svg"#),
        "{off}"
    );
}

#[test]
fn a_form_without_the_composer_draws_as_it_did() {
    let html = render(&form().into());
    assert!(!html.contains("composer"), "{html}");
    assert!(html.contains(r#"data-slot="form-actions""#), "{html}");
    let page = View::new("Plain").body(form());
    assert!(!page.uses().has(Uses::ACTIVITY));
}

#[test]
fn a_page_with_a_composer_links_the_activity_module_and_its_sheet() {
    let page = View::new("Lead").body(
        Composer::new("Add")
            .kind(ComposerKind::new("Note", icons::NOTEBOOK_PEN, "?add=note").current(true))
            .form(form().composer(ComposerFoot::new().hint(vec!["Ctrl", "Enter"], "to save"))),
    );
    assert!(page.uses().has(Uses::ACTIVITY));
    let html = page.to_html();
    for url in assets::scripts(Uses::ACTIVITY).chain(assets::stylesheets(Uses::ACTIVITY)) {
        assert!(html.contains(url), "{url}: {html}");
    }
}

#[test]
fn the_sheet_reads_every_colour_size_corner_and_kind_of_text_from_the_theme() {
    let css = sheet();
    for needle in [
        "--composer,var(--card,var(--ink-1))",
        "--composer-line,var(--line)",
        "--composer-kind-fg,var(--fg-1)",
        "--composer-kind-icon,var(--fg-3)",
        "--composer-kind-current,var(--accent)",
        "--composer-kind-current-fg,var(--fg)",
        "--composer-kind-locked-fg,var(--fg-3)",
        "--radius-composer,var(--radius-card,var(--radius-lg))",
        "--composer-kind-h,36px",
        "--composer-kind-px,8px",
        "--composer-text-min-h,64px",
        "--composer-pad-y,10px",
        "--composer-pad-x,12px",
        "--composer-foot-gap,8px",
        "--text-composer-kind-size,13px",
        "--text-composer-kind-weight,600",
        "--text-composer-kind-line,18px",
        "--shadow-card,var(--shadow-raised)",
    ] {
        assert!(css.contains(needle), "missing `{needle}` in composer.css");
    }
}
