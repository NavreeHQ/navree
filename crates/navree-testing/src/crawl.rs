//! [`Crawl`], [`CrawlReport`] and [`CrawledPage`]: walk every same-origin link
//! an app serves with `GET` requests and report pages that error.

use std::collections::{HashSet, VecDeque};
use std::fmt;

use http::StatusCode;
use http::header::{ACCEPT, CONTENT_TYPE, LOCATION};

use crate::client::Target;
use crate::{TestClient, TestResponse};

/// The default page limit for [`Crawl`].
const DEFAULT_MAX_PAGES: usize = 500;

/// Crawls an app's pages by following every same-origin link with a `GET`
/// request, keeping the client's cookies and recording each page's status.
///
/// Start one from a [`TestApp`](crate::TestApp) ([`TestApp::crawl`](crate::TestApp::crawl)),
/// a [`TestClient`] ([`TestClient::crawl`]), or [`Crawl::new`]. Each request
/// sends `Accept: text/html` so routes that negotiate content answer with
/// pages as a browser sees them. Forms are never submitted.
///
/// ```no_run
/// # async fn demo(app: navree_testing::TestApp) {
/// app.crawl()
///     .start("/")
///     .skip("/logout")
///     .max_pages(200)
///     .run()
///     .await
///     .assert_ok();
/// # }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a Crawl does nothing until `run().await`"]
pub struct Crawl {
    client: TestClient,
    start: String,
    max_pages: usize,
    skip: Vec<String>,
}

impl Crawl {
    /// Starts a crawl using `client` (sharing its cookie jar and `acting_as`
    /// principal), beginning at `"/"` with a cap of 500 pages.
    pub fn new(client: TestClient) -> Self {
        Self {
            client,
            start: "/".to_owned(),
            max_pages: DEFAULT_MAX_PAGES,
            skip: Vec::new(),
        }
    }

    /// Sets the starting path (or same-origin URL) to crawl from (default `"/"`).
    pub fn start(mut self, path: impl Into<String>) -> Self {
        self.start = path.into();
        self
    }

    /// Caps how many pages the crawl visits (default 500). When the limit is
    /// reached with links still queued, [`CrawlReport::truncated`] is `true`.
    pub fn max_pages(mut self, limit: usize) -> Self {
        self.max_pages = limit;
        self
    }

    /// Skips any path that starts with `prefix`. May be called more than once.
    pub fn skip(mut self, prefix: impl Into<String>) -> Self {
        self.skip.push(prefix.into());
        self
    }

    /// Runs the crawl and returns the report.
    ///
    /// Same-origin `<a href>` links on 2xx HTML responses and same-origin
    /// `Location` headers on 3xx redirects are queued in breadth-first order;
    /// fragments are stripped, non-HTTP schemes (`mailto:`, `tel:`, ...) and
    /// external hosts are ignored, and each normalized path is visited at most
    /// once.
    pub async fn run(self) -> CrawlReport {
        let mut own_origins = own_origins_from_target(self.client.target());
        let Some(start_path) = normalize_start(&self.start, &mut own_origins) else {
            return CrawlReport {
                visited: Vec::new(),
                failed: Vec::new(),
                truncated: false,
            };
        };

        let mut queue: VecDeque<(String, Option<String>)> = VecDeque::new();
        let mut seen: HashSet<String> = HashSet::new();
        if !should_skip(&start_path, &self.skip) && seen.insert(start_path.clone()) {
            queue.push_back((start_path, None));
        }

        let mut visited = Vec::new();
        let mut failed = Vec::new();
        let mut truncated = false;

        while let Some((path, from)) = queue.pop_front() {
            if visited.len() >= self.max_pages {
                truncated = true;
                break;
            }
            let response = self
                .client
                .get(&path)
                .header(ACCEPT, "text/html")
                .send()
                .await;
            let status = response.status();
            let page = CrawledPage {
                path: path.clone(),
                status,
                from,
            };
            if !page.is_ok() {
                failed.push(page.clone());
            }
            visited.push(page);

            if status.is_redirection() {
                if let Some(location) = response.header(LOCATION.as_str())
                    && let Some(next) = resolve_href(&path, location, &own_origins)
                    && !should_skip(&next, &self.skip)
                    && seen.insert(next.clone())
                {
                    queue.push_back((next, Some(path)));
                }
            } else if status.is_success() && is_html(&response) {
                for link in response.links() {
                    if let Some(next) = resolve_href(&path, &link.href, &own_origins)
                        && !should_skip(&next, &self.skip)
                        && seen.insert(next.clone())
                    {
                        queue.push_back((next, Some(path.clone())));
                    }
                }
            }
        }

        CrawlReport {
            visited,
            failed,
            truncated,
        }
    }
}

