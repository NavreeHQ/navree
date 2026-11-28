//! A data table's looks and options: the body on the card's surface, no toolbar and no footer
//! on one page, and the sizes of rows and cells the theme sets. Each option is held beside the
//! table that does not ask for it, which differs by what the option writes and nothing else.

use navree_ui::theme::{Sizes, TableSizes};
use navree_ui::{DataTable, TablePage, TableQuery, TableRow, render};

#[derive(Clone, TableRow)]
struct Deal {
    #[col(skip)]
    id: i64,
    #[col(sortable, search)]
    name: String,
    #[col(numeric)]
    seats: i64,
}

fn deals(count: i64) -> Vec<Deal> {
    (1..=count)
        .map(|id| Deal {
            id,
            name: format!("deal-{id:02}"),
            seats: id * 8,
        })
        .collect()
}

fn html(table: DataTable<'_, Deal>) -> String {
    render(&table.into())
}

#[test]
fn a_table_on_a_card_says_so_on_its_root_and_differs_in_nothing_else() {
    let query = TableQuery::<Deal>::parse("/deals", "");
    let page = TablePage::new(deals(3), 3);
    let plain = html(DataTable::new("deals", &query, &page));
    let on_card = html(DataTable::new("deals", &query, &page).on_card());
    assert!(!plain.contains("data-on-card"), "{plain}");
    assert_eq!(on_card.matches(" data-on-card").count(), 1, "{on_card}");
    assert!(
        on_card.starts_with(r#"<div data-slot="data-table""#) && on_card.contains(" data-on-card"),
        "{on_card}"
    );
    assert_eq!(on_card.replacen(" data-on-card", "", 1), plain);
}

#[test]
fn the_body_reads_the_card_only_where_the_flag_sets_it() {
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/25-table.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    // The flag sets a custom property, so a hovered, current or selected row (which set the
    // cell's ground themselves) keep theirs, and no rule gets more specific.
    assert!(
        sheet.contains(
            "[data-slot=data-table][data-on-card]{--table-body:var(--card,var(--ink-1))}"
        ),
        "the flag's rule"
    );
    assert!(
        sheet.contains("& tbody td{background:var(--table-body,var(--ink-1))}"),
        "the body reads it with the page's colour behind it"
    );
    assert!(
        sheet.contains("tbody tr:hover td{background:var(--ink-2)}"),
        "a hovered row keeps its own"
    );
}

#[test]
fn a_table_with_no_toolbar_keeps_the_form_its_controls_submit_to() {
    let query = TableQuery::<Deal>::parse("/deals", "q=deal&sort=name");
    let page = TablePage::new(deals(3), 3);
    let with = html(DataTable::new("deals", &query, &page));
    let without = html(DataTable::new("deals", &query, &page).without_toolbar());
    assert!(with.contains(r#"data-slot="table-toolbar""#) && with.contains("table-search"));
    assert!(!without.contains("table-toolbar"), "{without}");
    assert!(!without.contains("table-search"), "{without}");
    assert!(
        !without.contains("toolbar-end") && !without.contains("<noscript>"),
        "{without}"
    );
    // The form stays, with its id, its address and the state of the table in it.
    assert!(
        without.contains(r#"<form data-slot="toolbar-form" id="deals-f""#),
        "{without}"
    );
    assert!(without.contains(r#"action="/deals""#), "{without}");
    assert!(without.contains(r#"name="sort""#), "{without}");
    // The rest of the table is drawn as it was.
    assert!(without.contains(r#"data-slot="table-container""#));
    assert_eq!(without.matches("<tr data-key").count(), 3);
}

#[test]
fn a_table_that_updates_live_still_does_without_its_toolbar() {
    let query = TableQuery::<Deal>::parse("/deals", "");
    let page = TablePage::new(deals(3), 3);
    let live = html(
        DataTable::new("deals", &query, &page)
            .live(std::time::Duration::from_secs(5))
            .without_toolbar(),
    );
    assert!(live.contains(r#"data-ui-poll="5000""#), "{live}");
    assert!(
        !live.contains("table-live") && !live.contains("live-dot"),
        "{live}"
    );
}

#[test]
fn the_footer_of_one_page_is_left_out_on_request_and_a_longer_table_keeps_it() {
    let query = TableQuery::<Deal>::parse("/deals", "");
    let one = TablePage::new(deals(3), 3);
    let many = TablePage::new(deals(25), 60);
    let footer = r#"data-slot="table-footer""#;
    assert!(html(DataTable::new("deals", &query, &one)).contains(footer));
    assert!(
        !html(DataTable::new("deals", &query, &one).without_footer_on_one_page()).contains(footer)
    );
    // Several pages: the footer, the count and the page links, with the option as without it.
    let long = html(DataTable::new("deals", &query, &many));
    let long_asked = html(DataTable::new("deals", &query, &many).without_footer_on_one_page());
    assert!(
        long.contains(footer) && long.contains("pagination"),
        "{long}"
    );
    assert_eq!(long, long_asked);
}

#[test]
fn a_theme_sets_a_rows_height_a_headings_and_the_cells_padding() {
    let sizes = Sizes::new().tables(
        TableSizes::new()
            .row_height(46)
            .head_height(37)
            .padding_x(16)
            .padding_y(12),
    );
    assert!(!sizes.is_empty());
    assert!(Sizes::new().tables(TableSizes::new()).is_empty());
}
