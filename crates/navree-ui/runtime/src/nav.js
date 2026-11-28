// Link boosting and regions: fetch a page, morph what changed, keep the shell
// alive. A failed fetch falls back to a real navigation.
import { E, active, all, attr, body, byId, clean, closest, cookies, emit, every, fetchHere, fresh, head, hidden, holds, make, on, one, ownModule, root, sameOrigin, set, setTitle, titleOf, unset, who } from "./dom.js";
import { morph, pieces } from "./morph.js";
import { adoptToasts, announce, noteWrite, sameUser } from "./ui.js";

const HEADER = { "x-navree-ui": "1" };
/** The header on every page the app's `View` answers. */
const PAGE = "x-navree-page";
/** The build a document is of, or null when its page loads no runtime to name one. @param {Document} [doc] */
export const built = (doc) => attr(root(doc), "data-build");
// `Sec-Purpose` can't be set from `fetch`, so a prefetch says so itself.
const PREFETCH = { ...HEADER, "x-navree-prefetch": "1" };
const PREFETCH_MS = 65;
// A page with `no-store` may stand in only as a head start on the click it was
// fetched for; one with `max-age` for that long, up to the most anything stands in.
const HEAD_START = 3000;
const MOST = 10000;

/** @type {Map<string, {at: number, epoch: number, cookies: string, page: Promise<Response>}>} */
const prefetched = new Map();
/** Moves on with every page or region fetched; `paged` is the number of the newest page fetched. */
let generation = 0, paged = 0;
/** Moves on with every page or region shown: one that waited for its styles shows only if no later one began. */
let shows = 0, pageShown = 0;
/** What a page's look hangs on, on `<html>`: the server writes them, and a swap brings them along. */
const LOOK = ["data-theme", "data-mode", "data-density"];
/** How long a swap waits for stylesheets it brings before it shows anyway. */
const STYLE_WAIT = 4000;
/** Moves on whenever the page is swapped for another, or is about to be. */
let swaps = 0;
/** How many times the page has been swapped: what was typed on one belongs to it. */
export const pageSwaps = () => swaps;
/** Moves on whenever what a page shows may have changed. */
let epoch = 0;
/** Writes on their way: what is fetched meanwhile may be from before them. */
let writing = 0;
const tabs = "BroadcastChannel" in window ? new BroadcastChannel("navree-ui") : null;

/** What was fetched before now may be from before a change: it isn't shown. A module that fetches on its own hears it as `ui:stale`. */
function drop() {
  epoch++;
  prefetched.clear();
  emit(new Event("ui:stale"));
}
if (tabs) tabs.onmessage = drop;
/**
 * Who the page was drawn for: noted as it loads and as each page is swapped in, never as it is left (by
 * then the next document's cookies are stored, and a person who signed out would be taken for who the page was for).
 */
let person = who();
// A page kept for the back button that comes back to another person (one signed out, another in) is
// theirs no more: it loads again, for whoever is signed in now.
on(window, "pageshow", (/** @type {PageTransitionEvent} */ e) => {
  if (!e.persisted) return;
  if (who() !== person) location.reload();
  else drop();
});

/** A write or a change of user: nothing fetched before it may be shown, in any tab. */
export function forget() {
  drop();
  tabs?.postMessage(0);
  // Another user's toasts, and the posts they offer, don't stay for this one.
  sameUser();
}

/**
 * Runs `write`, with no prefetch standing or started until it's over. A write takes the page's turn:
 * a navigation that began before it is overtaken, so its answer never replaces the write's.
 * @template T @param {() => Promise<T>} write
 */
export async function whileWriting(write) {
  generation++;
  writing++;
  noteWrite(true);
  forget();
  try {
    return await write();
  } finally {
    writing--;
    noteWrite(false);
    forget();
  }
}

/** The address of a page, for the map: absolute, with no fragment. @param {string} url */
function keyOf(url) {
  const key = new URL(url, location.href);
  key.hash = "";
  return key.href;
}

/** How long this answer may stand in for a fresh one, from when it was asked for. @param {Response} response */
function standsInFor(response) {
  const control = (response.headers.get("cache-control") || "").toLowerCase();
  if (control.includes("no-cache")) return 0;
  const age = /max-age=(\d+)/.exec(control);
  if (age && !control.includes("no-store")) return Math.min(Number(age[1]) * 1000, MOST);
  return HEAD_START;
}

/** The prefetched answer for `key`, if it is still true. @param {string} key */
async function standing(key) {
  const hit = prefetched.get(key);
  prefetched.delete(key);
  // A session or token cookie that changed means another user, whoever changed it.
  if (!hit || hit.cookies !== cookies()) return null;
  const response = await hit.page.catch(() => null);
  if (!response?.ok || response.redirected || hit.epoch !== epoch) return null;
  if (!(response.headers.get("content-type") || "").startsWith("text/html")) return null;
  return performance.now() - hit.at < standsInFor(response) ? response : null;
}

