//! The module that answers errors with pages: it decides the form an error takes for
//! the asker, and draws it.
//!
//! | The asker | The answer |
//! |---|---|
//! | A route marked `json_only`, or a client that asks for JSON alone | the JSON error body, unchanged |
//! | A route under `http.api_prefix` that is not marked `page` | the JSON error body |
//! | A browser, JavaScript on or off, and the runtime's boosted links | a page: in the shell for a signed-in user, else on its own |
//! | The runtime fetching a region | the state alone, to put where the region was |
//! | The runtime posting an action | an ops envelope with a toast, so the form stays |

use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use futures_util::FutureExt as _;

use http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, HeaderName, HeaderValue, LOCATION, VARY,
};
use http::{Method, StatusCode};
use navree_http::response::{IntoResponse, Response};
use navree_http::{AppError, ErrorContext, ErrorPages, Preference, RouteKind};
use navree_kernel::BoxFuture;

use super::labels::{StateKind, StateLabels};
use super::options::PagesOptions;
use super::return_to::{ReturnTo, is_at_or_below};
use super::state::ErrorPage;
use crate::components::Toast;
use crate::html::{Href, LocalHref};
use crate::module::UiAlways;
use crate::node::{Node, el};
use crate::op::{Envelope, Op, ToastTone};
use crate::shell::Shell;
use crate::theme::Appearance;
use crate::view::View;
use crate::{AppFont, AppSheet};

/// The request header the runtime adds to a region's fetch, naming the region.
pub const REGION_HEADER: &str = "x-navree-region";

/// The region a request asks for: the value of [`REGION_HEADER`] as the page wrote the
/// region's id. The runtime and the native clients send an id percent-encoded, so one in
/// any script travels in a header: each `%` followed by two hex digits is read as the byte
/// they name. A `%` that two hex digits do not follow stays as it is, and so does a whole
/// value that is not UTF-8 once read or that holds a control character. `None` when the
/// request names no region.
///
/// ```
/// use http::HeaderMap;
/// use navree_ui::pages::{REGION_HEADER, region_asked};
///
/// let mut headers = HeaderMap::new();
/// assert_eq!(region_asked(&headers), None);
/// headers.insert(REGION_HEADER, "kpis".parse().unwrap());
/// assert_eq!(region_asked(&headers).as_deref(), Some("kpis"));
/// headers.insert(REGION_HEADER, "%E0%A8%97%E0%A8%BE%E0%A8%B9%E0%A8%95".parse().unwrap());
/// assert_eq!(region_asked(&headers).as_deref(), Some("ਗਾਹਕ"));
/// ```
pub fn region_asked(headers: &http::HeaderMap) -> Option<String> {
    let written = headers.get(REGION_HEADER)?.to_str().ok()?;
    Some(percent_decoded(written))
}

/// The answer to a region's fetch that is `fragment` alone: what goes in the region, or the
/// element with the region's id, written as it is with no page around it. It carries what a
/// [`View`](crate::View) answers with: `text/html`, the page's content security policy,
/// `Cache-Control: no-store`, and the header that says it is a page of this app, without
/// which the runtime draws no answer. Fetched by a region (the request names one in
/// [`REGION_HEADER`]) it is marked as that region's fragment, as a view is.
///
/// A region's source that answers with a part of a page rather than a whole [`View`]
/// answers through this. Headers of your own go on after it.
///
/// ```
/// use navree_ui::pages::region_answer;
/// use navree_ui::{PAGE_CSP, el};
///
/// let response = region_answer(el("div").id("kpis").child("₹2,50,000"));
/// assert_eq!(response.status(), 200);
/// assert_eq!(response.headers()["content-type"], "text/html; charset=utf-8");
/// assert_eq!(response.headers()["x-navree-page"], "1");
/// assert_eq!(response.headers()["cache-control"], "no-store");
/// assert_eq!(response.headers()["content-security-policy"], PAGE_CSP);
/// ```
///
/// [`View`]: crate::View
pub fn region_answer(fragment: impl Into<Node>) -> Response {
    let html = crate::render::render(&fragment.into());
    let mut response = (
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            ),
            (
                CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(crate::view::PAGE_CSP),
            ),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        html,
    )
        .into_response();
    response
        .headers_mut()
        .insert(crate::view::PAGE_HEADER, HeaderValue::from_static("1"));
    // Answered to a region's fetch, the reply layer marks it as the region's fragment.
    response.extensions_mut().insert(crate::view::ViewAnswer);
    response
}

/// `written` with each `%XX` read as its byte, or as it is when what comes out is not
/// text a region's id can be.
fn percent_decoded(written: &str) -> String {
    let bytes = written.as_bytes();
    let hex = |at: usize| {
        bytes
            .get(at)
            .and_then(|byte| char::from(*byte).to_digit(16))
    };
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match (bytes[at], hex(at + 1), hex(at + 2)) {
            (b'%', Some(high), Some(low)) => {
                read.push(u8::try_from(high * 16 + low).unwrap_or(b'%'));
                at += 3;
            }
            (byte, ..) => {
                read.push(byte);
                at += 1;
            }
        }
    }
    match String::from_utf8(read) {
        Ok(read) if !read.chars().any(char::is_control) => read,
        _ => written.to_owned(),
    }
}

