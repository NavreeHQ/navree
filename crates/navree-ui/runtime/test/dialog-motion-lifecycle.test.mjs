// Dialog lifecycle and directional popup placement:
// 1) `[commandfor]` opens/closes `<dialog>` modally via `showModal()`/`close()` when native invoker commands are absent.
// 2) A full-page morph (`reset: true`, as after a redirect) closes an open `<dialog>`, whereas a region morph (`reset: false`) keeps it open.
// 3) Placed popovers carry `data-open-side` matching the side they opened on (including after flipping).
import fs from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { fire, install } from "./fake-dom.mjs";

const page = install({
  url: "https://app.test/deals/42",
  html: `<!doctype html><html><body>
    <main id="main">
      <button id="open-btn" type="button" command="show-modal" commandfor="edit-deal">Edit</button>
      <dialog id="edit-deal" data-slot="sheet" data-side="right">
        <button id="close-btn" type="button" command="close" commandfor="edit-deal">Cancel</button>
      </dialog>
      <button id="menu-btn" type="button" popovertarget="menu">Options</button>
      <div id="menu" popover="auto" data-ui-place data-side="bottom"></div>
    </main>
  </body></html>`,
});
Object.assign(globalThis, { innerWidth: 1280, innerHeight: 800, visualViewport: undefined });
/** @type {any} */ (globalThis).getComputedStyle = () => ({ direction: "ltr", position: "static", maxHeight: "none" });

await import("../src/overlay.js");
const { morph } = await import("../src/morph.js");

const $ = (/** @type {string} */ id) => /** @type {any} */ (document.getElementById(id));

function server(/** @type {string} */ html) {
  const box = document.createElement("div");
  box.innerHTML = html;
  return /** @type {any} */ (box.firstElementChild);
}

test("commandfor fallback opens a sheet modally via showModal and closes it via close", () => {
  const dlg = $("edit-deal");
  let shownModally = 0;
  let closed = 0;
  const origShow = dlg.showModal.bind(dlg);
  const origClose = dlg.close.bind(dlg);
  dlg.showModal = () => { shownModally++; origShow(); };
  dlg.close = () => { closed++; origClose(); };

  assert.equal(dlg.open, false);
  $("open-btn").click();
  assert.equal(shownModally, 1);
  assert.equal(dlg.open, true);

  $("close-btn").click();
  assert.equal(closed, 1);
  assert.equal(dlg.open, false);
  assert.deepEqual(page.errors, []);
});

test("morph closes an open dialog on full navigation reset but keeps it open on region refresh", () => {
  const dlg = $("edit-deal");
  let closeCalls = 0;
  const origClose = dlg.close.bind(dlg);
  dlg.close = () => { closeCalls++; origClose(); };

  dlg.showModal();
  assert.equal(dlg.open, true);

  const nextClosed = `<main id="main">
    <button id="open-btn" type="button" command="show-modal" commandfor="edit-deal">Edit</button>
    <dialog id="edit-deal" data-slot="sheet" data-side="right">
      <button id="close-btn" type="button" command="close" commandfor="edit-deal">Cancel</button>
    </dialog>
  </main>`;

  // Region morph (reset: false) preserves open dialog state.
  morph($("main"), server(nextClosed));
  assert.equal(dlg.open, true, "region refresh must not snap an open drawer shut");
  assert.equal(closeCalls, 0);

  // Full navigation / redirect morph (reset: true) closes the open dialog cleanly.
  morph($("main"), server(nextClosed), { reset: true });
  assert.equal(dlg.open, false, "navigation reset must close an open drawer");
  assert.equal(closeCalls, 1);
});

test("overlay placement stamps data-open-side for both bottom and flipped top popovers", () => {
  const main = $("main");
  main.innerHTML = `
    <button id="menu-btn" type="button" popovertarget="menu">Options</button>
    <div id="menu" popover="auto" data-ui-place data-side="bottom"></div>`;
  const menu = $("menu");
  Object.defineProperty(menu, "offsetWidth", { get: () => 180 });
  Object.defineProperty(menu, "offsetHeight", { get: () => 120 });

  $("menu-btn").getBoundingClientRect = () => ({ top: 100, bottom: 128, left: 200, right: 300, width: 100, height: 28 });
  fire(menu, "toggle", { newState: "open" });
  assert.equal(menu.getAttribute("data-open-side"), "bottom");
  fire(menu, "toggle", { newState: "closed" });

  // Near bottom of 800px viewport: bottom lacks room for 120px, so it flips above.
  $("menu-btn").getBoundingClientRect = () => ({ top: 740, bottom: 768, left: 200, right: 300, width: 100, height: 28 });
  fire(menu, "toggle", { newState: "open" });
  assert.equal(menu.getAttribute("data-open-side"), "top");
  fire(menu, "toggle", { newState: "closed" });
});