/** @param {string} url */
async function fetchPage(url) {
  return (await standing(keyOf(url))) || fetchHere(url, { headers: HEADER });
}

/** @param {string} url */
function prefetch(url) {
  const key = keyOf(url);
  if (writing || prefetched.has(key) || /** @type {any} */ (navigator).connection?.saveData) return;
  if (prefetched.size > 8) prefetched.clear();
  const page = fetchHere(url, { headers: PREFETCH, priority: "low" });
  page.catch(() => prefetched.delete(key));
  prefetched.set(key, { at: performance.now(), epoch, cookies: cookies(), page });
}

/** The stylesheets added to this page that are still loading, by URL. */
const pendingSheets = new Map();

/**
 * Adds the stylesheets and the toolkit's modules of `doc` that this page lacks. A
 * script from `DOMParser` never runs, so a module gets a new element; no other
 * script loads, whatever the page's head says. Resolves when the stylesheets it
 * needs have loaded or failed, those it added and those an earlier show added
 * that are still loading, or after `STYLE_WAIT`: a page that changes theme
 * shows only once its theme is there, so it never paints in the wrong one.
 * @param {Document} doc
 * @returns {Promise<unknown> | null}
 */
function mergeHead(doc) {
  /** @type {Promise<unknown>[]} */
  const loading = [];
  for (const el of head(doc).querySelectorAll("link[rel=stylesheet],script[src]")) {
    const name = el.nodeName === "LINK" ? "href" : "src";
    const url = attr(el, name) || "";
    if (head().querySelector(`[${name}="${CSS.escape(url)}"]`)) {
      const pending = pendingSheets.get(url);
      if (pending) loading.push(pending);
      continue;
    }
    if (el.nodeName === "LINK") {
      const done = new Promise((settle) => {
        on(el, "load", settle, { once: true });
        on(el, "error", settle, { once: true });
      });
      pendingSheets.set(url, done);
      done.then(() => pendingSheets.get(url) === done && pendingSheets.delete(url));
      loading.push(done);
      head().append(el);
    } else if (attr(el, "type") === "module" && ownModule(url)) {
      const script = /** @type {HTMLScriptElement} */ (make("script"));
      script.type = "module";
      script.src = url;
      head().append(script);
    }
  }
  return loading.length ? Promise.race([Promise.all(loading), new Promise((done) => setTimeout(done, STYLE_WAIT))]) : null;
}

/**
 * Takes the look of `doc` onto this page: the theme, mode and density on `<html>`,
 * and the `color-scheme` meta. Only those: nothing else of the new root is copied.
 * @param {Document} doc
 */
function takeLook(doc) {
  const to = root(doc), from = root();
  for (const name of LOOK) {
    const value = attr(to, name);
    if (value === null) unset(from, name);
    else if (attr(from, name) !== value) set(from, name, value);
  }
  const scheme = head(doc).querySelector("meta[name=color-scheme]");
  const mine = head().querySelector("meta[name=color-scheme]");
  if (scheme && mine) set(mine, "content", attr(scheme, "content") || "");
}

/**
 * The theme stylesheets `doc` names. Read before `mergeHead`, which moves the new
 * ones out of `doc` into this page.
 * @param {Document} doc
 */
const sheetsOf = (doc) => new Set([...head(doc).querySelectorAll("link[data-ui-theme]")].map((link) => attr(link, "href")));

/**
 * Takes out the theme stylesheets the new page doesn't name, once it shows: a
 * theme left behind matches nothing, but would stay loaded for good.
 * @param {Set<string | null>} wanted
 */
function dropSheets(wanted) {
  for (const link of head().querySelectorAll("link[data-ui-theme]")) if (!wanted.has(attr(link, "href"))) link.remove();
}

/**
 * Shows a fetched HTML response in this page.
 * @param {Response} response
 * @param {{region?: string, push?: boolean, url?: string, keep?: boolean, since?: number, post?: boolean}} [how] `keep`: the same
 * page again, so what was typed stays. `since`: the epoch the fetch began in. `post`: the answer is to a form that was
 * posted and not redirected: an answer of another build, or of none because its page loads no runtime, is shown here and
 * the address stays as it is, the form's, where it would otherwise load the address of the post, which answers a GET with a 405.
 * @returns {Promise<true | undefined>} true when the answer was late, and nothing of it was shown
 */
