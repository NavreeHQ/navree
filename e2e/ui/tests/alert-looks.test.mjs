// An alert's looks in a real browser, against the proof app's `/more` and `/more/plain`: the info
// tone, a tint of each tone and the ratio of its words to it, no icon, and the title and words on
// one line with an action at the end, light and dark, at 1440 and 390 px.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/alert-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];
const TONES = [
  ["neutral", "--fg-3"],
  ["info", "--info"],
  ["success", "--success"],
  ["warning", "--amber"],
  ["danger", "--danger"],
];

commonSuite("alert looks", ({ open, styles, token, noSidewaysScroll }) => {
  /** What the browser paints for a CSS colour expression, as `[r, g, b]`, where `selector` sits. */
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

      test(`the info alert in ${at} has the info colour on its icon and its line, and the plain alert is as it was`, async () => {
        const page = await open(at);
        const info = "[data-proof=alert-info] [data-slot=alert]";
        assert.equal(await page.locator(info).getAttribute("role"), "status");
        assert.ok(near((await styles(page, `${info} > [data-slot=icon]`, ["color"])).color, await token(page, info, "--info")), "the icon is in the info colour");
        const line = (await styles(page, info, ["border-top-color"]))["border-top-color"];
        assert.ok(near(line, await painted(page, info, "color-mix(in oklab,var(--info) 32%,transparent)", "color"), 3), `the line is a tint of the info colour: ${line}`);
        const plain = "[data-proof=alert-plain] [data-slot=alert]";
        assert.ok(near((await styles(page, `${plain} > [data-slot=icon]`, ["color"])).color, await token(page, plain, "--success")), "a success alert tints only its icon");
        assert.ok(near((await styles(page, plain, ["background-color"]))["background-color"], await token(page, plain, "--ink-1")), "on the page's surface");
        await page.done();
      });

      for (const [tone, name] of TONES) {
        test(`a tinted ${tone} alert in ${at}: a tint of its tone, its words in the tone toward the text, 4.5:1 or more`, async () => {
          const page = await open(at);
          const alert = `[data-proof=alert-tinted-${tone}] [data-slot=alert]`;
          const surface = (await styles(page, alert, ["background-color", "color"]));
          const tint = await painted(page, alert, `color-mix(in srgb,var(${name}) 13%,var(--ink-1))`, "background-color");
          const words = await painted(page, alert, `color-mix(in oklab,var(${name}) 78%,var(--fg))`, "color");
          assert.ok(near(surface["background-color"], tint, 1), `surface ${surface["background-color"]} against ${tint}`);
          assert.ok(near(surface.color, words, 1), `words ${surface.color} against ${words}`);
          assert.ok(contrastOf(words, tint) >= 4.5, `contrast ${contrastOf(words, tint).toFixed(2)}`);
          // The title and the description read the alert's colour, not their own.
          assert.ok(near((await styles(page, `${alert} [data-slot=alert-title]`, ["color"])).color, words, 1), "title");
          assert.ok(near((await styles(page, `${alert} [data-slot=alert-description]`, ["color"])).color, words, 1), "description");
          // No icon: nothing is drawn, and the words start at the alert's own padding.
          assert.equal(await page.locator(`${alert} > [data-slot=icon]`).count(), 0);
          const edge = await page.evaluate((alert) => {
            const box = document.querySelector(alert);
            const title = box.querySelector("[data-slot=alert-title]").getBoundingClientRect().left;
            const style = getComputedStyle(box);
            return title - box.getBoundingClientRect().left - Number.parseFloat(style.borderLeftWidth) - Number.parseFloat(style.paddingLeft);
          }, alert);
          assert.ok(Math.abs(edge) <= 1, `the title starts at the padding: ${edge}`);
          await page.done();
        });
      }

      test(`a tinted alert with its icon in ${at} draws the icon in the words' colour`, async () => {
        const page = await open(at);
        const alert = "[data-proof=alert-icon-tinted] [data-slot=alert]";
        const words = (await styles(page, alert, ["color"])).color;
        assert.ok(near((await styles(page, `${alert} > [data-slot=icon]`, ["color"])).color, words, 1), "the icon");
        await page.done();
      });

      for (const width of WIDTHS) {
        test(`an inline alert in ${at} at ${width} px: title and words on a line while they fit, the action at the end`, async () => {
          const page = await open(at, { width });
          const alert = "[data-proof=alert-inline] [data-slot=alert]";
          const boxes = await page.evaluate((alert) => {
            const box = document.querySelector(alert);
            const rect = (selector) => box.querySelector(selector).getBoundingClientRect().toJSON();
            const style = getComputedStyle(box);
            return {
              box: box.getBoundingClientRect().toJSON(),
              title: rect("[data-slot=alert-title]"),
              words: rect("[data-slot=alert-description]"),
              actions: rect("[data-slot=alert-actions]"),
              padding: Number.parseFloat(style.paddingRight) + Number.parseFloat(style.borderRightWidth),
              display: style.display,
            };
          }, alert);
          assert.equal(boxes.display, "flex");
          if (width >= 1000) {
            assert.ok(Math.abs(boxes.title.top - boxes.words.top) <= 4, `one line: ${boxes.title.top} ${boxes.words.top}`);
            assert.ok(boxes.words.left >= boxes.title.right - 1, "the words follow the title");
            assert.ok(Math.abs(boxes.actions.right - (boxes.box.right - boxes.padding)) <= 1, `the action is at the end: ${boxes.actions.right} ${boxes.box.right}`);
            assert.ok(Math.abs(boxes.actions.top - boxes.title.top) <= 12, "on the same line");
          } else {
            assert.ok(boxes.actions.right <= boxes.box.right + 1, "the action stays inside");
          }
          assert.ok(await noSidewaysScroll(page), "no sideways scroll");
          await page.done();
        });
      }
    }
  }
});
