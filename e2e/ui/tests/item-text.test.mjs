// The text of an item in a real browser, against the proof app's `/more` (a theme that gives an item's
// title 15 px at weight 600 and its description 12 px with a line of 1.42) and `/more/plain`: the sizes,
// weights and lines the browser computes, light and dark.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/item-text.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("item text", ({ open, styles, token }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      test(`an item's title and description in ${at}: ${shaped ? "the theme's sizes" : "the toolkit's own"}`, async () => {
        const page = await open(at);
        const item = "[data-proof=item] [data-slot=item]";
        const title = await styles(page, `${item} [data-slot=item-title]`, ["font-size", "font-weight", "color"]);
        const text = await styles(page, `${item} [data-slot=item-description]`, ["font-size", "font-weight", "line-height", "color"]);
        assert.ok(near(title.color, await token(page, item, "--fg")), `title colour ${title.color}`);
        assert.ok(near(text.color, await token(page, item, "--fg-2")), `description colour ${text.color}`);
        if (shaped) {
          assert.equal(title["font-size"], "15px");
          assert.equal(title["font-weight"], "600");
          assert.equal(text["font-size"], "12px");
          assert.ok(Math.abs(Number.parseFloat(text["line-height"]) - 12 * 1.42) <= 0.2, `a line of 1.42: ${text["line-height"]}`);
        } else {
          const body = await page.evaluate((item) => getComputedStyle(document.querySelector(item).parentElement).fontSize, item);
          assert.equal(title["font-size"], body, "the title takes the size around it");
          assert.equal(title["font-weight"], "500");
          assert.equal(text["font-size"], "13px");
        }
        await page.done();
      });
    }
  }
});