export async function showPage(response, how = {}) {
  const url = how.url || response.url;
  const id = how.region;
  const ticket = ++shows;
  if (!id) pageShown = ticket;
  const turn = id ? next(shown, id) : 0;
  // A page or region that began while this one's body was on its way is the newer: the address, the page and the
  // title are its to make, and this one leaves them. A toast it brought is still shown. A region is overtaken only
  // by a page or by another show of itself: two tables sorted at once each show their own answer.
  const newer = () => (id ? pageShown > ticket || shown.get(id) !== turn : ticket !== shows);
  // Something was written, here or in another tab, since the fetch began (`since`): the answer may be from
  // before it. It is not shown, and the caller fetches again.
  const late = () => how.since !== undefined && how.since !== epoch;
  // A page of this app says so in a header, which no file the app serves as it is can carry.
  const ours = response.headers.has(PAGE);
  const doc = new DOMParser().parseFromString(await response.text(), "text/html");
  const cleanDoc = fresh(doc) || response.headers.has("x-navree-fresh");
  if (newer()) {
    clean(body(doc));
    if (ours && cleanDoc === fresh()) adoptToasts(doc);
    return;
  }
  if (late()) return true;
  // Anything else, a page from another build, or one without the runtime, loads for real.
  // A swap between a fresh and a plain page, and a fresh answer to a region of a plain page, load in full.
  // The answer to a post of another build is shown, not loaded again, and the address stays the form's: the address of
  // the post answers a GET with a 405. One of this build is the page the post moved to, as before: only it pushes.
  const sameBuild = built(doc) === built();
  if (!ours || (!sameBuild && !how.post) || (cleanDoc !== fresh() && (!id || cleanDoc))) {
    location.assign(url);
    return;
  }
  clean(body(doc));
  // A toast the last request left joins the standing toaster; the page's own is never morphed.
  adoptToasts(doc);
  // The styles it brings first: a page or region shows only in its own theme.
  const sheets = sheetsOf(doc);
  const styles = mergeHead(doc);
  if (styles) await styles;
  if (newer()) return;
  if (late()) return true;
  // The address is the page's once it is sure to show: one dropped as overtaken leaves no entry behind.
  const push = how.push !== false;
  if (sameBuild && push && url !== location.href) history.pushState(null, "", url);
  if (id) {
    const from = byId(id), to = byId(id, doc);
    if (from && to) {
      takeLook(doc);
      morph(from, to);
      dropSheets(sheets);
      setTitle(titleOf(doc));
      return;
    }
  }
  swaps++;
  takeLook(doc);
  morph(body(), body(doc), { reset: !id && !how.keep });
  // The page is drawn for whoever is signed in now.
  person = who();
  // The title changes with what it names, never ahead of it.
  setTitle(titleOf(doc));
  dropSheets(sheets);
  // The same page again is no navigation: the reader stays where they were, focus and scroll.
  const stay = how.keep && active() !== body() && holds(body(), active());
  if (!stay) {
    if (push) scrollTo(0, 0);
    /** @type {HTMLElement | null} */ (one("main"))?.focus({ preventScroll: true });
  }
  announce(titleOf(doc));
  whenQuiet();
}

/** A table whose fetch failed keeps its rows and says so. @param {Element} table @param {string} url @param {number} status */
function tableFailed(table, url, status) {
  // What was done here ahead of the answer is undone: the table shows what the URL says.
  table.dispatchEvent(new CustomEvent("ui:failed", { bubbles: true }));
  const alert = table.querySelector("[data-slot=table-alert]");
  if (!alert) return;
  let words = {};
  try {
    words = JSON.parse(table.getAttribute("data-l") || "{}");
  } catch {}
  const text = alert.querySelector("[data-slot=alert-text]");
  if (text) text.textContent = (status === 401 || status === 403 ? /** @type {any} */ (words).lost : /** @type {any} */ (words).failed) || "";
  alert.querySelector("[data-ui-retry]")?.setAttribute("href", url);
  alert.removeAttribute("hidden");
}

/**
 * Marks a table busy, within the frame of the request. A table that already shows the
 * answer, sorted here, isn't busy: the request only confirms it.
 * @param {Element | null} table @param {boolean} on
 */
function tablePending(table, on) {
  if (on && table?.hasAttribute("data-ui-confirm")) return;
  table?.toggleAttribute("data-pending", on);
  if (on) table?.setAttribute("aria-busy", "true");
  else table?.removeAttribute("aria-busy");
}

/** The fetches that show the page as loading, each as its `stale` test: it shows so while one is still current. @type {Set<() => boolean>} */
const loads = new Set();

/**
 * Goes to `url` like a boosted link. An answer that was on its way while something was written is fetched
 * again, twice at most (`tried`). A page that is written to as often as it is asked for then loads for real,
 * which shows what is there now and nothing from before a write; a region then draws what came, as its refresh
 * does, so what else is on the page (a form's answer, what was typed) stays.
 * @param {string} url @param {{region?: string, push?: boolean}} [how] @param {number} [tried]
 */
