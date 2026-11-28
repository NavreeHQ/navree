//! Option cards, a segmented choice and chips as widgets of a derived form: each draws real
//! radios or checkboxes under the field's label, help and error; a valid post decodes; a value
//! outside the field's choices is refused with the field's error; a form drawn again with its
//! errors keeps what was posted; and what each card says comes from the field's type or from
//! the page.

use std::collections::BTreeMap;

use navree_ui::form::{Many, decode};
use navree_ui::{Form, FormView, OptionCard, Options, Validate, icons, render};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Plan {
    /// Starter
    #[option(description = "One seat, no support", badge = "Free")]
    Starter,
    /// Team
    #[option(
        description = "Ten seats and a person to call",
        amount = "₹999",
        unit = "a month",
        icon = icons::USERS
    )]
    Team,
}

#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Period {
    /// Monthly
    Month,
    /// Yearly
    Year,
}

#[derive(Clone, Copy, Debug, Deserialize, Options, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Region {
    /// Mumbai
    Mumbai,
    /// Pune
    Pune,
    /// Chennai
    Chennai,
}

#[derive(Debug, Deserialize, Validate, Form)]
struct Choose {
    /// Plan
    #[validate(skip)]
    #[form(widget = option_cards, help = "You can change it later.")]
    plan: Plan,
    /// Billed
    #[validate(skip)]
    #[form(widget = segmented)]
    period: Period,
    /// Home region
    #[validate(skip)]
    #[form(widget = chips)]
    home: Region,
    /// Also in
    #[validate(skip)]
    #[form(widget = chips)]
    also: Many<Region>,
}

fn post(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn valid() -> Vec<(String, String)> {
    post(&[
        ("plan", "team"),
        ("period", "year"),
        ("home", "pune"),
        ("also", "mumbai"),
        ("also", "chennai"),
    ])
}

#[test]
fn a_valid_post_decodes() {
    let choice: Choose = decode(&valid()).expect("a valid post");
    assert_eq!(choice.plan, Plan::Team);
    assert_eq!(choice.period, Period::Year);
    assert_eq!(choice.home, Region::Pune);
    assert_eq!(choice.also.len(), 2);
}

#[test]
fn a_value_outside_the_choices_is_refused_with_the_fields_error() {
    for (name, bad) in [
        ("plan", "enterprise"),
        ("period", "weekly"),
        ("home", "delhi"),
    ] {
        let mut pairs: Vec<(String, String)> = valid()
            .into_iter()
            .filter(|(field, _)| field != name)
            .collect();
        pairs.push((name.to_owned(), bad.to_owned()));
        let errors = decode::<Choose>(&pairs).expect_err("refused");
        assert!(errors.contains_key(name), "{name}: {errors:?}");
        assert_eq!(errors.len(), 1, "{name}: {errors:?}");
    }
    // One value of a list that is not among its chips refuses the whole list.
    let mut pairs = valid();
    pairs.push(("also".to_owned(), "delhi".to_owned()));
    let errors = decode::<Choose>(&pairs).expect_err("refused");
    assert!(errors.contains_key("also"), "{errors:?}");
}

#[test]
fn a_form_drawn_again_with_its_errors_keeps_what_was_posted() {
    let mut pairs = valid();
    pairs.retain(|(name, _)| name != "plan");
    pairs.push(("plan".to_owned(), "enterprise".to_owned()));
    let errors: BTreeMap<String, Vec<String>> = decode::<Choose>(&pairs)
        .expect_err("refused")
        .into_iter()
        .collect();
    let html = render(
        &FormView::<Choose>::new()
            .with_values(pairs)
            .with_errors(errors)
            .into(),
    );
    // The segment, the chip and the chips that were chosen are still on; the card refused is not.
    assert!(html.contains(r#"value="year" checked"#), "{html}");
    assert!(html.contains(r#"value="pune" checked"#), "{html}");
    assert!(html.contains(r#"value="mumbai" checked"#), "{html}");
    assert!(html.contains(r#"value="chennai" checked"#), "{html}");
    assert!(!html.contains(r#"value="team" checked"#), "{html}");
    assert!(!html.contains(r#"value="enterprise""#), "{html}");
    // The refusal is under the field and tied to it.
    assert!(html.contains(r#"data-slot="field-error""#), "{html}");
    assert!(html.contains("aria-describedby"), "{html}");
}

#[test]
fn each_widget_draws_real_inputs_under_the_fields_label_help_and_error() {
    let html = render(&FormView::<Choose>::new().into());
    // Option cards: a fieldset of radios, each in its card, with what the type says.
    assert!(
        html.contains(r#"<fieldset data-slot="option-cards""#),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"data-slot="option-card""#).count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches(r#"type="radio" name="plan""#).count(),
        2,
        "{html}"
    );
    assert!(html.contains("One seat, no support"), "{html}");
    assert!(html.contains(">Free</span>"), "{html}");
    assert!(html.contains("₹999"), "{html}");
    assert!(html.contains("You can change it later."), "{html}");
    // Segments and chips: a toggle group in its look, radios for one, checkboxes for many.
    assert!(html.contains(r#"data-variant="segmented""#), "{html}");
    assert_eq!(html.matches(r#"data-variant="chips""#).count(), 2, "{html}");
    assert_eq!(
        html.matches(r#"type="radio" name="period""#).count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches(r#"type="radio" name="home""#).count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches(r#"type="checkbox" name="also""#).count(),
        3,
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="label">Billed</span>"#),
        "{html}"
    );
}

#[test]
fn a_page_can_say_what_its_cards_say() {
    let html = render(
        &FormView::<Choose>::new()
            .cards(
                "plan",
                [
                    OptionCard::new("starter", "Starter").amount("₹0", None),
                    OptionCard::new("team", "Team").amount("₹1,299", Some("a month".into())),
                ],
            )
            .into(),
    );
    assert!(html.contains("₹1,299"), "{html}");
    assert!(!html.contains("One seat, no support"), "{html}");
}
