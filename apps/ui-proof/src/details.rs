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
use navree::ui::form::FormView;
use navree::ui::marketing::{CtaBand, Feature, FeatureGrid, Ticker};
use navree::ui::theme::{
    Appearance, Corner, Corners, Face, Mode, Rgb, Roles, Shape, SidebarSizes, Sizes, TextStyle,
    Theme, ThemeId, TypeScale,
};
use navree::ui::*;
use serde::Deserialize;

/// The shaped theme of the page: a small step of 14 px and a caption of 11 px, badges 22 px high
/// with 8 px at their ends, a compact badge of the same, the focus ring a pixel off its control,
/// icons drawn with a stroke of 1.8, a sidebar whose group label is 20 px high and 12 px at weight
/// 500, whose links have 10 px at their sides and between icon and words and read their own text
/// colours, whose person's row is 44 px high, whose foot card has 14 px of padding and corners,
/// breadcrumbs whose separator is a faint grey, and segmented groups 40 px high with 13 px labels.
pub fn theme() -> Theme {
    let rgb = Rgb::hex;
    let spec = *Theme::NEUTRAL.spec();
    let shape = Shape::new()
        .type_scale(
            TypeScale::new()
                .small(TextStyle::px(14).weight(500))
                .caption(TextStyle::px(11).weight(600))
                .sidebar_label(TextStyle::px(12).weight(500))
                .segment(TextStyle::px(13).weight(500))
                .timeline_time(TextStyle::px(13).weight(500).face(Face::Mono))
                .timeline_title(TextStyle::px(13).weight(500))
                .timeline_detail(TextStyle::px(12).line(1.4))
                .fact_label(TextStyle::px(12).weight(500).tracking(0.0))
                .fact_value(TextStyle::px(12).face(Face::Mono))
                .fact_detail(TextStyle::px(12).weight(500))
                .stepper_value(TextStyle::px(44).weight(500).tracking(-0.04)),
        )
        .corners(Corners::new().sidebar_card(Corner::Px(14)))
        .sizes(
            Sizes::new()
                .badge_height(22)
                .badge_padding_x(8)
                .badge_compact_height(22)
                .badge_compact_padding_x(8)
                .focus_offset(1)
                .icon_stroke(1.8)
                .avatar(30)
                .segment_height(40)
                .timeline_time_width(44)
                .sidebar(
                    SidebarSizes::new()
                        .label_height(20)
                        .label_padding_bottom(6)
                        .item_padding_x(10)
                        .item_gap(10)
                        .user_height(44)
                        .user_padding_x(8)
                        .user_gap(10)
                        .card_padding(14),
                ),
        );
    let roles = Roles::new()
        .nav_text(rgb(0x3d3d3a), rgb(0xd6d6d2))
        .nav_text_current(rgb(0x0a0a0a), rgb(0xffffff))
        .breadcrumb_separator(rgb(0xc4c4bf), rgb(0x4a4a47));
    Theme::custom(
        ThemeId::parse("proof-details").expect("a theme id"),
        "Details",
        spec,
    )
    .and_then(|theme| theme.with_shape(shape))
    .and_then(|theme| theme.with_roles(roles))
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
                    .label("Trail in the page")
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

fn segments() -> Grid {
    let group = |name: &'static str| {
        ButtonGroup::new(name).segmented().children((
            Button::new("Month").href("/details").current(true),
            Button::new("Year").href("/details/plain"),
        ))
    };
    Grid::cols(2).gap(4).children((
        held("segments", group("Mode")),
        held("segments-flat", group("Flat mode").flat()),
    ))
}

/// A form whose fields come in two sections after its first two fields.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct Account {
    /// Name
    #[validate(length(min = 1))]
    name: String,
    /// Email
    #[validate(email)]
    #[form(widget = email)]
    email: String,
    /// Card number
    #[validate(length(min = 1))]
    #[form(
        section = "Billing",
        section_help = "We charge this card on the first of the month."
    )]
    card: String,
    /// Tax number
    #[validate(skip)]
    #[serde(default)]
    tax: String,
    /// Seats
    #[validate(skip)]
    #[serde(default)]
    #[form(section = "Team")]
    seats: String,
}

fn sections() -> Grid {
    Grid::cols(2).gap(4).children((
        held("sections", FormView::<Account>::new().post("/details")),
        held(
            "sections-none",
            Text::muted("A form with no section is as it was."),
        ),
    ))
}

