//! Activity cards, system rows and the activity stream: the markup of every part of a card in
//! its fixed order, escaping, the stream's items, which sheet a page links, and the sheet's
//! theme parameters with their defaults.

use navree_ui::{
    ActivityCard, ActivityStream, Badge, Button, DropdownMenu, FileRows, MenuItem, Meta, Node,
    Recording, Separator, Size, SystemRow, Tone, Uses, View, assets, el, icons, render,
};

fn sheet() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/activity-cards.css"),
    )
    .unwrap()
    .replace("\r\n", "\n")
}

/// The position of `needle` in `html`, which must hold it.
fn at(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("`{needle}` missing from {html}"))
}

#[test]
fn a_card_draws_its_mark_head_and_every_part_in_a_fixed_order() {
    let card = ActivityCard::new("Tanvi Arora", "recorded a payment")
        .icon(icons::BANKNOTE)
        .tone(Tone::named("green"))
        .label("Payment recorded")
        .tag(Badge::new("Gupshup").tone(Tone::named("orange")))
        .time("5:10 PM")
        .datetime("2026-11-22T17:10")
        .pinned("Pinned")
        .menu(
            DropdownMenu::icon(
                "payment-3-menu",
                icons::ELLIPSIS_VERTICAL,
                "Payment actions",
            )
            .item(MenuItem::link("Edit", "/payments/3/edit")),
        )
        .title("₹25,000 · Counselling fee")
        .meta(vec![
            Meta::icon(icons::CREDIT_CARD, "UPI"),
            Meta::icon(
                icons::FILE_TEXT,
                el("span").children(("Receipt ", el("b").child("RCP-00312"))),
            ),
        ])
        .call("Accepted", "Outgoing · 6 min 12 s")
        .body("Deposit by Friday.")
        .quote(
            "Papa will transfer the deposit on Friday.",
            "Received 10:05 AM",
        )
        .recording(Recording::new(
            "/calls/9/audio.mp3",
            "6:12",
            "Play recording",
        ))
        .change(
            Badge::new("Counselling").tone(Tone::named("yellow")),
            Badge::new("Admission").tone(Tone::named("pink")),
        )
        .files(FileRows::new("Uploaded documents").file(
            "Offer.pdf",
            "1.1 MB",
            "/files/4",
            "Download Offer.pdf",
        ))
        .foot(
            Some(Badge::new("Paid").tone(Tone::named("green")).into()),
            vec![Button::new("Send receipt").size(Size::Xs).into()],
        )
        .id("payment-3");
    let html = render(&card.into());

    assert!(
        html.starts_with(r#"<article data-slot="activity-card" data-tone="green" aria-label="Payment recorded" id="payment-3">"#),
        "{html}"
    );
    assert!(
        html.contains(
            r#"<span data-slot="activity-card-kind" aria-hidden="true"><svg data-slot="icon""#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<p data-slot="activity-card-summary"><span data-slot="activity-card-actor">Tanvi Arora</span> recorded a payment <span data-slot="badge" data-tone="orange">Gupshup</span></p>"#),
        "{html}"
    );
    assert!(
        html.contains(
            r#"<time data-slot="activity-card-time" datetime="2026-11-22T17:10">5:10 PM</time>"#
        ),
        "{html}"
    );
    // The menu's button is extra small and its menu lines up with the card's end.
    assert!(html.contains(r#"data-size="xs""#), "{html}");
    assert!(html.contains(r#"aria-haspopup="menu""#), "{html}");
    assert!(html.contains(r#"data-align="end""#), "{html}");
    assert!(
        html.contains(
            r#"<span data-slot="activity-card-call-extra">· Outgoing · 6 min 12 s</span>"#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="activity-card-quote-meta">Received 10:05 AM</span>"#),
        "{html}"
    );
    assert!(html.contains("<b>RCP-00312</b>"), "{html}");

    let order = [
        r#"data-slot="activity-card-kind""#,
        r#"data-slot="activity-card-main""#,
        r#"data-slot="activity-card-head""#,
        r#"data-slot="activity-card-summary""#,
        r#"data-slot="activity-card-pin""#,
        r#"data-slot="activity-card-time""#,
        r#"aria-haspopup="menu""#,
        r#"data-slot="activity-card-title""#,
        r#"data-slot="activity-card-meta""#,
        r#"data-slot="activity-card-call""#,
        r#"data-slot="activity-card-body""#,
        r#"data-slot="activity-card-quote""#,
        r#"data-slot="recording""#,
        r#"data-slot="activity-card-change""#,
        r#"data-slot="file-rows""#,
        r#"data-slot="activity-card-foot""#,
        r#"data-slot="activity-card-actions""#,
    ];
    for pair in order.windows(2) {
        assert!(
            at(&html, pair[0]) < at(&html, pair[1]),
            "{} before {}",
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn a_card_shows_only_the_parts_it_is_given_and_escapes_its_text() {
    let html = render(
        &ActivityCard::new("<Rohan>", "added a note & more")
            .time("19 Nov")
            .compact()
            .into(),
    );
    assert_eq!(
        html,
        concat!(
            r#"<article data-slot="activity-card" data-compact><div data-slot="activity-card-main">"#,
            r#"<div data-slot="activity-card-head"><p data-slot="activity-card-summary">"#,
            r#"<span data-slot="activity-card-actor">&lt;Rohan&gt;</span> added a note &amp; more</p>"#,
            r#"<span data-slot="activity-card-time">19 Nov</span></div></div></article>"#,
        )
    );
    // A neutral tone writes none, and a foot with no buttons draws no actions.
    let html = render(
        &ActivityCard::new("A", "did")
            .tone(Tone::Neutral)
            .foot(None, Vec::new())
            .into(),
    );
    assert!(!html.contains("data-tone"), "{html}");
    assert!(
        html.contains(r#"<div data-slot="activity-card-foot"></div>"#),
        "{html}"
    );
}

#[test]
fn a_system_row_draws_its_icon_text_and_time() {
    let html = render(
        &SystemRow::new(
            icons::REPEAT,
            el("span").children(("Came back through the ", el("b").child("website form"))),
            "18 Nov 2026, 9:41 PM",
        )
        .datetime("2026-11-18T21:41")
        .into(),
    );
    assert!(
        html.starts_with(r#"<p data-slot="system-row"><svg data-slot="icon""#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="system-row-text"><span>Came back through the <b>website form</b></span></span>"#),
        "{html}"
    );
    assert!(
        html.ends_with(r#"<time data-slot="system-row-time" datetime="2026-11-18T21:41">18 Nov 2026, 9:41 PM</time></p>"#),
        "{html}"
    );
}

#[test]
fn a_stream_is_an_ordered_list_of_lines_cards_rows_and_a_full_width_more_button() {
    let stream = ActivityStream::new("Activity")
        .divider(Separator::labelled("Pinned").meta("1"))
        .card(ActivityCard::new("Rohan Mehta", "added a note"))
        .system(SystemRow::new(icons::USER_PLUS, "Created", "14 Nov"))
        .more(
            Button::ghost("Show 14 older")
                .size(Size::Sm)
                .icon_end(icons::CHEVRON_DOWN),
        );
    let html = render(&stream.into());
    assert!(
        html.starts_with(r#"<ol data-slot="activity-stream" aria-label="Activity"><li data-slot="activity-stream-item" data-kind="divider"><div data-slot="separator" data-variant="label" role="separator" aria-label="Pinned, 1">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<li data-slot="activity-stream-item" data-kind="card"><article data-slot="activity-card">"#),
        "{html}"
    );
    assert!(
        html.contains(
            r#"<li data-slot="activity-stream-item" data-kind="system"><p data-slot="system-row">"#
        ),
        "{html}"
    );
    assert!(
        html.contains(r#"<li data-slot="activity-stream-item" data-kind="more"><button data-slot="button" data-variant="ghost" data-size="sm" data-block type="button">Show 14 older"#),
        "{html}"
    );
    assert!(html.ends_with("</li></ol>"), "{html}");
}

#[test]
fn only_a_page_with_a_stream_links_the_activity_sheet_and_a_plain_stream_loads_no_script() {
    let page = View::new("Lead").body(
        ActivityStream::new("Activity").card(ActivityCard::new("Rohan Mehta", "added a note")),
    );
    assert!(page.uses().has(Uses::ACTIVITY_CARDS));
    assert!(!page.uses().has(Uses::ACTIVITY));
    let html = page.to_html();
    let urls: Vec<&str> = assets::stylesheets(Uses::ACTIVITY_CARDS).collect();
    assert_eq!(urls.len(), 1);
    assert!(
        urls[0].starts_with("/_navree/ui/activity-cards-"),
        "{}",
        urls[0]
    );
    assert!(html.contains(urls[0]), "{html}");
    assert!(!html.contains("<script"), "{html}");
    assert_eq!(assets::scripts(Uses::ACTIVITY_CARDS).count(), 0);

    let plain: Node = Badge::new("Open").into();
    let plain = View::new("Plain").body(plain).to_html();
    assert!(!plain.contains("activity-cards"), "{plain}");

    // A recording in a card brings the activity module and its sheet.
    let with = View::new("Lead").body(
        ActivityCard::new("Imran", "logged a call").recording(Recording::new(
            "/calls/1.mp3",
            "0:42",
            "Play recording",
        )),
    );
    assert!(with.uses().has(Uses::ACTIVITY));
}

#[test]
fn the_sheet_reads_every_colour_size_corner_and_kind_of_text_from_the_theme() {
    let css = sheet();
    for needle in [
        "--activity-card,var(--card,var(--ink-1))",
        "--activity-card-line,var(--line)",
        "--activity-actor,var(--fg)",
        "--activity-text,var(--fg-1)",
        "--activity-meta,var(--fg-2)",
        "--activity-time,var(--fg-3)",
        "--activity-inset,var(--ink-2)",
        "--activity-files-line,var(--line-2)",
        "--activity-file-hover,var(--ink-2)",
        "--divider-line,var(--line)",
        "--divider-fg,var(--fg-2)",
        "--radius-activity,var(--radius-card,var(--radius-lg))",
        "--radius-activity-inset,var(--radius)",
        "--activity-pad,12px",
        "--activity-pad-compact,8px",
        "--activity-gap,10px",
        "--activity-kind,28px",
        "--activity-row-gap,6px",
        "--activity-stream-gap,8px",
        "--activity-inset-y,8px",
        "--activity-inset-x,10px",
        "--activity-file-h,32px",
        "--divider-gap,8px",
        "--text-activity-size,14px",
        "--text-activity-line,20px",
        "--text-activity-title-weight,600",
        "--text-activity-meta-size,13px",
        "--text-activity-meta-line,18px",
        "--text-activity-time-size,12px",
        "--text-activity-time-line,16px",
        "--text-divider-weight,700",
        "--tone-fill,color-mix(in oklab,var(--tone) 13%,transparent)",
        "--shadow-card,var(--shadow-raised)",
    ] {
        assert!(
            css.contains(needle),
            "missing `{needle}` in activity-cards.css"
        );
    }
    // The card's default tone is set without weight, so a `data-tone` on it wins.
    assert!(css.contains(":where([data-slot=activity-card]){--tone:var(--fg-3)}"));
}
