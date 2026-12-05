//! `/record` and `/record/plain`: record page header (`AppPage::record`, `leading`, `meta`),
//! `Shell::groups`, `FilterChips`, `KeyValues::stacked`, `ToggleButton::post`, `Grid::align`,
//! two-line table cells (`TableCell::lines` and `CellLines`), and `Button::inline`.
//!
//! `?mode=light` or `?mode=dark` picks the mode; `?stage=lead|won|at-risk` picks the current
//! filter chip; `?starred=1` draws the record's star toggle pressed.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::extract::RawQuery;
use navree::http::response::IntoResponse;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::theme::{Appearance, Mode};
use navree::ui::*;

use crate::shell_options::shell_theme;

#[derive(Clone, TableRow)]
struct ContactRow {
    #[col(skip)]
    id: i64,
    #[col(link = "/record?contact={id}")]
    person: CellLines,
    #[col(cell = role_cell)]
    role: String,
    city: String,
}

fn role_cell(row: &ContactRow) -> CellLines {
    CellLines::new(&row.role, &row.city)
}

fn query_value<'a>(query: Option<&'a str>, key: &str) -> Option<&'a str> {
    query.unwrap_or_default().split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

fn with_query(path: &str, query: Option<&str>) -> String {
    match query {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_owned(),
    }
}

fn section(id: &'static str, title: &'static str, content: impl IntoNodes) -> Element {
    el("section")
        .attr("id", id)
        .children((Heading::h2(title), Stack::gap(4).children(content)))
}

pub(crate) fn shell() -> Shell {
    Shell::new("Narmada").context("Record proof").groups([
        NavGroup::new("Sales")
            .item(NavItem::new("Overview", "/").icon(icons::LAYOUT_DASHBOARD))
            .item(NavItem::new("Record", "/record").icon(icons::USERS))
            .item(NavItem::new("Lead record", "/record/lead").icon(icons::USER)),
        NavGroup::new("Views")
            .item(NavItem::new("Record, built-in theme", "/record/plain").icon(icons::PALETTE))
            .item(NavItem::new("Shell options", "/shell/options").icon(icons::PANEL_LEFT)),
    ])
}

fn filter_chips_sample(base: &str, stage: &str, mode: Option<&str>) -> Element {
    let href = |next: &str| match mode {
        Some(mode) => format!("{base}?mode={mode}&stage={next}"),
        None => format!("{base}?stage={next}"),
    };
    el("div").attr("data-proof", "filter-chips").child(
        FilterChips::new("Filter deals by stage")
            .chip(
                FilterChip::new("Lead", href("lead"))
                    .tone(Tone::Info)
                    .count(12)
                    .current(stage == "lead"),
            )
            .chip(
                FilterChip::new("Won", href("won"))
                    .tone(Tone::Success)
                    .count(9)
                    .current(stage == "won"),
            )
            .chip(
                FilterChip::new("At risk", href("at-risk"))
                    .tone(Tone::Warning)
                    .count(4)
                    .current(stage == "at-risk"),
            )
            .chip(
                FilterChip::new("Lost", href("lost"))
                    .tone(Tone::Danger)
                    .count(2)
                    .current(stage == "lost"),
            )
            .total("Total", 27),
    )
}

fn stacked_details_sample(base: &str) -> Stack {
    let primary_card = Card::titled("Account details").body(
        el("div").attr("data-proof", "kv-stacked-3").child(
            KeyValues::new().stacked(3).rows([
                KeyValue::new("Owner", "Ananya Sharma"),
                KeyValue::new(
                    "Company",
                    el("span").attr("data-proof", "inline-link").child(
                        Button::new("Acme Logistics Pvt. Ltd.")
                            .variant(ButtonVariant::Link)
                            .href(base)
                            .inline(),
                    ),
                ),
                KeyValue::new("Region", "Mumbai"),
                KeyValue::new("Account ID", "ACC-00421").mono(),
                KeyValue::new(
                    "Billing email",
                    "accounts-payable@acme-logistics.example.com",
                ),
                KeyValue::new(
                    "Status",
                    Badge::new("Active").variant(BadgeVariant::Success),
                ),
            ]),
        ),
    );
    let compact_card =
        Card::titled("Renewal").body(el("div").attr("data-proof", "kv-stacked-2").child(
            KeyValues::new().stacked(2).rows([
                KeyValue::new("Renewal date", "2026-09-01").mono(),
                KeyValue::new("Annual value", "₹14,40,000").mono(),
            ]),
        ));
    let wide_card = Card::titled("Quarterly breakdown").body(
        el("div")
            .attr("data-proof", "kv-stacked-4")
            .child(KeyValues::new().stacked(4).rows([
                KeyValue::new("Q1", "₹3,20,000").mono(),
                KeyValue::new("Q2", "₹3,60,000").mono(),
                KeyValue::new("Q3", "₹3,80,000").mono(),
                KeyValue::new("Q4", "₹3,80,000").mono(),
            ])),
    );
    Stack::gap(4).children((
        el("div").attr("data-proof", "grid-align").child(
            Grid::cols(2)
                .gap(4)
                .align(Align::Start)
                .children((primary_card, compact_card)),
        ),
        wide_card,
    ))
}

