//! Choice cards: the markup of each look they take, held as it is; the chosen card marked for
//! assistive technology as a link and as a button; and what a page that draws a group loads.

use navree_ui::assets::{self, get};
use navree_ui::{
    Badge, ChoiceCard, ChoiceCards, ChoiceCardsVariant, Node, Tone, Uses, View, icons, render,
};

fn html(group: ChoiceCards) -> String {
    render(&group.into())
}

/// A group that asks for nothing writes a group of links and no option at all.
#[test]
fn the_tile_look_is_held() {
    let out = html(
        ChoiceCards::new("Mode").cards([
            ChoiceCard::link("Sales", "/start?mode=sales")
                .index("01")
                .badge(Badge::new("Recommended"))
                .description("Work deals and contacts")
                .chosen(true),
            ChoiceCard::link("Support", "/start?mode=support"),
        ]),
    );
    assert_eq!(
        out,
        concat!(
            r#"<div data-slot="choice-cards" role="group" aria-label="Mode">"#,
            r#"<a data-slot="choice-card" href="/start?mode=sales" aria-current="true"><span data-slot="choice-body">"#,
            r#"<span data-slot="choice-head"><span data-slot="choice-index">01</span>"#,
            r#"<span data-slot="choice-badge"><span data-slot="badge">Recommended</span></span></span>"#,
            r#"<span data-slot="choice-title">Sales</span>"#,
            r#"<span data-slot="choice-description">Work deals and contacts</span></span></a>"#,
            r#"<a data-slot="choice-card" href="/start?mode=support"><span data-slot="choice-body">"#,
            r#"<span data-slot="choice-title">Support</span></span></a>"#,
            "</div>"
        )
    );
}

/// With no index the title is in the head row beside the badge.
#[test]
fn a_title_with_a_badge_and_no_index_shares_the_head_row() {
    let out = html(
        ChoiceCards::new("Pick").card(
            ChoiceCard::button("Enterprise")
                .badge(Badge::new("Free"))
                .line("Unlimited seats"),
        ),
    );
    assert!(
        out.contains(concat!(
            r#"<span data-slot="choice-head"><span data-slot="choice-title">Enterprise</span>"#,
            r#"<span data-slot="choice-badge"><span data-slot="badge">Free</span></span></span>"#,
            r#"<span data-slot="choice-line">Unlimited seats</span>"#
        )),
        "{out}"
    );
}

#[test]
fn the_large_look_has_an_icon_tile_and_a_check() {
    let out = html(
        ChoiceCards::new("Role")
            .variant(ChoiceCardsVariant::Large)
            .card(
                ChoiceCard::link("Sales team", "/role/sales")
                    .icon(icons::HANDSHAKE, Tone::Info)
                    .description("Work deals")
                    .chosen(true),
            ),
    );
    assert!(out.contains(r#"data-variant="large""#), "{out}");
    assert!(
        out.contains(r#"<span data-slot="choice-icon" data-tone="info"><svg"#),
        "{out}"
    );
    assert!(out.ends_with(r#"<span data-slot="choice-check" aria-hidden="true"><svg data-slot="icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg></span></a></div>"#), "{out}");
}

#[test]
fn the_row_look_has_a_radio_ring_and_an_amount() {
    let out = html(
        ChoiceCards::new("Billing")
            .variant(ChoiceCardsVariant::Row)
            .card(
                ChoiceCard::button("Monthly seat")
                    .amount("₹150", Some("a seat a month".into()))
                    .description("Pay month by month"),
            ),
    );
    assert!(out.contains(r#"data-variant="row""#), "{out}");
    assert!(
        out.contains(r#"<span data-slot="choice-radio" aria-hidden="true"></span>"#),
        "{out}"
    );
    assert!(
        out.contains(concat!(
            r#"<span data-slot="choice-amount"><span data-slot="choice-price">₹150</span>"#,
            r#"<span data-slot="choice-unit">a seat a month</span></span>"#
        )),
        "{out}"
    );
}

#[test]
fn the_list_look_is_an_attribute() {
    let out = html(
        ChoiceCards::new("Queue")
            .variant(ChoiceCardsVariant::List)
            .card(ChoiceCard::link("Case 12", "/deals/12").index("#12")),
    );
    assert!(
        out.starts_with(
            r#"<div data-slot="choice-cards" role="group" aria-label="Queue" data-variant="list">"#
        ),
        "{out}"
    );
}

/// A link marks the chosen card with `aria-current`, a button with `aria-pressed` and says
/// so when it is not chosen too; a button can submit its form with a name and a value.
#[test]
fn the_chosen_card_is_marked_as_a_link_and_as_a_button() {
    let links = html(ChoiceCards::new("Links").cards([
        ChoiceCard::link("One", "/one").chosen(true),
        ChoiceCard::link("Two", "/two"),
    ]));
    assert_eq!(links.matches("aria-current").count(), 1, "{links}");
    assert!(!links.contains("aria-pressed"), "{links}");
    let buttons = html(ChoiceCards::new("Buttons").cards([
        ChoiceCard::button("One").chosen(true),
        ChoiceCard::button("Two").submit("pick", "two"),
    ]));
    assert!(
        buttons.contains(r#"<button data-slot="choice-card" type="button" aria-pressed="true">"#),
        "{buttons}"
    );
    assert!(
        buttons.contains(
            r#"<button data-slot="choice-card" type="submit" name="pick" value="two" aria-pressed="false">"#
        ),
        "{buttons}"
    );
    assert!(!buttons.contains("aria-current"), "{buttons}");
}

fn linked(html: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut scripts, mut sheets) = (Vec::new(), Vec::new());
    for asset in assets::FILES {
        let url = format!(
            "{}/{}-{}.{}",
            assets::MOUNT,
            asset.name,
            asset.hash,
            asset.ext
        );
        if html.contains(&url) {
            match asset.ext {
                "js" => scripts.push(asset.name),
                "css" => sheets.push(asset.name),
                _ => {}
            }
        }
    }
    (scripts, sheets)
}

#[test]
fn only_a_page_that_draws_a_group_links_its_sheet() {
    let sheet = std::str::from_utf8(get("choice-cards").expect("the sheet is built").bytes)
        .expect("a stylesheet is text");
    assert!(sheet.contains("[data-slot=choice-card]"));
    let core = std::str::from_utf8(get("navree-ui").expect("the core sheet").bytes)
        .expect("a stylesheet is text");
    assert!(
        !core.contains("choice-card"),
        "no rule of the cards is in the core sheet"
    );
    let page = |body: Node| linked(&View::new("x").body(body).to_html());
    let group: Node = ChoiceCards::new("a")
        .card(ChoiceCard::link("b", "/b"))
        .into();
    assert_eq!(page(group), (vec![], vec!["navree-ui", "choice-cards"]));
    assert_eq!(assets::scripts(Uses::CHOICE_CARDS).count(), 0);
}
