// The details a theme sets, in a real browser, against the proof app's `/details` (a shaped
// theme) and `/details/plain` (the built-in one): the small and caption text steps and what reads
// them (a help line, an error line, a breadcrumb, a badge), badges and compact badges in the
// theme's height and padding, the focus ring's gap, and the stroke of an icon, light and dark.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/theme-details.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];

commonSuite("theme details", ({ open, styles }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";

      test(`the help and error lines of ${at} read the small step`, async () => {
        const page = await open(at);
        for (const slot of ["field-description", "field-error"]) {
          const line = await styles(page, `[data-proof=small-text] [data-slot=${slot}]`, ["font-size", "font-weight"]);
          assert.equal(line["font-size"], shaped ? "14px" : "13px", `${slot} size`);
          assert.equal(line["font-weight"], shaped ? "500" : "400", `${slot} weight`);
        }
        await page.done();
      });

      test(`a breadcrumb in ${at} takes the small step`, async () => {
        const page = await open(at);
        const trail = await styles(page, "[data-proof=small-text] [data-slot=breadcrumb]", ["font-size"]);
        assert.equal(trail["font-size"], shaped ? "14px" : "13px");
        // The links keep the text's weight; the small step does not set the current page's.
        const current = await styles(page, "[data-proof=small-text] [data-slot=breadcrumb] [aria-current=page]", ["font-weight"]);
        assert.equal(current["font-weight"], "400");
        await page.done();
      });

      test(`a badge in ${at} takes the caption step, the theme's height and its padding`, async () => {
        const page = await open(at);
        const badge = await styles(page, "[data-proof=badges] [data-slot=badge]:not([data-size])", ["font-size", "font-weight", "height", "padding-left", "padding-right"]);
        assert.equal(badge["font-size"], shaped ? "11px" : "12px");
        assert.equal(badge["font-weight"], shaped ? "600" : "500");
        assert.equal(px(badge.height), shaped ? 22 : 20);
        assert.equal(px(badge["padding-left"]), shaped ? 8 : 6);
        assert.equal(px(badge["padding-right"]), shaped ? 8 : 6);
        await page.done();
      });

      test(`a compact badge in ${at} is 11 px in the theme's compact height and padding`, async () => {
        const page = await open(at);
        const badge = await styles(page, "[data-proof=badges] [data-slot=badge][data-size=compact]", ["font-size", "height", "padding-left", "padding-right"]);
        assert.equal(badge["font-size"], "11px");
        assert.equal(px(badge.height), shaped ? 22 : 18);
        assert.equal(px(badge["padding-left"]), shaped ? 8 : 5);
        assert.equal(px(badge["padding-right"]), shaped ? 8 : 5);
        await page.done();
      });

      test(`a field's ring in ${at}: ${shaped ? "a pixel outside the border, which stays" : "over the border, as it was"}`, async () => {
        const page = await open(at);
        const field = "[data-proof=focus] [data-slot=input]";
        const resting = await styles(page, field, ["border-top-color"]);
        await page.focus(field);
        const ring = await styles(page, field, ["outline-offset", "outline-width", "border-top-color", "outline-color"]);
        assert.equal(ring["outline-width"], "2px");
        assert.equal(ring["outline-offset"], shaped ? "1px" : "-1px");
        if (shaped) {
          assert.ok(resting["border-top-color"], "the field has a border");
          assert.ok(near(ring["border-top-color"], resting["border-top-color"], 0), `the border stays: ${ring["border-top-color"]}`);
        } else {
          assert.equal(ring["border-top-color"], null, "the border is hidden under the ring");
        }
        await page.done();
      });

      test(`a button's ring in ${at} is ${shaped ? 1 : 2} px off the button`, async () => {
        const page = await open(at);
        const button = "[data-proof=focus] [data-slot=button]";
        await page.keyboard.press("Tab");
        await page.focus(button);
        const ring = await styles(page, button, ["outline-offset", "outline-width"]);
        assert.equal(ring["outline-width"], "2px");
        assert.equal(ring["outline-offset"], shaped ? "1px" : "2px");
        await page.done();
      });

      test(`the stroke of an icon in ${at} is ${shaped ? "1.8" : "1.75"}`, async () => {
        const page = await open(at);
        const icon = await styles(page, "[data-proof=icons] [data-slot=button] [data-slot=icon]", ["stroke-width"]);
        assert.equal(px(icon["stroke-width"]), shaped ? 1.8 : 1.75);
        await page.done();
      });
    }
  }
});