/// The request header the runtime adds to a region's fetch and an action: the address of
/// the page the user is on, which is where to come back to after signing in.
pub const FROM_HEADER: &str = "x-navree-from";

/// The response header that says a non-`2xx` answer is a state the runtime may show in
/// the region it asked for.
pub const STATE_HEADER: &str = "x-navree-state";

/// How a shell is built for a page when the app has not registered one `Shell`
/// provider for everyone: a module contributes this to build the shell of a request,
/// with its user's name in the menu. Return `None` for a request that has no shell.
///
/// It gets the [`ErrorContext`] of the request, owned, so the future it returns can keep it.
/// It runs only for an error, and it has one second: a builder that is slower, that panics or
/// that returns `None` leaves the page on its own, with no sidebar.
///
/// A module of a plugin that is not one of the framework's own packages may not contribute
/// one: `UiModule` stops the boot if one does, and the app contributes such a plugin's shell
/// from a module of its own.
///
/// ```
/// use navree_http::ErrorContext;
/// use navree_kernel::ModuleBuilder;
/// use navree_ui::{ErrorShell, NavGroup, NavItem, Shell, icons};
/// use uuid::Uuid;
///
/// async fn shell_for(user: Option<Uuid>) -> Option<Shell> {
///     user.map(|_| {
///         Shell::new("Agra").group(
///             NavGroup::plain().item(NavItem::new("Deals", "/deals").icon(icons::HANDSHAKE)),
///         )
///     })
/// }
///
/// fn register(m: &mut ModuleBuilder) {
///     m.contribute(ErrorShell::new(|request| async move { shell_for(request.user).await }));
/// }
/// # let _: fn(ErrorContext) = |_| {};
/// ```
#[derive(Clone)]
pub struct ErrorShell(ShellBuilder);

/// Builds the shell of the request it is given.
type ShellBuilder = Arc<dyn Fn(ErrorContext) -> BoxFuture<'static, Option<Shell>> + Send + Sync>;

impl ErrorShell {
    /// A builder of shells.
    pub fn new<F, Fut>(build: F) -> Self
    where
        F: Fn(ErrorContext) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Option<Shell>> + Send + 'static,
    {
        Self(Arc::new(move |request| Box::pin(build(request))))
    }
}

impl std::fmt::Debug for ErrorShell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ErrorShell")
    }
}

/// What an error is answered with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// The JSON error body.
    Json,
    /// A page.
    Document,
    /// The state alone, for the region the runtime named.
    Region,
    /// An ops envelope.
    Action,
    /// The native protocol's envelope.
    #[cfg(feature = "native-preview")]
    Native,
}

/// The form `request` gets.
pub(crate) fn form_of(request: &ErrorContext) -> Form {
    let kind = request
        .route
        .as_ref()
        .map_or(RouteKind::Auto, |route| route.kind);
    if kind == RouteKind::Json {
        return Form::Json;
    }
    match crate::asked::who_asked(&request.headers) {
        // The runtime only asks for what the app wrote for it: pages, fragments and actions.
        crate::asked::WhoAsked::Runtime => {
            return if request.method == Method::GET || request.method == Method::HEAD {
                if request.headers.contains_key(REGION_HEADER) {
                    Form::Region
                } else {
                    Form::Document
                }
            } else {
                Form::Action
            };
        }
        // A native client asks only for what it can draw.
        #[cfg(feature = "native-preview")]
        crate::asked::WhoAsked::Native => return Form::Native,
        _ => {}
    }
    match (kind, request.accepts()) {
        // A page asked for in JSON alone is data.
        (RouteKind::Page, Preference::Json) => Form::Json,
        (RouteKind::Page, _) => Form::Document,
        (_, Preference::Html) if !request.is_api_path() => Form::Document,
        _ => Form::Json,
    }
}

/// The module registered with `ModuleBuilderHttpExt::error_pages`.
pub(crate) struct Renderer;

impl ErrorPages for Renderer {
    fn render<'a>(
        &'a self,
        request: &'a ErrorContext,
        error: &'a AppError,
    ) -> BoxFuture<'a, Option<Response>> {
        Box::pin(render(request, error))
    }
}

