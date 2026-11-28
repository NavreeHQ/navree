//! The details of the theme and of components that a strict design measures, in the states the
//! browser suite runs against.
//!
//! | Page | Shows |
//! |---|---|
//! | `/details` | small and caption text, compact badges, the focus ring's gap and the icons' stroke, in a theme with a shape |
//! | `/details/plain` | the same in the built-in theme |
//!
//! `?mode=light` or `?mode=dark` picks the mode.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::extract::RawQuery;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::theme::{
    Appearance, Mode, Shape, Sizes, TextStyle, Theme, ThemeId, Token, TypeScale,
};
use navree::ui::*;

/// The shaped theme of the page: a small step of 14 px and a caption of 11 px, badges 22 px high
/// with 8 px at their ends, a compact badge of the same, the focus ring a pixel off its control,
/// and icons drawn with a stroke of 1.8.
pub fn theme() -> Theme {
    let spec = *Theme::NEUTRAL.spec();
    let shape = Shape::new()
        .type_scale(
            TypeScale::new()
                .small(TextStyle::px(14).weight(500))
                .caption(TextStyle::px(11).weight(600)),
        )
        .sizes(
            Sizes::new()
                .badge_height(22)
                .badge_padding_x(8)
                .badge_compact_height(22)
                .badge_compact_padding_x(8)
                .focus_offset(1)
                .icon_stroke(1.8),
        );
    let _ = Token::Ink1;
    Theme::custom(
        ThemeId::parse("proof-details").expect("a theme id"),
        "Details",
        spec,
    )
    .and_then(|theme| theme.with_shape(shape))
    .expect("the details theme reads and its values are in range")
}

fn section(id: &'static str, title: &'static str, content: impl IntoNodes) -> Element {
    el("section")
        .attr("id", id)
        .children((Heading::h2(title), Stack::gap(4).children(content)))
}

/// A card to hold what a part is drawn in, as the pages of an app hold it.
fn held(proof: &'static str, body: impl IntoNodes) -> Element {
    el("div")
        .attr("data-proof", proof)
        .child(Card::new().body(Stack::gap(3).children(body)))
}

fn small_text() -> Grid {
    Grid::cols(2).gap(4).children((
        held(
            "small-text",
            (
                Field::new("details-name", "Name")
                    .help("A help line, in the small step.")
                    .control(Input::text("details-name")),
                Field::new("details-email", "Email")
                    .error("An error line, in the small step.")
                    .control(Input::text("details-email")),
                Breadcrumb::new()
                    .link("Sites", "/details")
                    .link("Ludhiana", "/details")
                    .current("Node 7"),
            ),
        ),
        held(
            "badges",
            (Stack::gap(2).children((
                Badge::new("Listed"),
                Badge::new("Healthy").variant(BadgeVariant::Success),
                Badge::new("Internal")
                    .variant(BadgeVariant::Solid)
                    .compact(),
                Badge::new("Compact").compact(),
            )),),
        ),
    ))
}

fn rings() -> Grid {
    Grid::cols(2).gap(4).children((
        held(
            "focus",
            (
                Field::new("details-focus", "A field").control(Input::text("details-focus")),
                Button::new("A button"),
            ),
        ),
        held(
            "icons",
            (
                Button::new("Home").icon(icons::HOUSE),
                Badge::new("Done").icon(icons::CHECK),
            ),
        ),
    ))
}

fn page(shell: AppShell, title: &'static str) -> AppPage {
    shell.page(title).body(Stack::gap(10).children((
        section("small", "Small and caption text", small_text()),
        section("rings", "Focus rings and icons", rings()),
    )))
}

fn at(path: &str, query: Option<&str>) -> String {
    match query {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_owned(),
    }
}

fn shell() -> Shell {
    crate::shell().group(
        NavGroup::new("Details")
            .item(NavItem::new("Details", "/details").icon(icons::PALETTE))
            .item(NavItem::new("Details, built-in theme", "/details/plain").icon(icons::PALETTE)),
    )
}

pub struct DetailPages;

impl Injectable for DetailPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for DetailPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/details",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/details", query.as_deref()), &headers);
                    page(shell, "Details")
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/details/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell =
                        shell().for_request(at("/details/plain", query.as_deref()), &headers);
                    page(shell, "Details")
                },
            )
            .public(),
        ]
    }
}
