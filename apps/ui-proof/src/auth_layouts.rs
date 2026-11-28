//! The page of a sign-in form in its layouts: the panel first or after the form, flush or inset
//! from the window's edges in the theme's panel corner, on the theme's inverse surface; the
//! app's brand at the top of the form's column and a line at its foot; a form with no card
//! around it and its links drawn as buttons, as `AuthPages` draws them with its options.
//!
//! | Page | Shows |
//! |---|---|
//! | `/auth-layouts?case=plain` | the layout as it always was: the panel first and flush, the form in a card |
//! | `/auth-layouts?case=flush-end` | the panel after the form, flush, its line facing the form |
//! | `/auth-layouts?case=start` | the panel first, inset and inverse, with a brand and a footer |
//! | `/auth-layouts?case=end` | the panel after the form, inset and inverse, a brand, a footer, a form column 400 px wide with no card and links as ghost buttons |
//! | `/auth-layouts?case=bar` | a bar across the top, a form column 560 px wide, the panel's content at its top with a foot, and the page's text in the theme's own steps |
//! | `/auth-layouts?case=bar-off` | the same layout in the same theme without the steps asked for |
//! | `/auth-layouts?case=marks` | the brand over the form and the one in the inverse panel each with a mark for a light and one for a dark surface |
//!
//! `?mode=dark` or `?mode=light` draws the page in that mode. The inset cases are in a theme with a
//! shape (a 12 px panel corner) and an inverse surface of its own.

use std::sync::Arc;

use http::Method;
use navree::http::extract::{Query, RawQuery};
use navree::http::{Controller, RouteDef};
use navree::kernel::{BoxFuture, Injectable, KernelError, ProviderKey, Resolver};
use navree::ui::form::FormView;
use navree::ui::marketing::Brand;
use navree::ui::theme::{
    Appearance, FieldSizes, Mode, Shape, Sizes, TextStyle, Theme, ThemeId, TypeScale,
};
use navree::ui::*;
use serde::Deserialize;

use crate::themes::{DISPLAY, shaped_theme};

/// The sign-in form of the proof pages.
#[derive(Debug, Deserialize, Validate, Form)]
struct SignIn {
    /// Work email
    #[validate(email, length(max = 255))]
    #[form(widget = email, autofocus)]
    email: String,
    /// Password
    #[validate(length(min = 1, max = 1024))]
    #[form(widget = password)]
    password: String,
}

/// The panel beside the form: a line about the app, a list, a quiet note.
fn panel() -> Node {
    Node::list((
        Stack::gap(4).children((
            Text::muted("For families of every size"),
            Heading::h2("Your health, clearly understood."),
        )),
        Stack::gap(3).children((
            Text::new("Sleep, heart and steps, scored every day."),
            Text::new("Recovery from the watch you already have."),
            Row::gap(2).children(Badge::new("Private by default")),
        )),
        Text::muted("An example, not real data."),
    ))
}

/// The heading and the line under it.
fn heading(title: &str, lead: &str) -> Node {
    Stack::gap(2)
        .children((
            el("h1").slot("page-title").child(title.to_owned()),
            Text::muted(lead.to_owned()),
        ))
        .into()
}

/// The form in a card, as the pages draw it by default.
fn carded() -> Node {
    Stack::gap(4)
        .children((
            el("h1").slot("page-title").child("Sign in"),
            Card::new()
                .description("Use the email address and password of your account.")
                .body(
                    Stack::gap(4).children((
                        Node::from(
                            FormView::<SignIn>::new()
                                .post("/auth-layouts")
                                .one_column()
                                .submit("Sign in"),
                        ),
                        el("a")
                            .href("/auth-layouts?case=plain")
                            .child("Forgot your password?"),
                    )),
                ),
        ))
        .into()
}

/// The form with no card around it and its links drawn as ghost buttons.
fn plain() -> Node {
    Stack::gap(6)
        .children((
            heading(
                "Sign in to Kesar",
                "Sleep, heart and steps, scored every day.",
            ),
            Node::from(
                FormView::<SignIn>::new()
                    .post("/auth-layouts")
                    .one_column()
                    .submit("Sign in"),
            ),
            Stack::gap(2).children((
                Button::ghost("Forgot your password?")
                    .href("/auth-layouts?case=end")
                    .block(),
                Button::ghost("Email me a sign-in link")
                    .href("/auth-layouts?case=end")
                    .block(),
            )),
        ))
        .into()
}

