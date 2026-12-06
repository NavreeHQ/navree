//! A money field's currency picked inside its box (`FormView::prefix_select`), and a flag before
//! each choice of a picker (`FormView::option_flags`).

use navree_ui::form::FormView;
use navree_ui::{Flag, Form, Node, Options, Uses, Validate, flags, measure, render};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
enum Currency {
    /// INR
    Inr,
    /// CAD
    Cad,
}

#[derive(Debug, Deserialize, Validate, Form)]
struct Preferences {
    /// Preferred country
    #[validate(skip)]
    #[form(widget = listbox)]
    country: String,
    /// Estimated budget
    #[validate(skip)]
    #[form(help = "Includes the GIC and the first year of fees")]
    budget: navree_ui::Money,
    /// Currency
    #[validate(skip)]
    #[form(widget = select)]
    currency: Currency,
}

fn flag(code: &str) -> Option<Node> {
    let code = match code {
        "CA" => flags::CA,
        "AU" => flags::AU,
        _ => return None,
    };
    Some(Flag::new(code).decorative().into())
}

fn countries() -> Vec<(String, String)> {
    [("CA", "Canada"), ("AU", "Australia"), ("NZ", "New Zealand")]
        .into_iter()
        .map(|(code, name)| (code.to_owned(), name.to_owned()))
        .collect()
}

#[test]
fn the_currency_is_drawn_inside_the_amounts_box_before_it_and_has_no_field_of_its_own() {
    let form = FormView::<Preferences>::new()
        .post("/leads/241/preferences")
        .prefix_select("budget", "currency")
        .with_values(vec![
            ("currency".to_owned(), "Cad".to_owned()),
            ("budget".to_owned(), "22,00,000".to_owned()),
        ]);
    let node: Node = form.into();
    assert!(measure(&node).uses.has(Uses::RECORD_PARTS));
    let html = render(&node);
    let group = html.find(r#"<div data-slot="input-group" data-prefix-select><div data-slot="input-group-addon"><select"#).unwrap_or_else(|| panic!("{html}"));
    let select = &html[group..];
    assert!(select.contains(r#"name="currency""#), "{select}");
    assert!(select.contains(r#"aria-label="Currency""#), "{select}");
    let currency = select.find(r#"name="currency""#).unwrap();
    let budget = select.find(r#"name="budget""#).unwrap();
    assert!(currency < budget, "the currency comes first: {select}");
    assert_eq!(html.matches(r#"name="currency""#).count(), 1, "{html}");
    assert!(
        !html.contains(">Currency</label>"),
        "no field of its own: {html}"
    );
    assert!(
        html.contains("Includes the GIC"),
        "the amount keeps its help: {html}"
    );
}

#[test]
fn what_is_wrong_with_the_currency_is_shown_under_the_box_and_named_by_its_select() {
    let errors = [("currency".to_owned(), vec!["Choose a currency.".to_owned()])]
        .into_iter()
        .collect();
    let html = render(
        &FormView::<Preferences>::new()
            .post("/leads/241/preferences")
            .prefix_select("budget", "currency")
            .with_errors(errors)
            .into(),
    );
    let id = html
        .split(r#"id=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .find(|id| id.ends_with("-currency-error"))
        .unwrap_or_else(|| panic!("the currency's error has its own id: {html}"));
    assert!(
        html.contains(&format!(
            r#"<p data-slot="field-error" id="{id}">Choose a currency.</p>"#
        )),
        "{html}"
    );
    let select = html.find(r#"name="currency""#).unwrap();
    let tag_start = html[..select].rfind('<').unwrap();
    let tag = &html[tag_start..html[tag_start..].find('>').unwrap() + tag_start];
    assert!(tag.contains(r#"aria-invalid="true""#), "{tag}");
    assert!(
        tag.contains(&format!(r#"aria-describedby="{id}""#)),
        "{tag}"
    );
    assert!(html.contains("data-invalid"), "the box is marked: {html}");
}

#[derive(Debug, Deserialize, Validate, Form)]
struct Fee {
    /// Fee
    #[validate(skip)]
    #[form(addon = "currency")]
    fee: navree_ui::Money,
    /// Currency
    #[validate(skip)]
    #[form(widget = select)]
    currency: Currency,
}

#[test]
fn what_is_wrong_with_a_select_after_the_amount_is_shown_under_the_box_too() {
    let errors = [("currency".to_owned(), vec!["Choose a currency.".to_owned()])]
        .into_iter()
        .collect();
    let html = render(
        &FormView::<Fee>::new()
            .post("/fees")
            .with_errors(errors)
            .into(),
    );
    let id = html
        .split(r#"id=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .find(|id| id.ends_with("-currency-error"))
        .unwrap_or_else(|| panic!("the currency's error has its own id: {html}"));
    assert!(
        html.contains(&format!(
            r#"<p data-slot="field-error" id="{id}">Choose a currency.</p>"#
        )),
        "{html}"
    );
    let select = html.find(r#"name="currency""#).unwrap();
    let tag_start = html[..select].rfind('<').unwrap();
    let tag = &html[tag_start..html[tag_start..].find('>').unwrap() + tag_start];
    assert!(tag.contains(r#"aria-invalid="true""#), "{tag}");
    assert!(
        tag.contains(&format!(r#"aria-describedby="{id}""#)),
        "{tag}"
    );
}

#[test]
fn with_no_error_on_the_currency_nothing_more_is_drawn() {
    let html = render(
        &FormView::<Preferences>::new()
            .prefix_select("budget", "currency")
            .into(),
    );
    assert!(!html.contains("-currency-error"), "{html}");
    assert!(!html.contains("aria-invalid"), "{html}");
}

#[test]
fn without_a_prefix_the_currency_is_a_field_of_its_own() {
    let html = render(&FormView::<Preferences>::new().into());
    assert!(!html.contains("data-prefix-select"), "{html}");
    assert!(html.contains(r#"name="currency""#), "{html}");
}

#[test]
fn a_flag_is_drawn_before_each_choice_it_is_given_for_and_in_the_control() {
    let html = render(
        &FormView::<Preferences>::new()
            .options("country", countries())
            .option_flags("country", flag)
            .with_values(vec![("country".to_owned(), "CA".to_owned())])
            .into(),
    );
    let trigger = html
        .split(r#"data-slot="select-trigger""#)
        .nth(1)
        .expect("the listbox's control");
    let trigger = &trigger[..trigger.find("</button>").unwrap()];
    assert!(trigger.contains(r#"data-lead"#), "{trigger}");
    assert!(trigger.contains(r#"data-slot="flag""#), "{trigger}");
    assert!(
        trigger.find("data-lead").unwrap() < trigger.find("Canada").unwrap(),
        "{trigger}"
    );
    // Two of the three countries have a flag, drawn in the list as well as in the control.
    assert!(html.matches(r#"data-slot="flag""#).count() >= 3, "{html}");
}

#[test]
fn a_form_without_flags_draws_its_choices_as_before() {
    let html = render(
        &FormView::<Preferences>::new()
            .options("country", countries())
            .into(),
    );
    assert!(!html.contains(r#"data-slot="flag""#), "{html}");
}

#[test]
fn the_sheet_draws_the_currency_as_a_segment_of_the_box() {
    let css = String::from_utf8(
        navree_ui::assets::get("record-parts")
            .unwrap()
            .bytes
            .to_vec(),
    )
    .unwrap();
    assert!(
        css.contains("[data-slot=input-group][data-prefix-select]"),
        "the rule"
    );
    assert!(css.contains("font-variant-numeric:tabular-nums"));
}
