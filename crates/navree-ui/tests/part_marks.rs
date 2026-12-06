//! The parts an app hands over as values, not nodes, each carry an attribute on their own
//! element: a fact under a record's title (`Meta`), a step of the breadcrumb (`Crumb`), a tab
//! and its panel, and a record pager's position. An app marks every part it draws this way to
//! measure it against a design's boards. Each attribute lands once, on its own element, and a
//! part drawn without one is drawn byte for byte as before.

use navree_ui::{
    Avatar, Crumb, Meta, NavGroup, NavItem, RecordPager, Shell, Size, Tab, Tabs, Tone, icons,
    render,
};

const MARK: &str = r#" data-mark="here""#;

/// The opening tag of the one element that carries [`MARK`].
fn marked(html: &str) -> &str {
    assert_eq!(html.matches(MARK).count(), 1, "the mark once: {html}");
    let at = html.find(MARK).unwrap();
    let start = html[..at].rfind('<').unwrap();
    let end = at + html[at..].find('>').unwrap() + 1;
    &html[start..end]
}

/// `with` is `without` and the mark, and nothing else.
fn only_the_mark_differs(with: &str, without: &str) {
    assert_eq!(with.replacen(MARK, "", 1), without, "{with}");
}

fn shell() -> Shell {
    Shell::new("Agra").group(NavGroup::new("Sales").item(NavItem::new("Leads", "/leads")))
}

#[test]
fn a_fact_carries_its_mark_on_its_list_item_in_every_form() {
    let facts = |mark: bool| {
        let m = |meta: Meta| {
            if mark {
                meta.attr("data-mark", "here")
            } else {
                meta
            }
        };
        [
            m(Meta::icon(icons::PHONE, "+919814483059")
                .ltr()
                .copy("+919814483059", "Copy the phone number")),
            m(Meta::person(
                Avatar::initials("Imran Qureshi")
                    .size(Size::Xs)
                    .tone(Tone::named("blue")),
                "Imran Qureshi",
            )
            .start("Lead manager")),
            m(Meta::add("Add email", "/leads/241/edit#email")),
            m(Meta::new("+91 ••••• 83059").hidden("Hidden by your role")),
            m(Meta::new("Due today")),
        ]
    };
    let plain = facts(false);
    for (at, fact) in facts(true).into_iter().enumerate() {
        let with = render(&Meta::list([fact]));
        let without = render(&Meta::list([plain[at].clone()]));
        assert!(
            marked(&with).starts_with(r#"<li data-slot="meta-item""#),
            "{with}"
        );
        only_the_mark_differs(&with, &without);
    }
    // And in a page's header.
    let page = |mark: bool| {
        let fact = Meta::new("Due today");
        shell()
            .page("Asha Verma", "/leads/241")
            .meta([if mark {
                fact.attr("data-mark", "here")
            } else {
                fact
            }])
            .to_view()
            .to_html()
    };
    let with = page(true);
    assert_eq!(
        marked(&with),
        r#"<li data-slot="meta-item" data-mark="here">"#
    );
    only_the_mark_differs(&with, &page(false));
}

#[test]
fn a_crumb_carries_its_mark_on_its_link() {
    let with = shell()
        .page("Asha Verma", "/leads/241")
        .crumbs([Crumb::new("Leads", "/leads").attr("data-mark", "here")])
        .to_view()
        .to_html();
    let without = shell()
        .page("Asha Verma", "/leads/241")
        .crumb("Leads", "/leads")
        .to_view()
        .to_html();
    assert_eq!(marked(&with), r#"<a href="/leads" data-mark="here">"#);
    only_the_mark_differs(&with, &without);
    // A prefetched trail keeps its flag before the mark.
    let prefetched = shell()
        .page("Asha Verma", "/leads/241")
        .crumbs([Crumb::new("Leads", "/leads").attr("data-mark", "here")])
        .prefetch_crumbs()
        .to_view()
        .to_html();
    assert_eq!(
        marked(&prefetched),
        r#"<a href="/leads" data-ui-prefetch data-mark="here">"#
    );
}

#[test]
fn a_tab_and_its_panel_each_carry_their_own_mark() {
    let tabs = |tab: Tab| {
        render(
            &Tabs::new("lead", "Lead sections")
                .tab(Tab::new("activity", "Activity").panel("The stream"))
                .tab(tab)
                .active("activity")
                .into(),
        )
    };
    let details = || {
        Tab::new("details", "Details")
            .count("4")
            .panel("The details")
    };
    let without = tabs(details());

    let with = tabs(details().attr("data-mark", "here"));
    let tab = marked(&with);
    assert!(
        tab.starts_with(r#"<a data-slot="tab" role="tab" id="lead-tab-details""#),
        "{tab}"
    );
    only_the_mark_differs(&with, &without);

    let with = tabs(details().panel_attr("data-mark", "here"));
    let panel = marked(&with);
    assert!(
        panel.starts_with(r#"<div data-slot="tabs-panel" role="tabpanel" id="lead-panel-details""#),
        "{panel}"
    );
    // The panel that is not open is hidden; the mark comes after.
    assert!(panel.ends_with(r#" hidden data-mark="here">"#), "{panel}");
    only_the_mark_differs(&with, &without);

    // A lazy panel keeps the mark on the panel, not on its placeholder.
    let lazy = tabs(
        Tab::new("files", "Files")
            .lazy("/leads/241/files")
            .panel_attr("data-mark", "here"),
    );
    assert!(
        marked(&lazy).starts_with(r#"<div data-slot="tabs-panel""#),
        "{lazy}"
    );
}

#[test]
fn a_pager_marks_its_position_or_the_whole_pager() {
    let pager = || {
        RecordPager::new("3 of 128")
            .prev("/leads/240", "Previous lead", "k")
            .next("/leads/242", "Next lead", "j")
    };
    let without = render(&pager().into());

    let with = render(&pager().position_attr("data-mark", "here").into());
    assert_eq!(
        marked(&with),
        r#"<span data-slot="record-pager-position" data-mark="here">"#
    );
    only_the_mark_differs(&with, &without);

    let with = render(&pager().attr("data-mark", "here").into());
    assert_eq!(
        marked(&with),
        r#"<div data-slot="record-pager" data-mark="here">"#
    );
    only_the_mark_differs(&with, &without);

    // Given to a page, the position keeps its mark in the top bar.
    let page = shell()
        .page("Asha Verma", "/leads/241")
        .pager(pager().position_attr("data-mark", "here"))
        .to_view()
        .to_html();
    assert_eq!(
        marked(&page),
        r#"<span data-slot="record-pager-position" data-mark="here">"#
    );
}
