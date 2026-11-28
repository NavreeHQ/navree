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
