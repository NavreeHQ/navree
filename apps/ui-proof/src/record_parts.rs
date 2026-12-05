//! `/record/lead` and `/record/lead/plain`: a lead's record page drawn with the record page's
//! parts and nothing of the app's own. The header's photo with its ring, badge and link, its
//! facts that copy, are hidden, add what is missing and name a person, the journey's `Steps`
//! with a `SelectMenu` at their end, `Presence` and a `RecordPager` in the top bar, a
//! `Callout`, tabs with counts, a card's count, masked text, a money field's currency picked
//! inside its box with flags beside the countries, and the side column's `Radial` and `Checks`,
//! `ItemList`, `TagChips` and `Pips`.
//!
//! `/record/lead` draws it in a theme that sets the tabs' and the record's own colours and sizes;
//! `/record/lead/plain` in the built-in theme, which sets none of them. Every button that
//! changes something posts to `/record/lead/act`, which comes back to the page.

use std::sync::Arc;

use http::{HeaderMap, Method};
use navree::http::response::IntoResponse;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::form::{FormView, Money};
use navree::ui::theme::{
    Appearance, Corner, Corners, Mode, RecordRoles, RecordSizes, Rgb, Roles, Shape, Sizes,
    TabRoles, TabSizes, TextStyle, Theme, ThemeId, TypeScale,
};
use navree::ui::*;
use serde::Deserialize;

use crate::deal_form::Currency;
use crate::record::shell;

/// Where every button that changes something posts.
const ACT: &str = "/record/lead/act";

/// The lead's budget and the country they want to study in: one money field with its currency
/// inside its box, and a country picker with a flag beside each country.
#[derive(Debug, Deserialize, Validate, Form)]
struct Budget {
    /// Estimated budget
    #[validate(skip)]
    #[form(placeholder = "20,00,000")]
    budget: Money,
    /// Currency
    #[validate(skip)]
    #[form(widget = select)]
    currency: Currency,
    /// Preferred country
    #[validate(skip)]
    #[form(widget = listbox)]
    country: String,
}

/// The flag of a country the picker offers.
fn country_flag(code: &str) -> Option<Node> {
    let code = match code {
        "CA" => flags::CA,
        "AU" => flags::AU,
        "GB" => flags::GB,
        "IE" => flags::IE,
        _ => return None,
    };
    Some(Flag::new(code).decorative().into())
}

/// A theme that sets the tabs' and the record parts' own colours and sizes: the open tab's
/// count solid in the accent and the others quiet, shorter tabs with a full-width line, and
/// the record header's gaps.
fn lead_theme() -> Theme {
    let rgb = Rgb::hex;
    let roles = Roles::new()
        .tabs(
            TabRoles::new()
                .text(rgb(0x3f4a44), rgb(0xa9b5ae))
                .current_line(rgb(0x0b7a3e), rgb(0x3dff8f))
                .count_fill(rgb(0xe8f3ec), rgb(0x12261b))
                .count_text(rgb(0x0b5f31), rgb(0x9fe8bd))
                .current_count_fill(rgb(0x0b7a3e), rgb(0x3dff8f))
                .current_count_text(rgb(0xffffff), rgb(0x03130a)),
        )
        .record(
            RecordRoles::new()
                .avatar_ring(rgb(0x0b7a3e), rgb(0x3dff8f))
                .steps_fill(rgb(0xf4f6f5), rgb(0x0e1411)),
        );
    let shape = Shape::new()
        .corners(Corners::new().tab_count(Corner::Pill).tag(Corner::Px(6)))
        .type_scale(
            TypeScale::new()
                .tab(TextStyle::px(13).weight(600))
                .tab_current(TextStyle::px(13).weight(700))
                .tab_count(TextStyle::px(11).weight(700)),
        )
        .sizes(
            Sizes::new()
                .tabs(
                    TabSizes::new()
                        .height(32)
                        .padding_x(10)
                        .gap(6)
                        .list_gap(4)
                        .line_inset(0)
                        .count_height(18)
                        .count_padding_x(6),
                )
                .record(RecordSizes::new().gap(8).fact_gap_x(16).tag_height(22)),
        );
    Theme::NAVREE
        .renamed(
            ThemeId::parse("lead-proof").expect("a theme id"),
            "Lead proof",
        )
        .with_shape(shape)
        .and_then(|theme| theme.with_roles(roles))
        .expect("every value of the shape and the roles in range")
}