/// The panel `navree_notify::ui::NotificationBell` draws, written out with the same slots (this
/// app does not depend on the crate, which needs a database): an unread notification with a
/// link and words, a read one with no link, and the time of each, as the bell writes it in UTC
/// and, once given the reader's zone, with its offset.
fn bell() -> Node {
    let time = |instant: &'static str, text: &'static str| {
        el("time").attr("datetime", instant).child(text)
    };
    let mark = |action: &'static str, label: &'static str| {
        el("form")
            .attr("method", "post")
            .attr("action", action)
            .child(Button::ghost(label).size(Size::Sm).submit())
    };
    el("div")
        .slot("notification-bell")
        .attr("data-unread", "1")
        .attr("aria-label", "Notifications")
        .children((
            el("div").slot("notification-head").children((
                el("h2").slot("notification-title").child("Notifications"),
                el("span")
                    .slot("notification-count")
                    .attr("aria-label", "1 unread")
                    .child(Badge::new("1")),
                mark("/details", "Mark all read"),
            )),
            el("ul").slot("notification-list").children((
                el("li")
                    .slot("notification")
                    .flag("data-unread", true)
                    .children((
                        el("a")
                            .slot("notification-link")
                            .attr("href", "/details")
                            .child("Contact moved"),
                        el("p")
                            .slot("notification-message")
                            .child("Gurpreet now works at Agra"),
                        time("2026-11-06T10:30:00Z", "6 Nov 2026, 16:00 +05:30"),
                        mark("/details", "Mark read"),
                    )),
                el("li").slot("notification").children((
                    el("span").slot("notification-link").child("Old news"),
                    time("2026-11-05T08:00:00Z", "5 Nov 2026, 08:00 UTC"),
                )),
            )),
        ))
        .into()
}

/// A ticker of recent activity, one item of it a link.
fn ticker() -> Node {
    held(
        "ticker",
        Ticker::new("Recent activity")
            .item("Harleen booked 8 seats in Ludhiana")
            .item(
                el("a")
                    .attr("href", "/details")
                    .child("A depot opened in Jalandhar"),
            )
            .item("Gurpreet topped up the balance")
            .item("A shop added 16 items in Agra")
            .item("Harleen approved a refund"),
    )
    .into()
}

/// A form of two fields drawn as one line with its button.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct Subscribe {
    /// Email
    #[validate(email)]
    #[form(widget = email)]
    email: String,
    /// Name
    #[validate(skip)]
    #[serde(default)]
    name: String,
}

/// A form on one line, a feature and a call-to-action band on the inverse surface, each beside
/// the same block drawn as it always was.
fn lines() -> Grid {
    Grid::cols(2).gap(4).children((
        held(
            "inline-form",
            FormView::<Subscribe>::new()
                .post("/details")
                .submit("Subscribe")
                .inline(),
        ),
        held(
            "plain-form",
            FormView::<Subscribe>::new()
                .post("/details")
                .submit("Subscribe"),
        ),
        held(
            "inverse-feature",
            FeatureGrid::new()
                .cols(2)
                .feature(Feature::new("Fast", "Pages in a blink.").inverse())
                .feature(Feature::new("Plain", "Drawn as it always was.")),
        ),
        held(
            "inverse-band",
            CtaBand::new("proof-cta", "Start today.")
                .lead("It takes a minute.")
                .action(Button::primary("Build my dashboard").href("/details"))
                .inverse(),
        ),
    ))
}

/// An amount that ticks two dollars a second, on its own and as a stat's figure.
fn tickers() -> Grid {
    let ticking = || {
        charts::CountUp::new(4820, "$4,820.00")
            .locale("en-US")
            .per_second(2.0)
            .places(2)
    };
    Grid::cols(2).gap(4).children((
        held("tick", Text::new(ticking()).inline()),
        held("tick-stat", Stat::new("Account balance", ticking())),
    ))
}

