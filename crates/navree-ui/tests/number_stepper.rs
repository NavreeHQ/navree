//! A number drawn as a stepper: a button, the value large in the mono face and a button. It is a
//! number input like any other, so what is posted is what is in the field and the server checks
//! it as it checks any number. A field that does not ask for it is the markup it was.

use navree_ui::form::{FormView, decode};
use navree_ui::theme::{Shape, TextStyle, Theme, ThemeId, TypeScale};
use navree_ui::{Form, Input, Node, NumberStepper, Uses, Validate, measure, render};
use serde::Deserialize;

fn input() -> Input {
    Input::number("price")
        .value("1.07")
        .attr("min", "0")
        .attr("max", "10")
        .attr("step", "0.05")
}

#[test]
fn a_stepper_is_two_buttons_around_the_number_input() {
    let html = render(
        &NumberStepper::new(input())
            .words("Lower the price by 5 cents", "Raise the price by 5 cents")
            .into(),
    );
    assert!(
        html.starts_with(r#"<div data-slot="number-stepper">"#),
        "{html}"
    );
    let (down, field, up) = (
        html.find(r#"data-ui-step="-1""#).unwrap(),
        html.find(r#"name="price""#).unwrap(),
        html.find(r#"data-ui-step="1""#).unwrap(),
    );
    assert!(down < field && field < up, "{html}");
    assert!(
        html.contains(r#"aria-label="Lower the price by 5 cents""#),
        "{html}"
    );
    assert!(
        html.contains(r#"aria-label="Raise the price by 5 cents""#),
        "{html}"
    );
    // The value is a plain number input with the bounds it was given.
    for attr in [
        "type=\"number\"",
        "value=\"1.07\"",
        "min=\"0\"",
        "max=\"10\"",
        "step=\"0.05\"",
    ] {
        assert!(html.contains(attr), "{attr}: {html}");
    }
    // The buttons post nothing: they are not submit buttons.
    assert!(!html.contains(r#"type="submit""#), "{html}");
    let uses = measure(&Node::from(NumberStepper::new(input()))).uses;
    assert!(uses.has(Uses::PARTS) && uses.has(Uses::LOOKS));
}

#[test]
fn the_buttons_have_names_a_screen_reader_can_say() {
    let plain = render(&NumberStepper::new(input()).into());
    assert!(
        plain.contains(r#"aria-label="Decrease""#) && plain.contains(r#"aria-label="Increase""#),
        "{plain}"
    );
}

#[derive(Debug, Deserialize, Validate, Form)]
struct Pricing {
    /// Price per hour
    #[validate(range(min = 0.0, max = 10.0))]
    #[form(stepper, help = "In dollars.")]
    price: f64,
    /// Seats
    #[validate(range(min = 1, max = 50))]
    seats: i32,
}

#[test]
fn a_derived_field_asks_for_the_stepper_with_its_bounds_and_its_label_and_help_tied_to_the_input() {
    let html = render(&FormView::<Pricing>::new().into());
    let at = html
        .find(r#"data-slot="number-stepper""#)
        .expect("a stepper");
    let stepper = &html[at..at + html[at..].find("</div>").unwrap()];
    assert!(
        stepper.contains(r#"name="price""#) && stepper.contains(r#"max="10"#),
        "{stepper}"
    );
    assert!(stepper.contains(r#"id="pricing-price""#), "{stepper}");
    assert!(stepper.contains(r#"aria-describedby="#), "{stepper}");
    assert!(
        html.contains(r#"<label data-slot="label" for="pricing-price">Price per hour</label>"#),
        "{html}"
    );
    // The field next to it is a number input as before, with no stepper.
    assert_eq!(
        html.matches(r#"data-slot="number-stepper""#).count(),
        1,
        "{html}"
    );
    assert!(html.contains(r#"name="seats""#), "{html}");
}

#[test]
fn a_form_that_asks_for_none_is_the_markup_it_was() {
    #[derive(Debug, Deserialize, Validate, Form)]
    struct Plain {
        /// Price
        #[validate(range(min = 0.0, max = 10.0))]
        price: f64,
    }
    let html = render(&FormView::<Plain>::new().into());
    assert!(
        !html.contains("number-stepper") && !html.contains("data-ui-step"),
        "{html}"
    );
    let page = |body: Node| navree_ui::View::new("x").body(body).to_html();
    assert!(!page(FormView::<Plain>::new().into()).contains("/parts-"));
}

#[test]
fn the_server_still_checks_what_was_posted() {
    let pairs = |price: &str| {
        vec![
            ("price".to_owned(), price.to_owned()),
            ("seats".to_owned(), "3".to_owned()),
        ]
    };
    let good: Pricing = decode(&pairs("1.07")).unwrap();
    assert!((good.price - 1.07).abs() < f64::EPSILON);
    // A value past a bound, or no number at all, is refused whatever the buttons did.
    for bad in ["11", "-0.05", "abc"] {
        let errors = decode::<Pricing>(&pairs(bad)).unwrap_err();
        assert!(format!("{errors:?}").contains("price"), "{bad}: {errors:?}");
    }
}

fn agra(scale: TypeScale) -> Theme {
    Theme::NAVREE
        .renamed(ThemeId::parse("agra").unwrap(), "Agra")
        .with_shape(Shape::new().type_scale(scale))
        .unwrap()
}

#[test]
fn a_theme_sets_the_value_in_its_own_step() {
    let theme = agra(TypeScale::new().stepper_value(TextStyle::px(44).weight(500).tracking(-0.04)));
    let css = theme.css().unwrap();
    for property in [
        "--text-stepper-value-size:44px",
        "--text-stepper-value-weight:500",
        "--text-stepper-value-tracking:-0.04em",
    ] {
        assert!(css.contains(property), "{property}: {css}");
    }
    assert!(
        !agra(TypeScale::new().h1(TextStyle::px(24)))
            .css()
            .unwrap()
            .contains("stepper")
    );
    let back = Theme::from_short_form(theme.short_form()).unwrap();
    assert_eq!(back.shape(), theme.shape());
    let rust = theme.to_rust("navree::ui");
    assert!(
        rust.contains(".stepper_value(TextStyle::px(44).weight(500).tracking(-0.04))"),
        "{rust}"
    );
}

#[test]
fn the_sheet_draws_the_value_large_in_the_mono_face_and_hides_the_buttons_without_a_script() {
    let sheet = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/39-looks.css"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    for read in [
        "font-size:var(--text-stepper-value-size,2rem);font-weight:var(--text-stepper-value-weight,500);line-height:var(--text-stepper-value-line,1.1)",
        "font-family:var(--text-stepper-value-face,var(--font-mono))",
        "&[aria-invalid=true]{border-color:var(--danger)}",
        "@media (scripting:none){[data-slot=number-stepper] > [data-ui-step]{display:none}}",
        "& > [data-ui-step][aria-disabled=true]{opacity:.4;cursor:default}",
    ] {
        assert!(sheet.contains(read), "{read}");
    }
}
