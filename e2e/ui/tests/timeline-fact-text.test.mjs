// The text of a plain timeline and of a fact card, and the width of the timeline's column of
// times, in a real browser, against the proof app's `/details` (a theme that sets them) and
// `/details/plain` (the built-in one), light and dark: each value the browser computes, the
// rail timeline untouched by the plain one's steps, and the toolkit's own values without them.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/timeline-fact-text.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];

commonSuite("timeline and fact card text", ({ open, styles }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";

      test(`a plain timeline in ${at}: the time column and the three texts`, async () => {
        const page = await open(at);
        const event = "[data-proof=timeline-plain] [data-slot=timeline-event]";
        const columns = await page.evaluate((selector) => getComputedStyle(document.querySelector(selector)).gridTemplateColumns.split(" ").map(Number.parseFloat), event);
        assert.equal(columns[0], shaped ? 44 : 72, `columns ${columns}`);
        const time = await styles(page, `${event} [data-slot=timeline-time]`, ["font-size", "font-weight", "font-family"]);
        assert.equal(time["font-size"], shaped ? "13px" : "12px");
        assert.equal(time["font-weight"], shaped ? "500" : "400");
        assert.match(time["font-family"], /monospace/);
        const title = await styles(page, `${event} [data-slot=timeline-title]`, ["font-size", "font-weight"]);
        assert.equal(title["font-size"], shaped ? "13px" : "14px");
        assert.equal(title["font-weight"], shaped ? "500" : "600");
        const detail = await styles(page, `${event} [data-slot=timeline-detail]`, ["font-size", "line-height"]);
        assert.equal(detail["font-size"], shaped ? "12px" : "13px");
        if (shaped) assert.equal(px(detail["line-height"]), 16.8);
        await page.done();
      });

      test(`the rail timeline in ${at} keeps its own column and text, whatever the theme sets`, async () => {
        const page = await open(at);
        const event = "[data-proof=timeline-rail] [data-slot=timeline-event]";
        const columns = await page.evaluate((selector) => getComputedStyle(document.querySelector(selector)).gridTemplateColumns.split(" ").map(Number.parseFloat), event);
        assert.equal(columns[0], 72);
        const time = await styles(page, `${event} [data-slot=timeline-time]`, ["font-size", "font-weight"]);
        assert.equal(time["font-size"], "12px");
        assert.equal(time["font-weight"], "400");
        const detail = await styles(page, `${event} [data-slot=timeline-detail]`, ["font-size"]);
        assert.equal(detail["font-size"], "13px");
        await page.done();
      });

      test(`a fact card in ${at}: its label, value and detail`, async () => {
        const page = await open(at);
        const card = "[data-proof=facts] [data-slot=fact-card]";
        const label = await styles(page, `${card} [data-slot=fact-label]`, ["font-size", "font-weight", "letter-spacing", "text-transform"]);
        assert.equal(label["font-size"], shaped ? "12px" : "11px");
        assert.equal(label["font-weight"], shaped ? "500" : "600");
        assert.equal(label["text-transform"], "uppercase", "the label stays in capitals");
        if (!shaped) assert.ok(px(label["letter-spacing"]) > 0, "the toolkit's tracking");
        const value = await styles(page, `${card} [data-slot=fact-value]`, ["font-size", "font-weight", "font-family"]);
        assert.equal(value["font-size"], shaped ? "12px" : "18px");
        assert.equal(value["font-weight"], shaped ? "600" : "600");
        if (shaped) assert.match(value["font-family"], /monospace/);
        const detail = await styles(page, `${card} [data-slot=fact-detail]`, ["font-size", "font-weight"]);
        assert.equal(detail["font-size"], shaped ? "12px" : "13px");
        assert.equal(detail["font-weight"], shaped ? "500" : "400");
        await page.done();
      });
    }
  }
});
