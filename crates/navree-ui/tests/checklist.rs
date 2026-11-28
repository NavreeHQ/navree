//! The checklist: the markup of each look it takes, held as it is, and what a page that
//! draws one loads.

use navree_ui::assets::{self, get};
use navree_ui::{
    Badge, BadgeVariant, Checklist, ChecklistItem, ChecklistVariant, Node, Spacing, Uses, View,
    render,
};

fn html(list: Checklist) -> String {
    render(&list.into())
}

/// A list that asks for nothing writes a list and no option at all.
#[test]
fn the_compact_look_is_held() {
    let out = html(
        Checklist::new()
            .item(ChecklistItem::new("Verified"))
            .item(ChecklistItem::plain("Paid on the 1st")),
    );
    assert!(
        out.starts_with(r#"<ul data-slot="checklist"><li data-slot="checklist-item">"#),
        "{out}"
    );
    assert!(
        out.contains(r#"<span data-slot="checklist-lead" data-kind="tick"><svg data-slot="icon""#),
        "{out}"
    );
    assert!(
        out.ends_with(concat!(
            r#"<span data-slot="checklist-text">Verified</span></li>"#,
            r#"<li data-slot="checklist-item"><span data-slot="checklist-text">Paid on the 1st</span></li></ul>"#
        )),
        "{out}"
    );
}

#[test]
fn the_body_and_large_looks_and_their_spacing_are_held() {
    let body = html(
        Checklist::new()
            .variant(ChecklistVariant::Body)
            .item(ChecklistItem::new("a")),
    );
    assert!(
        body.starts_with(r#"<ul data-slot="checklist" data-variant="body">"#),
        "{body}"
    );
    let large = html(
        Checklist::new()
            .variant(ChecklistVariant::Large)
            .spacing(Spacing::Px14)
            .item(ChecklistItem::new("a")),
    );
    assert!(
        large.starts_with(r#"<ul data-slot="checklist" data-variant="large" data-rows="14">"#),
        "{large}"
    );
}

#[test]
fn a_status_leads_a_line_in_its_own_node() {
    let out = html(Checklist::new().item(ChecklistItem::status(
        Badge::new("Done").variant(BadgeVariant::Success),
        "Verify your business",
    )));
    assert!(
        out.contains(concat!(
            r#"<li data-slot="checklist-item"><span data-slot="checklist-lead" data-kind="status">"#,
            r#"<span data-slot="badge" data-variant="success">Done</span></span>"#,
            r#"<span data-slot="checklist-text">Verify your business</span></li>"#
        )),
        "{out}"
    );
    assert!(!out.contains("<svg"), "{out}");
}

fn linked(html: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut scripts, mut sheets) = (Vec::new(), Vec::new());
    for asset in assets::FILES {
        let url = format!(
            "{}/{}-{}.{}",
            assets::MOUNT,
            asset.name,
            asset.hash,
            asset.ext
        );
        if html.contains(&url) {
            match asset.ext {
                "js" => scripts.push(asset.name),
                "css" => sheets.push(asset.name),
                _ => {}
            }
        }
    }
    (scripts, sheets)
}

#[test]
fn only_a_page_that_draws_a_checklist_links_its_sheet() {
    let sheet = std::str::from_utf8(get("checklist").expect("the sheet is built").bytes)
        .expect("a stylesheet is text");
    assert!(sheet.contains("[data-slot=checklist]"));
    let core = std::str::from_utf8(get("navree-ui").expect("the core sheet").bytes)
        .expect("a stylesheet is text");
    assert!(
        !core.contains("checklist"),
        "no rule of the list is in the core sheet"
    );
    let page = |body: Node| linked(&View::new("x").body(body).to_html());
    let list: Node = Checklist::new().item(ChecklistItem::new("a")).into();
    assert_eq!(page(list), (vec![], vec!["navree-ui", "checklist"]));
    assert_eq!(assets::scripts(Uses::CHECKLIST).count(), 0);
}
