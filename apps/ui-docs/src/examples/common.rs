//! KeyValues, Checklist, ChoiceCards, OptionCards, the segmented choice and chips in a form,
//! and an organisation's tile: the parts every app draws.

use navree::ui::*;

use crate::catalog::{Example, gallery, single};

const SOURCE: &str = include_str!("common.rs");

pub fn all() -> Vec<Example> {
    vec![
        single!("key-values", "thumb", "A key and value list", key_values_thumb).start(),
        single!("key-values", "default", "A key and value list", key_values_default).start(),
        gallery!("key-values", "looks", "Looks", key_values_looks).narrow(),
        single!("key-values", "summary", "A summary", key_values_summary)
            .start()
            .width(420),
        single!("checklist", "thumb", "A checklist", checklist_thumb).start(),
        single!("checklist", "default", "A checklist", checklist_default).start(),
        gallery!("checklist", "looks", "Looks", checklist_looks).narrow(),
        single!("checklist", "status", "Status badges and plain lines", checklist_status).start(),
        single!("checklist", "inverse", "On the inverse surface", checklist_inverse)
            .start()
            .width(420)
            .height(190),
        single!("choice-cards", "thumb", "Choice cards", choice_cards_thumb).start(),
        single!("choice-cards", "default", "Choice cards", choice_cards_default)
            .start()
            .width(620),
        gallery!("choice-cards", "looks", "Looks", choice_cards_looks).medium(),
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
            KeyValue::new("Nodes", "4").mono(),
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
            KeyValue::new("GPU time", "₹1,200").note("8 h at ₹150").mono(),
            KeyValue::new("GST", "₹216").mono(),
            KeyValue::new("Total", "₹1,416").total().mono(),
        ])
}

fn checklist_thumb() -> Checklist {
    Checklist::new().items([
        ChecklistItem::new("Account verified"),
        ChecklistItem::new("Payouts on the 1st"),
    ])
}

fn checklist_default() -> Checklist {
    Checklist::new().items([
        ChecklistItem::new("Your account is verified"),
        ChecklistItem::new("Payouts start on the 1st of next month"),
        ChecklistItem::new("Rentals are billed by the second"),
    ])
}

fn checklist_looks() -> impl IntoIterator<Item = (&'static str, Checklist)> {
    let lines = || {
        [
            ChecklistItem::new("Verified"),
            ChecklistItem::new("Paid by the second"),
        ]
    };
    [
        ("Compact", Checklist::new().items(lines())),
        (
            "Body",
            Checklist::new().variant(ChecklistVariant::Body).items(lines()),
        ),
        (
            "Large",
            Checklist::new().variant(ChecklistVariant::Large).items(lines()),
        ),
    ]
}

fn checklist_status() -> Checklist {
    Checklist::new().items([
        ChecklistItem::status(
            Badge::new("Done").variant(BadgeVariant::Success),
            "Verify your business",
        ),
        ChecklistItem::status(Badge::new("Next"), "Add a payout account"),
        ChecklistItem::status(
            Badge::new("Later").variant(BadgeVariant::Outline),
            "List your first server",
        ),
        ChecklistItem::plain("Payouts start on the 1st"),
    ])
}

fn checklist_inverse() -> Card {
    Card::titled("What you get")
        .variant(CardVariant::Inverse)
        .body(
            Checklist::new()
                .variant(ChecklistVariant::Body)
                .items([
                    ChecklistItem::new("Billing by the second"),
                    ChecklistItem::new("Payouts on the 1st"),
                ]),
        )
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
            ChoiceCards::new("Role").variant(ChoiceCardsVariant::Large).cards([
                ChoiceCard::link("Rent GPUs", "/start?role=buyer")
                    .icon(icons::CPU, Tone::Info)
                    .description("Run jobs by the second")
                    .chosen(true),
                ChoiceCard::link("List GPUs", "/start?role=seller")
                    .icon(icons::SERVER, Tone::Named("cyan"))
                    .description("Earn from idle capacity"),
            ]),
        ),
        (
            "Row",
            ChoiceCards::new("Billing").variant(ChoiceCardsVariant::Row).cards([
                ChoiceCard::link("Hourly", "/billing?by=hour")
                    .description("Pay as you go")
                    .amount("₹150", Some("an hour".into()))
                    .chosen(true),
                ChoiceCard::link("Monthly", "/billing?by=month")
                    .description("A fixed price")
                    .amount("₹90,000", Some("a month".into())),
            ]),
        ),
        (
            "List",
            ChoiceCards::new("Queue").variant(ChoiceCardsVariant::List).cards([
                ChoiceCard::link("Suspected abuse", "/cases/1042")
                    .index("C-1042")
                    .badge(Badge::new("High").variant(BadgeVariant::Danger))
                    .chosen(true),
                ChoiceCard::link("Slow disk", "/cases/1043").index("C-1043"),
            ]),
        ),
    ]
}
