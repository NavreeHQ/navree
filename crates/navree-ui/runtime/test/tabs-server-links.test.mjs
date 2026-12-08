// A tab without a client panel (no `aria-controls` target in the document) is a server link:
// clicking it lets navigation / link boosting proceed rather than blanking the active panel,
// and popstate defers to the page router rather than claiming the transition locally.
import { test } from "node:test";
import assert from "node:assert/strict";
import { install, settle } from "./fake-dom.mjs";

install({
  url: "https://app.test/records/1",
  cookie: "XSRF-TOKEN=tok",
  html: `<!doctype html><html data-build="b1"><head></head><body>
    <div id="tabs" data-ui-tabs="tab">
      <div role="tablist">
        <a id="tab-a" data-slot="tab" role="tab" aria-controls="panel-a" aria-selected="true" data-key="a" data-ui-noboost href="?tab=a">Overview</a>
        <a id="tab-b" data-slot="tab" role="tab" aria-controls="panel-b" aria-selected="false" data-key="b" data-ui-noboost href="?tab=b">Notes</a>
        <a id="tab-c" data-slot="tab" role="tab" aria-selected="false" data-key="c" href="?tab=c">Workflow</a>
      </div>
      <div id="panel-a" data-slot="tabs-panel" role="tabpanel" aria-labelledby="tab-a" data-active>Overview body</div>
      <div id="panel-b" data-slot="tabs-panel" role="tabpanel" aria-labelledby="tab-b" hidden>Notes body</div>
    </div>
  </body></html>`,
});

await import("../src/menus.js");
await settle();

test("clicking a tab with a local panel switches in-place and prevents default navigation", () => {
  const tabB = /** @type {any} */ (document.getElementById("tab-b"));
  const panelA = /** @type {any} */ (document.getElementById("panel-a"));
  const panelB = /** @type {any} */ (document.getElementById("panel-b"));
  const ev = new Event("click", { bubbles: true, cancelable: true });
  Object.defineProperty(ev, "button", { value: 0 });
  tabB.dispatchEvent(ev);
  assert.equal(ev.defaultPrevented, true);
  assert.equal(panelA.hasAttribute("hidden"), true);
  assert.equal(panelB.hasAttribute("hidden"), false);
  assert.equal(tabB.getAttribute("aria-selected"), "true");
});

test("clicking a server-rendered tab without a local panel does not prevent default or hide the current panel", () => {
  const tabC = /** @type {any} */ (document.getElementById("tab-c"));
  const panelB = /** @type {any} */ (document.getElementById("panel-b"));
  const ev = new Event("click", { bubbles: true, cancelable: true });
  Object.defineProperty(ev, "button", { value: 0 });
  tabC.dispatchEvent(ev);
  assert.equal(ev.defaultPrevented, false);
  assert.equal(panelB.hasAttribute("hidden"), false);
});

test("ui:popstate to a server-rendered tab does not claim the event locally", () => {
  history.replaceState(null, "", "https://app.test/records/1?tab=c");
  const pop = new Event("ui:popstate", { bubbles: true, cancelable: true });
  document.dispatchEvent(pop);
  assert.equal(pop.defaultPrevented, false);
});