/// One page visited by a [`Crawl`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrawledPage {
    /// The path (and query string, if any) that was requested.
    pub path: String,
    /// The HTTP status code the app answered with.
    pub status: StatusCode,
    /// The page whose link or redirect led here, or `None` for the start page.
    pub from: Option<String>,
}

impl CrawledPage {
    /// Whether the page answered 2xx or 3xx.
    pub fn is_ok(&self) -> bool {
        self.status.is_success() || self.status.is_redirection()
    }
}

/// The result of a [`Crawl`]: every page visited and every page that answered
/// neither 2xx nor 3xx.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrawlReport {
    /// Every page visited, in visit order.
    pub visited: Vec<CrawledPage>,
    /// Pages that answered neither 2xx nor 3xx, in visit order.
    pub failed: Vec<CrawledPage>,
    /// Whether the crawl stopped at [`Crawl::max_pages`] while unvisited links
    /// remained queued.
    pub truncated: bool,
}

impl CrawlReport {
    /// Whether every visited page answered 2xx or 3xx.
    pub fn is_ok(&self) -> bool {
        self.failed.is_empty()
    }

    /// Panics listing every failing page if any visited page answered neither
    /// 2xx nor 3xx.
    ///
    /// # Panics
    ///
    /// When [`failed`](Self::failed) is non-empty.
    #[track_caller]
    pub fn assert_ok(&self) {
        if !self.is_ok() {
            panic!("{self}");
        }
    }
}

impl fmt::Display for CrawlReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Crawl: {} page{} visited, {} failed",
            self.visited.len(),
            if self.visited.len() == 1 { "" } else { "s" },
            self.failed.len()
        )?;
        if self.truncated {
            write!(f, " (stopped at max_pages)")?;
        }
        writeln!(f)?;
        for page in &self.failed {
            match &page.from {
                Some(from) => writeln!(
                    f,
                    "  {}  {}  (from {from})",
                    page.status.as_u16(),
                    page.path
                )?,
                None => writeln!(f, "  {}  {}  (start)", page.status.as_u16(), page.path)?,
            }
        }
        Ok(())
    }
}

/// A parsed `(scheme, host, port)` origin, lower-cased with default ports
/// resolved (`80` for `http`, `443` for `https`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Origin {
    scheme: String,
    host: String,
    port: u16,
}

impl Origin {
    fn parse(url: &str) -> Option<Self> {
        let (scheme, rest) = url.split_once("://")?;
        let scheme = scheme.to_ascii_lowercase();
        let default = default_port(&scheme)?;
        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (host, port) = parse_authority(&rest[..authority_end])?;
        Some(Self {
            scheme,
            host,
            port: port.unwrap_or(default),
        })
    }

    fn matches_host_and_port(&self, host: &str, port: Option<u16>) -> bool {
        if self.host != host {
            return false;
        }
        match port {
            Some(explicit) => self.port == explicit,
            None => default_port(&self.scheme) == Some(self.port),
        }
    }
}

fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "http" => Some(80),
        "https" => Some(443),
        _ => None,
    }
}

