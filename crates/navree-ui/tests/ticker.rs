//! A band that scrolls a list of short items sideways without end, written twice so the loop has
//! no seam, with the second copy hidden from assistive technology and out of the keyboard's reach.

use navree_ui::marketing::{Ticker, TickerSpeed};
use navree_ui::{Node, View, el, render};

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

fn ticker() -> Ticker {
    Ticker::new("Recent activity")
        .item("Harleen booked 8 seats in Ludhiana")
        .item(
            el("a")
                .attr("href", "/depots/jalandhar")
                .child("A depot opened in Jalandhar"),
        )
}

#[test]
fn a_ticker_is_a_named_list_written_twice() {
    let html = render(&ticker().into());
    assert!(
        html.starts_with(
            r#"<section data-slot="ticker" aria-label="Recent activity"><ul data-slot="ticker-track">"#
        ),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"data-slot="ticker-item""#).count(),
        4,
        "{html}"
    );
    // The first copy is what a reader meets; the second only closes the loop.
    assert_eq!(
        html.matches(r#"<li data-slot="ticker-item">"#).count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches(r#"<li data-slot="ticker-item" aria-hidden="true" inert>"#)
            .count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches("A depot opened in Jalandhar").count(), 2);
}

#[test]
fn a_ticker_of_nothing_draws_nothing() {
    assert_eq!(render(&Ticker::new("Nothing").into()), "");
}

#[test]
fn the_speed_is_a_word_and_the_default_writes_none() {
    let at = |speed: TickerSpeed| render(&ticker().speed(speed).into());
    assert!(!at(TickerSpeed::Normal).contains("data-speed"));
    assert!(at(TickerSpeed::Slow).contains(r#" data-speed="slow""#));
    assert!(at(TickerSpeed::Fast).contains(r#" data-speed="fast""#));
}

#[test]
fn a_ticker_links_the_marketing_sheet_and_no_script() {
    let page = View::new("x").body(Node::from(ticker())).to_html();
    assert!(page.contains("/marketing-"), "{page}");
    assert!(!page.contains("<script"), "{page}");
}

#[test]
fn the_sheet_pauses_it_under_the_pointer_and_under_focus_and_stills_it_for_less_motion() {
    let sheet = source("styles/extra/marketing.css");
    for rule in [
        "[data-slot=ticker-track]{--ticker-time:40s;display:flex;gap:2.5rem;width:max-content;margin:0;padding:.75rem 0;list-style:none;animation:ui-ticker var(--ticker-time) linear infinite}",
        "[data-slot=ticker]:is(:hover,:focus-within) > [data-slot=ticker-track]{animation-play-state:paused}",
        "@keyframes ui-ticker{to{transform:translateX(calc(-50% - 1.25rem))}}",
        "@media (prefers-reduced-motion:reduce){",
        "[data-slot=ticker-track]{width:auto;flex-wrap:wrap;animation:none}",
        "[data-slot=ticker-item][aria-hidden]{display:none}",
    ] {
        assert!(sheet.contains(rule), "{rule}");
    }
}
