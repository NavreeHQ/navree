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
use navree::http::response::IntoResponse;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::form::{FormView, Many, Rejected};
use navree::ui::theme::{
    Appearance, ControlSizes, Corner, Corners, Elevation, Inverse, Mode, Rgb, Roles, Shape, Sizes,
    Theme, ThemeId, Token,
};
use navree::ui::*;
use serde::Deserialize;

/// The shaped theme the looks page draws in: pill toggles, 16 px cards, a soft shadow and the
/// segment's colours.
pub fn theme() -> Theme {
    let rgb = Rgb::hex;
    let mut spec = *Theme::NEUTRAL.spec();
    spec.light.set(Token::Ink1, rgb(0xfafaf9));
    let shape = Shape::new()
        .corners(
            Corners::new()
                .button(Corner::Pill)
                .badge(Corner::Pill)
                .toggle(Corner::Pill)
                .avatar(Corner::Px(8))
                .card(Corner::Px(16))
                .panel(Corner::Px(12)),
        )
        .sizes(
            Sizes::new()
                .controls(ControlSizes::new().sm(32).md(36).lg(48))
                .avatar(30),
        )
        .elevation(Elevation::Soft);
    let roles = Roles::new()
        .card(rgb(0xffffff), rgb(0x121212))
        .segment_track(rgb(0xf2f2f0), rgb(0x151515))
        .segment_on(rgb(0xffffff), rgb(0x1d1d1d))
        .inverse(
            Inverse::new()
                .surface(rgb(0x0a0a0a), rgb(0xffffff))
                .raised(rgb(0x161615), rgb(0xf2f2f0))
                .line(rgb(0x2a2a28), rgb(0xc4c4bf))
                .text(rgb(0xffffff), rgb(0x0a0a0a))
                .muted(rgb(0xb5b5b0), rgb(0x3d3d3a)),
        );
    Theme::custom(
        ThemeId::parse("proof-common").expect("a theme id"),
        "Common",
        spec,
    )
    .and_then(|theme| theme.with_shape(shape))
    .and_then(|theme| theme.with_roles(roles))
    .expect("the common theme reads and its values are in range")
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
                KeyValue::new("Seats", "4").mono(),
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
            KeyValues::new()
                .spacing(Spacing::Px10)
                .gap(Spacing::Px16)
                .rows([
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
                    KeyValue::new("Seats", "₹1,200")
                        .note("8 seats at ₹150")
                        .mono(),
                    KeyValue::new("Tax", "₹216").mono(),
                    KeyValue::new("Total", "₹1,416").total().mono(),
                ]),
        ),
        held(
            "kv-summary-plain",
            KeyValues::new().variant(KeyValuesVariant::Summary).rows([
                KeyValue::new("Seats", "₹1,200").mono(),
                KeyValue::new("Total", "₹1,416").total().mono(),
            ]),
        ),
        held(
            "kv-beside",
            KeyValues::new().values_beside().rows([
                KeyValue::new("Owner", "Harleen Kaur"),
                KeyValue::new("Region", "Pune"),
            ]),
        ),
    ))
}

