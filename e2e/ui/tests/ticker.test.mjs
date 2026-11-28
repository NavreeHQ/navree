// A ticker, a band that scrolls a list of short items sideways without end, in a real browser,
// against the proof app's `/details`, light and dark: it moves, loops without a seam, pauses under
// the pointer and under focus, stands still as a wrapping row for a reader who asks for less
// motion, hides its second copy from assistive technology and the keyboard, and runs axe.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/ticker.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite } from "./support/common-page.mjs";

const band = "[data-proof=ticker] [data-slot=ticker]";
const track = `${band} [data-slot=ticker-track]`;
const left = (page) => page.evaluate((track) => document.querySelector(track).getBoundingClientRect().left, track);

commonSuite("ticker", ({ open }) => {
  for (const mode of MODES) {
    const at = `/details?mode=${mode}`;

    test(`the ticker of ${at} moves sideways and keeps going`, async () => {
      const page = await open(at, { reducedMotion: "no-preference" });
      await page.locator(band).scrollIntoViewIfNeeded();
      const first = await left(page);
      await page.waitForTimeout(900);
      const second = await left(page);
      assert.ok(second < first - 5, `moved left: ${first} then ${second}`);
      const animation = await page.evaluate((track) => getComputedStyle(document.querySelector(track)).animationName, track);
      assert.equal(animation, "ui-ticker");
      await page.done();
    });

    test(`the ticker of ${at} pauses under the pointer and goes on when it leaves`, async () => {
      const page = await open(at, { reducedMotion: "no-preference" });
      await page.locator(band).scrollIntoViewIfNeeded();
      await page.locator(band).hover();
      const held = await left(page);
      await page.waitForTimeout(600);
      assert.equal(await left(page), held, "standing still under the pointer");
      assert.equal(await page.evaluate((track) => getComputedStyle(document.querySelector(track)).animationPlayState, track), "paused");
      await page.mouse.move(5, 5);
      await page.waitForTimeout(500);
      assert.notEqual(await left(page), held, "going again");
      await page.done();
    });

    test(`the ticker of ${at} pauses while focus is inside it`, async () => {
      const page = await open(at, { reducedMotion: "no-preference" });
      await page.locator(band).scrollIntoViewIfNeeded();
      await page.locator(`${band} a:not([inert] a)`).first().focus();
      await page.waitForTimeout(150);
      const held = await left(page);
      await page.waitForTimeout(600);
      assert.equal(await left(page), held, "standing still under focus");
      assert.equal(await page.evaluate((track) => getComputedStyle(document.querySelector(track)).animationPlayState, track), "paused");
      await page.done();
    });

    test(`a reader of ${at} who asks for less motion gets a still row of each item once`, async () => {
      const page = await open(at, { reducedMotion: "reduce" });
      await page.locator(band).scrollIntoViewIfNeeded();
      const before = await left(page);
      await page.waitForTimeout(700);
      assert.equal(await left(page), before);
      const shown = await page.evaluate((band) => [...document.querySelectorAll(`${band} [data-slot=ticker-item]`)].filter((item) => getComputedStyle(item).display !== "none").length, band);
      assert.equal(shown, 5, "each item once");
      assert.equal(await page.evaluate((track) => getComputedStyle(document.querySelector(track)).animationName, track), "none");
      await page.done();
    });

    test(`the second copy of ${at} is out of reach of a screen reader and of the keyboard`, async () => {
      const page = await open(at);
      const copies = await page.evaluate((band) => [...document.querySelectorAll(`${band} [data-slot=ticker-item]`)].map((item) => ({ hidden: item.getAttribute("aria-hidden"), inert: item.inert })), band);
      assert.equal(copies.length, 10);
      assert.deepEqual(copies.slice(0, 5).map((copy) => copy.hidden), [null, null, null, null, null]);
      assert.ok(copies.slice(5).every((copy) => copy.hidden === "true" && copy.inert));
      await page.done();
    });
  }

  test("the second copy lines up where the first began, so the loop has no seam", async () => {
    const page = await open("/details?mode=light", { reducedMotion: "no-preference" });
    const spans = await page.evaluate((band) => {
      const items = [...document.querySelectorAll(`${band} [data-slot=ticker-item]`)];
      const track = document.querySelector(`${band} [data-slot=ticker-track]`);
      const shift = getComputedStyle(track).transform;
      return { firstStart: items[0].offsetLeft, copyStart: items[5].offsetLeft, trackWidth: track.scrollWidth };
    }, band);
    // One lap is the distance from the first item to its copy, which the keyframes travel: half the
    // track and half a gap.
    const lap = spans.copyStart - spans.firstStart;
    assert.ok(Math.abs(lap - (spans.trackWidth / 2 + 20)) < 2, `lap ${lap}, track ${spans.trackWidth}`);
    await page.done();
  });

  for (const width of WIDTHS) {
    test(`the ticker at ${width} px: axe clean, no sideways scroll of the page`, async () => {
      const page = await open("/details?mode=light", { width, reducedMotion: "no-preference" });
      assert.deepEqual(await axe(page), []);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      assert.ok(over <= 0, `sideways scroll ${over}`);
      await page.done();
    });
  }
});
