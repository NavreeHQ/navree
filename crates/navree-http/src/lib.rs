//! # navree-http
//!
//! `HttpModule`: Navree's router and extractors, the default Tower layer
//! stack, JSON errors, controllers and route metadata.
//!
//! Items hidden from this documentation are not public API: Navree's own
//! macros and crates use them, and they can change in any release.
//!
//! - Modules contribute routes with [`Controller`]s
//!   ([`ModuleBuilderHttpExt::controller`]); each [`RouteDef`] carries a
//!   [`RouteMeta`] with its access declaration, guards, throttle, timeout,
//!   body limit, audit action and OpenAPI metadata. **Deny by default:** a
//!   route without [`public`](RouteDef::public),
//!   [`authenticated`](RouteDef::authenticated), [`roles`](RouteDef::roles),
//!   [`permissions`](RouteDef::permissions) or [`can`](RouteDef::can) fails
//!   the boot.
//! - Modules serve any tower service under a path prefix with a [`Mount`]
//!   ([`ModuleBuilderMountExt::mount`]), behind the same pipeline and access
//!   check as a route, and put a tower layer whose service can fail on the
//!   app with [`FallibleLayer`].
//! - Routes are matched by Navree's [`routing::Router`]: no path
//!   normalization (dot segments and backslashes are refused), strict
//!   percent-decoding of parameters, static before parameter before
//!   catch-all, `HEAD`, `OPTIONS` and 405 with `Allow`. Handlers are async
//!   functions whose arguments are [`extract`]ors ([`Path`], [`Query`],
//!   [`Json`], [`Form`], [`Multipart`], [`Extension`], [`Scoped`], ...).
//!   [`ws`] turns a request into a WebSocket.
//! - Responses are anything [`IntoResponse`] (with
//!   [`Html`](response::Html), [`Redirect`](response::Redirect) and
//!   [server-sent events](response::sse)), bodies are a boxed
//!   [`Body`](body::Body) that streams, and [`middleware`] turns an async
//!   function into a Tower layer.
//! - [`build_router`] assembles the app as an [`AppRouter`], which
//!   [`GlobalLayer`]s wrap. Request pipeline, outermost first:
//!   [`LayerSlot::Edge`] (protocols that share the port but not the
//!   pipeline, such as gRPC) → request id → tracing and request log → CORS
//!   → panic catcher → timeout →
//!   security headers → compression (not for `text/event-stream`) →
//!   error rendering → maintenance mode → per-IP rate limit → body limit →
//!   [`LayerSlot::Session`] → [`LayerSlot::AuthContext`] (the registered
//!   [`Authenticator`] runs first) → [`LayerSlot::Uow`] →
//!   [`LayerSlot::Context`] → router → per-route:
//!   authentication → per-user throttle → [`Guard`]s → [`RouteAuthorizer`]
//!   → route timeout → handler → audit action.
//! - [`serve()`] runs an app on a listener: HTTP/1 and HTTP/2 on hyper, with
//!   graceful shutdown and the limits of [`ServerOptions`], so a client
//!   cannot hold a connection without finishing a request.
//! - [`list`] is the one query-string grammar of lists: filters with
//!   operators, sort, search, numbered and cursor pages, read strictly
//!   against an allow-list per resource by the [`list::List`] extractor.
//! - Every error is an [`AppError`] rendered in one JSON shape, as
//!   `application/json`: `{"statusCode": 404, "message": "Not Found",
//!   "error": "Not Found", "code": "not_found"}`; `code` is one of the
//!   stable [`codes`] (or an app's own) for front ends to translate, and
//!   validation errors are 400s whose `message` lists every field message
//!   and whose `errors` maps fields to their messages.
//!   This covers panics (`"Internal server error"`, nothing leaked),
//!   timeouts, 404s and 405s, and extractor rejections (a body of the wrong
//!   shape is a 400), and every response carries `X-Request-Id` and, for
//!   allowed origins, the CORS headers.
//!
//! ```
//! use std::sync::Arc;
//!
//! use http::Method;
//! use navree_http::{Controller, Json, ModuleBuilderHttpExt, Path, RouteDef};
//! use navree_kernel::{BoxFuture, Injectable, KernelError, Module, ModuleBuilder, Resolver};
//!
//! struct HelloController;
//!
//! impl Injectable for HelloController {
//!     fn construct(_r: Resolver) -> BoxFuture<'static, Result<Self, KernelError>> {
//!         Box::pin(async { Ok(HelloController) })
//!     }
//! }
//!
//! impl Controller for HelloController {
//!     fn prefix(&self) -> &'static str {
//!         "/hello"
//!     }
//!
//!     fn version(&self) -> Option<&'static str> {
//!         Some("1")
//!     }
//!
//!     fn routes(self: Arc<Self>) -> Vec<RouteDef> {
//!         vec![
//!             // GET /api/v1/hello/{name}
//!             RouteDef::on(Method::GET, "/{name}", |Path(name): Path<String>| async move {
//!                 Json(serde_json::json!({ "hello": name }))
//!             })
//!             .public(),
//!         ]
//!     }
//! }
//!
//! struct HelloModule;
//!
//! impl Module for HelloModule {
//!     fn register(&self, m: &mut ModuleBuilder) {
//!         m.controller::<HelloController>();
//!     }
//! }
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod app;
mod auth;
pub mod body;
pub mod codes;
mod compression;
mod controller;
mod cors;
pub mod csrf;
mod declared;
mod error;
mod error_pages;
pub mod extract;
mod fallible;
pub mod handler;
mod limiter;
pub mod list;
mod maintenance;
pub mod middleware;
mod module;
mod mount;
mod network;
mod options;
mod pipeline;
pub mod response;
mod route;
mod router;
pub mod routing;
pub mod serve;
mod signed;
mod workspace;
pub mod ws;