async fn render(request: &ErrorContext, error: &AppError) -> Option<Response> {
    // Only an app that named `UiModule` has pages; a module that borrows the toolkit does not.
    if request.ctx.contributions::<UiAlways>().is_empty() {
        return None;
    }
    let form = form_of(request);
    if form == Form::Json {
        return None;
    }
    let options = request.ctx.try_get::<PagesOptions>().await?;
    let fresh_routes = request
        .ctx
        .try_get::<crate::module::UiGate>()
        .await
        .and_then(|gate| gate.2.clone());
    let fresh = match &fresh_routes {
        Some(routes) if matches!(form, Form::Document | Form::Region) => {
            routes.check_error(request).await
        }
        #[cfg(feature = "native-preview")]
        Some(routes) if form == Form::Native => routes.check_error(request).await,
        _ => false,
    };
    let mut response = match form {
        Form::Json => return None,
        Form::Document => {
            if fresh_routes.is_some() {
                crate::policy::in_fresh_scope(document(request, error, &options, fresh)).await
            } else {
                document(request, error, &options, false).await
            }
        }
        Form::Region => {
            let mut res = region(request, error, &options);
            if fresh {
                crate::policy::mark_fresh(&mut res);
            }
            res
        }
        Form::Action => action(request, error, &options),
        #[cfg(feature = "native-preview")]
        Form::Native => {
            let mut res = if fresh_routes.is_some() {
                crate::policy::in_fresh_scope(native(request, error, &options)).await
            } else {
                native(request, error, &options).await
            };
            if fresh && res.headers().contains_key(CONTENT_SECURITY_POLICY) {
                crate::policy::mark_fresh(&mut res);
            }
            res
        }
    };
    let headers = response.headers_mut();
    // `Retry-After`, `Allow`, `WWW-Authenticate`: the error's own headers belong to the answer.
    for (name, value) in error.headers.iter() {
        headers.insert(name.clone(), value.clone());
    }
    #[cfg(not(feature = "native-preview"))]
    headers.append(VARY, HeaderValue::from_static("accept, x-navree-ui"));
    // A native client's answer to the same URL is its own.
    #[cfg(feature = "native-preview")]
    headers.append(
        VARY,
        HeaderValue::from_static("accept, x-navree-ui, x-navree-native"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    // The pipeline draws an error outside every layer of the app, so no layer gives its page the
    // app's page policy: it is given here, as it is to any other page.
    if let Some(policy) = request.ctx.try_get::<crate::policy::PagePolicy>().await {
        crate::policy::apply(&policy, &mut response);
    }
    Some(response)
}

/// The error as an [`ErrorPage`], with what the request knows about where to go next.
fn page_of(request: &ErrorContext, error: &AppError, options: &PagesOptions) -> ErrorPage {
    let kind = StateKind::of(error.status, &error.code);
    let mut page = ErrorPage::new(error.status)
        .kind(kind)
        .labels(options.labels.clone())
        .home(Href::from(options.home.as_str()));
    // The error's own message, for what the person who asked can act on. A server failure's
    // words are ours: what went wrong inside never goes to the screen.
    if let Some(detail) = shown_detail(error, kind) {
        page = page.detail(detail);
    }
    if let Some(id) = &request.request_id {
        page = page.reference(id.as_str());
    }
    if let Some(seconds) = retry_after(error) {
        page = page.retry_after(seconds);
    }
    // A link repeats a `GET`. After a form posted without script, "Reload" and "Try again" would
    // be a `GET` of an address that only takes a `POST`, and a sign-in that comes back there would
    // land on a 405: such a page offers Home, and a plain sign-in.
    let repeatable = matches!(request.method, Method::GET | Method::HEAD);
    let here = repeatable.then(|| ReturnTo::of_uri(&request.uri)).flatten();
    if !repeatable {
        page = page.without_retry();
    } else if let Some(here) = &here {
        page = page.retry_to(Href::from(here.as_str()));
    }
    let back = back_to(request, &options.sign_in, here);
    page = page.sign_in(match &back {
        Some(back) => back.sign_in_href(&options.sign_in),
        None => Href::from(options.sign_in.as_str()),
    });
    if options.debug {
        page = page.debug(debug_details(request, error));
    }
    if options.offer_sign_in && request.user.is_none() {
        page = page.offer_sign_in();
    }
    // Only for the user someone acts as: a guest has no one acting as them.
    if let (Some(_), Some(_), Some(stop)) = (
        request.user,
        request.impersonator,
        options.stop_impersonating.as_deref(),
    ) {
        page = page.impersonating(Href::from(stop));
        if let Some(token) = csrf_of(&request.headers) {
            page = page.csrf(token);
        }
    }
    page
}

/// The session's CSRF token, from the cookie the session sets for scripts and forms.
fn csrf_of(headers: &http::HeaderMap) -> Option<String> {
    let cookie = navree_http::csrf::XSRF_COOKIE;
    headers
        .get_all(http::header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| match pair.trim().split_once('=') {
            Some((name, token)) if name == cookie => {
                navree_http::extract::urlencoded::parse(format!("x={token}").as_bytes())
                    .next()
                    .map(|(_, token)| token.into_owned())
            }
            _ => None,
        })
        .filter(|token| !token.is_empty())
}

/// Where to come back to after signing in: the page the user is on. A region fetch or an
/// action names it in `X-Navree-From`; a navigation is the request itself.
fn back_to(request: &ErrorContext, sign_in: &str, here: Option<ReturnTo>) -> Option<ReturnTo> {
    let named = request
        .headers
        .get(FROM_HEADER)
        .and_then(|value| value.to_str().ok());
    match named {
        Some(from) => ReturnTo::parse_for(from, sign_in),
        None => here.and_then(|found| ReturnTo::parse_for(found.as_str(), sign_in)),
    }
}

/// The message an error may show, trimmed and short.
fn shown_detail(error: &AppError, kind: StateKind) -> Option<String> {
    if kind == StateKind::Failed {
        return None;
    }
    let text = match (&error.errors, &error.detail) {
        (Some(fields), _) if !fields.is_empty() => fields
            .values()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" "),
        (_, Some(detail)) => detail.clone(),
        _ => return None,
    };
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    // The words the state already says are not said twice.
    if text.eq_ignore_ascii_case(&error.title) {
        return None;
    }
    Some(cut(text, 300))
}

/// `text` cut to at most `most` characters, with an ellipsis when it was longer.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}\u{2026}", text[..at].trim_end()),
        None => text.to_owned(),
    }
}

