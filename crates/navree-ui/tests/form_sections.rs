//! A derived form's fields in headed sections, in the order the struct declares them: a group of
//! fields under a heading and a line of help. A form that asks for none is the markup it was.

use navree_ui::{Form, FormView, Node, Uses, Validate, View, render};
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate, Form)]
struct Account {
    /// Name
    #[validate(length(min = 1))]
    name: String,
    /// Email
    #[validate(email)]
    #[form(widget = email)]
    email: String,
    /// Card number
    #[validate(length(min = 1))]
    #[form(
        section = "Billing",
        section_help = "We charge this card on the first of the month."
    )]
    card: String,
    /// Tax number
    #[validate(skip)]
    #[serde(default)]
    tax: String,
    /// Seats
    #[validate(skip)]
    #[serde(default)]
    #[form(section = "Team")]
    seats: String,
}

#[derive(Debug, Deserialize, Validate, Form)]
struct Plain {
    /// Name
    #[validate(length(min = 1))]
    name: String,
    /// Email
    #[validate(email)]
    #[form(widget = email)]
    email: String,
}

fn at(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("{needle} is not in {html}"))
}

#[test]
fn the_fields_are_drawn_in_sections_in_the_order_the_struct_declares_them() {
    let html = render(&FormView::<Account>::new().into());
    // The fields before the first section stand as they would; each section is a group
    // named by its heading.
    let (name, email) = (at(&html, r#"name="name""#), at(&html, r#"name="email""#));
    let billing = at(
        &html,
        r#"<legend data-slot="form-section-title">Billing</legend>"#,
    );
    let (card, tax) = (at(&html, r#"name="card""#), at(&html, r#"name="tax""#));
    let team = at(
        &html,
        r#"<legend data-slot="form-section-title">Team</legend>"#,
    );
    let seats = at(&html, r#"name="seats""#);
    assert!(name < email && email < billing, "{html}");
    assert!(billing < card && card < tax && tax < team, "{html}");
    assert!(team < seats, "{html}");
    assert_eq!(
        html.matches(r#"<fieldset data-slot="form-section""#)
            .count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches(r#"data-slot="form-sections""#).count(), 1);
}

#[test]
fn a_sections_help_describes_its_group() {
    let html = render(&FormView::<Account>::new().into());
    let start = at(&html, r#"<fieldset data-slot="form-section""#);
    let end = start + html[start..].find("</fieldset>").unwrap();
    let section = &html[start..end];
    assert!(
        section.contains(r#"aria-describedby="account-card-section-help""#),
        "{section}"
    );
    assert!(
        section.contains(
            r#"<p data-slot="form-section-help" id="account-card-section-help">We charge this card on the first of the month.</p>"#
        ),
        "{section}"
    );
    // A section with no help has no line and no description.
    let team_start = at(
        &html,
        r#"<legend data-slot="form-section-title">Team</legend>"#,
    );
    let team_open = html[..team_start].rfind("<fieldset").unwrap();
    assert!(
        !html[team_open..team_start].contains("aria-describedby"),
        "{html}"
    );
    assert_eq!(html.matches("form-section-help").count(), 1, "{html}");
}

#[test]
fn a_form_that_asks_for_none_is_the_markup_it_was_and_links_no_sheet() {
    let html = render(&FormView::<Plain>::new().into());
    assert!(!html.contains("form-section"), "{html}");
    assert!(html.contains(r#"<div data-slot="form-grid">"#), "{html}");
    let page = |body: Node| View::new("x").body(body).to_html();
    assert!(!page(FormView::<Plain>::new().into()).contains("looks-"));
    assert!(page(FormView::<Account>::new().into()).contains("looks-"));
    let _ = Uses::LOOKS;
}

#[test]
fn the_values_the_page_shows_and_the_ids_are_those_of_a_form_without_sections() {
    let sectioned = render(&FormView::<Account>::new().id_prefix("a").into());
    for id in ["a-account-name", "a-account-card", "a-account-seats"] {
        assert!(
            sectioned.contains(&format!(r#"id="{id}""#)),
            "{id}: {sectioned}"
        );
    }
    assert!(
        sectioned.contains(r#"id="a-account-card-section-help""#),
        "{sectioned}"
    );
}
