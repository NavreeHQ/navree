//! `/record/activity` and `/record/plain/activity`: a record's activity, in a shaped theme and
//! in the built-in one. Filter chips with a check on the active one (`FilterChip::check`), a
//! composer (`Composer`, `ComposerKind`, a locked kind, `FormView::composer` with
//! `ComposerFoot`'s attach, mention, pin and hint), and an activity stream (`ActivityStream`,
//! `Separator::labelled`, `ActivityCard` with every part, `Recording`, `FileRows` and
//! `SystemRow`).
//!
//! `?mode=light` or `?mode=dark` picks the mode; `?add=note|call|follow-up` picks the
//! composer's open kind; posting its form comes back to the page with `?added=1`.
//!
//! A recording is audio, which the toolkit's page policy refuses until an app allows where it
//! comes from (`ui.policy.allow.app.media_src`). These pages are their own, apart from the
//! record page, so the proof app's other pages keep the toolkit's exact policy: these two add
//! `media-src 'self'` to it, as an app that shows recordings allows its own origin, and play a
//! short tone drawn by `GET /record/calls/41.wav`.

use std::sync::Arc;

use http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue, Method};
use navree::http::extract::RawQuery;
use navree::http::response::{IntoResponse, Response};
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::form::FormView;
use navree::ui::theme::{Appearance, Mode};
use navree::ui::*;
use serde::Deserialize;

use crate::shell_options::shell_theme;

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
        ComposerKind::new(label, glyph, format!("{base}?add={key}")).current(add == key)
    };
    let action = base.to_owned();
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
                .call("Accepted", "Outgoing · 6 s")
                .body(
                    "Spoke to Navdeep about the January intake. He will send his IELTS result \
                     by Friday.",
                )
                .recording(Recording::new(
                    "/record/calls/41.wav",
                    "0:06",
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
        FilterChip::new(label, base.to_owned())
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

fn query_value<'a>(query: Option<&'a str>, key: &str) -> Option<&'a str> {
    query.unwrap_or_default().split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// The two activity pages only: a page reached by a link in the page keeps the policy of the
/// first page loaded, so the shell links no page whose policy refuses audio.
fn shell() -> Shell {
    Shell::new("Narmada").context("Activity proof").group(
        NavGroup::new("Records")
            .item(NavItem::new("Activity", "/record/activity").icon(icons::ACTIVITY))
            .item(
                NavItem::new("Activity, built-in theme", "/record/plain/activity")
                    .icon(icons::PALETTE),
            ),
    )
}

/// The page at `base` (`/record/activity` or `/record/plain/activity`), with the toolkit's
/// page policy and audio from this app allowed.
fn page(headers: &HeaderMap, query: Option<&str>, shaped: bool) -> Response {
    let base = if shaped {
        "/record/activity"
    } else {
        "/record/plain/activity"
    };
    let add = query_value(query, "add").unwrap_or("note");
    let added = query_value(query, "added") == Some("1");
    let mut app_shell = shell();
    if shaped {
        app_shell = app_shell.appearance(Appearance::new(shell_theme(), Mode::Light));
    }
    let address = match query {
        Some(query) if !query.is_empty() => format!("{base}?{query}"),
        _ => base.to_owned(),
    };
    let mut response = app_shell
        .for_request(address, headers)
        .page("Activity")
        .crumb("Ananya Sharma", "/record")
        .body(
            el("div")
                .attr("data-proof", "activity")
                .child(Stack::gap(4).children((
                    added.then(|| Alert::new(AlertTone::Success).title("Added to the activity.")),
                    filters(base),
                    composer(base, add),
                    stream(),
                ))),
        )
        .into_response();
    response.headers_mut().insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_str(&format!("{PAGE_CSP}; media-src 'self'"))
            .expect("the page policy is a header value"),
    );
    response
}

/// Six seconds of a quiet 440 Hz tone, as 8 kHz 8-bit mono WAV: the call recording the
/// activity pages play.
fn tone() -> Vec<u8> {
    const RATE: u32 = 8_000;
    const SECONDS: u32 = 6;
    let samples = RATE * SECONDS;
    let mut wav = Vec::with_capacity(44 + samples as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + samples).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&8_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&samples.to_le_bytes());
    for at in 0..samples {
        let wave = (f64::from(at) * 440.0 * std::f64::consts::TAU / f64::from(RATE)).sin();
        // 8-bit WAV is unsigned around 128; a swing of 12 keeps it quiet.
        wav.push((128.0 + 12.0 * wave).round() as u8);
    }
    wav
}

/// The activity pages, where their composer's forms post (back to the page, saying it was
/// added), and the recording they play.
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
            RouteDef::on(
                Method::GET,
                "!/record/activity",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    page(&headers, query.as_deref(), true)
                },
            )
            .public(),
            RouteDef::on(
                Method::GET,
                "!/record/plain/activity",
                |headers: HeaderMap, RawQuery(query): RawQuery| async move {
                    page(&headers, query.as_deref(), false)
                },
            )
            .public(),
            RouteDef::on(Method::POST, "!/record/activity", || async move {
                Reply::redirect("/record/activity?added=1").into_response()
            })
            .public(),
            RouteDef::on(Method::POST, "!/record/plain/activity", || async move {
                Reply::redirect("/record/plain/activity?added=1").into_response()
            })
            .public(),
            RouteDef::on(Method::GET, "!/record/calls/41.wav", || async move {
                ([(CONTENT_TYPE, "audio/wav")], tone()).into_response()
            })
            .public(),
        ]
    }
}
