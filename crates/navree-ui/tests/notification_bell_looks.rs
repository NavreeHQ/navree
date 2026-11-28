//! The notification bell's panel is drawn by rules of the looks sheet that read the theme: the
//! card title's step for its title, the body's for a link, the small step for the words, the
//! caption step for the time and the card's padding. Each is read with the toolkit's own value
//! behind it, so a theme that sets none draws the toolkit's panel.
//!
//! The bell itself is `navree_notify::ui::NotificationBell`; its markup's slots are the ones
//! below, and a test of that crate holds the same list.

/// Every slot the bell draws of its own, in the order it writes them.
const SLOTS: [&str; 9] = [
    "notification-bell",
    "notification-head",
    "notification-title",
    "notification-count",
    "notification-list",
    "notification",
    "notification-link",
    "notification-message",
    "notification-empty",
];

fn source(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn every_slot_the_bell_draws_has_a_rule() {
    let sheet = source("styles/39-looks.css");
    for slot in SLOTS {
        assert!(
            sheet.contains(&format!("[data-slot={slot}]{{")),
            "{slot} has no rule"
        );
    }
}

#[test]
fn the_rules_read_the_themes_steps_and_padding_with_the_toolkits_own_behind() {
    let sheet = source("styles/39-looks.css");
    for read in [
        "padding:.75rem var(--card-pad,1rem)",
        "font-size:var(--text-card-title-size,14px);font-weight:var(--text-card-title-weight,600)",
        "padding:.625rem var(--card-pad,1rem)",
        "font-size:var(--text-caption-size,12px)",
        "font-size:var(--text-body-size,14px);font-weight:500",
        "font-size:var(--text-small-size,13px);font-weight:var(--text-small-weight)",
        "padding:1.5rem var(--card-pad,1rem)",
    ] {
        assert!(sheet.contains(read), "{read}");
    }
}

#[test]
fn an_unread_notification_is_marked_by_a_dot_before_its_link_in_the_accent() {
    let sheet = source("styles/39-looks.css");
    assert!(sheet.contains(
        "&[data-unread] > [data-slot=notification-link]::before{content:\"\";display:inline-block;width:.4375rem;height:.4375rem;margin-inline-end:.5rem;border-radius:50%;background:var(--accent-text)}"
    ));
}
