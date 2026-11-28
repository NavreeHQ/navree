// A stat as a tint of its tone and with a large figure, in a real browser, against the proof app's
// `/more` (a theme with a hero style of 36 px mono at 500) and `/more/plain`: the tint and the words
// as the browser paints them and their ratio, the figure's size, face and weight, light and dark.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/stat-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];
const TONES = [
  ["neutral", "--fg-3"],
  ["success", "--success"],
  ["danger", "--danger"],
];

commonSuite("stat looks", ({ open, styles }) => {
  const painted = (page, selector, expression, property) =>
    page.evaluate(
      ([selector, expression, property]) => {
        const probe = document.createElement("span");
        probe.style.setProperty(property, expression);
        document.querySelector(selector).append(probe);
        const value = getComputedStyle(probe).getPropertyValue(property);
        probe.remove();
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = 1;
        const ctx = canvas.getContext("2d", { willReadFrequently: true });
        ctx.fillStyle = value;
        ctx.fillRect(0, 0, 1, 1);
        const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
        return [r, g, b];
      },
      [selector, expression, property],
    );

  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      for (const [tone, name] of TONES) {
        test(`a tinted ${tone} stat in ${at}: a tint of its tone with every word in the tone toward the text, 4.5:1 or more`, async () => {
          const page = await open(at);
          const stat = `[data-proof=stat-tinted-${tone}] [data-slot=stat]`;
          const tile = await styles(page, stat, ["background-color", "color"]);
          const tint = await painted(page, stat, `color-mix(in srgb,var(${name}) 13%,var(--ink-1))`, "background-color");
          const words = await painted(page, stat, `color-mix(in oklab,var(${name}) 78%,var(--fg))`, "color");
          assert.ok(near(tile["background-color"], tint, 1), `tint ${tile["background-color"]} against ${tint}`);
          assert.ok(near(tile.color, words, 1), `words ${tile.color} against ${words}`);
          assert.ok(contrastOf(words, tint) >= 4.5, `ratio ${contrastOf(words, tint).toFixed(2)}`);
          for (const part of ["stat-label", "stat-value", "stat-caption"]) {
            assert.ok(near((await styles(page, `${stat} [data-slot=${part}]`, ["color"])).color, words, 1), part);
          }
          await page.done();
        });
      }

      test(`the plain stat in ${at} is on the card's colour with the text colours it had`, async () => {
        const page = await open(at);
        const stat = "[data-proof=stat-plain] [data-slot=stat]";
        const label = await styles(page, `${stat} [data-slot=stat-label]`, ["color"]);
        const value = await styles(page, `${stat} [data-slot=stat-value]`, ["color"]);
        assert.notDeepEqual(label.color, value.color, "a muted label and a figure in the text colour");
        await page.done();
      });

      test(`a hero stat in ${at}: ${shaped ? "the theme's 36 px mono at 500" : "32 px with the figure's own weight"}`, async () => {
        const page = await open(at);
        const figure = await styles(page, "[data-proof=stat-hero] [data-slot=stat-value]", ["font-size", "font-weight", "font-family"]);
        const plain = await styles(page, "[data-proof=stat-plain] [data-slot=stat-value]", ["font-size", "font-weight", "font-family"]);
        if (shaped) {
          assert.equal(figure["font-size"], "36px");
          assert.equal(figure["font-weight"], "500");
          assert.match(figure["font-family"], /monospace/);
        } else {
          assert.equal(figure["font-size"], "32px");
          assert.equal(figure["font-weight"], plain["font-weight"]);
          assert.equal(figure["font-family"], plain["font-family"]);
        }
        assert.notEqual(figure["font-size"], plain["font-size"]);
        await page.done();
      });
    }
  }
});
