//! KeyValues, Checklist, ChoiceCards, OptionCards, the segmented choice and chips in a form,
//! and an organisation's tile: the parts every app draws.

use navree::ui::*;

use crate::catalog::{Example, gallery, single};

const SOURCE: &str = include_str!("common.rs");

pub fn all() -> Vec<Example> {
    vec![
        single!(
            "key-values",
            "thumb",
            "A key and value list",
            key_values_thumb
        )
        .start(),
        single!(
            "key-values",
            "default",
            "A key and value list",
            key_values_default
        )
        .start(),
        gallery!("key-values", "looks", "Looks", key_values_looks).narrow(),
        single!("key-values", "summary", "A summary", key_values_summary)
            .start()
            .width(420),
        single!("checklist", "thumb", "A checklist", checklist_thumb).start(),
        single!("checklist", "default", "A checklist", checklist_default).start(),
        gallery!("checklist", "looks", "Looks", checklist_looks).narrow(),
        single!(
            "checklist",
            "status",
            "Status badges and plain lines",
            checklist_status
        )
        .start(),
        single!(
            "checklist",
            "inverse",
            "On the inverse surface",
            checklist_inverse
        )
        .start()
        .width(420)
        .height(190),
        single!("choice-cards", "thumb", "Choice cards", choice_cards_thumb).start(),
        single!(
            "choice-cards",
            "default",
            "Choice cards",
            choice_cards_default
        )
        .start()
        .width(620),
        gallery!("choice-cards", "looks", "Looks", choice_cards_looks).medium(),
        single!(
            "toggle-group",
            "segmented",
            "Segments",
            toggle_group_segmented
        )
        .start(),
        single!("toggle-group", "chips", "Chips", toggle_group_chips).start(),
        single!("avatar", "tiles", "Tiles filled with a tone", avatar_tiles).start(),
        single!("option-cards", "thumb", "Option cards", option_cards_thumb).start(),
        single!(
            "option-cards",
            "default",
            "Option cards",
            option_cards_default
        )
        .start()
        .width(560),
        single!("option-cards", "rows", "Rows", option_cards_rows)
            .start()
            .width(480),
    ]
}

fn key_values_thumb() -> KeyValues {
    KeyValues::new().rows([
        KeyValue::new("Plan", "Team"),
        KeyValue::new("Seats", "12").mono(),
    ])
}

fn key_values_default() -> KeyValues {
    KeyValues::new().rows([
        KeyValue::new("Plan", "Team"),
        KeyValue::new("Seats", "12").mono(),
        KeyValue::new("Billing", Badge::new("Paid").variant(BadgeVariant::Success)),
    ])
}

fn key_values_looks() -> impl IntoIterator<Item = (&'static str, KeyValues)> {
    let rows = || {
        [
            KeyValue::new("Region", "Mumbai"),
            KeyValue::new("Seats", "4").mono(),
            KeyValue::new("Status", Badge::new("Active")),
        ]
    };
    [
        ("Plain", KeyValues::new().rows(rows())),
        (
            "Divided",
            KeyValues::new()
                .variant(KeyValuesVariant::Divided)
                .rows(rows()),
        ),
        (
            "Values beside their keys",
            KeyValues::new().values_beside().rows(rows()),
        ),
    ]
}

fn key_values_summary() -> KeyValues {
    KeyValues::new()
        .variant(KeyValuesVariant::Summary)
        .key_color(KeyColor::Text)
        .spacing(Spacing::Px12)
        .gap(Spacing::Px16)
        .total_spacing(Spacing::Px14)
        .large_total()
        .rows([
            KeyValue::new("Seats", "₹1,200")
                .note("8 seats at ₹150")
                .mono(),
            KeyValue::new("GST", "₹216").mono(),
            KeyValue::new("Total", "₹1,416").total().mono(),
        ])
}

fn checklist_thumb() -> Checklist {
    Checklist::new().items([
        ChecklistItem::new("Account verified"),
        ChecklistItem::new("Invoices on the 1st"),
    ])
}

fn checklist_default() -> Checklist {
    Checklist::new().items([
        ChecklistItem::new("Your account is verified"),
        ChecklistItem::new("Invoices go out on the 1st of next month"),
        ChecklistItem::new("Seats are billed by the day"),
    ])
}

fn checklist_looks() -> impl IntoIterator<Item = (&'static str, Checklist)> {
    let lines = || {
        [
            ChecklistItem::new("Verified"),
            ChecklistItem::new("Billed by the day"),
        ]
    };
    [
        ("Compact", Checklist::new().items(lines())),
        (
            "Body",
            Checklist::new()
                .variant(ChecklistVariant::Body)
                .items(lines()),
        ),
        (
            "Large",
            Checklist::new()
                .variant(ChecklistVariant::Large)
                .items(lines()),
        ),
    ]
}

fn checklist_status() -> Checklist {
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
        ChecklistItem::plain("Invoices go out on the 1st"),
    ])
}