/// A theme with a step for each of the sign-in page's own texts: a 20 px brand, a 32 px heading, a
/// 15 px lead and input, links at weight 500, and fields 44 px high.
fn steps_theme() -> Theme {
    let shape = Shape::new()
        .type_scale(
            TypeScale::new()
                .auth_brand(TextStyle::px(20).weight(600).tracking(-0.03))
                .auth_heading(TextStyle::px(32).line(1.1).weight(600).tracking(-0.03))
                .auth_lead(TextStyle::px(15).line(1.6))
                .auth_input(TextStyle::px(15))
                .auth_link(TextStyle::px(13).weight(500)),
        )
        .sizes(Sizes::new().fields(FieldSizes::new().md(44).padding_x(14)));
    Theme::custom(
        ThemeId::parse("proof-auth-steps").expect("a theme id"),
        "Auth steps",
        *Theme::NEUTRAL.spec(),
    )
    .and_then(|theme| theme.with_shape(shape))
    .expect("the steps theme reads and its values are in range")
}

/// The bar layout: a header across the top, a wide column, a panel lined up at its top with a foot.
fn bar(steps: bool) -> AuthLayout {
    let layout = AuthLayout::new(plain())
        .header(Row::gap(3).children((Text::new("Kesar").strong(), Text::muted("Step 2 of 4"))))
        .brand(brand())
        .footer(footer())
        .aside(panel())
        .aside_label("About Kesar")
        .aside_end()
        .aside_top()
        .aside_foot(Text::muted("Trusted by two thousand teams."))
        .wide_body(560);
    if steps { layout.type_steps() } else { layout }
}

/// A mark for each scheme, told apart by what they carry: the light one is for a light surface.
fn scheme_mark(scheme: &'static str) -> Node {
    el("svg")
        .attr("data-mark", scheme)
        .attr("width", "24")
        .attr("height", "24")
        .attr("viewBox", "0 0 24 24")
        .child(Node::Static(if scheme == "light" {
            r##"<rect width="24" height="24" rx="7" fill="#0a0a0a"/>"##
        } else {
            r##"<rect width="24" height="24" rx="7" fill="#ffffff"/>"##
        }))
        .into()
}

/// The brand with a mark for a light surface and one for a dark one.
fn marked_brand() -> Brand {
    Brand::new("Kesar", "/auth-layouts?case=marks")
        .mark(scheme_mark("light"))
        .mark_dark(scheme_mark("dark"))
}

/// The marks layout: the brand over the form, and the same brand in the inverse panel.
fn marks() -> AuthLayout {
    AuthLayout::new(plain())
        .brand(marked_brand())
        .footer(footer())
        .aside(panel())
        .aside_label("About Kesar")
        .aside_end()
        .aside_inverse()
        .aside_foot(marked_brand())
}

fn brand() -> Brand {
    Brand::new("Kesar", "/auth-layouts?case=end").mark(Picture::decorative(
        &crate::app_blocks::MARK,
        24,
        24,
    ))
}

fn footer() -> Text {
    Text::new("Every sign-in is checked for a new device.")
}

/// The case `name`: the layout and the theme it is drawn in. An unknown name is `end`.
fn layout(name: &str) -> (AuthLayout, Theme) {
    match name {
        "plain" => (
            AuthLayout::new(carded())
                .aside(panel())
                .aside_label("About Kesar"),
            Theme::NAVREE,
        ),
        "flush-end" => (
            AuthLayout::new(carded())
                .aside(panel())
                .aside_label("About Kesar")
                .aside_end(),
            Theme::NAVREE,
        ),
        "start" => (
            AuthLayout::new(carded())
                .brand(brand())
                .footer(footer())
                .aside(panel())
                .aside_label("About Kesar")
                .aside_inset()
                .aside_inverse(),
            shaped_theme(),
        ),
        "bar" => (bar(true), steps_theme()),
        "bar-off" => (bar(false), steps_theme()),
        "marks" => (marks(), Theme::NAVREE),
        _ => (
            AuthLayout::new(plain())
                .brand(brand())
                .footer(footer())
                .aside(panel())
                .aside_label("About Kesar")
                .aside_end()
                .aside_inset()
                .aside_inverse()
                .body_width(400),
            shaped_theme(),
        ),
    }
}

#[derive(Default, Deserialize)]
struct Case {
    case: Option<String>,
}

fn page(headers: &http::HeaderMap, case: &Case, query: Option<&str>) -> View {
    let (layout, theme) = layout(case.case.as_deref().unwrap_or("end"));
    View::new("Sign in")
        .appearance(Appearance::new(theme, Mode::Light).for_reader(headers, query))
        .font(&DISPLAY)
        .body(layout)
}

pub struct AuthLayoutPages;

impl Injectable for AuthLayoutPages {
    fn dependencies() -> Vec<ProviderKey> {
        Vec::new()
    }

    fn construct(_: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async { Ok(Self) })
    }
}

impl Controller for AuthLayoutPages {
    fn prefix(&self) -> &'static str {
        ""
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        vec![
            RouteDef::on(
                Method::GET,
                "!/auth-layouts",
                |headers: http::HeaderMap, Query(case): Query<Case>, RawQuery(query): RawQuery| async move {
                    page(&headers, &case, query.as_deref())
                },
            )
            .public(),
        ]
    }
}
