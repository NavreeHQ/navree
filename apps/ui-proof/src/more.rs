//! More looks and options of the components the toolkit already has, in the states the browser
//! suite runs against.
//!
//! | Page | Shows |
//! |---|---|
//! | `/more` | plain mono text and medium text, tables in cards and alerts, in a theme with a shape and colour roles |
//! | `/more/plain` | the same in the built-in theme |
//!
//! `?mode=light` or `?mode=dark` picks the mode.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::extract::RawQuery;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::theme::{
    Appearance, Corner, Corners, Face, Inverse, Mode, Rgb, Roles, Shape, Sizes, TableSizes,
    TextStyle, Theme, ThemeId, Token, TypeScale,
};
use navree::ui::*;

/// The shaped theme of the page: white cards on a tinted page, and the sizes of a table a design
/// measured, rows 46 px high under a heading 37 px high, cells padded 12 px above and below and
/// 16 px at their sides.
pub fn theme() -> Theme {
    let rgb = Rgb::hex;
    let mut spec = *Theme::NEUTRAL.spec();
    spec.light.set(Token::Ink1, rgb(0xfafaf9));
    let shape = Shape::new()
        .type_scale(
            TypeScale::new()
                .page_title(TextStyle::px(28).weight(600))
                .page_title_mono(TextStyle::px(26).weight(500))
                .item_title(TextStyle::px(15).weight(600))
                .item_description(TextStyle::px(12).line(1.42))
                .stat_hero(TextStyle::px(36).weight(500).face(Face::Mono)),
        )
        .corners(Corners::new().card(Corner::Px(16)).panel(Corner::Px(12)))
        .sizes(
            Sizes::new().tables(
                TableSizes::new()
                    .row_height(46)
                    .head_height(37)
                    .padding_x(16)
                    .padding_y(12),
            ),
        );
    let roles = Roles::new().card(rgb(0xffffff), rgb(0x121212)).inverse(
        Inverse::new()
            .surface(rgb(0x0a0a0a), rgb(0xffffff))
            .raised(rgb(0x161615), rgb(0xf2f2f0))
            .line(rgb(0x2a2a28), rgb(0xc4c4bf))
            .text(rgb(0xffffff), rgb(0x0a0a0a))
            .muted(rgb(0xb5b5b0), rgb(0x3d3d3a)),
    );
    Theme::custom(
        ThemeId::parse("proof-more").expect("a theme id"),
        "More",
        spec,
    )
    .and_then(|theme| theme.with_shape(shape))
    .and_then(|theme| theme.with_roles(roles))
    .expect("the more theme reads and its values are in range")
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

#[derive(Clone, TableRow)]
struct Lease {
    #[col(skip)]
    id: i64,
    #[col(sortable)]
    name: String,
    #[col(numeric)]
    seats: i64,
}

fn leases(count: i64) -> Vec<Lease> {
    (1..=count)
        .map(|id| Lease {
            id,
            name: format!("lease-{id:02}"),
            seats: id * 8,
        })
        .collect()
}

/// Tables in cards: one with no option, one on the card's surface with no toolbar and no footer
/// on its one page, and one of several pages with the same options.
fn tables() -> Stack {
    let query = |id: &str| TableQuery::<Lease>::parse(format!("/more/{id}"), "");
    let one = TablePage::new(leases(3), 3);
    let many = TablePage::new(leases(10), 60);
    let default_query = query("default");
    let bare_query = query("bare");
    let paged_query = query("paged");
    let default: Node = DataTable::new("lease-default", &default_query, &one).into();
    let bare: Node = DataTable::new("lease-bare", &bare_query, &one)
        .on_card()
        .without_toolbar()
        .without_footer_on_one_page()
        .into();
    let paged: Node = DataTable::new("lease-paged", &paged_query, &many)
        .on_card()
        .without_toolbar()
        .without_footer_on_one_page()
        .into();
    let actions_query = query("actions");
    let actions: Node = DataTable::new("lease-actions", &actions_query, &one)
        .on_card()
        .without_toolbar()
        .without_footer_on_one_page()
        .csrf("proof-token")
        .row_actions(|lease| match lease.id {
            1 => vec![RowAction::link("View", format!("/more/lease/{}", lease.id)).in_row()],
            2 => vec![
                RowAction::link("View", format!("/more/lease/{}", lease.id)).in_row(),
                RowAction::post("End", format!("/more/lease/{}/end", lease.id))
                    .destructive()
                    .in_row(),
                RowAction::link("Receipt", format!("/more/lease/{}/receipt", lease.id)),
            ],
            _ => vec![RowAction::link(
                "Receipt",
                format!("/more/lease/{}/receipt", lease.id),
            )],
        })
        .into();
    Stack::gap(6).children((
        el("div")
            .attr("data-proof", "table-actions")
            .child(Card::new().body(actions)),
        el("div")
            .attr("data-proof", "table-default")
            .child(Card::new().body(default)),
        el("div")
            .attr("data-proof", "table-bare")
            .child(Card::new().body(bare)),
        el("div")
            .attr("data-proof", "table-paged")
            .child(Card::new().body(paged)),
    ))
}

/// Alerts in the info tone, tinted, with no icon and on one line, beside the plain ones.
fn alerts() -> Stack {
    let tinted = |tone: AlertTone, proof: &'static str, title: &'static str| {
        el("div").attr("data-proof", proof).child(
            Alert::new(tone)
                .tinted()
                .without_icon()
                .title(title)
                .body("Nothing else to do."),
        )
    };
    Stack::gap(3).children((
        el("div")
            .attr("data-proof", "alert-info")
            .child(Alert::new(AlertTone::Info).title("Cards are charged at the end of the month")),
        el("div").attr("data-proof", "alert-plain").child(
            Alert::new(AlertTone::Success)
                .title("Saved")
                .body("Nothing else to do."),
        ),
        tinted(AlertTone::Neutral, "alert-tinted-neutral", "A note"),
        tinted(AlertTone::Info, "alert-tinted-info", "A tip"),
        tinted(AlertTone::Success, "alert-tinted-success", "You keep it"),
        tinted(AlertTone::Warning, "alert-tinted-warning", "Check it"),
        tinted(AlertTone::Danger, "alert-tinted-danger", "Blocked"),
        el("div").attr("data-proof", "alert-inline").child(
            Alert::new(AlertTone::Danger)
                .tinted()
                .without_icon()
                .inline()
                .title("Two nodes are down.")
                .body("Rentals on them are paused.")
                .actions(Button::new("Open").href("/nodes")),
        ),
        el("div").attr("data-proof", "alert-icon-tinted").child(
            Alert::new(AlertTone::Warning)
                .tinted()
                .title("With its icon")
                .body("The icon takes the tint's text colour."),
        ),
    ))
}

/// Code blocks: the design's (no bar, a word to copy by, wrapped, plain, on the inverse surface)
/// and the toolkit's own beside it.
fn code_blocks() -> Stack {
    let long = "navree new my-app --database timescale --kit saas --name \"My Application\" --description \"A multi-tenant application\" && cd my-app && navree dock up --detach --wait && navree migrate --seed && navree dev --port 8100 --watch --open --host 0.0.0.0";
    Stack::gap(4).children((
        el("div").attr("data-proof", "code-design").child(
            CodeBlock::new("sh", long)
                .copy_text("Copy")
                .without_bar()
                .wrap()
                .plain()
                .inverse(),
        ),
        el("div")
            .attr("data-proof", "code-default")
            .child(CodeBlock::new("rust", "let total = 42;").copy_button()),
        el("div")
            .attr("data-proof", "code-long")
            .child(CodeBlock::new("sh", long)),
        el("div")
            .attr("data-proof", "code-wrapped")
            .child(CodeBlock::new("sh", long).wrap()),
    ))
}

/// Copy fields: on the page's surface and on the inverse surface.
fn copy_fields() -> Stack {
    Stack::gap(4).children((
        el("div").attr("data-proof", "copy-plain").child(
            CopyField::new("copy-plain", "Your key", "nk_live_4f9a2c81d7e0")
                .help("Shown once. Keep it safe."),
        ),
        el("div").attr("data-proof", "copy-inverse").child(
            CopyField::new("copy-inverse", "Your key", "nk_live_4f9a2c81d7e0")
                .help("Shown once. Keep it safe.")
                .inverse(),
        ),
    ))
}

/// A meter in a card that has a title of its own: pill ends, a soft segment, no title or switch.
fn meters() -> Stack {
    use navree::ui::charts::{Ink, Meter, Segment, TableMode};
    let phases = || {
        Meter::new("Node phases")
            .segment(Segment::new("Leased", 5).ink(Ink::tone(Tone::Success)))
            .segment(Segment::new("Ready", 1).ink(Ink::tone(Tone::Success).soft()))
            .segment(Segment::new("Maintenance", 1).ink(Ink::slot(4)))
    };
    Stack::gap(4).children((
        el("div")
            .attr("data-proof", "meter-plain")
            .child(Card::titled("Phases, as the toolkit draws them").body(phases())),
        el("div").attr("data-proof", "meter-design").child(
            Card::titled("Node phases").body(
                phases()
                    .pill()
                    .height(12)
                    .hide_title()
                    .table(TableMode::ScreenReader),
            ),
        ),
    ))
}

/// Items: a title and a description the theme gives its own sizes.
fn items() -> Stack {
    Stack::gap(3).children(
        el("div").attr("data-proof", "item").child(
            Item::new("Pay by card")
                .description("Charged at the end of each month.")
                .variant(ItemVariant::Outline),
        ),
    )
}

/// Stats: tinted in each tone, and one with its figure drawn large.
fn stats() -> Grid {
    let tinted = |proof: &'static str, tone: Tone| {
        el("div").attr("data-proof", proof).child(
            Stat::new("You keep", "₹9,00,000")
                .tone(tone)
                .variant(StatVariant::Tinted)
                .caption("after fees"),
        )
    };
    Grid::cols(2).gap(4).children((
        el("div")
            .attr("data-proof", "stat-plain")
            .child(Stat::new("You keep", "₹9,00,000").caption("after fees")),
        tinted("stat-tinted-neutral", Tone::Neutral),
        tinted("stat-tinted-success", Tone::Success),
        tinted("stat-tinted-danger", Tone::Danger),
        el("div")
            .attr("data-proof", "stat-hero")
            .child(Stat::new("Balance", "₹1,24,000").hero()),
    ))
}

fn page(shell: AppShell) -> AppPage {
    shell
        .page("More looks")
        .title_face(Face::Mono)
        .subtitle((
            "Looks of ",
            Text::new("navree-ui").inline().mono(),
            " components",
        ))
        .body(Stack::gap(10).children((
            section("text", "Plain mono text and medium text", text_looks()),
            section("tables", "Tables in cards", tables()),
            section("alerts", "Alerts", alerts()),
            section("code", "Code blocks", code_blocks()),
            section("copy", "Copy fields", copy_fields()),
            section("meters", "Meters", meters()),
            section("items", "Items", items()),
            section("stats", "Stats", stats()),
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
                        .appearance(Appearance::new(theme(), Mode::Light))
                        .for_request(at("/more", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/more/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    let shell = shell().for_request(at("/more/plain", query.as_deref()), &headers);
                    page(shell)
                },
            )
            .public(),
        ]
    }
}