fn checklist_inverse() -> Card {
    Card::titled("What you get")
        .variant(CardVariant::Inverse)
        .body(Checklist::new().variant(ChecklistVariant::Body).items([
            ChecklistItem::new("Billing by the day"),
            ChecklistItem::new("Invoices on the 1st"),
        ]))
}

fn choice_cards_thumb() -> ChoiceCards {
    ChoiceCards::new("Billing period").cards([
        ChoiceCard::link("Monthly", "/billing?period=month").chosen(true),
        ChoiceCard::link("Yearly", "/billing?period=year"),
    ])
}

fn choice_cards_default() -> ChoiceCards {
    ChoiceCards::new("Billing period").cards([
        ChoiceCard::link("Monthly", "/billing?period=month")
            .index("01")
            .description("Pay each month")
            .chosen(true),
        ChoiceCard::link("Yearly", "/billing?period=year")
            .index("02")
            .badge(Badge::new("Save 2 months").variant(BadgeVariant::Success))
            .description("Pay each year"),
    ])
}

fn choice_cards_looks() -> impl IntoIterator<Item = (&'static str, ChoiceCards)> {
    [
        (
            "Large",
            ChoiceCards::new("Role")
                .variant(ChoiceCardsVariant::Large)
                .cards([
                    ChoiceCard::link("Sales team", "/start?role=sales")
                        .icon(icons::HANDSHAKE, Tone::Info)
                        .description("Work deals and contacts")
                        .chosen(true),
                    ChoiceCard::link("Support team", "/start?role=support")
                        .icon(icons::USERS, Tone::Named("cyan"))
                        .description("Answer tickets and calls"),
                ]),
        ),
        (
            "Row",
            ChoiceCards::new("Billing")
                .variant(ChoiceCardsVariant::Row)
                .cards([
                    ChoiceCard::link("Monthly seat", "/billing?by=month")
                        .description("Pay month by month")
                        .amount("₹150", Some("a seat a month".into()))
                        .chosen(true),
                    ChoiceCard::link("Yearly", "/billing?by=year")
                        .description("Two months free")
                        .amount("₹1,500", Some("a seat a year".into())),
                ]),
        ),
        (
            "List",
            ChoiceCards::new("Queue")
                .variant(ChoiceCardsVariant::List)
                .cards([
                    ChoiceCard::link("Renewal overdue", "/deals/1042")
                        .index("#1042")
                        .badge(Badge::new("High").variant(BadgeVariant::Danger))
                        .chosen(true),
                    ChoiceCard::link("Quote requested", "/deals/1043").index("#1043"),
                ]),
        ),
    ]
}

fn option_cards_thumb() -> OptionCards {
    OptionCards::new("plan", "Plan")
        .cards([
            OptionCard::new("starter", "Starter").icon(icons::USER_ROUND),
            OptionCard::new("team", "Team").icon(icons::USERS),
        ])
        .selected("team")
}

fn option_cards_default() -> OptionCards {
    OptionCards::new("method", "Pay with")
        .cards([
            OptionCard::new("card", "Card").icon(icons::CREDIT_CARD),
            OptionCard::new("upi", "UPI").icon(icons::SMARTPHONE),
            OptionCard::new("bank", "Bank transfer").icon(icons::LANDMARK),
        ])
        .selected("upi")
}

fn option_cards_rows() -> OptionCards {
    OptionCards::new("plan", "Plan")
        .layout(OptionCardsLayout::Rows)
        .cards([
            OptionCard::new("starter", "Starter")
                .description("One seat, no support")
                .badge(Badge::new("Free")),
            OptionCard::new("team", "Team")
                .description("Ten seats and a person to call")
                .amount("₹999", Some("a month".into())),
        ])
        .selected("team")
}

fn toggle_group_segmented() -> ToggleGroup {
    ToggleGroup::single("period", "Billed")
        .variant(ToggleVariant::Segmented)
        .item(ToggleItem::new("month", "Monthly"))
        .item(ToggleItem::new("quarter", "Quarterly"))
        .item(ToggleItem::new("year", "Yearly"))
        .value("quarter")
}

fn toggle_group_chips() -> Stack {
    Stack::gap(3).children((
        ToggleGroup::single("home", "Home region")
            .variant(ToggleVariant::Chips)
            .item(ToggleItem::new("mumbai", "Mumbai"))
            .item(ToggleItem::new("pune", "Pune"))
            .item(ToggleItem::new("chennai", "Chennai"))
            .value("pune"),
        ToggleGroup::multiple("also", "Also in")
            .variant(ToggleVariant::Chips)
            .item(ToggleItem::new("mumbai", "Mumbai"))
            .item(ToggleItem::new("pune", "Pune"))
            .item(ToggleItem::new("chennai", "Chennai"))
            .values(["mumbai", "chennai"]),
    ))
}

fn avatar_tiles() -> Row {
    Row::gap(3).children((
        Avatar::initials("Narmada Roadways").solid_in(Tone::Info),
        Avatar::initials("Kaveri Cargo").solid_in(Tone::named("cyan")),
        Avatar::initials("Beas Logistics").solid(),
    ))
}