export async function go(url, how = {}, tried = 0) {
  // Leaving the site is said by name: `leave`.
  if (!sameOrigin(url)) return;
  const id = how.region;
  const mine = ++generation;
  if (!id) {
    paged = mine;
    swaps++;
  }
  // A fetch of the region that began before this is out of date. So is a page's, whatever it was for, but a fetch
  // of another region is not: a sort of one table overtaken by a sort of another still shows, and ends.
  const turn = id ? newest(id) : 0;
  const stale = () => (id ? paged > mine || regions.get(id) !== turn : mine !== generation);
  const html = root();
  const region = id ? byId(id) : null;
  const table = region?.hasAttribute("data-ui-table") ? region : null;
  // A table sorted here already shows the answer: the request only confirms it.
  if (!table?.hasAttribute("data-ui-confirm")) {
    loads.add(stale);
    html.setAttribute("data-ui-loading", "");
  }
  tablePending(table, true);
  // As a region's refresh: an answer fetched before a write, a sign-out or another tab's change is from
  // before it, and is fetched again (a write began here overtakes this outright: see `whileWriting`).
  const since = epoch, more = tried < 2;
  // Asked again twice already, a page loads for real instead; a region takes the answer as it came.
  const late = more || !id;
  const again = () => (more ? go(url, how, tried + 1) : location.assign(url));
  try {
    const response = await fetchPage(url);
    if (stale()) return;
    if (late && epoch !== since) return again();
    if (table && !response.ok) {
      tableFailed(table, url, response.status);
      return;
    }
    if (!(response.headers.get("content-type") || "").startsWith("text/html")) {
      location.assign(url);
      return;
    }
    if ((await showPage(response, { ...how, url: response.url || url, since: late ? since : undefined })) && !stale()) return again();
  } catch {
    if (stale()) return;
    if (table) tableFailed(table, url, 0);
    else location.assign(url);
  } finally {
    loads.delete(stale);
    for (const load of loads) if (load()) loads.delete(load);
    if (!loads.size) html.removeAttribute("data-ui-loading");
    // The table's own newest fetch is over: it is no longer busy, whatever else is on its way.
    if (regions.get(id) === turn) tablePending(table, false);
  }
}

/** Goes to another site, for real: only to a web address, and with nothing of the runtime's. @param {string} href */
export function leave(href) {
  const url = new URL(href, location.href);
  if (url.protocol === "https:" || url.protocol === "http:") location.assign(url.href);
}

/** Changes the address bar. @param {string} href @param {string} mode */
export function setUrl(href, mode) {
  if (!sameOrigin(href)) return;
  if (mode === "replace") history.replaceState(null, "", href);
  else history.pushState(null, "", href);
}

/** The newest fetch of each region: an older answer is dropped. @type {Map<string | undefined, number>} */
const regions = new Map();
/** The newest show of each region. @type {Map<string | undefined, number>} */
const shown = new Map();

/** Numbers the next of `id`'s turns in `turns`: every older one is out of date. @param {Map<string | undefined, number>} turns @param {string} id */
function next(turns, id) {
  const n = (turns.get(id) || 0) + 1;
  turns.set(id, n);
  return n;
}

/** Starts a fetch of region `id`, and numbers it. @param {string} id */
const newest = (id) => next(regions, id);

/** Statuses of a door that stays shut: a poll stops knocking on it. */
const SHUT = [401, 403, 404, 410];

/**
 * What went wrong with a region lately: how many fetches in a row, when it may be asked again
 * (a poll waits until then), and the status last said aloud.
 * @type {WeakMap<Element, {n: number, until: number, said: number}>}
 */
const trouble = new WeakMap();

/**
 * The request of a region's fetch: the runtime's, and the region and the page it is on, so a
 * refusal can say where to sign in and come back to.
 * @param {string} id
 */
// A header holds bytes 0x21 to 0x7E, and a browser refuses anything past Latin-1: an id written in
// Gurmukhi or Devanagari is sent percent-encoded, `%` and all. The address is encoded already.
const asking = (id) => ({ ...HEADER, "x-navree-region": encodeURIComponent(id), "x-navree-from": location.pathname + location.search });

/**
 * A fetch of a region ended in `status` (0: nothing answered). A shut door stops its poll. Any
 * other failure makes the poll wait, twice as long each time up to five minutes, or as long as
 * `Retry-After` says, up to an hour.
 * @param {Element} el @param {number} status @param {string | null} [retry]
 */