fn checklists() -> Grid {
    let ticks = |variant: ChecklistVariant| {
        Checklist::new().variant(variant).items([
            ChecklistItem::new("Your account is verified"),
            ChecklistItem::new(
                "Invoices go out on the 1st of next month and a long line runs on to a second line",
            ),
            ChecklistItem::new("Seats are billed by the day"),
        ])
    };
    let inverse = |variant: ChecklistVariant| {
        Card::new()
            .variant(CardVariant::Inverse)
            .body(ticks(variant))
    };
    Grid::cols(2).gap(4).children((
        held("cl-compact", ticks(ChecklistVariant::Compact)),
        held("cl-body", ticks(ChecklistVariant::Body)),
        held("cl-large", ticks(ChecklistVariant::Large)),
        held(
            "cl-status",
            Checklist::new().items([
                ChecklistItem::status(
                    Badge::new("Done").variant(BadgeVariant::Success),
                    "Verify your business",
                ),
                ChecklistItem::status(Badge::new("Next"), "Add a billing contact"),
                ChecklistItem::status(
                    Badge::new("Later").variant(BadgeVariant::Outline),
                    "Import your first contacts",
                ),
            ]),
        ),
        held(
            "cl-plain",
            Checklist::new().spacing(Spacing::Px12).items([
                ChecklistItem::plain("Invoices go out on the 1st"),
                ChecklistItem::plain("Invoices are issued monthly"),
            ]),
        ),
        el("div")
            .attr("data-proof", "cl-inverse")
            .child(inverse(ChecklistVariant::Compact)),
        el("div")
            .attr("data-proof", "cl-inverse-large")
            .child(inverse(ChecklistVariant::Large)),
    ))
}

/// What the query chose: the card the choice cards mark.
struct Asked {
    choice: String,
}

fn asked(query: Option<&str>) -> Asked {
    let mut out = Asked {
        choice: "a".to_owned(),
    };
    for pair in query.unwrap_or_default().split('&') {
        if let Some(("choice", value)) = pair.split_once('=')
            && matches!(value, "a" | "b" | "c")
        {
            value.clone_into(&mut out.choice);
        }
    }
    out
}

fn choices(path: &str, asked: &Asked) -> Stack {
    let at = |choice: &str| format!("{path}?choice={choice}#choices");
    let is = |choice: &str| asked.choice == choice;
    Stack::gap(5).children((
        el("div").attr("data-proof", "cc-tile").child(
            ChoiceCards::new("Mode").cards([
                ChoiceCard::link("Sales", at("a"))
                    .index("01")
                    .badge(Badge::new("Recommended").variant(BadgeVariant::Success))
                    .description("Work deals and contacts")
                    .chosen(is("a")),
                ChoiceCard::link("Support", at("b"))
                    .index("02")
                    .description("Answer tickets and calls")
                    .chosen(is("b")),
                ChoiceCard::link("Enterprise", at("c"))
                    .badge(Badge::new("Free"))
                    .line("Unlimited seats")
                    .chosen(is("c")),
            ]),
        ),
        el("div").attr("data-proof", "cc-large").child(
            ChoiceCards::new("Role")
                .variant(ChoiceCardsVariant::Large)
                .cards([
                    ChoiceCard::link("Sales team", at("a"))
                        .icon(icons::HANDSHAKE, Tone::Info)
                        .description("Work deals and contacts")
                        .chosen(is("a")),
                    ChoiceCard::link("Support team", at("b"))
                        .icon(icons::USERS, Tone::Named("cyan"))
                        .description("Answer tickets and calls")
                        .chosen(is("b")),
                ]),
        ),
        el("div").attr("data-proof", "cc-row").child(
            Card::new().body(
                ChoiceCards::new("Billing")
                    .variant(ChoiceCardsVariant::Row)
                    .cards([
                        ChoiceCard::link("Monthly seat", at("a"))
                            .description("Pay month by month")
                            .amount("₹150", Some("a seat a month".into()))
                            .chosen(is("a")),
                        ChoiceCard::link("Yearly", at("b"))
                            .description("Two months free")
                            .amount("₹1,500", Some("a seat a year".into()))
                            .chosen(is("b")),
                    ]),
            ),
        ),
        el("div").attr("data-proof", "cc-list").child(
            Card::new().body(
                ChoiceCards::new("Queue")
                    .variant(ChoiceCardsVariant::List)
                    .cards([
                        ChoiceCard::link("Renewal overdue", at("a"))
                            .index("#1042")
                            .badge(Badge::new("High").variant(BadgeVariant::Danger))
                            .description("Owner: Harleen Kaur")
                            .chosen(is("a")),
                        ChoiceCard::link("Quote requested", at("b"))
                            .index("#1043")
                            .description("Owner: Dalbir Oberoi")
                            .chosen(is("b")),
                        ChoiceCard::link("Contract signed", at("c"))
                            .index("#1044")
                            .description("Owner: Simran Arora")
                            .chosen(is("c")),
                    ]),
            ),
        ),
        el("form")
            .attr("data-proof", "cc-buttons")
            .attr("method", "get")
            .attr("action", path.to_owned())
            .child(
                ChoiceCards::new("Pick by button")
                    .variant(ChoiceCardsVariant::Large)
                    .cards([
                        ChoiceCard::button("Sales")
                            .submit("choice", "a")
                            .icon(icons::HANDSHAKE, Tone::Info)
                            .chosen(is("a")),
                        ChoiceCard::button("Support")
                            .submit("choice", "b")
                            .icon(icons::USERS, Tone::Named("cyan"))
                            .chosen(is("b")),
                    ]),
            ),
    ))
}

