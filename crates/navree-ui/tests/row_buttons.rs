//! A row action drawn as a button in the row: what it writes for a link, a post and an action
//! that can't be taken, that it is named for its row, that a row with none in the row is drawn
//! as it was, and what each links.

use navree_ui::{DataTable, Node, RowAction, TablePage, TableQuery, TableRow, Uses, View, render};

#[derive(Clone, TableRow)]
struct Key {
    #[col(skip)]
    id: i64,
    name: String,
}

fn keys() -> Vec<Key> {
    ["ci-deploy", "staging"]
        .into_iter()
        .zip(1..)
        .map(|(name, id)| Key {
            id,
            name: name.to_owned(),
        })
        .collect()
}

fn table(actions: fn(&Key) -> Vec<RowAction>) -> String {
    let query = TableQuery::<Key>::parse("/keys", "");
    let page = TablePage::new(keys(), 2);
    render(
        &DataTable::new("keys", &query, &page)
            .csrf("tok")
            .row_actions(actions)
            .into(),
    )
}

fn uses(actions: fn(&Key) -> Vec<RowAction>) -> Uses {
    let query = TableQuery::<Key>::parse("/keys", "");
    let page = TablePage::new(keys(), 2);
    let table: Node = DataTable::new("keys", &query, &page)
        .row_actions(actions)
        .into();
    View::new("x").body(table).uses()
}

fn cells(html: &str) -> Vec<&str> {
    html.split(r#"<td data-slot="cell-actions" data-sticky="e""#)
        .skip(1)
        .map(|rest| rest.split("</td>").next().unwrap_or(rest))
        .collect()
}

#[test]
fn a_row_with_its_actions_in_the_menu_is_drawn_as_it_was() {
    let html = table(|key| vec![RowAction::link("Open", format!("/keys/{}", key.id))]);
    let cell = cells(&html)[0];
    assert!(cell.starts_with(">"), "no flag on the cell: {cell}");
    assert!(cell.contains("popovertarget"), "{cell}");
    assert!(
        !html.contains("row-buttons") && !html.contains("data-in-row"),
        "{html}"
    );
    assert!(
        cell.contains(r#"aria-label="Actions for ci-deploy""#),
        "{cell}"
    );
}

#[test]
fn a_link_in_the_row_is_a_ghost_link_named_for_its_row_and_leaves_no_menu() {
    let html = table(|key| vec![RowAction::link("Open", format!("/keys/{}", key.id)).in_row()]);
    let cell = cells(&html)[1];
    assert!(cell.starts_with(" data-in-row>"), "{cell}");
    assert!(
        cell.contains(
            r#"<span data-slot="row-buttons"><a data-slot="button" data-size="sm" aria-label="Open staging" data-variant="ghost" href="/keys/2">Open</a></span>"#
        ),
        "{cell}"
    );
    assert!(
        !cell.contains("popovertarget") && !cell.contains("menu"),
        "{cell}"
    );
    assert!(
        !uses(|key| vec![RowAction::link("Open", format!("/keys/{}", key.id)).in_row()])
            .has(Uses::LOOKS)
    );
}

#[test]
fn a_post_in_the_row_is_a_small_form_with_the_tables_token() {
    let html =
        table(|key| vec![RowAction::post("Rotate", format!("/keys/{}/rotate", key.id)).in_row()]);
    let cell = cells(&html)[0];
    assert!(
        cell.contains(r#"<form method="post" action="/keys/1/rotate" data-ui-form>"#),
        "{cell}"
    );
    assert!(cell.contains(r#"value="tok""#), "{cell}");
    assert!(
        cell.contains(r#"type="submit""#) && cell.contains(r#"aria-label="Rotate ci-deploy""#),
        "{cell}"
    );
}

#[test]
fn a_destructive_action_in_the_row_is_a_destructive_outline_button_and_links_the_looks_sheet() {
    let actions: fn(&Key) -> Vec<RowAction> = |key| {
        vec![
            RowAction::post("Revoke", format!("/keys/{}/revoke", key.id))
                .destructive()
                .in_row(),
        ]
    };
    let html = table(actions);
    assert!(
        html.contains(r#"data-variant="destructive-outline""#),
        "{html}"
    );
    assert!(uses(actions).has(Uses::LOOKS));
}

#[test]
fn an_action_that_cannot_be_taken_is_a_disabled_button_with_no_address() {
    let html = table(|_| vec![RowAction::link("Open", "/keys/1").disabled(true).in_row()]);
    let cell = cells(&html)[0];
    assert!(
        cell.contains(r#"<button data-slot="button" data-size="sm" aria-label="Open ci-deploy" data-variant="ghost" type="button" aria-disabled="true">Open</button>"#),
        "{cell}"
    );
    assert!(!cell.contains("/keys/1"), "{cell}");
}

#[test]
fn a_row_with_both_has_the_button_first_and_the_rest_in_its_menu() {
    let html = table(|key| {
        vec![
            RowAction::link("Open", format!("/keys/{}", key.id)).in_row(),
            RowAction::post("Revoke", format!("/keys/{}/revoke", key.id)).destructive(),
        ]
    });
    let cell = cells(&html)[0];
    let button = cell.find("row-buttons").expect("the button");
    let menu = cell.find("popovertarget").expect("the menu");
    assert!(button < menu, "{cell}");
    assert!(cell.contains(">Revoke<"), "{cell}");
    assert_eq!(
        cell.matches(">Open<").count(),
        1,
        "the button is not repeated in the menu: {cell}"
    );
}
