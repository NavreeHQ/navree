// A form drawn as one line, and the marketing feature and call-to-action blocks on the inverse
// surface, in a real browser, against the proof app's `/details`, light and dark: the fields and
// the button in one row on a wide screen and wrapping on a phone, the labels kept; the inverse
// tile and band painted in the other palette with their words readable on it, beside the same
// blocks as they always were.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/inline-form-inverse-blocks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const rect = (page, selector) =>
  page.evaluate((selector) => {
    const r = document.querySelector(selector).getBoundingClientRect();
    return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, height: r.height };
  }, selector);

commonSuite("inline form and inverse blocks", ({ open, styles }) => {
  for (const mode of MODES) {
    const at = `/details?mode=${mode}`;

    test(`the inline form of ${at} is one row of two fields and a button, with its labels`, async () => {
      const page = await open(at);
      const form = "[data-proof=inline-form] [data-slot=form]";
      const email = await rect(page, `${form} input[name=email]`);
      const name = await rect(page, `${form} input[name=name]`);
      const button = await rect(page, `${form} [data-slot=button]`);
      assert.ok(Math.abs(email.bottom - name.bottom) < 1 && Math.abs(email.bottom - button.bottom) < 1, `one row: ${email.bottom}, ${name.bottom}, ${button.bottom}`);
      assert.ok(email.right <= name.left + 1 && name.right <= button.left + 1, "in order, side by side");
      const labels = await page.evaluate((form) => [...document.querySelectorAll(`${form} label`)].map((label) => label.textContent), form);
      assert.deepEqual(labels, ["Email", "Name"]);
      const plain = await rect(page, "[data-proof=plain-form] [data-slot=form] [data-slot=button]");
      const plainField = await rect(page, "[data-proof=plain-form] [data-slot=form] input[name=email]");
      assert.ok(plain.top > plainField.bottom, "the form drawn as before keeps its button under its fields");
      await page.done();
    });

    test(`the inverse feature of ${at} is the other palette, its words readable, and the plain one is not`, async () => {
      const page = await open(at);
      const tiles = await page.evaluate(() =>
        [...document.querySelectorAll("[data-proof=inverse-feature] [data-slot=feature]")].map((tile) => {
          const bg = getComputedStyle(tile).backgroundColor.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number);
          const fg = getComputedStyle(tile.querySelector("h3,h4,[data-slot=feature-title]") || tile).color.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number);
          return { bg, fg, inverse: tile.hasAttribute("data-inverse") };
        }));
      assert.equal(tiles.length, 2);
      const [inverse, plain] = tiles;
      assert.equal(inverse.inverse, true);
      assert.equal(plain.inverse, false);
      assert.ok(contrastOf(inverse.fg, inverse.bg) >= 4.5, `inverse words ${inverse.fg} on ${inverse.bg}`);
      assert.ok(!near(inverse.bg, plain.bg, 40), `the inverse tile is not the plain one's colour: ${inverse.bg} against ${plain.bg}`);
      // On a dark page the inverse tile is light, on a light page it is dark.
      const luminance = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
      assert.equal(luminance(inverse.bg) > 128, mode === "dark", `${mode}: ${inverse.bg}`);
      await page.done();
    });

    test(`the inverse band of ${at} paints its panel in the other palette with a button that reads on it`, async () => {
      const page = await open(at);
      const panel = "[data-proof=inverse-band] [data-slot=cta-band-panel]";
      const colours = await page.evaluate((panel) => {
        const node = document.querySelector(panel);
        const rgb = (value) => value.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number);
        return { bg: rgb(getComputedStyle(node).backgroundColor), title: rgb(getComputedStyle(node.querySelector("[data-slot=cta-band-title]")).color), inverse: node.hasAttribute("data-inverse") };
      }, panel);
      assert.equal(colours.inverse, true);
      assert.ok(contrastOf(colours.title, colours.bg) >= 4.5, `${colours.title} on ${colours.bg}`);
      const luminance = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
      assert.equal(luminance(colours.bg) > 128, mode === "dark", `${mode}: ${colours.bg}`);
      const button = await styles(page, `${panel} [data-slot=button]`, ["color", "background-color"]);
      assert.ok(contrastOf(button.color, button["background-color"]) >= 4.5, `${button.color} on ${button["background-color"]}`);
      await page.done();
    });
  }

  for (const width of WIDTHS) {
    test(`the page at ${width} px: the inline form wraps, axe is clean, nothing scrolls sideways`, async () => {
      const page = await open("/details?mode=light", { width });
      assert.deepEqual(await axe(page), []);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      assert.ok(over <= 0, `sideways scroll ${over}`);
      if (width === 390) {
        const email = await rect(page, "[data-proof=inline-form] input[name=email]");
        const button = await rect(page, "[data-proof=inline-form] [data-slot=button]");
        assert.ok(button.top > email.bottom - 1, "the button wraps under the fields on a phone");
      }
      await page.done();
    });
  }
});
