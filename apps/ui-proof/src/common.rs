//! The parts every app draws, in the states the browser suite runs against.
//!
//! | Page | Shows |
//! |---|---|
//! | `/common` | a key and value list in each look and step, in a theme with a shape and colour roles |
//! | `/common/plain` | the same in the built-in theme |
//!
//! `?mode=light` or `?mode=dark` picks the mode.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::extract::RawQuery;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::theme::{Appearance, Mode, Theme};
use navree::ui::*;

/// The shaped theme the looks page draws in: pill toggles, 16 px cards, a soft shadow and the
/// segment's colours.
pub fn theme() -> Theme {
    crate::looks::looks_theme()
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

fn key_values() -> Grid {
    let divided = |steps: Spacing, gap: Spacing| {
        KeyValues::new()
            .variant(KeyValuesVariant::Divided)
            .spacing(steps)
            .gap(gap)
            .rows([
                KeyValue::new("Region", "Mumbai").mono(),
                KeyValue::new("Nodes", "4").mono(),
                KeyValue::new("Status", Badge::new("Active")),
            ])
    };
    Grid::cols(2).gap(4).children((
        held(
            "kv-plain",
            KeyValues::new().rows([
                KeyValue::new("Plan", "Team"),
                KeyValue::new("Seats", "12").mono(),
                KeyValue::new("Billing", Badge::new("Paid").variant(BadgeVariant::Success)),
            ]),
        ),
        held("kv-plain-10", {
            KeyValues::new().spacing(Spacing::Px10).gap(Spacing::Px16).rows([
                KeyValue::new("Plan", "Team"),
                KeyValue::new("Seats", "12").mono(),
            ])
        }),
        held("kv-divided-7", divided(Spacing::Px7, Spacing::Px12)),
        held("kv-divided-8", divided(Spacing::Px8, Spacing::Px12)),
        held("kv-divided-9", divided(Spacing::Px9, Spacing::Px16)),
        held(
            "kv-summary",
            KeyValues::new()
                .variant(KeyValuesVariant::Summary)
                .key_color(KeyColor::Text)
                .spacing(Spacing::Px12)
                .gap(Spacing::Px16)
                .total_spacing(Spacing::Px14)
                .large_total()
                .strong_total_line()
                .rows([
                    KeyValue::new("Hire", "₹1,200").note("8 h at ₹150").mono(),
                    KeyValue::new("Tax", "₹216").mono(),
                    KeyValue::new("Total", "₹1,416").total().mono(),
                ]),
        ),
        held(
            "kv-summary-plain",
            KeyValues::new()
                .variant(KeyValuesVariant::Summary)
                .rows([
                    KeyValue::new("Hire", "₹1,200").mono(),
                    KeyValue::new("Total", "₹1,416").total().mono(),
                ]),
        ),
        held(
            "kv-beside",
            KeyValues::new()
                .values_beside()
                .rows([KeyValue::new("Owner", "Harleen Kaur"), KeyValue::new("Region", "Pune")]),
        ),
    ))
}

fn page(shell: AppShell) -> AppPage {
    shell
        .page("Common parts")
        .body(Stack::gap(10).children((section(
            "key-values",
            "Key and value lists",
            key_values(),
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
        NavGroup::new("Common")
            .item(NavItem::new("Common parts", "/common").icon(icons::PALETTE))
            .item(NavItem::new("Common parts, built-in theme", "/common/plain").icon(icons::PALETTE)),
    )
}

pub struct CommonPages;

impl Injectable for CommonPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for CommonPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/common",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/common", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/common/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell().for_request(at("/common/plain", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
        ]
    }
}