/// A fleet's capacity as a waffle, and a release's stages as a waterfall of seconds.
fn charts() -> Grid {
    let row = |name: &'static str, free: usize| {
        let cells: Vec<&str> = (0..8)
            .map(|at| match at {
                at if at < 4 => "Booked",
                at if at < 4 + free => "Free",
                _ => "Held",
            })
            .collect();
        (name, cells)
    };
    let mut waffle = charts::Heatmap::new("Capacity")
        .category("Booked", charts::Ink::slot(1))
        .category("Free", charts::Ink::slot(2))
        .category("Held", charts::Ink::slot(3))
        .columns(["1", "2", "3", "4", "5", "6", "7", "8"]);
    for (name, free) in [("Row 1", 2), ("Row 2", 3), ("Row 3", 4), ("Row 4", 1)] {
        let (name, cells) = row(name, free);
        waffle = waffle.category_row(name, cells);
    }
    Grid::cols(2).gap(4).children((
        held("waffle", waffle.waffle()),
        held(
            "stages",
            charts::Waterfall::new("A release, stage by stage")
                .format(charts::NumberFormat::number().max_decimals(1).suffix(" s"))
                .start("Request accepted", 0.3)
                .step("Server chosen", 0.4)
                .step("Image built", 1.2)
                .step("Disk attached", 0.9)
                .step("Ready", 0.4)
                .total("Total"),
        ),
    ))
}

/// A price in dollars to the cent, in steps of five cents, between none and ten.
#[derive(Debug, Deserialize, Validate, Form)]
pub struct Pricing {
    /// Price per hour
    #[validate(range(min = 0.0, max = 10.0))]
    #[form(stepper, help = "In dollars, in steps of five cents.")]
    price: f64,
}

fn steppers() -> Grid {
    Grid::cols(2).gap(4).children((
        held(
            "stepper",
            NumberStepper::new(
                Input::number("proof-price")
                    .attr("aria-label", "Price per hour")
                    .value("1.07")
                    .attr("min", "0")
                    .attr("max", "1.2")
                    .attr("step", "0.05"),
            )
            .words("Lower the price by 5 cents", "Raise the price by 5 cents"),
        ),
        held("stepper-form", FormView::<Pricing>::new().post("/details")),
    ))
}

fn bells() -> Grid {
    Grid::cols(2).gap(4).children((
        held("bell", bell()),
        held(
            "bell-empty",
            el("div")
                .slot("notification-bell")
                .attr("data-unread", "0")
                .attr("aria-label", "Notifications")
                .children((
                    el("div")
                        .slot("notification-head")
                        .child(el("h2").slot("notification-title").child("Notifications")),
                    el("p")
                        .slot("notification-empty")
                        .child("You're all caught up"),
                )),
        ),
    ))
}

fn events() -> Grid {
    let timeline = |id: &'static str, plain: bool| {
        let timeline = Timeline::new(id, "Site events")
            .event(
                TimelineEvent::new("Node 7 drained")
                    .time_text("09:41")
                    .detail("Scheduled maintenance"),
            )
            .event(
                TimelineEvent::new("Node 7 back")
                    .time_text("10:02")
                    .detail("Ready for work"),
            );
        if plain {
            timeline.variant(TimelineVariant::Plain)
        } else {
            timeline
        }
    };
    Grid::cols(2).gap(4).children((
        held("timeline-plain", timeline("events-plain", true)),
        held("timeline-rail", timeline("events-rail", false)),
        held(
            "facts",
            FactGrid::new()
                .card(FactCard::new("Disk 5", "61 °C").detail("Healthy"))
                .card(FactCard::new("Disk 6", "64 °C").detail("Healthy")),
        ),
    ))
}

fn page(shell: AppShell, title: &'static str) -> AppPage {
    shell
        .badge(
            Badge::new("Internal")
                .variant(BadgeVariant::Solid)
                .compact(),
        )
        .footer_slot(Card::new().body(Stack::gap(2).children((
            Stat::new("Account balance", "$4,820.00"),
            Button::primary("Add funds").size(Size::Sm),
        ))))
        .user_menu(
            UserMenu::new("Dalbir Oberoi", "dalbir@example.com")
                .avatar(Avatar::initials("Dalbir Oberoi").shape(AvatarShape::Circle))
                .chevron(false)
                .action("Sign out", "/sign-out"),
        )
        .page(title)
        .crumb("Sites", "/details")
        .current_crumb("Details")
        .body(Stack::gap(10).children((
            section("small", "Small and caption text", small_text()),
            section("rings", "Focus rings and icons", rings()),
            section("segments", "Segmented groups", segments()),
            section("events", "Timelines and fact cards", events()),
            section("sections", "A form in sections", sections()),
            section("bell", "The notification bell's panel", bells()),
            section("stepper", "A number as a stepper", steppers()),
            section("charts", "A waffle and a release's stages", charts()),
            section("tick", "A figure that counts on", tickers()),
            section("lines", "A form on one line and inverse blocks", lines()),
            section("ticker", "A ticker", ticker()),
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
