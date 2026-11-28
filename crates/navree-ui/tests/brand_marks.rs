//! A brand can have a mark for a dark surface: both marks are drawn and the looks sheet shows the
//! one that suits the surface the brand stands on. A brand with one mark is the markup it was.

use navree_ui::marketing::Brand;
use navree_ui::{AuthLayout, Node, View, el, render};

fn light() -> Node {
    el("img").attr("src", "/mark.svg").into()
}

fn dark() -> Node {
    el("img").attr("src", "/mark-dark.svg").into()
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

fn page(body: impl Into<Node>) -> String {
    View::new("x").body(body.into()).to_html()
}

#[test]
fn a_brand_with_one_mark_is_the_markup_it_was_and_links_no_sheet() {
    let brand = Brand::new("Kesar", "/").mark(light());
    assert_eq!(
        render(&brand.clone().into()),
        r#"<a data-slot="site-brand" href="/"><span data-slot="site-brand-mark" aria-hidden="true"><img src="/mark.svg"></span><span data-slot="site-brand-name">Kesar</span></a>"#
    );
    assert!(!page(brand).contains("looks-"));
    let bare = Brand::new("Kesar", "/");
    assert_eq!(
        render(&bare.into()),
        r#"<a data-slot="site-brand" href="/"><span data-slot="site-brand-name">Kesar</span></a>"#
    );
}

#[test]
fn a_brand_with_a_dark_mark_draws_both_in_the_same_hidden_box() {
    let brand = Brand::new("Kesar", "/").mark(light()).mark_dark(dark());
    assert_eq!(
        render(&brand.clone().into()),
        concat!(
            r#"<a data-slot="site-brand" href="/"><span data-slot="site-brand-mark" aria-hidden="true">"#,
            r#"<span data-slot="brand-mark-scheme" data-scheme="light"><img src="/mark.svg"></span>"#,
            r#"<span data-slot="brand-mark-scheme" data-scheme="dark"><img src="/mark-dark.svg"></span>"#,
            r#"</span><span data-slot="site-brand-name">Kesar</span></a>"#
        )
    );
    assert!(page(brand).contains("looks-"));
    // A dark mark alone is drawn for a dark surface only.
    let alone = render(&Brand::new("Kesar", "/").mark_dark(dark()).into());
    assert!(
        alone.contains(r#"data-scheme="dark""#) && !alone.contains(r#"data-scheme="light""#),
        "{alone}"
    );
}

#[test]
fn a_sign_in_layout_takes_the_brand_as_it_takes_any() {
    let layout =
        AuthLayout::new(el("form")).brand(Brand::new("Kesar", "/").mark(light()).mark_dark(dark()));
    let html = page(layout);
    assert!(
        html.contains(r#"<div data-slot="auth-brand"><a data-slot="site-brand""#),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"data-slot="brand-mark-scheme""#).count(),
        2,
        "{html}"
    );
    assert!(
        html.contains("/looks-") && html.contains("/auth-layout-"),
        "{html}"
    );
}

#[test]
fn the_sheet_chooses_by_the_surface_in_an_order_that_lets_each_flip_win() {
    let sheet = source("styles/39-looks.css");
    let at = |needle: &str| {
        sheet
            .find(needle)
            .unwrap_or_else(|| panic!("{needle} is not in the looks sheet"))
    };
    let scheme = "[data-slot=brand-mark-scheme]";
    let dark = ":root:not([data-mode=light]):not([data-mode=system])";
    let order = [
        format!("{scheme}{{display:contents}}"),
        format!("{scheme}[data-scheme=dark]{{display:none}}"),
        format!("{scheme}[data-scheme=light]:where([data-inverse] *){{display:none}}"),
        format!("{scheme}[data-scheme=dark]:where([data-inverse] *){{display:contents}}"),
        format!("{scheme}[data-scheme=light]:where({dark} *){{display:none}}"),
        format!("{scheme}[data-scheme=dark]:where({dark} *){{display:contents}}"),
        format!("{scheme}[data-scheme=light]:where({dark} [data-inverse] *){{display:contents}}"),
        format!("{scheme}[data-scheme=dark]:where({dark} [data-inverse] *){{display:none}}"),
        "@media (prefers-color-scheme:dark){".to_owned(),
    ];
    let places: Vec<usize> = order.iter().map(|rule| at(rule)).collect();
    assert!(
        places.windows(2).all(|pair| pair[0] < pair[1]),
        "{places:?}"
    );
    // The device's choice counts only for a page that says system.
    let media = &sheet[at("@media (prefers-color-scheme:dark){")..];
    assert_eq!(media.matches(":where(:root[data-mode=system]").count(), 4);
    assert!(!media.contains("data-mode=dark"), "{media}");
}
