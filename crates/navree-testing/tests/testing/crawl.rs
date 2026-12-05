//! Integration tests for `TestResponse::links`, `TestResponse::forms` and `Crawl`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use http::header::{ACCEPT, SET_COOKIE};
use http::{HeaderMap, Method, StatusCode};
use navree_http::response::{Html, IntoResponse, Redirect, Response};
use navree_http::{Controller, CurrentPrincipal, Form as FormBody, ModuleBuilderHttpExt, RouteDef};
use navree_kernel::{BoxFuture, Injectable, KernelError, Module, ModuleBuilder, Resolver};
use navree_testing::{Crawl, Form, Link, TestApp, principal};
use uuid::Uuid;

use crate::support::request_cookie;

/// The message of the panic `f` raises.
fn panic_message(f: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(f)).expect_err("expected a panic");
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .expect("a string panic message")
}

/// Counts hits to form endpoints that a crawl must never submit.
#[derive(Default)]
struct FormHits(AtomicUsize);

struct SiteController {
    form_hits: Arc<FormHits>,
}

impl Injectable for SiteController {
    fn construct(r: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
        Box::pin(async move {
            let form_hits = r.get::<FormHits>().await?;
            Ok(Self { form_hits })
        })
    }
}

impl Controller for SiteController {
    fn prefix(&self) -> &'static str {
        "/"
    }

    fn routes(self: Arc<Self>) -> Vec<RouteDef> {
        let post_hits = self.form_hits.clone();
        let get_hits = self.form_hits.clone();
        vec![
            RouteDef::on(Method::GET, "!/", home).public(),
            RouteDef::on(Method::GET, "!/about", about).public(),
            RouteDef::on(Method::GET, "!/broken", broken).public(),
            RouteDef::on(Method::GET, "!/go", || async { Redirect::to("/ok") }).public(),
            RouteDef::on(Method::GET, "!/ok", ok_page).public(),
            RouteDef::on(Method::GET, "!/away", || async {
                Redirect::to("https://external.example/docs")
            })
            .public(),
            RouteDef::on(Method::GET, "!/loop-a", || async {
                Redirect::to("/loop-b")
            })
            .public(),
            RouteDef::on(Method::GET, "!/loop-b", || async {
                Redirect::to("/loop-a")
            })
            .public(),
            RouteDef::on(Method::GET, "!/same-origin", same_origin_root).public(),
            RouteDef::on(Method::GET, "!/on-site", || async {
                Html("<h1>On site</h1>")
            })
            .public(),
            RouteDef::on(Method::GET, "!/proto-rel", || async {
                Html("<h1>Protocol relative</h1>")
            })
            .public(),
            RouteDef::on(Method::POST, "!/never-post", move || {
                let hits = post_hits.clone();
                async move {
                    hits.0.fetch_add(1, Ordering::SeqCst);
                    StatusCode::NO_CONTENT
                }
            })
            .public(),
            RouteDef::on(Method::GET, "!/never-get", move || {
                let hits = get_hits.clone();
                async move {
                    hits.0.fetch_add(1, Ordering::SeqCst);
                    Html("<h1>Should not be visited</h1>")
                }
            })
            .public(),
            RouteDef::on(Method::GET, "!/sign-in", sign_in).public(),
            RouteDef::on(Method::GET, "!/secret", secret_root).public(),
            RouteDef::on(Method::GET, "!/secret/child", secret_child).public(),
            RouteDef::on(Method::GET, "!/member", member_page).authenticated(),
            RouteDef::on(Method::GET, "!/member/next", member_next).authenticated(),
            RouteDef::on(Method::GET, "!/negotiated", negotiated).public(),
            RouteDef::on(Method::GET, "!/form", form_page).public(),
            RouteDef::on(Method::POST, "!/submit", form_submit).public(),
        ]
    }
}

struct SiteModule;

impl Module for SiteModule {
    fn register(&self, m: &mut ModuleBuilder) {
        m.value(FormHits::default());
        m.controller::<SiteController>();
    }
}

async fn home() -> Html<&'static str> {
    Html(
        r##"<!DOCTYPE html>
        <html>
        <body>
            <a href="/about">About us</a>
            <a href="/broken">Broken page</a>
            <a href="#top">Top</a>
            <a href="mailto:hi@example.test">Email</a>
            <a href="tel:+15551234">Call</a>
        </body>
        </html>"##,
    )
}

