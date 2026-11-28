// Count-up: a number the server wrote counts up from zero to it when it comes into view.
// The page holds the number as the server formatted it, so nothing changes for a reader
// with no script or who asks for less motion. While counting, what comes before and
// after the digits (a currency sign, a percent sign) stays, the digits are grouped as
// the element's locale does it, and the count ends on the server's own text. A number a
// region morphs in again keeps its value and does not count twice. A number with a rate
// (`data-rate`, per second) does not count up to anything: it counts on from the value
// written, at that rate, for as long as it is on the page, in the places it was written in.
import { attr, every, on } from "./dom.js";

const SELECTOR = "[data-slot=count-up][data-to]";
const calm = matchMedia("(prefers-reduced-motion: reduce)");
/** Numbers counted already, or waiting to come into view, and when the script first saw each. @type {WeakMap<Element, number>} */
const seen = new WeakMap();

/** @param {HTMLElement} el */
function count(el) {
  const to = Number(attr(el, "data-to"));
  const text = el.textContent ?? "";
  const parts = /^(\D*)(.*\d)(\D*)$/s.exec(text);
  if (!parts || !Number.isFinite(to)) return;
  const rate = Number(attr(el, "data-rate"));
  const places = attr(el, "data-places") ? Number(attr(el, "data-places")) : (attr(el, "data-to")?.split(".")[1] ?? "").length;
  let format;
  try {
    format = new Intl.NumberFormat(attr(el, "data-locale") || el.closest("[lang]")?.getAttribute("lang") || "en", {
      minimumFractionDigits: places,
      maximumFractionDigits: places,
      numberingSystem: "latn",
    });
  } catch {
    return;
  }
  if (rate) {
    // From the value written, at the rate, since the script saw it: what it shows is always the written
    // value plus the time that has passed, whatever the frames did.
    const from = /** @type {number} */ (seen.get(el));
    const tick = (/** @type {number} */ now) => {
      if (!el.isConnected) return;
      el.textContent = parts[1] + format.format(to + (rate * (now - from)) / 1000) + parts[3];
      setTimeout(() => requestAnimationFrame(tick), 100);
    };
    requestAnimationFrame(tick);
    return;
  }
  const start = performance.now();
  const step = (/** @type {number} */ now) => {
    const t = Math.min(1, (now - start) / 1200);
    if (t >= 1 || !el.isConnected || el.textContent !== shown) {
      if (el.isConnected && el.textContent === shown) el.textContent = text;
      return;
    }
    // Fast at first, settling into the value.
    el.textContent = shown = parts[1] + format.format(to * (1 - (1 - t) ** 3)) + parts[3];
    requestAnimationFrame(step);
  };
  let shown = (el.textContent = parts[1] + format.format(0) + parts[3]);
  requestAnimationFrame(step);
}

const view = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    if (!entry.isIntersecting) continue;
    view.unobserve(entry.target);
    count(/** @type {HTMLElement} */ (entry.target));
  }
});

function scan() {
  for (const el of every(SELECTOR)) {
    if (seen.has(el)) continue;
    seen.set(el, performance.now());
    if (!calm.matches) view.observe(el);
  }
}
scan();
on(document, "ui:swap", scan);
