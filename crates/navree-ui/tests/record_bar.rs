//! The top bar's end on a record page (`Presence`, `RecordPager`, `AppPage::presence`,
//! `AppPage::pager`): who else is viewing, the record's place in its list with the keys that
//! move through it, and thin lines between them.

use navree_ui::assets;
use navree_ui::{
    Avatar, NavGroup, NavItem, Presence, RecordPager, Shell, Size, Uses, icons, render,
};

fn pager() -> RecordPager {
    RecordPager::new("3 of 128")
        .prev("/leads/240", "Previous lead", "k")
        .next("/leads/242", "Next lead", "j")
}

#[test]
fn presence_shows_a_colleague_and_what_they_are_doing() {
    let html = render(
        &Presence::new(
            Avatar::initials("Rohan Mehta").size(Size::Xs).online(),
            "Rohan is viewing",
        )
        .into(),
    );
    assert!(
        html.starts_with(r#"<span data-slot="presence"><span data-slot="avatar""#),
        "{html}"
    );
    assert!(html.contains(r#"aria-label="Online""#), "{html}");
    assert!(html.ends_with("Rohan is viewing</span>"), "{html}");
}

#[test]
fn the_pager_links_the_next_and_previous_records_on_their_keys() {
    let html = render(&pager().into());
    assert!(
        html.starts_with(
            r#"<div data-slot="record-pager"><span data-slot="record-pager-position">3 of 128"#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="record-pager-keys" aria-hidden="true">"#),
        "{html}"
    );
    assert!(
        html.contains(">K</kbd>") && html.contains(">J</kbd>"),
        "{html}"
    );
    for (href, key, label) in [
        ("/leads/240", "k", "Previous lead"),
        ("/leads/242", "j", "Next lead"),
    ] {
        let at = html
            .find(&format!(r#"href="{href}""#))
            .unwrap_or_else(|| panic!("{href}: {html}"));
        let open = html[..at].rfind('<').unwrap();
        let tag = &html[open..at + html[at..].find('>').unwrap()];
        assert!(tag.contains(&format!(r#"data-ui-hotkey="{key}""#)), "{tag}");
        assert!(
            tag.contains(&format!(r#"aria-keyshortcuts="{key}""#)),
            "{tag}"
        );
        assert!(tag.contains(&format!(r#"aria-label="{label}""#)), "{tag}");
    }
}

#[test]
fn a_pager_with_no_way_on_shows_no_keys() {
    let html = render(&RecordPager::new("1 of 1").into());
    assert!(!html.contains("record-pager-keys"), "{html}");
    assert!(!html.contains("<a"), "{html}");
}

#[test]
fn the_top_bar_puts_presence_then_the_pager_then_the_actions_with_lines_between() {
    let view = Shell::new("Kesar")
        .group(NavGroup::new("Sales").item(NavItem::new("Leads", "/leads").icon(icons::USERS)))
        .page("Navdeep Gill", "/leads/241")
        .record()
        .presence(Presence::new(
            Avatar::initials("Rohan Mehta").size(Size::Xs),
            "Rohan is viewing",
        ))
        .pager(pager())
        .to_view();
    let html = view.to_html();
    assert!(view.uses().has(Uses::RECORD_PARTS));
    let presence = html.find(r#"data-slot="presence""#).expect("presence");
    let pager = html.find(r#"data-slot="record-pager""#).expect("the pager");
    assert!(presence < pager, "{html}");
    let between = &html[presence..pager];
    assert!(
        between.contains(r#"<span data-slot="topbar-vsep" aria-hidden="true"></span>"#),
        "{between}"
    );
    // The keys are the runtime's hotkeys, which never fire while a field has focus.
    assert!(view.uses().has(Uses::KEYS));
}

#[test]
fn the_sheet_hides_the_words_on_a_phone() {
    let css = String::from_utf8(assets::get("record-parts").unwrap().bytes.to_vec()).unwrap();
    assert!(css.contains("[data-slot=topbar-vsep]"));
    assert!(
        css.contains("@media(max-width:767.98px){"),
        "the phone rule"
    );
}