/// Parses `host[:port]` (including `[::1]:port`), lower-casing the host.
fn parse_authority(authority: &str) -> Option<(String, Option<u16>)> {
    if authority.is_empty()
        || authority.contains('@')
        || authority
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b < 0x20 || b == 0x7f)
    {
        return None;
    }
    if let Some(rest) = authority.strip_prefix('[') {
        let close = rest.find(']')?;
        let host = authority[..=close + 1].to_ascii_lowercase();
        let after = &rest[close + 1..];
        let port = if after.is_empty() {
            None
        } else {
            let port_str = after.strip_prefix(':')?;
            if port_str.is_empty() {
                None
            } else {
                Some(port_str.parse::<u16>().ok()?)
            }
        };
        return Some((host, port));
    }
    match authority.split_once(':') {
        Some((host, port_str)) => {
            if host.is_empty() {
                return None;
            }
            let port = if port_str.is_empty() {
                None
            } else {
                Some(port_str.parse::<u16>().ok()?)
            };
            Some((host.to_ascii_lowercase(), port))
        }
        None => Some((authority.to_ascii_lowercase(), None)),
    }
}

/// Builds the set of origins considered the app's own host from `target`.
fn own_origins_from_target(target: &Target) -> Vec<Origin> {
    let mut origins = Vec::new();
    let mut push_unique = |origin: Origin| {
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    };

    if let Some(app_url) = &target.app_url {
        if let Some(origin) = Origin::parse(app_url) {
            push_unique(origin);
        }
        return origins;
    }

    if let Some(cors_origin) = target.origin.as_ref().and_then(|v| v.to_str().ok())
        && let Some(origin) = Origin::parse(cors_origin)
    {
        push_unique(origin);
    }

    if let Some((host, port)) = parse_authority(target.addr.trim()) {
        let port = port.unwrap_or(80);
        let loopback = matches!(host.as_str(), "127.0.0.1" | "0.0.0.0" | "[::1]");
        push_unique(Origin {
            scheme: "http".to_owned(),
            host,
            port,
        });
        if loopback {
            push_unique(Origin {
                scheme: "http".to_owned(),
                host: "localhost".to_owned(),
                port,
            });
        }
    }

    origins
}

/// Normalizes the starting path (or absolute URL), adding its origin to
/// `own_origins` if an absolute `http`/`https` URL was given.
fn normalize_start(start: &str, own_origins: &mut Vec<Origin>) -> Option<String> {
    let trimmed = start.trim_matches(|c: char| c.is_ascii_whitespace());
    let without_fragment = trimmed.split_once('#').map_or(trimmed, |(b, _)| b);
    if without_fragment.is_empty() {
        return Some("/".to_owned());
    }
    if let Some(origin) = Origin::parse(without_fragment) {
        if !own_origins.contains(&origin) {
            own_origins.push(origin);
        }
        return resolve_href("/", without_fragment, own_origins);
    }
    if without_fragment.starts_with('/') {
        resolve_href("/", without_fragment, own_origins)
    } else {
        let prefixed = format!("/{without_fragment}");
        resolve_href("/", &prefixed, own_origins)
    }
}

