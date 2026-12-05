//! Steps (`Steps`, `Step`, `AppPage::steps`): a record's journey as a track of marks, each
//! step's state in words, links to what was recorded, and the strip at the foot of a record's
//! header.

use navree_ui::assets;
use navree_ui::{
    NavGroup, NavItem, SelectMenu, Shell, Step, StepperLabels, Steps, Uses, icons, render,
};

fn journey() -> Steps {
    Steps::new("Journey")
        .step(
            Step::new("Lead")
                .caption("21 Nov")
                .done()
                .href("/leads/241/stages/lead"),
        )
        .step(Step::new("Counselling").caption("24 Nov").done())
        .step(Step::new("Admission").caption("Offer received").current())
        .step(Step::new("Visa"))
        .step(Step::new("Enrolled").number(9))
}

#[test]
fn each_step_draws_its_state_its_mark_and_its_words() {
    let html = render(&journey().into());
    assert!(
        html.starts_with(
            r#"<div data-slot="steps"><ol data-slot="steps-track" aria-label="Journey">"#
        ),
        "{html}"
    );
    assert_eq!(html.matches(r#"data-state="done""#).count(), 2, "{html}");
    assert_eq!(html.matches(r#"aria-current="step""#).count(), 1, "{html}");
    assert!(
        html.contains(r#"<li data-slot="steps-item" data-state="current" aria-current="step">"#),
        "{html}"
    );
    assert_eq!(
        html.matches(r#"data-state="upcoming""#).count(),
        2,
        "{html}"
    );
    // A step ahead shows its number, or the one it is given.
    assert!(
        html.contains(r#"<span data-slot="steps-mark" aria-hidden="true">4</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="steps-mark" aria-hidden="true">9</span>"#),
        "{html}"
    );
    // A done step's state is said in words; its mark is a tick hidden from assistive technology.
    assert!(
        html.contains(r#"<span data-ui-sr=""> (completed)</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-ui-sr=""> (current step)</span>"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="steps-caption">Offer received</span>"#),
        "{html}"
    );
}

#[test]
fn a_step_with_a_link_opens_what_was_recorded_for_it() {
    let html = render(&journey().into());
    assert!(
        html.contains(r#"<a data-slot="steps-link" href="/leads/241/stages/lead"><span data-slot="steps-mark""#),
        "{html}"
    );
    assert_eq!(html.matches("steps-link").count(), 1, "{html}");
}

#[test]
fn the_words_follow_the_pages_language_and_the_end_holds_a_node() {
    let labels = StepperLabels {
        done: "terminé".into(),
        current: "en cours".into(),
        ..StepperLabels::default()
    };
    let html = render(
        &journey()
            .labels(labels)
            .end(SelectMenu::new("Status", "Assigned").disabled(true))
            .into(),
    );
    assert!(html.contains(" (terminé)"), "{html}");
    assert!(html.contains(" (en cours)"), "{html}");
    assert!(
        html.contains(r#"</ol><div data-slot="steps-end"><div data-slot="select-menu">"#),
        "{html}"
    );
}

#[test]
fn a_record_header_draws_the_steps_after_its_actions_and_links_the_sheet() {
    let view = Shell::new("Kesar")
        .group(NavGroup::new("Sales").item(NavItem::new("Leads", "/leads").icon(icons::USERS)))
        .page("Navdeep Gill", "/leads/241")
        .record()
        .steps(journey())
        .to_view();
    let html = view.to_html();
    assert!(view.uses().has(Uses::RECORD_PARTS));
    let header = html
        .find(r#"data-variant="record""#)
        .expect("a record header");
    let steps = html.find(r#"<div data-slot="steps">"#).expect("the steps");
    assert!(header < steps, "{html}");
}

#[test]
fn the_sheet_draws_the_steps_from_the_theme() {
    let css = String::from_utf8(assets::get("record-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "var(--step-mark,1.5rem)",
        "var(--success-mark,var(--success))",
        "var(--text-step-size,12px)",
        "var(--text-step-caption-size,11px)",
        "var(--record-steps,var(--ink-2))",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
