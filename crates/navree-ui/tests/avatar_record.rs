//! A record's avatar (`Avatar::ring`, `Avatar::badge`, `Avatar::href`, `Avatar::online`): the
//! ring of the brand's colour, a badge, a link named by what it does, and the online dot.

use navree_ui::assets;
use navree_ui::{Avatar, AvatarShape, Size, Tone, Uses, View, icons, render};

#[test]
fn a_plain_avatar_is_drawn_as_it_was_and_links_no_record_sheet() {
    let plain = Avatar::initials("Navdeep Gill");
    let view = View::new("Lead").body(plain.clone());
    assert!(!view.uses().has(Uses::RECORD_PARTS));
    let html = render(&plain.into());
    assert!(
        html.starts_with(
            r#"<span data-slot="avatar" role="img" aria-label="Navdeep Gill" data-initials"#
        ),
        "{html}"
    );
    assert!(
        !html.contains("data-ring")
            && !html.contains("avatar-badge")
            && !html.contains("avatar-status"),
        "{html}"
    );
}

#[test]
fn a_record_photo_takes_a_ring_a_badge_and_a_link_named_by_what_it_does() {
    let photo = Avatar::initials("Navdeep Gill")
        .size(Size::Lg)
        .shape(AvatarShape::Circle)
        .tone(Tone::named("blue"))
        .ring()
        .badge(icons::CAMERA)
        .href("/leads/241/photo", "Change the photo of Navdeep Gill");
    let view = View::new("Lead").body(photo.clone());
    assert!(view.uses().has(Uses::RECORD_PARTS));
    let html = render(&photo.into());
    assert!(
        html.starts_with(r#"<a data-slot="avatar" data-initials"#),
        "{html}"
    );
    assert!(
        !html.contains(r#"role="img""#),
        "a link is not a picture: {html}"
    );
    assert!(!html.contains(r#"aria-label="Navdeep Gill""#), "{html}");
    assert!(
        html.contains(r#"href="/leads/241/photo" aria-label="Change the photo of Navdeep Gill""#),
        "{html}"
    );
    assert!(html.contains(" data-ring"), "{html}");
    assert!(html.contains(r#"data-size="lg""#), "{html}");
    assert!(
        html.contains(r#"<span data-slot="avatar-badge" aria-hidden="true"><svg"#),
        "{html}"
    );
    assert!(html.ends_with("</span></a>"), "{html}");
}

#[test]
fn an_online_colleague_has_the_dot_said_as_online() {
    let html = render(
        &Avatar::initials("Rohan Mehta")
            .size(Size::Xs)
            .online()
            .into(),
    );
    assert!(
        html.contains(r#"<span data-slot="avatar-status" role="img" aria-label="Online"></span>"#),
        "{html}"
    );
}

#[test]
fn the_sheet_draws_the_ring_badge_and_dot_in_the_themes_roles() {
    let css = String::from_utf8(assets::get("record-parts").unwrap().bytes.to_vec()).unwrap();
    for read in [
        "[data-slot=avatar][data-ring]{border:2px solid var(--avatar-ring,var(--accent))",
        "[data-slot=avatar-badge]",
        "[data-slot=avatar-status]",
        "background:var(--success-mark,var(--success))",
    ] {
        assert!(css.contains(read), "{read}");
    }
}
