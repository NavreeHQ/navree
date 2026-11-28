//! A theme's type scale has steps for the text of a plain timeline and of a fact card, and its
//! sizes the width of the timeline's column of times. The sheets read each with today's value
//! behind it, and a theme that sets none writes what it wrote.

use navree_ui::theme::{Face, Shape, Sizes, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{FactCard, FactGrid, Timeline, TimelineEvent, TimelineVariant, View};

fn agra() -> Theme {
    Theme::NAVREE.renamed(ThemeId::parse("agra").unwrap(), "Agra")
}

fn shaped() -> Theme {
    agra()
        .with_shape(
            Shape::new()
                .type_scale(
                    TypeScale::new()
                        .timeline_time(TextStyle::px(13).weight(500).face(Face::Mono))
                        .timeline_title(TextStyle::px(13).weight(500))
                        .timeline_detail(TextStyle::px(12).line(1.4))
                        .fact_label(TextStyle::px(12).weight(500).tracking(0.0))
                        .fact_value(TextStyle::px(12).face(Face::Mono))
                        .fact_detail(TextStyle::px(12).weight(500)),
                )
                .sizes(Sizes::new().timeline_time_width(44)),
        )
        .unwrap()
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_theme_writes_each_step_and_the_columns_width() {
    let css = shaped().css().unwrap();
    for property in [
        "--timeline-time-w:44px",
        "--text-timeline-time-size:13px",
        "--text-timeline-time-weight:500",
        "--text-timeline-time-face:var(--font-mono)",
        "--text-timeline-title-size:13px",
        "--text-timeline-detail-size:12px",
        "--text-timeline-detail-line:1.4",
        "--text-fact-label-size:12px",
        "--text-fact-label-tracking:0em",
        "--text-fact-value-face:var(--font-mono)",
        "--text-fact-detail-weight:500",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
}

#[test]
fn a_theme_that_sets_none_writes_none() {
    let css = agra().css().unwrap();
    for name in ["timeline", "text-fact", "fact-"] {
        assert!(!css.contains(name), "{name}");
    }
}

#[test]
fn the_steps_after_the_first_group_have_a_group_of_their_own_in_the_short_form() {
    let theme = shaped();
    let form = theme.short_form();
    assert!(form.contains("-ua"), "{form}");
    let back = Theme::from_short_form(form).unwrap();
    assert_eq!(back.shape(), theme.shape());
    assert_eq!(back.css().unwrap(), theme.css().unwrap());
    // With a step of the first group too, the groups are written in order, `t` before `u`.
    let both = agra()
        .with_shape(
            Shape::new().type_scale(
                TypeScale::new()
                    .segment(TextStyle::px(13))
                    .fact_value(TextStyle::px(12)),
            ),
        )
        .unwrap();
    let form = both.short_form();
    let (t, u) = (
        form.find("-ty").expect("-ty"),
        form.find("-ue").expect("-ue"),
    );
    assert!(t < u, "{form}");
    assert_eq!(Theme::from_short_form(form).unwrap().shape(), both.shape());
    // A key the group has no step for, and entries out of order, are refused.
    let base = agra().short_form().to_owned();
    for bad in ["-ugzzzzzzzzzz", "-ubzzzzzzzzzzazzzzzzzzzzz"] {
        assert!(
            Theme::from_short_form(&format!("{base}{bad}")).is_none(),
            "{bad}"
        );
    }
    // The first group's form is as it was.
    let old = agra()
        .with_shape(Shape::new().type_scale(TypeScale::new().page_title(TextStyle::px(28))))
        .unwrap();
    assert!(old.short_form().contains("-ta"), "{}", old.short_form());
    assert!(!old.short_form().contains("-u"), "{}", old.short_form());
}

#[test]
fn the_stored_theme_and_the_rust_export_carry_them() {
    let theme = shaped();
    let stored = Theme::from_json(&theme.to_json()).unwrap();
    assert_eq!(stored.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    for call in [
        ".timeline_time(TextStyle::px(13).weight(500).face(Face::Mono))",
        ".timeline_detail(TextStyle::px(12).line(1.4))",
        ".fact_label(TextStyle::px(12).weight(500).tracking(0.0))",
        ".timeline_time_width(44)",
    ] {
        assert!(rust.contains(call), "{call}: {rust}");
    }
}

#[test]
fn the_plain_timeline_and_the_fact_card_read_the_theme_with_todays_values_behind() {
    let looks = source("styles/39-looks.css");
    for read in [
        "grid-template-columns:var(--timeline-time-w,4.5rem) minmax(0,1fr)",
        "font-size:var(--text-timeline-time-size,12px);font-weight:var(--text-timeline-time-weight,400);line-height:var(--text-timeline-time-line,1.25rem)",
        "font-family:var(--text-timeline-time-face,var(--font-mono))",
        "font-weight:var(--text-timeline-title-weight,600)",
        "font-size:var(--text-timeline-detail-size,13px)",
    ] {
        assert!(looks.contains(read), "{read}");
    }
    let facts = source("styles/26-activity.css");
    for read in [
        "font-size:var(--text-fact-label-size,11px);font-weight:var(--text-fact-label-weight,600)",
        "letter-spacing:var(--text-fact-label-tracking,.06em)",
        "font-size:var(--text-fact-value-size,1.125rem);font-weight:var(--text-fact-value-weight,600);line-height:var(--text-fact-value-line,1.35)",
        "font-size:var(--text-fact-detail-size,13px)",
    ] {
        assert!(facts.contains(read), "{read}");
    }
}

#[test]
fn a_timeline_and_a_fact_card_are_the_markup_they_were_and_link_what_they_did() {
    let timeline = |variant: Option<TimelineVariant>| {
        let timeline = Timeline::new("events", "Events")
            .event(TimelineEvent::new("Booted").time_text("09:41"));
        match variant {
            Some(variant) => timeline.variant(variant),
            None => timeline,
        }
    };
    let page = |body: navree_ui::Node| View::new("x").body(body).to_html();
    let rail = page(timeline(None).into());
    assert!(!rail.contains("looks-"), "{rail}");
    let plain = page(timeline(Some(TimelineVariant::Plain)).into());
    assert!(plain.contains("looks-"), "{plain}");
    let grid = page(
        FactGrid::new()
            .card(FactCard::new("Device", "iPhone").detail("Seen today"))
            .into(),
    );
    assert!(!grid.contains("looks-"), "{grid}");
}

#[test]
fn values_out_of_range_are_refused_by_name() {
    let refused = agra().with_shape(
        Shape::new()
            .type_scale(
                TypeScale::new()
                    .timeline_time(TextStyle::px(9))
                    .fact_label(TextStyle::px(80)),
            )
            .sizes(Sizes::new().timeline_time_width(20)),
    );
    let text = format!("{:?}", refused.unwrap_err());
    for name in [
        "text-timeline-time-size",
        "text-fact-label-size",
        "timeline-time-w",
    ] {
        assert!(text.contains(name), "{name}: {text}");
    }
}