fn two_line_tables_sample() -> Stack {
    let plain = Table::new()
        .label("Plain two-line table")
        .head((TableHead::new("Contact"), TableHead::new("Location")))
        .rows((
            TableRowEl::new((
                TableCell::lines("Ananya Sharma", "ananya@acme.test"),
                TableCell::lines("Mumbai", "India Standard Time"),
            )),
            TableRowEl::new((
                TableCell::lines("Kabir Bedi", "kabir@acme.test"),
                TableCell::lines("Ludhiana", "Punjab"),
            )),
        ));

    let rows = vec![
        ContactRow {
            id: 1,
            person: CellLines::new("Ananya Sharma", "ananya.sharma@acme-logistics.example.com"),
            role: "VP Operations".to_owned(),
            city: "Mumbai".to_owned(),
        },
        ContactRow {
            id: 2,
            person: CellLines::new(
                "Harpreet Singh Gill — Regional Fleet Coordinator",
                "harpreet.singh.gill.operations@northern-corridor-logistics.example.com",
            ),
            role: "Regional Operations Director".to_owned(),
            city: "Ludhiana".to_owned(),
        },
    ];
    let query = TableQuery::<ContactRow>::parse("/record", "");
    let page = TablePage::new(rows, 2);
    let data_table: Node = DataTable::new("record-contacts", &query, &page)
        .caption("Contacts")
        .without_toolbar()
        .without_footer_on_one_page()
        .into();

    Stack::gap(4).children((
        el("div")
            .attr("data-proof", "table-cell-lines")
            .child(plain),
        el("div")
            .attr("data-proof", "data-table-cell-lines")
            .child(data_table),
    ))
}

fn toggle_post_sample(star_path: &str, starred: bool) -> Element {
    el("div").attr("data-proof", "toggle-post").child(
        Card::titled("Posting toggles").body(
            Row::gap(2).wrap().children((
                ToggleButton::post(star_path, starred)
                    .icon(icons::PIN)
                    .label(if starred { "Pinned" } else { "Pin" }),
                ToggleButton::post(star_path, !starred)
                    .icon(icons::BELL)
                    .label(if !starred { "Muted" } else { "Mute" })
                    .size(Size::Sm),
                ToggleButton::post(star_path, starred)
                    .icon(icons::MAIL)
                    .aria_label("Email updates")
                    .size(Size::Sm),
            )),
        ),
    )
}

fn build_page(headers: &HeaderMap, query: Option<&str>, shaped: bool) -> AppPage {
    let base = if shaped { "/record" } else { "/record/plain" };
    let star_path = if shaped {
        "/record/star"
    } else {
        "/record/plain/star"
    };
    let stage = query_value(query, "stage").unwrap_or("lead");
    let mode = query_value(query, "mode");
    let starred = query_value(query, "starred") == Some("1");

    let mut base_shell = shell();
    if shaped {
        base_shell = base_shell.appearance(Appearance::new(shell_theme(), Mode::Light));
    }
    let app_shell = base_shell.for_request(with_query(base, query), headers);

    app_shell
        .page("Ananya Sharma")
        .crumb("Contacts", base)
        .record()
        .leading(Avatar::initials("Ananya Sharma").solid_in(Tone::Info))
        .title_aside((
            Badge::new("Active").variant(BadgeVariant::Success),
            Badge::new("Enterprise"),
        ))
        .subtitle("Acme Logistics · Enterprise account")
        .meta([
            Meta::icon(icons::MAIL, "ananya@acme.test"),
            Meta::icon(icons::PHONE, "+91 98200 12345"),
            Meta::new("Mumbai"),
        ])
        .actions((
            ToggleButton::post(star_path, starred)
                .icon(icons::STAR)
                .label(if starred { "Starred" } else { "Star" }),
            Button::outline("Edit").href(base),
            Button::primary("New note"),
        ))
        .body(Stack::gap(8).children((
            section(
                "filter-chips",
                "Filter chips",
                filter_chips_sample(base, stage, mode),
            ),
            section(
                "stacked-details",
                "Stacked details",
                stacked_details_sample(base),
            ),
            section("two-line-cells", "Two-line cells", two_line_tables_sample()),
            section(
                "toggles",
                "Posting toggle buttons",
                toggle_post_sample(star_path, starred),
            ),
            section(
                "activity",
                "Activity",
                crate::record_activity::activity_sample(
                    base,
                    query_value(query, "add").unwrap_or("note"),
                    query_value(query, "added") == Some("1"),
                ),
            ),
        )))
}

pub struct RecordPages;

impl Injectable for RecordPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for RecordPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/record",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    build_page(&headers, query.as_deref(), true)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/record/plain",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    build_page(&headers, query.as_deref(), false)
                },
            )
            .public(),
            RouteDef::on(Method::POST, "!/record/star", || async move {
                Reply::redirect("/record?starred=1").into_response()
            })
            .public(),
            RouteDef::on(Method::POST, "!/record/plain/star", || async move {
                Reply::redirect("/record/plain?starred=1").into_response()
            })
            .public(),
        ]
    }
}
