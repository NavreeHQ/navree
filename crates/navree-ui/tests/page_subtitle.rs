//! The line under a page's title takes text as it always did, and a node: a link, or inline
//! mono text for an id.

use navree_ui::{Button, Shell, Text};

fn html(page: navree_ui::AppPage) -> String {
    page.to_view().to_html()
}

fn page() -> navree_ui::AppPage {
    Shell::new("Kesar").page("Lease", "/leases/1")
}

#[test]
fn text_is_drawn_as_it_was() {
    let out = html(page().subtitle("Wholesale · Ludhiana"));
    assert!(
        out.contains(r#"<p data-slot="page-subtitle">Wholesale · Ludhiana</p>"#),
        "{out}"
    );
    let owned = html(page().subtitle(format!("{} · India Standard Time", "Today")));
    assert!(
        owned.contains(r#"<p data-slot="page-subtitle">Today · India Standard Time</p>"#),
        "{owned}"
    );
    // Text is escaped as any text is.
    let escaped = html(page().subtitle("<b>"));
    assert!(
        escaped.contains(r#"page-subtitle">&lt;b&gt;</p>"#),
        "{escaped}"
    );
}

#[test]
fn a_node_holds_inline_mono_text_and_a_link() {
    let mono = html(page().subtitle((
        "Started on node ",
        Text::new("hyd-1-n07").inline().mono(),
        " 4 days ago",
    )));
    assert!(
        mono.contains(r#"<p data-slot="page-subtitle">Started on node <span data-slot="text" data-mono>hyd-1-n07</span> 4 days ago</p>"#),
        "{mono}"
    );
    let link = html(page().subtitle(Button::new("Site HYD-1").href("/sites/hyd-1")));
    assert!(
        link.contains(r#"<p data-slot="page-subtitle"><a data-slot="button""#),
        "{link}"
    );
    assert!(link.contains(r#"href="/sites/hyd-1""#), "{link}");
}

#[test]
fn a_page_with_no_subtitle_draws_none() {
    assert!(!html(page()).contains("page-subtitle"));
}