/// Organisations' tiles: filled with a tone or the accent, tinted, round, and the sizes.
fn avatars() -> Stack {
    let tile = |name: &'static str| Avatar::initials(name);
    Stack::gap(4).children((
        el("div")
            .attr("data-proof", "av-solid")
            .child(Row::gap(3).wrap().children((
                tile("Narmada Roadways").solid_in(Tone::Info),
                tile("Kaveri Cargo").solid_in(Tone::Named("cyan")),
                tile("Beas Logistics").solid(),
                tile("Sutlej Freight").solid_in(Tone::Success),
                tile("Ravi Movers").solid_in(Tone::Warning),
                tile("Chenab Haulage").solid_in(Tone::Danger),
                tile("Jhelum Express").solid_in(Tone::Named("violet")),
                tile("Tapti Lines").solid_in(Tone::Named("rose")),
                tile("Godavari Trans").solid_in(Tone::Named("orange")),
                tile("Krishna Carriers").solid_in(Tone::Named("slate")),
            ))),
        el("div")
            .attr("data-proof", "av-tint")
            .child(Row::gap(3).wrap().children((
                tile("Narmada Roadways").tone(Tone::Info),
                tile("Beas Logistics"),
            ))),
        el("div")
            .attr("data-proof", "av-sizes")
            .child(Row::gap(3).wrap().children((
                tile("Narmada Roadways").solid_in(Tone::Info).size(Size::Xs),
                tile("Narmada Roadways").solid_in(Tone::Info).size(Size::Sm),
                tile("Narmada Roadways").solid_in(Tone::Info),
                tile("Narmada Roadways").solid_in(Tone::Info).size(Size::Lg),
            ))),
        el("div").attr("data-proof", "av-inverse").child(
            Card::new()
                .variant(CardVariant::Inverse)
                .body(tile("Narmada Roadways").solid_in(Tone::Info)),
        ),
    ))
}

/// The choices the form widgets draw.
#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// Starter
    #[option(description = "One seat, no support", badge = "Free", icon = icons::USER_ROUND)]
    Starter,
    /// Team
    #[option(
        description = "Ten seats and a person to call",
        amount = "₹999",
        unit = "a month",
        icon = icons::USERS
    )]
    Team,
    /// Scale
    #[option(description = "As many as you need", amount = "₹9,999", unit = "a month", icon = icons::ZAP)]
    Scale,
}

/// A billing period.
#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    /// Monthly
    Month,
    /// Quarterly
    Quarter,
    /// Yearly
    Year,
}

/// A region.
#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    /// Mumbai
    Mumbai,
    /// Pune
    Pune,
    /// Chennai
    Chennai,
}