function troubled(el, status, retry) {
  if (SHUT.includes(status)) {
    clearInterval(/** @type {any} */ (el).uiPoll);
    /** @type {any} */ (el).uiPoll = 0;
    el.removeAttribute("data-ui-poll");
    return;
  }
  const mine = trouble.get(el) || { n: 0, until: 0, said: -1 };
  const asked = Number(retry);
  mine.until = Date.now() + (asked >= 1 ? Math.min(asked, 3600) * 1000 : Math.min((Number(el.getAttribute("data-ui-poll")) || 5000) * 2 ** ++mine.n, 300000));
  trouble.set(el, mine);
}

/** Whether `status` is news for `el`: the same answer to the next poll says nothing new. @param {Element} el @param {number} status */
function news(el, status) {
  const mine = trouble.get(el) || { n: 0, until: 0, said: -1 };
  trouble.set(el, mine);
  const fresh = mine.said !== status;
  mine.said = status;
  return fresh;
}

/** How long a region's fetch may take, its answer's body included, before the page gives up on it. */
const FETCH_LIMIT = 15000;

/** A signal that ends a fetch that takes too long. */
const withinLimit = () => (typeof AbortSignal.timeout === "function" ? AbortSignal.timeout(FETCH_LIMIT) : undefined);

/**
 * Whether a region can use this answer. A redirect means the place moved, as when
 * a session ends and the answer is the login page: the user goes there, and its
 * form doesn't land inside the region. Only HTML is markup.
 * @param {Response} response
 */
function takes(response) {
  if (response.redirected) {
    if (sameOrigin(response.url)) location.assign(response.url);
    return false;
  }
  // A state the server drew for this region (a 403, a 404, a 500) is shown where the region was.
  return (response.ok || response.headers.has("x-navree-state")) && (response.headers.get("content-type") || "").startsWith("text/html");
}

/** How many rows a feed keeps: its own limit, or 200 when it has none that makes sense. @param {Element} el */
function keeps(el) {
  const n = Number(el.getAttribute("data-ui-feed-max"));
  return Number.isFinite(n) && n >= 1 ? Math.min(Math.floor(n), 5000) : 200;
}

/** Drops the oldest rows past `most`, but never the one the reader is in. @param {Element} into @param {number} most */
function trim(into, most) {
  const keep = active();
  for (let row = into.lastElementChild; row && into.childElementCount > most; ) {
    const before = row.previousElementSibling;
    if (!(keep && row.contains(keep))) row.remove();
    row = before;
  }
}

/** Writes how many rows are left out into the notice over a feed, and shows it only when there are some. @param {Element} el @param {Element} into */
function notice(el, into) {
  const box = all(el, "[data-slot=hidden-notice]")[0];
  const text = box && all(box, "[data-slot=hidden-notice-text]")[0];
  if (!box || !text) return;
  const n = all(into, "[data-filtered]").length;
  const words = (n === 1 && text.getAttribute("data-ui-one")) || text.getAttribute("data-ui-many") || "";
  if (words) text.textContent = words.replace("{n}", String(n));
  box.toggleAttribute("hidden", n === 0 || box.hasAttribute("data-dismissed"));
}

/** What a feed has to say, and has not said yet: one announcement once rows stop coming. @type {WeakMap<Element, {n: number, soon: number, late: number}>} */
const saying = new WeakMap();

/** Says that `n` rows came, once they have stopped coming (or five seconds have passed). @param {Element} el @param {number} n */
function say(el, n) {
  if (!n || !(el.getAttribute("data-ui-feed-say") || el.getAttribute("data-ui-feed-say-one"))) return;
  const mine = saying.get(el) || { n: 0, soon: 0, late: 0 };
  saying.set(el, mine);
  mine.n += n;
  const flush = () => {
    clearTimeout(mine.soon);
    clearTimeout(mine.late);
    mine.soon = mine.late = 0;
    const total = mine.n;
    mine.n = 0;
    const words = (total === 1 && el.getAttribute("data-ui-feed-say-one")) || el.getAttribute("data-ui-feed-say");
    if (total && words) announce(words.replace("{n}", String(total)));
  };
  clearTimeout(mine.soon);
  mine.soon = /** @type {any} */ (setTimeout(flush, 1000));
  if (!mine.late) mine.late = /** @type {any} */ (setTimeout(flush, 5000));
}

/**
 * A feed region asks for what is newer than its cursor and adds it at the start
 * of its container. The rows are the server's own markup, as in an `append` op.
 * Only elements are added, and one whose id the page already has is not added,
 * whatever the cursor said; ids inside a drawing, which every copy of it shares,
 * don't count. A fetch that takes longer than the limit is given up on. An answer that is no longer
 * `current` (`refresh` says when), or for a source the region has since left (the reader changed the
 * period), is dropped, and the cursor stays where it was.
 * @param {Element} el @param {string} src @param {() => boolean} current
 */
