//! Record page headers (`AppPage::record`, `AppPage::leading`, `AppPage::meta`),
//! `Shell::groups`, and `Grid::align`.

use navree_ui::theme::Face;
use navree_ui::{
    Align, Avatar, Badge, BadgeVariant, Button, Grid, Meta, NavGroup, NavItem, Shell, Uses, icons,
    render,
};

fn shell() -> Shell {
    Shell::new("Kesar").groups([
        NavGroup::new("Sales").item(NavItem::new("Contacts", "/contacts").icon(icons::USERS)),
        NavGroup::new("System").item(NavItem::new("Settings", "/settings").icon(icons::SETTINGS)),
    ])
}

#[test]
fn record_header_draws_leading_title_aside_subtitle_meta_and_actions() {
    let view = shell()
        .page("Ananya Sharma", "/contacts/42")
        .record()
        .leading(Avatar::initials("Ananya Sharma"))
        .title_aside(Badge::new("Active").variant(BadgeVariant::Success))
        .subtitle("Acme Logistics · Mumbai")
        .meta([
            Meta::icon(icons::MAIL, "ananya@acme.test"),
            Meta::icon(icons::PHONE, "+91 98200 12345"),
        ])
        .actions((
            Button::outline("Edit").href("/contacts/42/edit"),
            Button::primary("Message"),
        ))
        .to_view();
    let html = view.to_html();
    assert!(view.uses().has(Uses::SHELL_PARTS));
    assert!(
        html.contains(r#"<div data-slot="page-header" data-variant="record">"#),
        "{html}"
    );
    let header_at = html.find(r#"data-slot="page-header""#).unwrap();
    let heading_at = html.find(r#"data-slot="page-heading""#).unwrap();
    let leading_at = html.find(r#"data-slot="page-leading""#).unwrap();
    let title_at = html
        .find(r#"<h1 data-slot="page-title">Ananya Sharma</h1>"#)
        .unwrap();
    let subtitle_at = html
        .find(r#"<p data-slot="page-subtitle">Acme Logistics · Mumbai</p>"#)
        .unwrap();
    let meta_at = html.find(r#"<ul data-slot="meta">"#).unwrap();
    let actions_at = html.find(r#"data-slot="page-actions""#).unwrap();

    assert!(header_at < heading_at);
    assert!(heading_at < leading_at);
    assert!(leading_at < title_at);
    assert!(title_at < subtitle_at);
    assert!(subtitle_at < meta_at);
    assert!(meta_at < actions_at);
    // The subtitle's `<p>` closes before `<ul data-slot="meta">` opens (valid HTML).
    assert!(html[subtitle_at..meta_at].contains("</p>"));
    assert!(html.contains("ananya@acme.test"));
    assert!(html.contains("+91 98200 12345"));
}

#[test]
fn meta_without_subtitle_still_draws_as_a_list_inside_page_heading() {
    let html = shell()
        .page("INV-2041", "/invoices/2041")
        .record()
        .title_face(Face::Mono)
        .meta([Meta::new("Due 15 Dec"), Meta::new("₹42,000")])
        .to_view()
        .to_html();
    assert!(html.contains(r#"data-variant="record""#), "{html}");
    assert!(
        html.contains(r#"<h1 data-slot="page-title" data-face="mono">INV-2041</h1>"#),
        "{html}"
    );
    assert!(!html.contains("page-subtitle"), "{html}");
    assert!(html.contains(r#"<ul data-slot="meta">"#), "{html}");
}

#[test]
fn a_page_without_record_leading_or_meta_renders_as_before() {
    let view = shell().page("Contacts", "/contacts").to_view();
    let html = view.to_html();
    assert!(!view.uses().has(Uses::SHELL_PARTS));
    assert!(
        html.contains(
            r#"<div data-slot="page-header"><h1 data-slot="page-title">Contacts</h1></div>"#
        ),
        "{html}"
    );
    assert!(!html.contains(r#"data-variant="record""#));
    assert!(!html.contains("page-leading"));
    assert!(!html.contains("page-heading"));
    assert!(!html.contains(r#"data-slot="meta""#));

    // Empty meta adds nothing either.
    let empty_meta = shell()
        .page("Contacts", "/contacts")
        .meta(std::iter::empty())
        .to_view();
    assert_eq!(empty_meta.to_html(), html);
    assert!(!empty_meta.uses().has(Uses::SHELL_PARTS));
}

#[test]
fn shell_groups_matches_chaining_group() {
    let many = shell().page("Contacts", "/contacts").to_view().to_html();
    let chained = Shell::new("Kesar")
        .group(
            NavGroup::new("Sales").item(NavItem::new("Contacts", "/contacts").icon(icons::USERS)),
        )
        .group(
            NavGroup::new("System")
                .item(NavItem::new("Settings", "/settings").icon(icons::SETTINGS)),
        )
        .page("Contacts", "/contacts")
        .to_view()
        .to_html();
    assert_eq!(many, chained);
}

#[test]
fn grid_align_sets_data_align_and_leaves_plain_grids_unchanged() {
    let aligned = render(
        &Grid::cols(2)
            .align(Align::Start)
            .children(("a", "b"))
            .into(),
    );
    assert_eq!(
        aligned,
        r#"<div data-slot="grid" data-cols="2" data-gap="4" data-align="start">ab</div>"#
    );
    let plain = render(&Grid::cols(2).children(("a", "b")).into());
    assert_eq!(
        plain,
        r#"<div data-slot="grid" data-cols="2" data-gap="4">ab</div>"#
    );
}

#[test]
fn shell_parts_stylesheet_reads_every_record_header_property() {
    let css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/41-shell-parts.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=page-leading]",
        "[data-slot=page-header][data-variant=record]",
        "var(--card,var(--ink-1))",
        "1px solid var(--record-line,var(--line))",
        "var(--radius-card,var(--radius-lg))",
        "var(--record-py,.75rem) var(--record-px,1rem)",
        "--text-record-title-size",
        "--text-record-title-weight",
        "--text-record-title-line",
        "--text-record-title-tracking",
        "--text-record-title-face",
        "[data-slot=page-title-row]",
        "grid-template-columns:[body] minmax(0,1fr) [actions] auto [end]",
        "grid-template-columns:[lead] auto [body] minmax(0,1fr) [actions] auto [end]",
        "gap:var(--record-gap,.375rem) .75rem",
        "{display:contents}",
        "{grid-column:body/end}",
        "grid-area:1/actions;flex-wrap:nowrap",
    ] {
        assert!(
            css.contains(needle),
            "missing `{needle}` in 41-shell-parts.css"
        );
    }
}
