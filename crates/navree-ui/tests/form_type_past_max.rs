//! A field whose most is a warning: the browser lets typing run past it, so the person sees all
//! they typed and the field's error says why, and the server still refuses the post.

use navree_ui::form::{Form as _, FormView, decode};
use navree_ui::{Form, Validate, render};
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate, Form)]
struct Sender {
    /// Name in SMS
    #[validate(length(min = 2, max = 30))]
    #[form(
        type_past_max,
        error = "Keep the SMS name to 30 characters, or phones cut it."
    )]
    sms_name: String,
    /// Agency name
    #[validate(length(min = 2, max = 80))]
    name: String,
    /// About
    #[validate(length(max = 500))]
    #[form(widget = textarea, type_past_max)]
    about: Option<String>,
}

fn opening_tag<'a>(html: &'a str, name: &str) -> &'a str {
    let at = html
        .find(&format!(r#"name="{name}""#))
        .unwrap_or_else(|| panic!("no field {name} in {html}"));
    let start = html[..at].rfind('<').unwrap();
    let end = at + html[at..].find('>').unwrap();
    &html[start..end]
}

#[test]
fn a_field_that_lets_typing_run_past_its_most_has_no_maxlength() {
    assert!(Sender::FIELDS[0].type_past_max);
    assert!(!Sender::FIELDS[1].type_past_max);
    let html = render(&FormView::<Sender>::new().post("/agency").into());
    let sms = opening_tag(&html, "sms_name");
    assert!(!sms.contains("maxlength"), "{sms}");
    // The rest of what the rule says still reaches the browser.
    assert!(sms.contains(r#"minlength="2""#), "{sms}");
    assert!(sms.contains("required"), "{sms}");
    let about = opening_tag(&html, "about");
    assert!(!about.contains("maxlength"), "{about}");
    // A field that does not say so stops typing at its most, as before.
    assert!(
        opening_tag(&html, "name").contains(r#"maxlength="80""#),
        "{html}"
    );
}

#[test]
fn the_server_still_refuses_what_runs_past_the_most() {
    let pairs = |sms: &str| {
        vec![
            ("sms_name".to_owned(), sms.to_owned()),
            ("name".to_owned(), "Northwind Travel".to_owned()),
            ("about".to_owned(), String::new()),
        ]
    };
    let errors = decode::<Sender>(&pairs("Northwind Study Abroad Services")).unwrap_err();
    assert_eq!(
        errors.get("sms_name").map(Vec::as_slice),
        Some(&["Keep the SMS name to 30 characters, or phones cut it.".to_owned()][..])
    );
    assert!(decode::<Sender>(&pairs("Northwind Travel")).is_ok());
}
