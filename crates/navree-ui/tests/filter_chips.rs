//! Filter chips: markup, attributes, escaping, stylesheet loading and theme tokens.

use http::{HeaderMap, StatusCode};
use navree_ui::assets;
use navree_ui::{Badge, FilterChip, FilterChips, Node, Tone, Uses, View, render};

#[test]
fn filter_chips_renders_nav_links_dots_counts_current_and_non_link_total() {
    let chips = FilterChips::new("Filter by stage")
        .chip(
            FilterChip::new("Lead", "/deals?stage=lead")
                .tone(Tone::Info)
                .count(18)
                .current(true),
        )
        .chips([
            FilterChip::new("Won", "/deals?stage=won")
                .tone(Tone::Success)
                .count(9_u64),
            FilterChip::new("Archived", "/deals?stage=archived").current(false),
        ])
        .total("All", 27_usize);

    let html = render(&chips.into());
    assert_eq!(
        html,
        concat!(
            r#"<nav data-slot="filter-chips" aria-label="Filter by stage">"#,
            r#"<a data-slot="filter-chip" href="/deals?stage=lead" aria-current="true">"#,
            r#"<span data-tone="info" aria-hidden="true"><span data-slot="badge-dot"></span></span>"#,
            r#"Lead<span data-slot="filter-chip-count">18</span></a>"#,
            r#"<a data-slot="filter-chip" href="/deals?stage=won">"#,
            r#"<span data-tone="success" aria-hidden="true"><span data-slot="badge-dot"></span></span>"#,
            r#"Won<span data-slot="filter-chip-count">9</span></a>"#,
            r#"<a data-slot="filter-chip" href="/deals?stage=archived">Archived</a>"#,
            r#"<span data-slot="filter-chip" data-total>All<span data-slot="filter-chip-count">27</span></span>"#,
            "</nav>"
        )
    );
}

#[test]
fn filter_chips_escapes_text_and_blocks_unsafe_hrefs() {
    let html = render(
        &FilterChips::new("Filter <stages>")
            .chip(
                FilterChip::new("<script>", "javascript:alert(1)")
                    .tone(Tone::named("violet"))
                    .count(3),
            )
            .total("Total & all", 3)
            .into(),
    );
    assert!(
        html.contains(r#"aria-label="Filter &lt;stages&gt;""#),
        "{html}"
    );
    assert!(html.contains(r##"href="#""##), "{html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(html.contains(r#"data-tone="violet""#), "{html}");
    assert!(html.contains("Total &amp; all"), "{html}");
}

#[test]
fn only_a_page_with_filter_chips_links_its_sheet_and_never_loads_script() {
    let with = View::new("Deals").body(
        FilterChips::new("Stages").chip(FilterChip::new("Open", "/deals?stage=open").count(4)),
    );
    assert!(with.uses().has(Uses::FILTER_CHIPS));
    assert!(!with.uses().has(Uses::CORE));
    let html = with.to_html();
    let urls: Vec<&str> = assets::stylesheets(Uses::FILTER_CHIPS).collect();
    assert_eq!(urls.len(), 1);
    assert!(
        urls[0].starts_with("/_navree/ui/filter-chips-"),
        "{}",
        urls[0]
    );
    assert!(html.contains(urls[0]), "{html}");
    assert!(!html.contains("<script"), "{html}");

    // Serving the linked stylesheet URL succeeds.
    let file = urls[0].strip_prefix("/_navree/ui/").unwrap();
    let response = assets::respond(file, &HeaderMap::new());
    assert_eq!(response.status(), StatusCode::OK);

    // A page without FilterChips renders as before and does not link the sheet.
    let plain: Node = Badge::new("Open").into();
    let plain_html = View::new("Plain").body(plain).to_html();
    assert!(!plain_html.contains("filter-chips"), "{plain_html}");
    assert_eq!(assets::scripts(Uses::FILTER_CHIPS).count(), 0);
}

#[test]
fn filter_chips_stylesheet_reads_all_design_tokens_and_scopes_to_its_slot() {
    let css = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/filter-chips.css"),
    )
    .unwrap();
    for needle in [
        "[data-slot=filter-chips]",
        "--chip,",
        "--chip-line",
        "--chip-fg",
        "--chip-count",
        "--chip-current,",
        "--chip-current-line",
        "--chip-current-count",
        "--chip-h",
        "--chip-ps",
        "--chip-pe",
        "--chip-gap",
        "--radius-chip,999px",
        "--text-chip-size,12px",
        "--text-chip-weight,500",
        "--text-chip-line,1.33",
        "--text-chip-count-weight,600",
    ] {
        assert!(
            css.contains(needle),
            "missing `{needle}` in filter-chips.css"
        );
    }
}
