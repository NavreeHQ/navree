// The answer to a form that was posted and not redirected. One of another build, or of none because
// its page loads no runtime (the recovery codes after setting two-factor up), is shown in place and
// the address stays the page the form was on, for the address of the post answers a GET with a 405.
// One of this page's own build is shown at the address of the post, as it always was. A redirect is
// followed where it goes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { answer, install, settle } from "./fake-dom.mjs";

const FORM_HTML = `<form id="confirm" data-ui-form method="post" action="/account/two-factor/confirm"><button id="turn-on" type="submit">Turn it on</button></form>`;
const page = install({
  url: "https://app.test/account/two-factor",
  html: `<!doctype html><html data-build="b1"><head><title>Two-factor</title></head><body data-ui-boost>
    <main id="main"><h1 id="heading">Set it up</h1>${FORM_HTML}</main>
  </body></html>`,
});

await import("../src/core.js");
await settle();

const $ = (/** @type {string} */ id) => /** @type {any} */ (document.getElementById(id));
const PAGE = { "content-type": "text/html; charset=utf-8", "x-navree-page": "1" };
const POSTED = "https://app.test/account/two-factor/confirm";
const FORM = "https://app.test/account/two-factor";

/** A page of `build` ("" names none) whose heading says `heading`, with the form still on it. @param {string} build @param {string} heading */
const drawn = (build, heading) =>
  `<!doctype html><html${build ? ` data-build="${build}"` : ""}><head><title>${heading}</title></head><body data-ui-boost><main id="main"><h1 id="heading">${heading}</h1>${FORM_HTML}</main></body></html>`;

/** Posts the form, answered with `html`, and settles. @param {string} html @param {{redirected?: boolean, url?: string}} [init] */
async function post(html, init = {}) {
  page.assigned.length = 0;
  page.pushed.length = 0;
  page.answers.push(answer(html, { url: POSTED, headers: PAGE, ...init }));
  $("turn-on").click();
  await settle();
}

test("an answer that names no build is shown in place and the address stays the form's", async () => {
  await post(drawn("", "Two-factor authentication is on."));
  assert.deepEqual(page.assigned, [], "the address of the post is not loaded");
  assert.equal($("heading").textContent, "Two-factor authentication is on.");
  assert.equal(location.href, FORM, "a reload or Back goes to a page that answers a GET");
  assert.deepEqual(page.pushed, [], "nothing is pushed: the reader is where the form was");
});

test("an answer of another build is shown in place and the address stays the form's", async () => {
  await post(drawn("b2", "Saved"));
  assert.deepEqual(page.assigned, []);
  assert.equal($("heading").textContent, "Saved");
  assert.deepEqual(page.pushed, []);
  assert.equal(location.href, FORM);
});

test("an answer of another build after a redirect is loaded where the redirect went", async () => {
  await post(drawn("b2", "Next"), { redirected: true, url: "https://app.test/account/next" });
  assert.deepEqual(page.assigned, ["https://app.test/account/next"]);
  assert.deepEqual(page.pushed, []);
  assert.equal(location.href, FORM);
});

test("an answer of this page's own build is shown at the address of the post, as before", async () => {
  await post(drawn("b1", "Answered"));
  assert.deepEqual(page.assigned, []);
  assert.equal($("heading").textContent, "Answered");
  assert.deepEqual(page.pushed, [POSTED], "the address a post that is answered by a page of the same build moves to");
  assert.equal(location.href, POSTED);
});
