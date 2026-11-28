// A copy field on the inverse surface in a real browser, against the proof app's `/more` and
// `/more/plain`: the row on the theme's other palette with its text and button reading it, the label
// and the line under the field on the page's colours, and the text's contrast against the row,
// light and dark.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/copy-field-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("copy field looks", ({ open, styles, token }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      test(`the inverse copy field in ${at}: its row is on the other palette, its words on the page's`, async () => {
        const page = await open(at);
        const field = "[data-proof=copy-inverse] [data-slot=copy-field]";
        const row = `${field} [data-slot=copy-field-row]`;
        const plainRow = "[data-proof=copy-plain] [data-slot=copy-field-row]";
        const ground = (await styles(page, row, ["background-color"]))["background-color"];
        assert.ok(ground, "the row has a ground");
        const ink = (await styles(page, `${row} [data-slot=input]`, ["color"])).color;
        assert.ok(contrastOf(ink, ground) >= 4.5, `the value reads on the row: ${contrastOf(ink, ground).toFixed(2)}`);
        const button = (await styles(page, `${row} [data-slot=copy-field-button]`, ["color", "background-color"]));
        assert.ok(contrastOf(button.color, button["background-color"] ?? ground) >= 4.5, "the button's words read");
        // The row is the opposite of the page: dark on a light page, light on a dark one.
        const page_ground = await token(page, field, "--ink-0");
        const lum = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
        assert.ok(mode === "light" ? lum(ground) < lum(page_ground) : lum(ground) > lum(page_ground), `${ground} against the page ${page_ground}`);
        if (shaped) {
          const surface = mode === "light" ? [10, 10, 10] : [255, 255, 255];
          assert.ok(near(ground, surface, 1), `the theme's inverse surface ${surface}: ${ground}`);
        }
        // The label and the help keep the page's colours: the same as the plain field's.
        const label = await styles(page, `${field} [data-slot=label]`, ["color"]);
        const plainLabel = await styles(page, "[data-proof=copy-plain] [data-slot=label]", ["color"]);
        assert.deepEqual(label.color, plainLabel.color);
        const help = await styles(page, `${field} [data-slot=field-description]`, ["color"]);
        const plainHelp = await styles(page, "[data-proof=copy-plain] [data-slot=field-description]", ["color"]);
        assert.deepEqual(help.color, plainHelp.color);
        // The plain field has no ground of its own.
        assert.equal((await styles(page, plainRow, ["background-color"]))["background-color"], null);
        await page.done();
      });

      test(`the inverse copy field in ${at} still copies: its button is there and named`, async () => {
        const page = await open(at);
        const button = "[data-proof=copy-inverse] [data-slot=copy-field-button]";
        assert.equal((await page.locator(button).innerText()).trim().startsWith("Copy"), true);
        await page.hover(button);
        const hovered = await styles(page, button, ["background-color"]);
        assert.ok(hovered["background-color"], "a ground on hover");
        await page.done();
      });
    }
  }
});