async fn about() -> Html<&'static str> {
    Html(
        r##"<html><body>
            <a href="/">Home</a>
            <a href="/broken#details">Broken again</a>
        </body></html>"##,
    )
}

async fn broken() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn ok_page() -> Html<&'static str> {
    Html(
        r#"<html><body>
            <a href="/on-site">On site</a>
            <a href="/away">External redirect</a>
            <a href="/loop-a">Loop</a>
        </body></html>"#,
    )
}

async fn same_origin_root() -> Html<&'static str> {
    Html(
        r#"<html><body>
            <a href="https://demo.test/on-site#frag">Absolute same host</a>
            <a href="//demo.test/proto-rel">Protocol relative same host</a>
            <a href="https://other.test/off-site">External host</a>
            <a href="javascript:void(0)">JS</a>
            <form method="post" action="/never-post">
                <input type="hidden" name="k" value="1">
                <button type="submit" name="go" value="yes">Submit</button>
            </form>
            <form method="get" action="/never-get">
                <input name="q" value="abc">
            </form>
        </body></html>"#,
    )
}

async fn sign_in() -> Response {
    let mut response = Html("Signed in").into_response();
    response
        .headers_mut()
        .append(SET_COOKIE, "session=ok; Path=/; HttpOnly".parse().unwrap());
    response
}

async fn secret_root(headers: HeaderMap) -> Response {
    if request_cookie(&headers, "session").as_deref() != Some("ok") {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    Html(r#"<a href="/secret/child">Child</a>"#).into_response()
}

async fn secret_child(headers: HeaderMap) -> Response {
    if request_cookie(&headers, "session").as_deref() != Some("ok") {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    Html("<h1>Secret child</h1>").into_response()
}

async fn member_page(CurrentPrincipal(me): CurrentPrincipal) -> Html<String> {
    Html(format!(
        r#"<p>{}</p><a href="/member/next">Next</a>"#,
        me.user_id
    ))
}

async fn member_next() -> Html<&'static str> {
    Html("<h1>Member next</h1>")
}

async fn negotiated(headers: HeaderMap) -> Response {
    let accept = headers
        .get(ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if accept.contains("text/html") {
        Html(r#"<a href="/on-site">Go</a>"#).into_response()
    } else {
        StatusCode::NOT_ACCEPTABLE.into_response()
    }
}

async fn form_page() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
        <a href="/about">  <span>Read</span>  more </a>
        <form method="post" action="/submit">
            <input type="hidden" name="_token" value="t1">
            <input type="text" name="title" value="Agra &amp; Co">
            <input type="checkbox" name="urgent" value="true">
            <input type="checkbox" name="notify" value="true" checked>
            <select name="stage">
                <option value="open">Open</option>
                <option value="won" selected>Won</option>
            </select>
            <textarea name="notes">Hello</textarea>
            <button type="submit" name="intent" value="save">Save</button>
        </form>"#,
    )
}

async fn form_submit(FormBody(fields): FormBody<Vec<(String, String)>>) -> Html<String> {
    let summary = fields
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(",");
    Html(summary)
}

#[tokio::test]
async fn crawl_finds_three_linked_pages_and_reports_the_failing_one() {
    let app = TestApp::builder().module(SiteModule).build().await;

    let report = app.crawl().start("/").run().await;

    let visited_paths: Vec<(&str, u16)> = report
        .visited
        .iter()
        .map(|p| (p.path.as_str(), p.status.as_u16()))
        .collect();
    assert_eq!(
        visited_paths,
        vec![("/", 200), ("/about", 200), ("/broken", 500)]
    );
    assert!(!report.is_ok());
    assert!(!report.truncated);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].path, "/broken");
    assert_eq!(report.failed[0].status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(report.failed[0].from.as_deref(), Some("/"));

    let message = panic_message(|| report.assert_ok());
    assert!(message.contains("500"), "{message}");
    assert!(message.contains("/broken"), "{message}");
    assert!(message.contains("from /"), "{message}");

    app.shutdown().await.unwrap();
}

#[tokio::test]
async fn crawl_follows_same_origin_redirects_and_stops_on_loops() {
    let app = TestApp::builder().module(SiteModule).build().await;

    let report = app.crawl().start("/go").run().await;
    report.assert_ok();

    let visited: Vec<(&str, u16)> = report
        .visited
        .iter()
        .map(|p| (p.path.as_str(), p.status.as_u16()))
        .collect();
    assert_eq!(
        visited,
        vec![
            ("/go", 303),
            ("/ok", 200),
            ("/on-site", 200),
            ("/away", 303),
            ("/loop-a", 303),
            ("/loop-b", 303),
        ]
    );

    app.shutdown().await.unwrap();
}

#[tokio::test]
async fn crawl_follows_app_url_host_ignores_external_and_never_submits_forms() {
    let app = TestApp::builder()
        .config("app.url", "https://demo.test")
        .module(SiteModule)
        .build()
        .await;

    let report = app.crawl().start("/same-origin").run().await;
    report.assert_ok();

    let paths: Vec<&str> = report.visited.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, vec!["/same-origin", "/on-site", "/proto-rel"]);
    assert_eq!(
        app.get::<FormHits>().await.0.load(Ordering::SeqCst),
        0,
        "crawl never submits forms"
    );

    app.shutdown().await.unwrap();
}