/// `Retry-After` in whole seconds, when it is a number of seconds.
fn retry_after(error: &AppError) -> Option<u64> {
    error
        .headers
        .get(http::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
        .filter(|seconds| (1..=86_400).contains(seconds))
}

/// What a development build adds: everything the log has.
fn debug_details(request: &ErrorContext, error: &AppError) -> Node {
    let mut rows: Vec<(&str, String)> = vec![
        (
            "Status",
            format!("{} {}", error.status.as_u16(), error.code),
        ),
        (
            "Request",
            format!("{} {}", request.method, request.uri.path()),
        ),
    ];
    if let Some(route) = &request.route {
        rows.push((
            "Route",
            route
                .name
                .clone()
                .unwrap_or_else(|| route.full_path.clone()),
        ));
    }
    if let Some(detail) = &error.detail {
        rows.push(("Message", detail.clone()));
    }
    let mut cause = String::new();
    let mut next: Option<&(dyn std::error::Error + 'static)> = error
        .source
        .as_deref()
        .map(|source| source as &(dyn std::error::Error + 'static));
    while let Some(source) = next {
        if !cause.is_empty() {
            cause.push_str("\ncaused by: ");
        }
        cause.push_str(&source.to_string());
        next = source.source();
    }
    if !cause.is_empty() {
        rows.push(("Cause", cut(&cause, 4000)));
    }
    let mut list = el("dl");
    for (name, value) in rows {
        list = list.child((
            el("dt").child(name),
            el("dd").child(el("code").attr("dir", "ltr").child(value)),
        ));
    }
    list.into()
}

/// A page: in the shell for a signed-in user, on its own for anyone else.
async fn document(
    request: &ErrorContext,
    error: &AppError,
    options: &PagesOptions,
    fresh: bool,
) -> Response {
    let page = page_of(request, error, options);
    let kind = StateKind::of(error.status, &error.code);
    // Not from the sign-in page itself, or from below it: when it answers a guest with a 401 the
    // redirect would be to the page it came from, round and round.
    if kind == StateKind::SignIn
        && options.redirect_guests
        && request.method == Method::GET
        && !is_at_or_below(request.uri.path(), &options.sign_in)
    {
        let target = back_to(request, &options.sign_in, ReturnTo::of_uri(&request.uri))
            .map_or_else(
                || Href::from(options.sign_in.as_str()),
                |back| back.sign_in_href(&options.sign_in),
            );
        if let Ok(location) = HeaderValue::from_bytes(target.as_str().as_bytes()) {
            let mut response = StatusCode::SEE_OTHER.into_response();
            response.headers_mut().insert(LOCATION, location);
            return response;
        }
    }
    // A guest, and a request for something that must work when much else does not, get the page
    // on its own.
    let wants_shell = request.user.is_some()
        && !matches!(
            kind,
            StateKind::SignIn | StateKind::RateLimited | StateKind::Unavailable
        );
    // A native client's web view draws no chrome: the client draws its own.
    #[cfg(feature = "native-preview")]
    let wants_shell = wants_shell && !crate::asked::in_web_view(&request.headers);
    if wants_shell && let Some(shell) = shell_of(request).await {
        // The path and its query: a `?theme=` or `?mode=` in the address holds here too.
        let app = shell.for_request(path_and_query(&request.uri), &request.headers);
        let in_shell = page.in_shell(&app);
        let in_shell = if fresh { in_shell.fresh() } else { in_shell };
        return in_shell.into_response();
    }
    let view = match look_of(request, options).await {
        Some(look) => look.dress(page),
        None => page.into_view(),
    };
    let view = if fresh { view.fresh() } else { view };
    view.into_response()
}

/// How a page drawn on its own looks when the options give it the app's look.
struct Look {
    appearance: Appearance,
    sheets: Vec<AppSheet>,
    fonts: Vec<AppFont>,
    /// The registered shell the look comes from, for its title template.
    shell: Option<Shell>,
}

impl Look {
    /// `page` on its own, in this look.
    fn dress(self, page: ErrorPage) -> View {
        let short = page.short_title();
        let title = match &self.shell {
            Some(shell) => shell.document_title(&short),
            None => short,
        };
        let mut view = page.into_view_titled(title).appearance(self.appearance);
        for sheet in &self.sheets {
            view = view.stylesheet(sheet);
        }
        for font in &self.fonts {
            view = view.font(font);
        }
        view
    }
}

/// The look the options give a page drawn on its own, or `None` for Navree's own look: the
/// appearance given or the registered shell's, under the reader's theme cookie and the
/// address's `?theme=` and `?mode=`, and the stylesheets and typefaces of both.
async fn look_of(request: &ErrorContext, options: &PagesOptions) -> Option<Look> {
    if !options.shell_look
        && options.appearance.is_none()
        && options.stylesheets.is_empty()
        && options.fonts.is_empty()
    {
        return None;
    }
    let shell = if options.shell_look {
        registered_shell(request).await
    } else {
        None
    };
    let base = options
        .appearance
        .clone()
        .or_else(|| {
            shell
                .as_ref()
                .map(|shell| shell.default_appearance().clone())
        })
        .unwrap_or_default();
    // The shell reads the reader's choice as on any of its pages, and keeps only the themes it
    // offers; with no shell, the built-in ones.
    let reader = shell
        .clone()
        .unwrap_or_else(|| Shell::new(""))
        .appearance(base)
        .for_request(path_and_query(&request.uri), &request.headers);
    let mut sheets: Vec<AppSheet> = shell
        .iter()
        .flat_map(|shell| shell.stylesheets().iter().copied())
        .collect();
    let mut fonts: Vec<AppFont> = shell
        .iter()
        .flat_map(|shell| shell.fonts().iter().copied())
        .collect();
    sheets.extend(options.stylesheets.iter().copied());
    fonts.extend(options.fonts.iter().copied());
    Some(Look {
        appearance: reader.appearance(),
        sheets,
        fonts,
        shell,
    })
}

/// The app's registered `Shell`, for its look: within the same second as a shell that is built,
/// and never taking the answer down with it.
async fn registered_shell(request: &ErrorContext) -> Option<Shell> {
    let attempt = AssertUnwindSafe(request.ctx.try_get::<Shell>()).catch_unwind();
    match tokio::time::timeout(SHELL_DEADLINE, attempt).await {
        Ok(Ok(Some(shell))) => Some((*shell).clone()),
        _ => None,
    }
}

/// The request's path with its query, as [`Shell::for_request`] reads it.
fn path_and_query(uri: &http::Uri) -> &str {
    uri.path_and_query()
        .map_or_else(|| uri.path(), |both| both.as_str())
}

/// How long the app's shell gets to be built. The page on its own is the answer when it takes
/// longer; the hook that calls this has three seconds in all.
const SHELL_DEADLINE: Duration = Duration::from_secs(1);

/// The shell of the app for this request, when it has one. What builds it is the app's own
/// code: one that panics, or that never answers, leaves the page on its own, and does not take
/// the answer down with it.
pub(crate) async fn shell_of(request: &ErrorContext) -> Option<Shell> {
    let attempt = AssertUnwindSafe(build_shell(request)).catch_unwind();
    match tokio::time::timeout(SHELL_DEADLINE, attempt).await {
        Ok(Ok(shell)) => shell,
        _ => None,
    }
}

async fn build_shell(request: &ErrorContext) -> Option<Shell> {
    if let Some(build) = request.ctx.contributions::<ErrorShell>().into_iter().next() {
        return (build.value.0)(request.clone()).await;
    }
    request
        .ctx
        .try_get::<Shell>()
        .await
        .map(|shell| (*shell).clone())
}

/// The state alone, for the region that asked.
fn region(request: &ErrorContext, error: &AppError, options: &PagesOptions) -> Response {
    let page = page_of(request, error, options);
    let mut response = page.into_fragment().into_response();
    // Not every answer is for the region to show: the runtime shows the ones that say so.
    if let Ok(value) = HeaderValue::from_str(&error.status.as_u16().to_string()) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(STATE_HEADER), value);
    }
    response
}

/// An ops envelope for an action: a toast that says what happened, and for a guest the
/// way to sign in.
fn action(request: &ErrorContext, error: &AppError, options: &PagesOptions) -> Response {
    let mut response = Envelope::new(action_ops(request, error, options)).into_response();
    *response.status_mut() = error.status;
    response
}

/// The ops of [`action`]'s envelope.
fn action_ops(request: &ErrorContext, error: &AppError, options: &PagesOptions) -> Vec<Op> {
    let kind = StateKind::of(error.status, &error.code);
    let tone = match kind {
        StateKind::SignIn | StateKind::Conflict | StateKind::Expired | StateKind::RateLimited => {
            ToastTone::Warning
        }
        _ => ToastTone::Danger,
    };
    let mut text = options.labels.words(kind).toast.to_string();
    if let Some(detail) = shown_detail(error, kind)
        && matches!(
            kind,
            StateKind::Conflict
                | StateKind::Invalid
                | StateKind::Client
                | StateKind::Forbidden
                | StateKind::Unavailable
        )
    {
        text = detail;
    }
    if let Some(seconds) = retry_after(error)
        && kind == StateKind::RateLimited
    {
        text = format!("{text} {}", options.labels.wait_text(seconds));
    }
    if kind == StateKind::Failed
        && let Some(id) = &request.request_id
    {
        text = format!("{text} {} {}.", options.labels.reference, id.as_str());
    }
    let mut ops = vec![Op::toast_with(Toast::new(tone, text))];
    if kind == StateKind::SignIn {
        let back = back_to(request, &options.sign_in, None);
        let target = back.map_or_else(
            || Href::from(options.sign_in.as_str()),
            |back| back.sign_in_href(&options.sign_in),
        );
        ops.push(match LocalHref::parse(target.as_str()) {
            Ok(local) => Op::navigate(local),
            Err(_) => Op::navigate_external(target),
        });
    }
    ops
}

/// The error as a native client draws it: the way to sign in for a guest, the
/// state as a screen for a page, and a toast for an action, in the native
/// protocol's envelope with the error's status.
#[cfg(feature = "native-preview")]
async fn native(request: &ErrorContext, error: &AppError, options: &PagesOptions) -> Response {
    let Some(client) =
        crate::native::swap::client_of(&request.headers, &request.uri, &request.ctx).await
    else {
        return action(request, error, options);
    };
    let kind = StateKind::of(error.status, &error.code);
    let repeatable = matches!(request.method, Method::GET | Method::HEAD);
    if !repeatable {
        return crate::native::swap::ops_for(
            &client,
            error.status,
            &action_ops(request, error, options),
        );
    }
    // A page asked for by a guest is the way in, back to the page after: the client
    // presents sign-in as the shell's routes say. Not from the sign-in page itself.
    if kind == StateKind::SignIn && !is_at_or_below(request.uri.path(), &options.sign_in) {
        let target = back_to(request, &options.sign_in, ReturnTo::of_uri(&request.uri))
            .map_or_else(
                || Href::from(options.sign_in.as_str()),
                |back| back.sign_in_href(&options.sign_in),
            );
        let op = match LocalHref::parse(target.as_str()) {
            Ok(local) => Op::navigate(local),
            Err(_) => Op::navigate_external(target),
        };
        return crate::native::swap::ops_for(&client, error.status, &[op]);
    }
    crate::native::swap::view_for(page_of(request, error, options).into_view(), &client)
}

/// Words for tests and docs: the labels as a page would use them.
#[allow(dead_code)]
pub(crate) fn default_labels() -> StateLabels {
    StateLabels::default()
}

#[cfg(test)]
mod tests {
    use http::{HeaderMap, Method, Uri};
    use navree_http::RouteMeta;

    use crate::op::UI_HEADER;

    use super::*;

    fn context(method: Method, uri: &str, headers: &[(&str, &str)]) -> ErrorContext {
        context_in(&app(), method, uri, headers)
    }

    /// An app with nothing in it, booted once for the tests that need a context.
    fn app() -> navree_kernel::AppContext {
        static APP: std::sync::OnceLock<navree_kernel::AppContext> = std::sync::OnceLock::new();
        APP.get_or_init(|| {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("a runtime");
            runtime.block_on(async {
                navree_kernel::Navree::app()
                    .boot()
                    .await
                    .expect("an empty app boots")
                    .ctx()
                    .clone()
            })
        })
        .clone()
    }

    fn context_in(
        ctx: &navree_kernel::AppContext,
        method: Method,
        uri: &str,
        headers: &[(&str, &str)],
    ) -> ErrorContext {
        let mut map = HeaderMap::new();
        for (name, value) in headers {
            map.append(
                HeaderName::from_bytes(name.as_bytes()).expect("a name"),
                HeaderValue::from_str(value).expect("a value"),
            );
        }
        let mut context =
            ErrorContext::new(method, uri.parse::<Uri>().expect("a uri"), ctx.clone());
        context.headers = map;
        context
    }

    fn with_route(mut request: ErrorContext, kind: RouteKind) -> ErrorContext {
        request.route = Some(Arc::new(RouteMeta {
            kind,
            ..RouteMeta::default()
        }));
        request
    }

    /// A region's source that answers with a part of a page carries what a page does, so the
    /// runtime draws it, and is marked as the region's fragment by the reply layer.
    #[test]
    fn a_region_answer_is_the_fragment_alone_with_what_a_page_carries() {
        let response = region_answer(el("div").attr("id", "kpis").child("₹2,50,000"));
        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert_eq!(headers[crate::view::PAGE_HEADER], "1");
        assert_eq!(headers[CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(headers[CACHE_CONTROL], "no-store");
        assert_eq!(headers[CONTENT_SECURITY_POLICY], crate::view::PAGE_CSP);
        assert!(
            response
                .extensions()
                .get::<crate::view::ViewAnswer>()
                .is_some()
        );
    }

    #[test]
    fn a_regions_id_is_read_as_the_page_wrote_it() {
        for (sent, read) in [
            ("kpis", "kpis"),
            ("orders-items", "orders-items"),
            // An id in Gurmukhi, and one with a `%` of its own, as the runtime sends them.
            ("%E0%A8%97%E0%A8%BE%E0%A8%B9%E0%A8%95-list", "ਗਾਹਕ-list"),
            ("%e0%a8%97", "ਗ"),
            ("half%25off", "half%off"),
            // What is not a byte written in hex stays as it is.
            ("100%", "100%"),
            ("a%zzb", "a%zzb"),
            ("a%4", "a%4"),
            // Not UTF-8 once read, or a control character: the whole value as written.
            ("%FF%FE", "%FF%FE"),
            ("a%0Ab", "a%0Ab"),
            ("a%00", "a%00"),
        ] {
            assert_eq!(percent_decoded(sent), read, "{sent}");
        }
        let mut headers = http::HeaderMap::new();
        assert_eq!(region_asked(&headers), None);
        headers.insert(REGION_HEADER, "%E0%A8%97".parse().unwrap());
        assert_eq!(region_asked(&headers).as_deref(), Some("ਗ"));
    }

    #[test]
    fn a_browser_navigation_gets_a_page_and_a_script_gets_json() {
        let html = "text/html,application/xhtml+xml,*/*;q=0.8";
        let page =
            |uri: &str, accept: &str| form_of(&context(Method::GET, uri, &[("accept", accept)]));
        assert_eq!(page("/deals", html), Form::Document);
        assert_eq!(page("/deals", "application/json"), Form::Json);
        assert_eq!(page("/deals", "*/*"), Form::Json);
        assert_eq!(
            page("/deals", "application/json, text/plain, */*"),
            Form::Json
        );
        assert_eq!(
            form_of(&context(Method::GET, "/deals", &[])),
            Form::Json,
            "curl asks for nothing in particular"
        );
    }

    #[test]
    fn the_api_stays_json_even_for_a_browser() {
        let html = [("accept", "text/html")];
        assert_eq!(
            form_of(&context(Method::GET, "/api/v1/deals", &html)),
            Form::Json
        );
        assert_eq!(form_of(&context(Method::GET, "/api", &html)), Form::Json);
        assert_eq!(
            form_of(&context(Method::GET, "/apiary", &html)),
            Form::Document
        );
        // A route that says it is a page is one wherever it is mounted.
        let page = with_route(context(Method::GET, "/api/pages/x", &html), RouteKind::Page);
        assert_eq!(form_of(&page), Form::Document);
    }

    #[test]
    fn a_marked_route_is_decided_by_its_mark() {
        let json = with_route(
            context(Method::GET, "/deals", &[("accept", "text/html")]),
            RouteKind::Json,
        );
        assert_eq!(form_of(&json), Form::Json);
        let json = with_route(
            context(
                Method::GET,
                "/deals",
                &[("accept", "text/html"), (UI_HEADER, "1")],
            ),
            RouteKind::Json,
        );
        assert_eq!(form_of(&json), Form::Json, "even the runtime");
        for accept in [None, Some("*/*"), Some("text/html"), Some("text/*")] {
            let headers: Vec<(&str, &str)> = accept.map(|a| ("accept", a)).into_iter().collect();
            let page = with_route(context(Method::GET, "/deals", &headers), RouteKind::Page);
            assert_eq!(form_of(&page), Form::Document, "{accept:?}");
        }
        let asked_for_data = with_route(
            context(Method::GET, "/deals", &[("accept", "application/json")]),
            RouteKind::Page,
        );
        assert_eq!(form_of(&asked_for_data), Form::Json);
    }

    #[test]
    fn the_runtime_gets_what_it_can_use() {
        let ui = [(UI_HEADER, "1")];
        assert_eq!(
            form_of(&context(Method::GET, "/deals", &ui)),
            Form::Document
        );
        assert_eq!(
            form_of(&context(Method::GET, "/api/x", &ui)),
            Form::Document
        );
        let region = [(UI_HEADER, "1"), (REGION_HEADER, "kpis")];
        assert_eq!(
            form_of(&context(Method::GET, "/frag", &region)),
            Form::Region
        );
        assert_eq!(
            form_of(&context(Method::HEAD, "/frag", &region)),
            Form::Region
        );
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            assert_eq!(form_of(&context(method, "/deals", &region)), Form::Action);
        }
        assert_eq!(form_of(&context(Method::POST, "/deals", &ui)), Form::Action);
        // The region header alone is not the runtime.
        assert_eq!(
            form_of(&context(Method::GET, "/frag", &[(REGION_HEADER, "kpis")])),
            Form::Json
        );
    }

    #[test]
    fn a_plain_form_post_in_a_browser_gets_a_page() {
        let post = context(Method::POST, "/deals", &[("accept", "text/html,*/*;q=0.8")]);
        assert_eq!(form_of(&post), Form::Document);
    }

    #[test]
    fn a_long_message_is_cut_and_a_server_failure_says_nothing_of_itself() {
        let long = "x".repeat(1000);
        let error = AppError::conflict(long);
        let shown = shown_detail(&error, StateKind::Conflict).unwrap();
        assert!(shown.chars().count() <= 301, "{}", shown.len());
        assert!(shown.ends_with('\u{2026}'));
        let internal = AppError::internal("password=hunter2").with_detail("SELECT * FROM users");
        assert_eq!(shown_detail(&internal, StateKind::Failed), None);
        assert_eq!(
            shown_detail(&AppError::forbidden(), StateKind::Forbidden),
            None
        );
        assert_eq!(
            shown_detail(&AppError::conflict("Email taken"), StateKind::Conflict).as_deref(),
            Some("Email taken")
        );
        assert_eq!(cut("abcdef", 3), "abc\u{2026}");
        assert_eq!(cut("abc", 3), "abc");
        assert_eq!(cut("\u{e9}t\u{e9}", 2), "\u{e9}t\u{2026}");
        assert_eq!(cut("", 3), "");
    }

    #[test]
    fn a_wait_is_a_number_of_seconds_in_a_sane_range() {
        let with = |value: &str| {
            AppError::too_many_requests(std::time::Duration::from_secs(1)).with_header(
                http::header::RETRY_AFTER,
                HeaderValue::from_str(value).unwrap(),
            )
        };
        assert_eq!(retry_after(&with("12")), Some(12));
        assert_eq!(retry_after(&with(" 7 ")), Some(7));
        assert_eq!(retry_after(&with("0")), None);
        assert_eq!(retry_after(&with("999999999")), None);
        assert_eq!(retry_after(&with("Wed, 21 Oct 2026 07:28:00 GMT")), None);
        assert_eq!(retry_after(&AppError::not_found()), None);
    }

    /// A request in which Ishaan Verma, an administrator, acts as Harleen Kaur.
    fn impersonated(uri: &str, cookie: &str) -> ErrorContext {
        let mut request = context(
            Method::GET,
            uri,
            &[("accept", "text/html"), ("cookie", cookie)],
        );
        request.user = Some(uuid::Uuid::from_u128(7));
        request.impersonator = Some(uuid::Uuid::from_u128(9));
        request
    }

    #[test]
    fn an_impersonation_is_said_and_can_be_stopped_with_the_sessions_token() {
        let options = PagesOptions::default().stop_impersonating("/impersonate/stop");
        let request = impersonated("/deals/7", "sid=1; XSRF-TOKEN=a%2Bb%3D; theme=ocean");
        let html = page_of(&request, &AppError::not_found(), &options)
            .into_view()
            .to_html();
        assert!(
            html.contains("You&#39;re acting as another user."),
            "{html}"
        );
        assert!(
            html.contains(r#"<form method="post" action="/impersonate/stop"><input type="hidden" name="_csrf" value="a+b="><button"#),
            "{html}"
        );
        assert!(html.contains("Stop impersonating"), "{html}");
        assert!(
            !html.contains("<script"),
            "a form posts with no script: {html}"
        );
        // Not asked for: nothing is said.
        let quiet = page_of(&request, &AppError::not_found(), &PagesOptions::default())
            .into_view()
            .to_html();
        assert!(!quiet.contains("Stop impersonating"), "{quiet}");
        // A request of the user's own, and a guest, are no impersonation.
        let mut own = impersonated("/deals/7", "");
        own.impersonator = None;
        let html = page_of(&own, &AppError::not_found(), &options)
            .into_view()
            .to_html();
        assert!(!html.contains("Stop impersonating"), "{html}");
        let mut guest = impersonated("/deals/7", "");
        guest.user = None;
        let html = page_of(&guest, &AppError::not_found(), &options)
            .into_view()
            .to_html();
        assert!(!html.contains("Stop impersonating"), "{html}");
        // A region's state leaves it to the page around it.
        let fragment = page_of(&request, &AppError::not_found(), &options)
            .into_fragment()
            .to_html();
        assert!(!fragment.contains("Stop impersonating"), "{fragment}");
        // With no session token, the form still names its target.
        let bare = page_of(
            &impersonated("/x", "sid=1"),
            &AppError::not_found(),
            &options,
        )
        .into_view()
        .to_html();
        assert!(
            bare.contains(r#"<form method="post" action="/impersonate/stop"><button"#),
            "{bare}"
        );
    }

    #[test]
    fn an_address_to_stop_at_that_is_not_on_this_site_is_dropped() {
        for wrong in [
            "https://evil.example/stop",
            "//evil.example/stop",
            "javascript:alert(1)",
            "",
        ] {
            let options = PagesOptions::default().stop_impersonating(wrong).checked();
            assert_eq!(options.stop_impersonating, None, "{wrong}");
        }
        let options = PagesOptions::default()
            .stop_impersonating("/impersonate/stop")
            .checked();
        assert_eq!(
            options.stop_impersonating.as_deref(),
            Some("/impersonate/stop")
        );
    }

    #[test]
    fn a_guest_is_offered_sign_in_beside_home_when_asked() {
        let options = PagesOptions::default().offer_sign_in(true);
        let guest = context(Method::GET, "/missing", &[("accept", "text/html")]);
        let html = page_of(&guest, &AppError::not_found(), &options)
            .into_view()
            .to_html();
        assert!(html.contains("Go to home"), "{html}");
        assert!(
            html.contains(r#"href="/sign-in?next=%2Fmissing""#),
            "{html}"
        );
        // Off by default, and never for a signed-in user.
        let html = page_of(&guest, &AppError::not_found(), &PagesOptions::default())
            .into_view()
            .to_html();
        assert!(!html.contains("/sign-in"), "{html}");
        let mut user = guest.clone();
        user.user = Some(uuid::Uuid::from_u128(7));
        let html = page_of(&user, &AppError::not_found(), &options)
            .into_view()
            .to_html();
        assert!(!html.contains("/sign-in"), "{html}");
        // The sign-in page itself offers it once.
        let html = page_of(&guest, &AppError::unauthenticated(), &options)
            .into_view()
            .to_html();
        assert_eq!(html.matches(r#"href="/sign-in"#).count(), 1, "{html}");
    }

    #[test]
    fn the_sessions_token_is_read_from_its_cookie_and_nothing_else() {
        let token = |cookie: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(http::header::COOKIE, HeaderValue::from_str(cookie).unwrap());
            csrf_of(&headers)
        };
        assert_eq!(token("XSRF-TOKEN=abc").as_deref(), Some("abc"));
        assert_eq!(token("a=1; XSRF-TOKEN=a%2Bb%3D").as_deref(), Some("a+b="));
        assert_eq!(token("XSRF-TOKENS=abc"), None);
        assert_eq!(token("XSRF-TOKEN="), None);
        assert_eq!(csrf_of(&HeaderMap::new()), None);
    }
}
