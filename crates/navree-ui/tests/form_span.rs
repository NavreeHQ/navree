//! 12-column responsive form spans, start-aligned containers, and external submit buttons.

use navree_ui::described::{DescribedForm, FieldSpec};
use navree_ui::form::{FormView, Widget};
use navree_ui::{Button, Container, ContainerSize, Form, InputKind, Validate, render};
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate, Form)]
struct BandForm {
    /// Listening
    #[validate(skip)]
    #[form(span = 2)]
    listening: String,
    /// Reading
    #[validate(skip)]
    #[form(span = 2)]
    reading: String,
    /// Pincode
    #[validate(skip)]
    #[form(span = 3)]
    pincode: String,
    /// Name
    #[validate(skip)]
    name: String,
}

#[test]
fn form_derive_and_described_fields_emit_data_span_only_when_set() {
    let html = render(&FormView::<BandForm>::new().into());
    assert!(html.contains(r#"data-span="2""#), "{html}");
    assert!(html.contains(r#"data-span="3""#), "{html}");
    assert!(
        html.contains(r#"<div data-slot="field"><label data-slot="label" for="band-form-name">"#),
        "default span omits data-span attribute: {html}"
    );

    let described = DescribedForm::new("filter")
        .field(FieldSpec::new("q", "Search", Widget::Input(InputKind::Text)).span(6))
        .field(FieldSpec::new("status", "Status", Widget::Input(InputKind::Text)).span(3));
    let dhtml = render(&described.view().inline().into());
    assert!(dhtml.contains(r#"data-span="6""#), "{dhtml}");
    assert!(dhtml.contains(r#"data-span="3""#), "{dhtml}");
}

#[test]
fn button_form_and_container_start_render_expected_attributes() {
    let btn = render(&Button::primary("Save").submit().form("lead-form").into());
    assert!(btn.contains(r#"type="submit""#), "{btn}");
    assert!(btn.contains(r#"form="lead-form""#), "{btn}");

    let box_html = render(&Container::new().size(ContainerSize::Sm).start().into());
    assert!(box_html.contains(r#"data-size="sm""#), "{box_html}");
    assert!(box_html.contains(r#"data-start"#), "{box_html}");
}