#[tokio::test]
async fn crawl_keeps_client_cookies_and_acting_as_and_sends_accept_html() {
    let app = TestApp::builder().module(SiteModule).build().await;

    // Without the cookie, `/secret` answers 401.
    let guest_report = app.crawl().start("/secret").run().await;
    assert_eq!(guest_report.failed.len(), 1);
    assert_eq!(guest_report.failed[0].status, StatusCode::UNAUTHORIZED);

    // Sign in through the client so its cookie jar holds the session cookie.
    let client = app.client();
    client.get("/sign-in").send().await.assert_status(200);
    let cookie_report = Crawl::new(client).start("/secret").run().await;
    cookie_report.assert_ok();
    let paths: Vec<&str> = cookie_report
        .visited
        .iter()
        .map(|p| p.path.as_str())
        .collect();
    assert_eq!(paths, vec!["/secret", "/secret/child"]);

    // `acting_as` works through `TestClient::crawl`.
    let member_report = app
        .acting_as(principal(Uuid::now_v7()))
        .crawl()
        .start("/member")
        .run()
        .await;
    member_report.assert_ok();
    assert_eq!(member_report.visited.len(), 2);

    // Requests carry `Accept: text/html`.
    let negotiated_report = app.crawl().start("/negotiated").run().await;
    negotiated_report.assert_ok();
    assert_eq!(negotiated_report.visited.len(), 2);

    app.shutdown().await.unwrap();
}

#[tokio::test]
async fn crawl_honors_skip_prefixes_and_max_pages() {
    let app = TestApp::builder().module(SiteModule).build().await;

    let skipped = app.crawl().start("/").skip("/broken").run().await;
    skipped.assert_ok();
    let paths: Vec<&str> = skipped.visited.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, vec!["/", "/about"]);

    let capped = app.crawl().start("/").max_pages(2).run().await;
    assert_eq!(capped.visited.len(), 2);
    assert!(capped.truncated);

    app.shutdown().await.unwrap();
}

#[tokio::test]
async fn response_links_and_forms_work_end_to_end_with_client_form() {
    let app = TestApp::builder().module(SiteModule).build().await;
    let client = app.client();

    let response = client
        .get("/form")
        .header("accept", "text/html")
        .send()
        .await
        .assert_status(200);

    assert_eq!(
        response.links(),
        vec![Link {
            href: "/about".into(),
            text: "Read more".into(),
        }]
    );

    let forms = response.forms();
    assert_eq!(
        forms,
        vec![Form {
            method: "POST".into(),
            action: "/submit".into(),
            fields: vec![
                ("_token".into(), "t1".into()),
                ("title".into(), "Agra & Co".into()),
                ("notify".into(), "true".into()),
                ("stage".into(), "won".into()),
                ("notes".into(), "Hello".into()),
                ("intent".into(), "save".into()),
            ],
        }]
    );

    let submitted = client
        .post(&forms[0].action)
        .form(&forms[0].fields)
        .send()
        .await
        .assert_status(200);
    assert_eq!(
        submitted.text(),
        "_token=t1,title=Agra & Co,notify=true,stage=won,notes=Hello,intent=save"
    );

    app.shutdown().await.unwrap();
}
