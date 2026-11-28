//! More looks and options of the components the toolkit already has, in the states the browser
//! suite runs against.
//!
//! | Page | Shows |
//! |---|---|
//! | `/more` | plain mono text and medium text, in a theme with a shape and colour roles |
//! | `/more/plain` | the same in the built-in theme |
//!
//! `?mode=light` or `?mode=dark` picks the mode.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::extract::RawQuery;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::theme::{Appearance, Mode};
use navree::ui::*;

use crate::common;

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

fn text_looks() -> Grid {
    Grid::cols(2).gap(4).children((
        held(
            "text-mono",
            (
                Text::new((
                    "Lease ",
                    Text::new("lease_01HZ").inline().mono(),
                    " ends in 4 days.",
                )),
                Text::muted((
                    "Node ",
                    Text::new("hyd-1-n07").inline().mono(),
                    " is draining.",
                )),
                Text::new(("An id as a chip: ", Text::code("lease_01HZ"))),
            ),
        ),
        held(
            "text-strong",
            (
                Text::new("Hyderabad 1").inline().strong(),
                Text::new("₹1,416").inline().mono().strong(),
                Text::muted("A muted name").inline().strong(),
            ),
        ),
    ))
}

fn page(shell: AppShell) -> AppPage {
    shell
        .page("More looks")
        .body(Stack::gap(10).children((section(
            "text",
            "Plain mono text and medium text",
            text_looks(),
        ),)))
}

fn at(path: &str, query: Option<&str>) -> String {
    match query {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_owned(),
    }
}

fn shell() -> Shell {
    crate::shell().group(
        NavGroup::new("More")
            .item(NavItem::new("More looks", "/more").icon(icons::PALETTE))
            .item(NavItem::new("More looks, built-in theme", "/more/plain").icon(icons::PALETTE)),
    )
}

pub struct MorePages;

impl Injectable for MorePages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for MorePages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/more",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell()
                        .appearance(Appearance::new(common::theme(), Mode::Light))
                        .for_request(at("/more", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/more/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell =
                        shell().for_request(at("/more/plain", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
        ]
    }
}