test("clicking popovertarget places a data-ui-place popover synchronously before toggle fires", () => {
  const main = $("main");
  main.innerHTML = `
    <button id="rail-btn" type="button" popovertarget="rail-pop">User</button>
    <div id="rail-pop" popover="auto" data-ui-place data-side="right"></div>`;
  const pop = $("rail-pop");
  let showed = 0;
  pop.showPopover = () => { showed++; };
  Object.defineProperty(pop, "offsetWidth", { get: () => 180 });
  Object.defineProperty(pop, "offsetHeight", { get: () => 120 });
  $("rail-btn").getBoundingClientRect = () => ({ top: 720, bottom: 760, left: 8, right: 176, width: 168, height: 40 });

  $("rail-btn").click();
  assert.equal(showed, 1, "popover is opened synchronously on click");
  assert.equal(pop.getAttribute("data-open-side"), "right", "data-open-side is stamped before paint");
  assert.equal(pop.style.left, "180px", "placed next to left rail, never centered at viewport middle");
  fire(pop, "toggle", { newState: "closed" });
});

test("anchor links carrying commandfor open their modal dialog on plain click and preserve modified clicks", () => {
  const main = $("main");
  main.innerHTML = `
    <a id="new-link" href="/deals/new" command="show-modal" commandfor="left-sheet">New</a>
    <dialog id="left-sheet" data-slot="sheet" data-side="left"></dialog>`;
  const dlg = $("left-sheet");
  let shownModally = 0;
  const origShow = dlg.showModal.bind(dlg);
  dlg.showModal = () => { shownModally++; origShow(); };

  // Modified click (Ctrl+Click) preserves browser open-in-new-tab navigation.
  const modEvent = new Event("click", { bubbles: true, cancelable: true });
  Object.assign(modEvent, { button: 0, ctrlKey: true, metaKey: false, shiftKey: false, altKey: false });
  $("new-link").dispatchEvent(modEvent);
  assert.equal(modEvent.defaultPrevented, false, "Ctrl+Click must keep href navigation");
  assert.equal(shownModally, 0, "Ctrl+Click must not hijack into dialog");

  // Plain left click intercepts before nav boost and opens the modal sheet.
  const plainEvent = new Event("click", { bubbles: true, cancelable: true });
  Object.assign(plainEvent, { button: 0, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false });
  $("new-link").dispatchEvent(plainEvent);
  assert.equal(plainEvent.defaultPrevented, true, "plain click on commandfor anchor prevents link navigation");
  assert.equal(shownModally, 1, "plain click opens dialog modally");
  assert.equal(dlg.open, true);
  dlg.close();
});

test("overlay CSS isolates popover --_tx from parent sheets, sets increased durations, and spaces genui forms", () => {
  const overlaysCss = fs.readFileSync(new URL("../../styles/30-overlays.css", import.meta.url), "utf8");
  const displayCss = fs.readFileSync(new URL("../../styles/20-display.css", import.meta.url), "utf8");

  assert.match(overlaysCss, /\[popover\]:not\(\[data-slot=toaster\],\[data-ghost\]\)\{[^}]*--_tx:0px;/, "popovers must explicitly reset --_tx:0px so they never inherit a parent sheet's --_tx");
  assert.match(overlaysCss, /\[data-slot=sheet\][\s\S]*?transition-duration:\.38s/, "sheets open in 380ms");
  assert.match(overlaysCss, /\[data-slot=drawer\][\s\S]*?transition-duration:\.36s/, "drawers open in 360ms");
  assert.match(overlaysCss, /\[data-slot=dialog\],\[data-slot=alert-dialog\][\s\S]*?--_d:\.3s/, "modals open in 300ms");
  assert.match(overlaysCss, /\[data-slot=command-dialog\][\s\S]*?--_d:\.28s/, "command palette opens in 280ms");
  assert.match(overlaysCss, /&:popover-open\{[^}]*--_d:\.22s/, "popovers open in 220ms");
  assert.match(displayCss, /\[data-genui=composer\][^{]*\{[^}]*display:flex;flex-direction:column;gap:\.75rem/, "genui composer must space field and Send button by 12px");
  assert.match(displayCss, /\[data-genui=surface-actions\]\{display:flex;flex-wrap:wrap;gap:\.5rem\}/, "genui surface actions must space buttons by 8px");
});