fn header_facts() -> Vec<Meta> {
    vec![
        Meta::icon(icons::PHONE, "+91 98144 83059")
            .ltr()
            .copy("+919814483059", "Copy the phone number"),
        Meta::add("Add email", "/record/lead#email").start(icon(icons::MAIL)),
        Meta::icon(icons::ID_CARD, "•••••• 41").hidden("Hidden by your role"),
        Meta::person(
            Avatar::initials("Imran Qureshi")
                .size(Size::Xs)
                .tone(Tone::named("blue")),
            "Imran Qureshi",
        )
        .start("Lead manager"),
    ]
}

fn journey() -> Steps {
    Steps::new("Journey")
        .step(
            Step::new("Lead")
                .caption("Assigned 21 Nov")
                .done()
                .href("/record/lead#lead"),
        )
        .step(Step::new("Application").caption("Submitted 24 Nov").done())
        .step(Step::new("Admission").caption("Offer received").current())
        .step(Step::new("Visa").caption("Not started"))
        .step(Step::new("Enrolment").caption("Not started"))
        .end(
            SelectMenu::new("Lead status", "Assigned")
                .item(MenuItem::post("Contacted", ACT))
                .item(MenuItem::post("Cold", ACT))
                .item(MenuItem::post("Lost", ACT)),
        )
}

fn main_column() -> Stack {
    let personal = Card::titled("Personal details")
        .count("9 of 10")
        .action(
            Button::icon_only(icons::PENCIL, "Edit personal details")
                .variant(ButtonVariant::Ghost)
                .size(Size::Xs),
        )
        .body(KeyValues::new().stacked(2).rows([
            KeyValue::new("Date of birth", "14 Mar 2003"),
            KeyValue::new("City", "Ludhiana"),
            KeyValue::new("Passport", Text::masked("•••••• 41")),
            KeyValue::new("Highest education", "B.Com, 2024"),
        ]));
    let budget = Card::titled("Budget and country").body(
        FormView::<Budget>::new()
            .post(ACT)
            .prefix_select("budget", "currency")
            .options(
                "country",
                [
                    ("CA".to_owned(), "Canada".to_owned()),
                    ("AU".to_owned(), "Australia".to_owned()),
                    ("GB".to_owned(), "United Kingdom".to_owned()),
                    ("IE".to_owned(), "Ireland".to_owned()),
                ],
            )
            .option_flags("country", country_flag)
            .with_values(vec![("country".to_owned(), "CA".to_owned())])
            .submit("Save"),
    );
    Stack::gap(4).children((personal, budget))
}

fn side_column() -> Stack {
    let complete = Card::titled("Profile").body(
        Stack::gap(3).children((
            Row::gap(3).children((
                Radial::new(86, "Profile complete").tone(Tone::Success),
                Text::new("86% complete: three things are missing."),
            )),
            Checks::new("Missing")
                .row(CheckRow::new("Passport expiry date").action("Add", "/record/lead#passport"))
                .row(CheckRow::new("IELTS score").action("Add", "/record/lead#ielts"))
                .row(CheckRow::new("Statement of purpose").locked("Lead manager")),
        )),
    );
    let people = Card::titled("People").body(
        ItemList::new()
            .item(
                Item::new("Imran Qureshi")
                    .media(
                        Avatar::initials("Imran Qureshi")
                            .size(Size::Md)
                            .tone(Tone::named("blue")),
                    )
                    .description("Lead manager")
                    .aside(Badge::new("Owner")),
            )
            .item(
                Item::new("Tanvi Arora")
                    .media(
                        Avatar::initials("Tanvi Arora")
                            .size(Size::Md)
                            .tone(Tone::named("purple")),
                    )
                    .description("Counsellor for Canada and the United Kingdom, intake 2027"),
            ),
    );
    let tags = Card::titled("Tags").body(
        TagChips::new("Tags")
            .tag("IELTS 7+", Tone::named("blue"))
            .tag("Scholarship", Tone::named("pink"))
            .tag("Canada", Tone::named("green"))
            .add(
                "Add tag",
                Row::gap(2).children((
                    Input::text("tag").placeholder("New tag").size(Size::Sm),
                    Button::primary("Add").size(Size::Sm).post(ACT),
                )),
            ),
    );
    let walk_ins = Card::titled("Walk-ins").body(
        Pips::new(3, 5, "3 walk-ins")
            .href("/record/lead#walk-ins")
            .end(
                Button::new("Record walk-in")
                    .variant(ButtonVariant::Link)
                    .post(ACT),
            ),
    );
    Stack::gap(4).children((complete, people, tags, walk_ins))
}

