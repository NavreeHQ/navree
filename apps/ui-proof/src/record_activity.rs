//! The record page's activity section, on `/record` and `/record/plain`: filter chips with a
//! check on the active one (`FilterChip::check`), a composer (`Composer`, `ComposerKind`, a
//! locked kind, `FormView::composer` with `ComposerFoot`'s attach, mention, pin and hint), and
//! an activity stream (`ActivityStream`, `Separator::labelled`, `ActivityCard` with every part,
//! `Recording`, `FileRows` and `SystemRow`).
//!
//! `?add=note|call|follow-up` picks the composer's open kind; posting its form comes back to
//! the page with `?added=1`.

use std::sync::Arc;

use http::Method;
use navree::http::response::IntoResponse;
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::form::FormView;
use navree::ui::*;
use serde::Deserialize;

/// A note added from the composer.
#[derive(Debug, Deserialize, Validate, Form)]
struct NewNote {
    /// Note
    #[validate(length(min = 1, max = 4000))]
    #[form(widget = textarea, placeholder = "Write a note, @ to mention a colleague")]
    note: String,
    /// Pinned
    #[validate(skip)]
    #[form(widget = switch)]
    pinned: bool,
}

/// A call logged from the composer.
#[derive(Debug, Deserialize, Validate, Form)]
struct NewCall {
    /// Summary
    #[validate(length(min = 1, max = 4000))]
    #[form(widget = textarea)]
    summary: String,
    /// Outcome
    #[validate(length(max = 80))]
    outcome: String,
    /// Pinned
    #[validate(skip)]
    #[form(widget = switch)]
    pinned: bool,
}

fn foot() -> ComposerFoot {
    ComposerFoot::new()
        .attach("Attach a file", "#activity")
        .mention("Mention a colleague")
        .pin("pinned", "Pin")
        .hint(vec!["Ctrl", "Enter"], "to save")
}

fn composer(base: &str, add: &str) -> Composer {
    let kind = |label: &'static str, glyph, key: &str| {
        ComposerKind::new(label, glyph, format!("{base}?add={key}#activity")).current(add == key)
    };
    let action = format!("{base}/activity");
    let form: Node = if add == "call" {
        FormView::<NewCall>::new()
            .post(action)
            .submit("Save call")
            .composer(foot())
            .into()
    } else {
        FormView::<NewNote>::new()
            .post(action)
            .submit(if add == "follow-up" {
                "Save follow-up"
            } else {
                "Save note"
            })
            .composer(foot())
            .into()
    };
    Composer::new("Add to the activity")
        .kind(kind("Note", icons::NOTEBOOK_PEN, "note"))
        .kind(kind("Call log", icons::PHONE, "call"))
        .kind(kind("Follow-up", icons::CALENDAR_PLUS, "follow-up"))
        .kind(ComposerKind::new("Email", icons::MAIL, "#activity").locked(true))
        .end(
            Button::ghost("Templates")
                .size(Size::Xs)
                .icon(icons::FILE_TEXT),
        )
        .form(form)
}

