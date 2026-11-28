//! Authentication and authorization seams: [`Authenticator`],
//! [`RouteAuthorizer`], [`Guard`] and the [`CurrentPrincipal`] extractor.

use std::fmt;
use std::sync::Arc;

use http::request::Parts;
use navree_contracts::{AuthState, Principal};
use navree_kernel::BoxFuture;

use crate::extract::FromRequestParts;
use crate::{AppError, RouteMeta};

/// Establishes who is making a request (implemented by navree-auth; fakes in
/// tests). Registered as `dyn Authenticator` and resolved with
/// `AppContext::try_get`.
///
/// The pipeline calls it once per request, in the `AuthContext` layer slot,
/// and stores the result as [`AuthState`] in the request extensions.
/// `Ok(None)` means a guest; an error is returned to the client as is.
pub trait Authenticator: Send + Sync + 'static {
    /// The principal of the request, if any.
    fn authenticate<'a>(
        &'a self,
        parts: &'a mut Parts,
    ) -> BoxFuture<'a, Result<Option<Principal>, AppError>>;
}

/// What an [`Authenticator`] keeps in the request when it cannot say yet whether a request must
/// be refused, because it does not know the route: the authenticator answers `Ok(None)`, a
/// guest, and puts this in the request. A route that is `public` is served to the request as to
/// a guest; any other route is refused with this error in place of the 401 a guest gets, and so
/// is a route with an answer for a guest and one for a signed-in reader
/// ([`RouteDef::on_guest_or`](crate::RouteDef::on_guest_or)): the request is neither. A
/// session that must still set up its second factor is the case: the pages it needs and the
/// toolkit's own files are public, and everything else is refused with `two_factor_required`.
///
/// ```
/// use navree_http::{AppError, SignInRefusal};
///
/// let refusal = SignInRefusal::new(AppError::forbidden);
/// assert_eq!(refusal.error().status.as_u16(), 403);
/// ```
#[derive(Clone)]
pub struct SignInRefusal(Arc<dyn Fn() -> AppError + Send + Sync>);

impl SignInRefusal {
    /// A refusal that makes `error` when a route that needs a sign-in meets it.
    pub fn new(error: impl Fn() -> AppError + Send + Sync + 'static) -> Self {
        Self(Arc::new(error))
    }

    /// The error a route that needs a sign-in answers with.
    pub fn error(&self) -> AppError {
        (self.0)()
    }
}

impl fmt::Debug for SignInRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SignInRefusal")
    }
}

/// Checks a route's roles, permissions and abilities (implemented by
/// navree-access). Registered as `dyn RouteAuthorizer` and resolved with
/// `AppContext::try_get`.
///
/// Called after authentication, throttling and guards, only for routes that
/// declare roles, permissions or `can`. It may store data for extractors in
/// `parts.extensions` (a record loaded for `can(.., from = "id")`).
pub trait RouteAuthorizer: Send + Sync + 'static {
    /// `Ok(())` to let the request through; usually 403 or 404 otherwise.
    fn authorize<'a>(
        &'a self,
        parts: &'a mut Parts,
        meta: &'a RouteMeta,
    ) -> BoxFuture<'a, Result<(), AppError>>;
}

/// A custom per-route check, run after authentication and throttling and
/// before authorization and the handler. A guard alone is not an access
/// declaration.
pub trait Guard: Send + Sync + 'static + fmt::Debug {
    /// `Ok(())` to continue; the error is returned to the client.
    fn check<'a>(&'a self, parts: &'a mut Parts) -> BoxFuture<'a, Result<(), AppError>>;
}

/// The authenticated principal of the request; 401 for guests.
#[derive(Clone, Debug)]
pub struct CurrentPrincipal(pub Principal);

impl CurrentPrincipal {
    /// The principal the pipeline authenticated for the request of `parts`;
    /// 401 for a guest.
    pub fn from_parts(parts: &Parts) -> Result<Self, AppError> {
        parts
            .extensions
            .get::<AuthState>()
            .and_then(|state| state.0.clone())
            .map(CurrentPrincipal)
            .ok_or_else(AppError::unauthenticated)
    }
}

impl FromRequestParts for CurrentPrincipal {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts) -> Result<Self, Self::Rejection> {
        Self::from_parts(parts)
    }
}