/// Resolves `href` (from a page at `current`) to a same-origin request target
/// (`path` with optional `?query`, fragment stripped), or `None` if `href` is
/// off-site, uses a non-HTTP scheme, is fragment-only/empty, or cannot form a
/// valid URI.
fn resolve_href(current: &str, href: &str, own_origins: &[Origin]) -> Option<String> {
    let href = href.trim_matches(|c: char| c.is_ascii_whitespace());
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    if href.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return None;
    }
    let raw = href.split_once('#').map_or(href, |(before, _)| before);
    if raw.is_empty() {
        return None;
    }
    // Reject leading backslashes, which browsers read as scheme-relative hosts.
    if raw.starts_with('\\') || raw.starts_with("/\\") {
        return None;
    }

    // Protocol-relative: `//host[:port]/...`
    if let Some(rest) = raw.strip_prefix("//") {
        let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (host, port) = parse_authority(&rest[..authority_end])?;
        if !own_origins
            .iter()
            .any(|origin| origin.matches_host_and_port(&host, port))
        {
            return None;
        }
        return normalize_tail(&rest[authority_end..]);
    }

    // Scheme: `<scheme>:...`
    if let Some(colon) = raw.find([':', '/', '?'])
        && raw.as_bytes()[colon] == b':'
    {
        let scheme = &raw[..colon];
        if !is_scheme(scheme) {
            return None;
        }
        if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
            return None;
        }
        let rest = raw[colon + 1..].strip_prefix("//")?;
        let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (host, port) = parse_authority(&rest[..authority_end])?;
        let scheme_lower = scheme.to_ascii_lowercase();
        let port = port.unwrap_or(default_port(&scheme_lower)?);
        let candidate = Origin {
            scheme: scheme_lower,
            host,
            port,
        };
        if !own_origins.contains(&candidate) {
            return None;
        }
        return normalize_tail(&rest[authority_end..]);
    }

    // Root-relative: `/path[?query]`
    if raw.starts_with('/') {
        return normalize_tail(raw);
    }

    // Query-relative: `?query`
    if raw.starts_with('?') {
        let base_path = current.split_once('?').map_or(current, |(p, _)| p);
        let base_path = if base_path.is_empty() { "/" } else { base_path };
        return encode_request_target(&format!("{base_path}{raw}"));
    }

    // Path-relative: `sub/page[?query]`, `./next`, `../up`
    let (rel_path, query) = match raw.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (raw, None),
    };
    let current_path = current.split_once('?').map_or(current, |(p, _)| p);
    let dir = match current_path.rfind('/') {
        Some(slash) => &current_path[..=slash],
        None => "/",
    };
    let joined = format!("{dir}{rel_path}");
    let normalized = remove_dot_segments(&joined);
    let full = match query {
        Some(q) => format!("{normalized}?{q}"),
        None => normalized,
    };
    encode_request_target(&full)
}

/// Normalizes the path+query tail of an origin-matched or root-relative URL.
fn normalize_tail(tail: &str) -> Option<String> {
    let (path, query) = match tail.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (tail, None),
    };
    let normalized = if path.is_empty() {
        "/".to_owned()
    } else if path.contains("/.") {
        remove_dot_segments(path)
    } else {
        path.to_owned()
    };
    let full = match query {
        Some(q) => format!("{normalized}?{q}"),
        None => normalized,
    };
    encode_request_target(&full)
}

/// RFC 3986 §3.1 scheme syntax.
fn is_scheme(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}

/// RFC 3986 §5.2.4 dot-segment removal on a rooted path.
fn remove_dot_segments(path: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();
    let mut trailing_slash = path.ends_with('/');
    for part in path.split('/') {
        match part {
            "" => {}
            "." => {
                trailing_slash = true;
            }
            ".." => {
                segments.pop();
                trailing_slash = true;
            }
            other => {
                segments.push(other);
                trailing_slash = false;
            }
        }
    }
    if path.ends_with('/') {
        trailing_slash = true;
    }
    if segments.is_empty() {
        return "/".to_owned();
    }
    let mut out = String::with_capacity(path.len());
    for seg in &segments {
        out.push('/');
        out.push_str(seg);
    }
    if trailing_slash {
        out.push('/');
    }
    out
}

/// Percent-encodes bytes that `http::Uri` rejects (spaces, non-ASCII UTF-8 and
/// unwise ASCII characters) and verifies the result parses as a valid URI.
fn encode_request_target(target: &str) -> Option<String> {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let needs_encoding = |b: u8| {
        b <= 0x20
            || b >= 0x7f
            || matches!(
                b,
                b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}'
            )
    };
    let encoded = if target.bytes().any(needs_encoding) {
        let mut out = String::with_capacity(target.len() + 16);
        for b in target.bytes() {
            if needs_encoding(b) {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0f) as usize] as char);
            } else {
                out.push(b as char);
            }
        }
        out
    } else {
        target.to_owned()
    };
    http::Uri::try_from(encoded.as_str()).ok()?;
    Some(encoded)
}

fn should_skip(path: &str, prefixes: &[String]) -> bool {
    prefixes
        .iter()
        .any(|prefix| !prefix.is_empty() && path.starts_with(prefix.as_str()))
}