/// A form of option cards, a segmented choice and chips.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct Order {
    /// Plan
    #[validate(skip)]
    #[form(widget = option_cards, help = "You can change it later.")]
    pub plan: Plan,
    /// Billed
    #[validate(skip)]
    #[form(widget = segmented)]
    pub period: Period,
    /// Home region
    #[validate(skip)]
    #[form(widget = chips)]
    pub home: Region,
    /// Also in
    #[validate(skip)]
    #[form(widget = chips)]
    pub also: Many<Region>,
}

fn order_page(shell: AppShell, form: FormView<Order>, saved: Option<String>) -> AppPage {
    shell.page("Order").body(
        Stack::gap(6).children((
            el("div")
                .attr("data-proof", "order")
                .child(Card::titled("Choose a plan").body(form.post("/common/form"))),
            saved.map(|text| el("p").attr("data-proof", "saved").child(text)),
        )),
    )
}

/// A form of option rows.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct RowsOrder {
    /// Plan
    #[validate(skip)]
    #[form(widget = option_rows)]
    pub plan: Plan,
}

fn rows_page(shell: AppShell, form: FormView<RowsOrder>, saved: Option<String>) -> AppPage {
    shell.page("Order rows").body(
        Stack::gap(6).children((
            el("div")
                .attr("data-proof", "order-rows")
                .child(Card::titled("Choose a plan").body(form.post("/common/form/rows"))),
            saved.map(|text| el("p").attr("data-proof", "saved").child(text)),
        )),
    )
}

fn page(shell: AppShell, path: &str, asked: &Asked) -> AppPage {
    shell.page("Common parts").body(Stack::gap(10).children((
        section("key-values", "Key and value lists", key_values()),
        section("checklist", "Checklists", checklists()),
        section("choices", "Choice cards", choices(path, asked)),
        section("avatars", "Organisations' tiles", avatars()),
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
        NavGroup::new("Common")
            .item(NavItem::new("Common parts", "/common").icon(icons::PALETTE))
            .item(
                NavItem::new("Common parts, built-in theme", "/common/plain").icon(icons::PALETTE),
            ),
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
                    let asked = asked(query.as_deref());
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/common", query.as_deref()), &headers);
                    page(shell, "/common", &asked)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/common/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let asked = asked(query.as_deref());
                    let shell = shell().for_request(at("/common/plain", query.as_deref()), &headers);
                    page(shell, "/common/plain", &asked)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/common/form",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/common/form", query.as_deref()), &headers);
                    order_page(shell, FormView::<Order>::new(), None)
                },
            )
            .public(),
            RouteDef::on(
                Method::POST,
                "!/common/form",
                |headers: HeaderMap, sent: Result<Submit<Order>, Rejected<Order>>| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request("/common/form".to_owned(), &headers);
                    match sent {
                        Ok(Submit(order)) => {
                            let saved = format!(
                                "{:?} {:?} {:?} {}",
                                order.plan,
                                order.period,
                                order.home,
                                order.also.len()
                            );
                            order_page(shell, FormView::<Order>::new(), Some(saved)).into_response()
                        }
                        Err(rejected) => rejected
                            .respond(|form| order_page(shell.clone(), form, None))
                            .into_response(),
                    }
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/common/form/rows",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/common/form/rows", query.as_deref()), &headers);
                    rows_page(shell, FormView::<RowsOrder>::new(), None)
                },
            )
            .public(),
            RouteDef::on(
                Method::POST,
                "!/common/form/rows",
                |headers: HeaderMap, sent: Result<Submit<RowsOrder>, Rejected<RowsOrder>>| async move {
                    let shell = shell()
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request("/common/form/rows".to_owned(), &headers);
                    match sent {
                        Ok(Submit(order)) => rows_page(
                            shell,
                            FormView::<RowsOrder>::new(),
                            Some(format!("{:?}", order.plan)),
                        )
                        .into_response(),
                        Err(rejected) => rejected
                            .respond(|form| rows_page(shell.clone(), form, None))
                            .into_response(),
                    }
                },
            )
            .public(),
        ]
    }
}