fn build_page(headers: &HeaderMap, shaped: bool) -> AppPage {
    let base = if shaped {
        "/record/lead"
    } else {
        "/record/lead/plain"
    };
    let mut base_shell = shell();
    if shaped {
        base_shell = base_shell.appearance(Appearance::new(lead_theme(), Mode::Light));
    }
    base_shell
        .for_request(base, headers)
        .page("Navdeep Gill")
        .crumb("Leads", base)
        .presence(Presence::new(
            Avatar::initials("Tanvi Arora")
                .size(Size::Xs)
                .tone(Tone::named("purple"))
                .online(),
            "Tanvi Arora is viewing",
        ))
        .pager(
            RecordPager::new("5 of 248 in All leads")
                .prev(base, "Previous lead", "k")
                .next(base, "Next lead", "j"),
        )
        .record()
        .leading(
            Avatar::initials("Navdeep Gill")
                .size(Size::Lg)
                .shape(AvatarShape::Circle)
                .tone(Tone::named("blue"))
                .ring()
                .badge(icons::CAMERA)
                .href("/record/lead#photo", "Change the photo of Navdeep Gill"),
        )
        .title_aside(Badge::new("Hot").variant(BadgeVariant::Danger))
        .meta(header_facts())
        .actions((
            Button::outline("Edit").href(base),
            Button::primary("Log activity").post(ACT),
        ))
        .steps(journey())
        .body(
            Stack::gap(6).children((
                Callout::new("Collect the Conestoga deposit of CAD 2,000 by 28 Nov 2026")
                    .kicker("Next best action")
                    .body("Offer received 21 Nov · the seat is held for 5 more days")
                    .icon(icons::ZAP)
                    .actions((
                        Button::primary("Send payment link").post(ACT),
                        Button::outline("Record payment").post(ACT),
                    )),
                Tabs::new("lead-tabs", "Lead")
                    .variant(TabsVariant::Underline)
                    .tab(
                        Tab::new("details", "Details").count("9").panel(
                            Grid::cols(2)
                                .gap(4)
                                .align(Align::Start)
                                .children((main_column(), side_column())),
                        ),
                    )
                    .tab(
                        Tab::new("activity", "Activity")
                            .count("12")
                            .panel(Text::muted("The activity of the lead.")),
                    )
                    .tab(
                        Tab::new("documents", "Documents")
                            .count("4")
                            .panel(Text::muted("The documents of the lead.")),
                    ),
            )),
        )
}

pub struct RecordPartsPages;

impl Injectable for RecordPartsPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for RecordPartsPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/record/lead",
                |headers: HeaderMap| async move { build_page(&headers, true) },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/record/lead/plain",
                |headers: HeaderMap| async move { build_page(&headers, false) },
            )
            .public(),
            RouteDef::on(Method::POST, "!/record/lead/act", || async move {
                Reply::redirect("/record/lead").into_response()
            })
            .public(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use http::HeaderMap;

    #[test]
    fn the_lead_theme_passes_the_contrast_check_and_writes_its_tab_and_record_values() {
        let theme = super::lead_theme();
        let css = theme.css().expect("a theme with values of its own");
        for value in [
            "--tab-current-count:",
            "--tab-h:",
            "--radius-tab-count:",
            "--avatar-ring:",
            "--record-gap:",
        ] {
            assert!(css.contains(value), "{value}");
        }
    }

    #[test]
    fn the_lead_page_draws_every_record_part_in_both_themes() {
        for shaped in [true, false] {
            let html = super::build_page(&HeaderMap::new(), shaped)
                .to_view()
                .to_html();
            for slot in [
                "data-ring",
                "avatar-badge",
                "avatar-status",
                "meta-copy",
                "meta-hidden",
                "meta-add",
                "meta-key",
                "steps-track",
                "select-menu",
                "presence",
                "record-pager",
                "callout",
                "tab-count",
                "card-count",
                "data-masked",
                "data-prefix-select",
                "radial",
                "check-row",
                "item-list",
                "tag-chips",
                "pips",
            ] {
                assert!(html.contains(slot), "{slot} when shaped is {shaped}");
            }
        }
    }
}
