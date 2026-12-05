//! A record's facts (`Meta::copy`, `Meta::hidden`, `Meta::add`, `Meta::person`): a fact with a
//! copy button, one hidden by the reader's role, a link that adds what is missing, and a person.

use navree_ui::assets;
use navree_ui::{Avatar, Meta, Size, Uses, View, icons, render};

#[test]
fn a_fact_can_be_copied_by_a_button_that_only_a_script_shows() {
    let facts = Meta::list([Meta::icon(icons::MAIL, "navdeep.gill@example.com")
        .ltr()
        .copy("navdeep.gill@example.com", "Copy email")]);
    let view = View::new("Lead").body(facts.clone());
    assert!(view.uses().has(Uses::RECORD_PARTS));
    assert!(view.uses().has(Uses::CORE), "the copy runs in the runtime");
    let html = render(&facts);
    assert!(html.contains(r#"<span data-slot="meta-text" dir="ltr"><bdi>navdeep.gill@example.com</bdi></span><button data-slot="meta-copy" type="button" aria-label="Copy email" data-script-only"#), "{html}");
}

#[test]
fn a_fact_hidden_by_the_readers_role_shows_a_lock_and_why() {
    let html = render(&Meta::list([
        Meta::icon(icons::PHONE, "•••••• 059").hidden("Hidden by your role")
    ]));
    assert!(
        html.contains(r#"<span data-slot="meta-hidden"><svg"#),
        "{html}"
    );
    assert!(html.contains("Hidden by your role</span>"), "{html}");
}

#[test]
fn a_missing_fact_is_a_link_that_adds_it() {
    let html = render(&Meta::list([Meta::add(
        "Add email",
        "/leads/241/edit#email",
    )]));
    assert!(
        html.contains(r#"<a data-slot="meta-add" href="/leads/241/edit#email"><svg"#),
        "{html}"
    );
    assert!(html.contains("<bdi>Add email</bdi></a>"), "{html}");
}

#[test]
fn a_person_reads_as_their_role_and_name_with_their_face_hidden() {
    let html = render(&Meta::list([Meta::person(
        Avatar::initials("Imran Qureshi").size(Size::Xs),
        "Imran Qureshi",
    )
    .start("Lead manager")]));
    let key = html
        .find(r#"<span data-slot="meta-key">Lead manager</span>"#)
        .expect("the key");
    let face = html
        .find(r#"<span data-slot="meta-avatar" aria-hidden="true"><span data-slot="avatar""#)
        .expect("the face");
    let name = html.find("<bdi>Imran Qureshi</bdi>").expect("the name");
    assert!(key < face && face < name, "{html}");
}

#[test]
fn a_plain_fact_links_no_record_sheet() {
    let view = View::new("Lead").body(Meta::list([Meta::new("Punjab, India")]));
    assert!(!view.uses().has(Uses::RECORD_PARTS));
}

#[test]
fn the_sheet_draws_the_facts_parts_in_the_themes_colours() {
    let css = String::from_utf8(assets::get("record-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "[data-slot=meta-copy]",
        "var(--record-meta-icon,currentColor)",
        "[data-slot=meta-add]",
        "var(--link,var(--fg))",
        "[data-slot=meta-hidden]",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