fn stream() -> ActivityStream {
    let orange = Tone::named("orange");
    ActivityStream::new("Activity")
        .divider(Separator::labelled("Pinned").meta("1"))
        .card(
            ActivityCard::new("Imran Qureshi", "scheduled a follow-up")
                .id("entry-follow-up")
                .icon(icons::CALENDAR_PLUS)
                .tone(orange)
                .pinned("Pinned")
                .time("10:20 AM")
                .datetime("2026-11-23T10:20")
                .menu(
                    DropdownMenu::icon(
                        "follow-up-menu",
                        icons::ELLIPSIS_VERTICAL,
                        "Follow-up actions",
                    )
                    .item(MenuItem::link("Edit", "#activity"))
                    .item(MenuItem::link("Unpin", "#activity")),
                )
                .title("Call Navdeep and his father to confirm the deposit")
                .meta(vec![
                    Meta::icon(
                        icons::USER,
                        el("span").children(("Assigned to ", el("b").child("Imran Qureshi"))),
                    ),
                    Meta::icon(icons::BELL, "Reminder 30 min before"),
                ])
                .foot(
                    Some(Badge::new("Due tomorrow, 11:00 AM").tone(orange).into()),
                    vec![
                        Button::outline("Reschedule").size(Size::Xs).into(),
                        Button::primary("Mark done")
                            .size(Size::Xs)
                            .icon(icons::CHECK)
                            .into(),
                    ],
                ),
        )
        .divider(Separator::labelled("Today").meta("23 Nov 2026"))
        .card(
            ActivityCard::new("Rohan Mehta", "logged a call")
                .icon(icons::PHONE)
                .tone(Tone::Success)
                .time("10:05 AM")
                .call("Accepted", "Outgoing · 6 min 12 s")
                .body(
                    "Spoke to Navdeep about the January intake. He will send his IELTS result \
                     by Friday.",
                )
                .recording(Recording::new(
                    "/record/calls/41.mp3",
                    "6:12",
                    "Play recording",
                )),
        )
        .card(
            ActivityCard::new("Navdeep Singh", "replied on WhatsApp")
                .icon(icons::MESSAGE_CIRCLE)
                .tone(Tone::named("green"))
                .tag(Badge::new("WhatsApp").tone(Tone::named("green")))
                .time("9:52 AM")
                .quote(
                    "Thank you. I will share the TRF and my passport today.",
                    "Received 9:52 AM",
                ),
        )
        .card(
            ActivityCard::new("Harleen Virk", "added a note")
                .icon(icons::NOTEBOOK_PEN)
                .tone(Tone::named("yellow"))
                .time("9:45 AM")
                .body("Documents received at the front desk.")
                .files(
                    FileRows::new("Files with the note")
                        .file(
                            "IELTS TRF.pdf",
                            "840 KB",
                            "#activity",
                            "Download IELTS TRF.pdf",
                        )
                        .file(
                            "Passport.jpg",
                            "2.1 MB",
                            "#activity",
                            "Download Passport.jpg",
                        ),
                ),
        )
        .card(
            ActivityCard::new("Harleen Virk", "moved the stage")
                .icon(icons::ARROW_RIGHT_LEFT)
                .tone(Tone::Info)
                .time("9:40 AM")
                .change(
                    Badge::new("Counselling"),
                    Badge::new("Admission").tone(Tone::Info),
                )
                .compact(),
        )
        .divider(Separator::labelled("14 Nov 2026"))
        .system(SystemRow::new(
            icons::USER_PLUS,
            el("span").children((
                el("b").child("Harleen Virk"),
                " created the lead from a walk-in",
            )),
            "10:02 AM",
        ))
        .more(
            Button::ghost("Show 14 older")
                .size(Size::Sm)
                .icon_end(icons::CHEVRON_DOWN),
        )
}

fn filters(base: &str) -> FilterChips {
    let chip = |label: &'static str, count: u32, current: bool| {
        FilterChip::new(label, format!("{base}#activity"))
            .count(count)
            .current(current)
            .check()
    };
    FilterChips::new("Show in the activity")
        .chip(chip("All", 24, true))
        .chip(chip("Notes", 6, false))
        .chip(chip("Calls", 9, false))
        .chip(chip("Follow-ups", 3, false))
}

/// The activity section's content for the record page at `base`, with the composer's open
/// kind `add` and a saved notice when `added`.
pub(crate) fn activity_sample(base: &str, add: &str, added: bool) -> Element {
    el("div")
        .attr("data-proof", "activity")
        .child(Stack::gap(4).children((
            added.then(|| Alert::new(AlertTone::Success).title("Added to the activity.")),
            filters(base),
            composer(base, add),
            stream(),
        )))
}

/// Where the composer's forms post: back to the page, saying it was added.
pub struct ActivityPages;

impl Injectable for ActivityPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for ActivityPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(Method::POST, "!/record/activity", || async move {
                Reply::redirect("/record?added=1#activity").into_response()
            })
            .public(),
            RouteDef::on(Method::POST, "!/record/plain/activity", || async move {
                Reply::redirect("/record/plain?added=1#activity").into_response()
            })
            .public(),
        ]
    }
}