async function feed(el, src, current) {
  const into = byId(el.getAttribute("data-ui-feed") || "");
  if (!into || !el.contains(into)) return;
  const url = new URL(src, location.href);
  url.searchParams.set("after", el.getAttribute("data-ui-after") || "0");
  const stale = () => !current() || el.getAttribute("data-ui-src") !== src;
  const response = await fetchHere(url, { headers: asking(el.id), signal: withinLimit() });
  // Before anything is done for it, a redirect too: a newer fetch may have been answered since.
  if (stale()) return;
  // A fresh answer is never drawn into a plain page. The rows carry no document, so the header says it.
  if (response.headers.has("x-navree-fresh") && !fresh()) {
    failed(el, 403);
    return;
  }
  const taken = takes(response);
  // An error is not rows: it is not added to the feed, and a door that is shut stops the poll.
  if (!taken || response.headers.has("x-navree-state")) {
    if (!response.redirected) {
      troubled(el, response.status, response.headers.get("retry-after"));
      failed(el, response.status);
    }
    return;
  }
  trouble.delete(el);
  const html = await response.text();
  if (stale()) return;
  const cursor = response.headers.get("x-ui-cursor");
  if (cursor) el.setAttribute("data-ui-after", cursor);
  if (html.trim()) {
    const have = new Set();
    for (const row of into.children) if (row.id) have.add(row.id);
    /** @type {Element[]} */
    const fresh = [];
    for (const row of pieces(html).children) {
      // A row may not bring an id the page already answers to, anywhere in it: a lookup by it would find the row.
      if (row.id) {
        if (have.has(row.id) || byId(row.id)) continue;
        have.add(row.id);
      }
      // Ids inside a drawing name its parts, and every copy of the drawing has the same ones
      // (a flag's artwork): a lookup by one finds the same parts, so those don't count.
      const inside = [...all(row, "[id]")].filter((el) => !closest(el, "svg *"));
      if (inside.some((el) => byId(el.id) || have.has(el.id))) continue;
      for (const el of inside) have.add(el.id);
      fresh.push(row);
    }
    if (fresh.length) {
      into.prepend(...fresh);
      byId(el.getAttribute("data-ui-feed-empty") || "")?.remove();
      // A feed that runs for days keeps its newest rows only.
      trim(into, keeps(el));
      notice(el, into);
      say(el, fresh.filter((row) => !row.hasAttribute("data-filtered")).length);
      // What came in the rows starts, and what went with the rows dropped ends.
      emit(new Event("ui:swap"));
    }
  }
}

/**
 * Where a region fetches from, or null. A region with no source (the server leaves `data-ui-src` out for an
 * address it refuses, or writes `#`) has nowhere to fetch from: it is never read as this page.
 * @param {Element | null} el
 */
const sourceOf = (el) => {
  const src = el && attr(el, "data-ui-src");
  return src && src !== "#" ? src : null;
};

/**
 * Refetches a region. `polled`: the poll asked, which says nothing it has said before. An answer fetched
 * while something was written is fetched again, twice at most (`tried`), then drawn.
 * @param {string} id @param {boolean} [polled] @param {number} [tried]
 */