fn is_html(response: &TestResponse) -> bool {
    match response.header(CONTENT_TYPE.as_str()) {
        None => true,
        Some(ct) => {
            let mime = ct.split(';').next().unwrap_or("").trim();
            mime.eq_ignore_ascii_case("text/html")
                || mime.eq_ignore_ascii_case("application/xhtml+xml")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origins(urls: &[&str]) -> Vec<Origin> {
        urls.iter().filter_map(|u| Origin::parse(u)).collect()
    }

    #[test]
    fn resolves_relative_and_root_relative_links_and_strips_fragments() {
        let own = origins(&["https://app.example"]);
        assert_eq!(
            resolve_href("/deals/42", "/contacts#top", &own).as_deref(),
            Some("/contacts")
        );
        assert_eq!(
            resolve_href("/deals/42", "edit", &own).as_deref(),
            Some("/deals/edit")
        );
        assert_eq!(
            resolve_href("/deals/42/", "notes", &own).as_deref(),
            Some("/deals/42/notes")
        );
        assert_eq!(
            resolve_href("/deals/42", "../contacts?page=2#list", &own).as_deref(),
            Some("/contacts?page=2")
        );
        assert_eq!(
            resolve_href("/deals/42?old=1", "?tab=notes#x", &own).as_deref(),
            Some("/deals/42?tab=notes")
        );
        assert_eq!(
            resolve_href("/deals/42", "./42/../99", &own).as_deref(),
            Some("/deals/99")
        );
        assert_eq!(
            resolve_href("/deals/42", "/search?q=a b", &own).as_deref(),
            Some("/search?q=a%20b")
        );
    }

    #[test]
    fn follows_same_origin_absolute_and_protocol_relative_links_only() {
        let own = origins(&["https://app.example", "http://localhost:3000"]);
        assert_eq!(
            resolve_href("/", "https://app.example/deals?a=1#h", &own).as_deref(),
            Some("/deals?a=1")
        );
        assert_eq!(
            resolve_href("/", "https://APP.EXAMPLE:443", &own).as_deref(),
            Some("/")
        );
        assert_eq!(
            resolve_href("/", "//app.example/pricing", &own).as_deref(),
            Some("/pricing")
        );
        assert_eq!(
            resolve_href("/", "http://localhost:3000/home", &own).as_deref(),
            Some("/home")
        );
        assert_eq!(
            resolve_href("/", "//localhost:3000/home", &own).as_deref(),
            Some("/home")
        );
        // Cross-origin: different host, scheme or port.
        assert_eq!(resolve_href("/", "https://other.example/deals", &own), None);
        assert_eq!(resolve_href("/", "http://app.example/deals", &own), None);
        assert_eq!(
            resolve_href("/", "https://app.example:8443/deals", &own),
            None
        );
        assert_eq!(resolve_href("/", "//other.example/deals", &own), None);
        assert_eq!(resolve_href("/", "//localhost/home", &own), None);
    }

    #[test]
    fn ignores_fragments_non_http_schemes_and_backslash_hosts() {
        let own = origins(&["https://app.example"]);
        for ignored in [
            "",
            "#",
            "#section",
            "mailto:hi@app.example",
            "MAILTO:hi@app.example",
            "tel:+15551234567",
            "javascript:void(0)",
            "data:text/html,hi",
            "ftp://app.example/file",
            r"\\evil.example/x",
            r"/\evil.example/x",
        ] {
            assert_eq!(resolve_href("/page", ignored, &own), None, "{ignored}");
        }
    }

    #[test]
    fn dot_segments_preserve_trailing_slashes_and_hidden_names() {
        assert_eq!(remove_dot_segments("/"), "/");
        assert_eq!(remove_dot_segments("/a/b/.."), "/a/");
        assert_eq!(remove_dot_segments("/a/b/."), "/a/b/");
        assert_eq!(remove_dot_segments("/a/b/c/./../../g"), "/a/g");
        assert_eq!(remove_dot_segments("/../../x"), "/x");
        assert_eq!(
            remove_dot_segments("/.well-known/health"),
            "/.well-known/health"
        );
    }
}
