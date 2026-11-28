//! A waffle of cells coloured by category, which a heat map draws when asked, and the stages of a
//! release as bars on one time axis, which a waterfall of durations already draws.

use navree_ui::charts::{Heatmap, Ink, NumberFormat, Waterfall};
use navree_ui::render;

fn fleet() -> Heatmap {
    Heatmap::new("Capacity")
        .category("Booked", Ink::slot(1))
        .category("Free", Ink::slot(2))
        .category("Held", Ink::slot(3))
        .columns(["1", "2", "3", "4", "5"])
        .category_row("Row 1", ["Booked", "Booked", "Free", "Free", "Held"])
        .category_row("Row 2", ["Booked", "Free", "Free", "Free", "Free"])
}

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn a_heat_map_that_does_not_ask_for_a_waffle_is_the_markup_it_was() {
    let plain = render(&fleet().into());
    assert!(!plain.contains("data-waffle"), "{plain}");
    let waffle = render(&fleet().waffle().into());
    assert_eq!(waffle.replace(" data-waffle", ""), plain);
    assert!(
        waffle.contains(r#"data-slot="heat-grid" data-waffle"#),
        "{waffle}"
    );
}

#[test]
fn a_waffle_keeps_its_legend_its_cells_words_and_its_table() {
    let html = render(&fleet().waffle().into());
    // The legend names every category.
    for category in ["Booked", "Free", "Held"] {
        assert!(html.contains(category), "{category}");
    }
    // A cell has its own words for a screen reader and a tooltip, and the table holds every row
    // and column by name, so hiding the names along the grid loses none.
    assert_eq!(
        html.matches(r#"data-slot="heat-cell""#).count(),
        10,
        "{html}"
    );
    assert!(html.contains("<table"), "{html}");
    assert!(html.contains("Row 2"), "{html}");
}

#[test]
fn the_sheet_draws_a_waffle_square_and_close_with_no_names_along_it() {
    let sheet = source("styles/extra/chart-grids.css");
    for rule in [
        "[data-slot=heat-grid][data-waffle]{--cell:20px;--gap:3px;width:max-content;min-width:0;padding-inline-end:0}",
        "[data-slot=heat-grid][data-waffle] [data-slot=heat-cell]{flex:none;width:var(--cell)}",
        "[data-slot=heat-colhead],[data-slot=heat-rowend],[data-slot=heat-row]:first-child){display:none}",
    ] {
        assert!(sheet.contains(rule), "{rule}");
    }
}

// The stages of a release, from the first to the last, are a waterfall of seconds: each bar floats
// where the one before it ended and is as long as its stage, on one axis, and the table has the
// running time after each.
#[test]
fn the_stages_of_a_release_are_bars_that_start_where_the_last_ended() {
    let release = Waterfall::new("A release, stage by stage")
        .format(NumberFormat::number().max_decimals(1).suffix(" s"))
        .start("Request accepted", 0.3)
        .step("Server chosen", 0.4)
        .step("Image built", 1.2)
        .step("Disk attached", 0.9)
        .step("Ready", 0.4)
        .total("Total");
    let html = render(&release.into());
    for stage in [
        "Request accepted",
        "Server chosen",
        "Image built",
        "Disk attached",
        "Ready",
        "Total",
    ] {
        assert!(html.contains(stage), "{stage}: {html}");
    }
    // Each stage's length as the row writes it, and the whole.
    assert!(html.contains("+1.2 s"), "{html}");
    assert!(html.contains("3.2 s"), "{html}");
    assert!(html.contains("<table"), "{html}");
}