pub use app::AppRouter;
pub use auth::{Authenticator, CurrentPrincipal, Guard, RouteAuthorizer, SignInRefusal};
pub use compression::{Compression, CompressionLayer, may_compress};
pub use controller::{ApplyLayer, Controller, GlobalLayer, LayerSlot, ModuleBuilderHttpExt};
pub use cors::{Cors, CorsLayer};
pub use error::{AppError, ERROR_CONTENT_TYPE, ErrorMapper, Result};
pub use error_pages::{
    ErrorContext, ErrorPages, ErrorPagesHandle, Preference, RouteKind, preference,
};
pub use extract::{
    ClientIp, Extension, Form, Json, Multipart, MultipartLimits, Path, Query, RawQuery, Scoped,
};
pub use fallible::{FallibleLayer, FallibleService};
pub use handler::Handler;
pub use limiter::{KeyedRateLimiter, Limited, MemoryRateLimitStore, RateLimitStore, StoreVerdict};
pub use maintenance::{MaintenanceInfo, MaintenanceMode};
pub use module::{HttpModule, HttpServer};
pub use mount::{ModuleBuilderMountExt, Mount};
pub use network::{DEFAULT_IPV6_PREFIX, rate_limit_key};
pub use options::{CorsOptions, ErrorOptions, HttpOptions, ServerOptions};
pub use response::{Created, IntoResponse, NoContent, Response};
pub use route::{
    AccessSpec, ApiMeta, CanSpec, ListSpecFn, RouteDef, RouteMeta, SchemaFn, Throttle, list_spec,
    schema_fn,
};
pub use router::{RouteErrors, build_router, route_table};
pub use routing::PathParams;
pub use serve::serve;
pub use signed::{UrlSigner, ValidSignature};
pub use workspace::RequestWorkspace;

/// Items Navree's own crates use; not public API.
#[doc(hidden)]
pub mod __private {
    pub use crate::declared::{AccessDeclarations, DeclaredAccess, declared_access};
    pub use crate::error::mappers_of_plugins;
    pub use crate::router::layers_of_plugins;
    pub use crate::serve::GivesWay;
}
