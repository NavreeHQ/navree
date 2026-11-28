// A derived form in headed sections, in a real browser, against the proof app's `/details` (a
// shaped theme) and `/details/plain` (the built-in one), light and dark, at 1440 and 390 px: the
// groups, their headings and lines of help as the browser computes them, the order of the
// fields, the group's name and description as the accessibility tree has them, and axe.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/form-sections.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];

commonSuite("form sections", ({ open, styles }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";

      test(`the sections of ${at} are groups named by their headings, in the order of the struct`, async () => {
        const page = await open(at);
        const form = "[data-proof=sections]";
        const groups = await page.evaluate((form) => [...document.querySelectorAll(`${form} fieldset[data-slot=form-section]`)].map((set) => ({
          name: set.querySelector("legend").textContent,
          described: set.getAttribute("aria-describedby") && document.getElementById(set.getAttribute("aria-describedby"))?.textContent,
          fields: [...set.querySelectorAll("input")].map((input) => input.name),
        })), form);
        assert.deepEqual(groups, [
          { name: "Billing", described: "We charge this card on the first of the month.", fields: ["card", "tax"] },
          { name: "Team", described: null, fields: ["seats"] },
        ]);
        const all = await page.evaluate((form) => [...document.querySelectorAll(`${form} input[name]`)].map((input) => input.name).filter((name) => name !== "_csrf"), form);
        assert.deepEqual(all, ["name", "email", "card", "tax", "seats"]);
        // The first two fields are before the first section, outside any group.
        const lead = await page.evaluate((form) => ["name", "email"].map((name) => document.querySelector(`${form} input[name=${name}]`).closest("fieldset")), form);
        assert.deepEqual(lead, [null, null]);
        await page.done();
      });

      test(`the heading and the help of ${at} are drawn in the theme's steps`, async () => {
        const page = await open(at);
        const heading = await styles(page, "[data-proof=sections] [data-slot=form-section-title]", ["font-size", "font-weight", "display"]);
        assert.equal(heading["font-size"], "14px");
        assert.equal(heading["font-weight"], "600");
        const help = await styles(page, "[data-proof=sections] [data-slot=form-section-help]", ["font-size", "font-weight", "margin-bottom"]);
        assert.equal(help["font-size"], shaped ? "14px" : "13px", "the help reads the small step");
        assert.equal(help["font-weight"], shaped ? "500" : "400");
        const set = await styles(page, "[data-proof=sections] fieldset[data-slot=form-section]", ["border-top-width", "padding-top", "margin-top"]);
        assert.equal(set["border-top-width"], "0px");
        assert.equal(px(set["padding-top"]), 0);
        await page.done();
      });

      for (const width of WIDTHS) {
        test(`a form in sections in ${at} at ${width} px: axe clean, no sideways scroll`, async () => {
          const page = await open(at, { width });
          assert.deepEqual(await axe(page), []);
          const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          assert.ok(over <= 0, `sideways scroll ${over}`);
          await page.done();
        });
      }
    }
  }
});