export async function refresh(id, polled = false, tried = 0) {
  const el = byId(id);
  const src = sourceOf(el);
  if (!el || !src) return;
  // A lazy list fetches what changed since its revision, not its first page again.
  if (el.hasAttribute("data-ui-lazy-list")) {
    const detail = /** @type {{done?: Promise<unknown>}} */ ({});
    el.dispatchEvent(new CustomEvent("ui:refresh", { bubbles: true, detail }));
    return detail.done;
  }
  const mine = newest(id);
  const since = epoch;
  // The page it was asked from: another page's region of the same id (the morph keeps the element) is not its to draw.
  const page = swaps;
  el.removeAttribute("data-ui-failed");
  const table = el.hasAttribute("data-ui-table") ? el : null;
  // Whether a newer fetch of the region began, or the user moved on while this was on its way: it answers a state
  // that's gone. Asked after the headers and again after the body, which a newer fetch can overtake.
  const newer = () => regions.get(id) !== mine || !!(table && (el.getAttribute("data-ui-src") !== src || el.hasAttribute("data-pending")));
  // So does an answer asked from a page that has been drawn again since, or left.
  const old = () => newer() || swaps !== page;
  // Whether something was written since this fetch began, here or in another tab, or the page was shown again from
  // the back-forward cache: the answer may be from before the write, and drawn after the page was drawn again for
  // it, it would put back what the write changed. Asked wherever `old` is.
  const late = () => tried < 2 && epoch !== since;
  // An answer that is old or late is not drawn. A late one is asked for again, also when the write's reply has drawn
  // the page again meanwhile, unless a newer fetch is on its way to draw the region: polled or not, a region is left
  // showing what came after the last write, never before it.
  const again = () => (newer() || !late() ? undefined : refresh(id, polled, tried + 1));
  try {
    if (el.hasAttribute("data-ui-feed")) {
      await feed(el, src, () => !old() && !late());
      return late() ? again() : undefined;
    }
    const response = await fetchHere(src, { headers: asking(id), signal: withinLimit() });
    if (old() || late()) return again();
    if (table && !response.ok) {
      troubled(table, response.status, response.headers.get("retry-after"));
      tableFailed(table, src, response.status);
      return;
    }
    // An answer that is no page of this app (a file served as it is, a proxy's page) is not drawn.
    if (!takes(response) || !response.headers.has(PAGE)) {
      if (!response.redirected) {
        troubled(el, response.status, response.headers.get("retry-after"));
        failed(el, response.status);
      }
      return;
    }
    const text = await response.text();
    const doc = new DOMParser().parseFromString(text, "text/html");
    if (old() || late()) return again();
    const build = built(doc);
    if (build && build !== built()) {
      location.reload();
      return;
    }
    // A fresh page's answer is never drawn into a plain page's region.
    if (fresh(doc) && !fresh()) {
      failed(el, 403);
      return;
    }
    clean(body(doc));
    // A part the answer brings that this page has none of yet needs its module's styles and script: they come first.
    const styles = mergeHead(doc);
    if (styles) await styles;
    if (old() || late()) return again();
    let to = byId(id, doc);
    if (!to) {
      // A page with the runtime that lacks the region is somewhere else, not a fragment. So is a whole page that
      // answers a table without it (a sign-in page a proxy serves at the table's own address). An answer the server
      // marks as the region's fragment is one, whatever it loads: a lazy tab inside it needs the runtime too.
      const fragment = response.headers.has("x-navree-fragment");
      if (!fragment && (build || (table && /^\s*<(!doctype|html)/i.test(text)))) {
        if (sameOrigin(response.url)) location.assign(response.url);
        return;
      }
      to = /** @type {HTMLElement} */ (el.cloneNode(false));
      to.append(...body(doc).childNodes);
      // What the region says when a fetch gets no answer stays, whatever the fragment holds.
      for (const kept of all(el, ":scope > [data-slot=region-failed]")) to.append(kept.cloneNode(true));
      // The page has its post form already: a second one would only share its name.
      if (byId("ui-post")) for (const form of all(to, "#ui-post")) form.remove();
    }
    to.removeAttribute("data-ui-lazy");
    to.removeAttribute("aria-busy");
    const state = Number(response.headers.get("x-navree-state"));
    if (state) {
      troubled(el, state, response.headers.get("retry-after"));
      // A door that stays shut is not knocked on again.
      if (SHUT.includes(state)) to.removeAttribute("data-ui-poll");
    } else trouble.delete(el);
    morph(el, to);
    // Said once: a poll that gets the same answer again says nothing new.
    if (state && (news(el, state) || !polled)) announce(all(el, "[data-slot=state-title]")[0]?.textContent || "");
  } catch (error) {
    if (regions.get(id) !== mine || swaps !== page) return;
    troubled(el, 0);
    if (table) tableFailed(table, src, 0);
    // Nothing answered (the connection failed), or the answer took too long: only the first is being offline.
    else failed(el, /** @type {any} */ (error)?.name === "TimeoutError" ? "timeout" : 0);
  }
}

/** Says a region could not be fetched, to whatever draws that region. @param {Element} el @param {number | string} status */
function failed(el, status) {
  // A lazy region is asked for once; with Retry it can be asked again, but a later swap doesn't.
  // The mark stays for whatever draws the failure and wasn't there yet to hear the event.
  el.removeAttribute("data-ui-lazy");
  // Nothing more is on its way: a region that says it failed is not one to wait for.
  el.removeAttribute("aria-busy");
  el.setAttribute("data-ui-failed", String(status));
  el.dispatchEvent(new CustomEvent("ui:region-error", { bubbles: true, detail: { status } }));
}

/** Starts lazy and polling regions, on load and after each swap. */
export function startRegions() {
  for (const el of every("[data-ui-lazy]")) refresh(el.id);
  for (const el of every("[data-ui-poll]")) {
    // A region with no source has nothing to ask.
    if (/** @type {any} */ (el).uiPoll || !sourceOf(el)) continue;
    // Once a second at the most, whatever the page asks.
    const ms = Math.max(1000, Number(el.getAttribute("data-ui-poll")) || 5000);
    /** @type {any} */ (el).uiPoll = setInterval(() => {
      if (!el.isConnected) clearInterval(/** @type {any} */ (el).uiPoll);
      else if (!hidden() && (trouble.get(el)?.until || 0) < Date.now()) refresh(el.id, true);
    }, ms);
  }
}

