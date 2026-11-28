// A figure that counts on at a steady rate from the value the page was written with, in a real
// browser, against the proof app's `/details`: it ticks two dollars a second, keeping its sign and
// its two decimals; it stands still for a reader who asks for less motion; with JavaScript off it
// reads as written; and a stat's figure ticks the same.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/count-on.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite } from "./support/common-page.mjs";

const figure = "[data-proof=tick] [data-slot=count-up]";
const inStat = "[data-proof=tick-stat] [data-slot=count-up]";
const dollars = (text) => Number.parseFloat(text.replace(/[^0-9.]/g, ""));

commonSuite("count on", ({ open }) => {
  for (const mode of MODES) {
    test(`the figure of ${mode} mode ticks on from the written value, in its own format`, async () => {
      const page = await open(`/details?mode=${mode}`, { reducedMotion: "no-preference" });
      await page.locator(figure).scrollIntoViewIfNeeded();
      await page.waitForFunction((selector) => document.querySelector(selector).textContent !== "$4,820.00", figure, { timeout: 5000 });
      const first = await page.locator(figure).textContent();
      assert.match(first, /^\$4,82\d\.\d{2}$/, first);
      await page.waitForTimeout(1300);
      const later = await page.locator(figure).textContent();
      assert.match(later, /^\$4,8[23]\d\.\d{2}$/, later);
      // About two dollars a second: more than a second's worth since the first look, and rising.
      assert.ok(dollars(later) - dollars(first) > 1.5, `${first} then ${later}`);
      assert.ok(dollars(first) >= 4820, "never below the value written");
      await page.done();
    });
  }

  test("a stat's figure ticks as well", async () => {
    const page = await open("/details?mode=light", { reducedMotion: "no-preference" });
    await page.locator(inStat).scrollIntoViewIfNeeded();
    await page.waitForFunction((selector) => document.querySelector(selector).textContent !== "$4,820.00", inStat, { timeout: 5000 });
    assert.match(await page.locator(inStat).textContent(), /^\$4,8\d\d\.\d{2}$/);
    await page.done();
  });

  test("a reader who asks for less motion sees the written value, standing still", async () => {
    const page = await open("/details?mode=light", { reducedMotion: "reduce" });
    await page.locator(figure).scrollIntoViewIfNeeded();
    await page.waitForTimeout(1500);
    assert.equal(await page.locator(figure).textContent(), "$4,820.00");
    assert.equal(await page.locator(inStat).textContent(), "$4,820.00");
    await page.done();
  });

  test("with JavaScript off the page reads as written", async () => {
    const page = await open("/details?mode=light", { javaScriptEnabled: false, reducedMotion: "no-preference" });
    await page.waitForTimeout(1200);
    assert.equal(await page.locator(figure).textContent(), "$4,820.00");
    await page.done();
  });
});