/** @param {EventTarget | null} target */
function linkOf(target) {
  // A link in stored content is followed too: boosted, it goes where the browser would.
  const a = /** @type {HTMLAnchorElement | null} */ (target instanceof Element ? E.closest.call(target, "a[href]") : null);
  if (!a || a.origin !== location.origin || a.target || a.hasAttribute("download") || a.hasAttribute("data-ui-noboost")) return null;
  if (!body().hasAttribute("data-ui-boost")) return null;
  // A link to a place on this page is the browser's.
  if (a.pathname === location.pathname && a.search === location.search && a.hash) return null;
  return a;
}

/**
 * The link to fetch ahead of a click. A GET can change state (a sign-out written
 * as a link, a delete), and a fetch ahead costs bytes, so nothing is fetched unless the
 * page asks: a link marked `data-ui-prefetch`, or a region's own link (a table's sort
 * and page links) in a region marked so.
 * @param {EventTarget | null} target
 */
function safeLinkOf(target) {
  const a = linkOf(target);
  return a && (a.hasAttribute("data-ui-prefetch") || (a.hasAttribute("data-ui-in-region") && a.closest("[data-ui-region][data-ui-prefetch]"))) ? a : null;
}

/** How many links a page may have fetched as soon as it is quiet. */
const EAGER_MOST = 4;

/**
 * Fetches ahead the links marked `data-ui-prefetch="eager"`, as soon as the page is
 * quiet, with no hover. Only a link the page marks this way, at most four per page, never
 * while a write is on its way or the connection is slow or saving data. It pays most for a
 * page that is the same for every user and says so with `max-age`: a `no-store` answer
 * stands in for only a few seconds.
 */
function eager() {
  const connection = /** @type {any} */ (navigator).connection;
  if (/(^|-)2g$/.test(connection?.effectiveType || "")) return;
  let left = EAGER_MOST;
  for (const a of every("a[data-ui-prefetch=eager]")) {
    const link = safeLinkOf(a);
    if (!link) continue;
    prefetch(link.href);
    if (--left === 0) break;
  }
}

/** Runs `eager` once the page has nothing better to do. */
function whenQuiet() {
  if (!one("a[data-ui-prefetch=eager]")) return;
  if ("requestIdleCallback" in window) requestIdleCallback(eager, { timeout: 2000 });
  else setTimeout(eager, 500);
}

let intent = 0;
/** @param {Event} e */
function onIntent(e) {
  const a = safeLinkOf(e.target);
  if (!a) return;
  clearTimeout(intent);
  intent = setTimeout(() => prefetch(a.href), PREFETCH_MS);
}

/** Wires up links. */
export function startNav() {
  whenQuiet();
  on(document, "click", (e) => {
    if (e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    const a = linkOf(e.target);
    if (!a) return;
    e.preventDefault();
    // The press focused the link: its intent is spent, not a reason to fetch again.
    clearTimeout(intent);
    const region = closest(a, "[data-ui-region]");
    go(a.href, region && a.hasAttribute("data-ui-in-region") ? { region: region.id } : {}).then(startRegions);
  });
  on(document, "mouseover", onIntent, { passive: true });
  on(document, "focusin", onIntent, { passive: true });
  on(document, "touchstart", (e) => {
    const a = safeLinkOf(e.target);
    if (a) prefetch(a.href);
  }, { passive: true });
  // A component that wants its region fetched again (a tab shown for the first time).
  on(document, "ui:refresh", (e) => {
    const region = closest(e.target, "[data-ui-region]");
    if (!region?.id) return;
    const done = refresh(region.id);
    // A module that wants to know when the fetch is over gives a `detail` for it.
    const detail = /** @type {CustomEvent} */ (e).detail;
    if (detail && typeof detail === "object") detail.done = done;
  });
  on(document, "click", (e) => {
    const button = closest(e.target, "[data-ui-refresh]");
    const region = button && closest(button, "[data-ui-region]");
    if (region) refresh(region.id);
  });
  on(window, "popstate", () => {
    // A component may claim an entry it made itself (tabs): it says so by cancelling this.
    if (!emit(new CustomEvent("ui:popstate", { cancelable: true }))) return;
    // Back within a table's own states changes the table, not the page.
    const table = one("[data-ui-table]");
    const same = table && new URL(table.getAttribute("data-ui-src") || "", location.href).pathname === location.pathname;
    go(location.href, same ? { push: false, region: table.id } : { push: false }).then(startRegions);
  });
}
