// A number drawn as a stepper, in a real browser, against the proof app's `/details` (a theme
// whose stepper step is 44 px) and `/details/plain` (the built-in one), light and dark: the value
// large in the mono face in the theme's step, the two buttons by pointer and by keyboard stepping
// by the field's step and stopping at its bounds, the value the browser would post, the unavailable
// button at a bound, the derived field with its label and help, and no buttons without a script.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/number-stepper.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];
const stepper = "[data-proof=stepper] [data-slot=number-stepper]";
const field = `${stepper} input`;

commonSuite("number stepper", ({ open, styles }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";

      test(`the value of ${at} is large, in the mono face and the theme's step`, async () => {
        const page = await open(at);
        const value = await styles(page, field, ["font-size", "font-weight", "font-family", "text-align", "letter-spacing"]);
        assert.equal(value["font-size"], shaped ? "44px" : "32px");
        assert.equal(value["font-weight"], "500");
        assert.match(value["font-family"], /monospace/);
        assert.equal(value["text-align"], "center");
        if (shaped) assert.equal(px(value["letter-spacing"]), -1.76);
        await page.done();
      });

      test(`the buttons of ${at} step by the field's step and stop at its bounds`, async () => {
        const page = await open(at);
        const up = page.locator(`${stepper} [data-ui-step="1"]`);
        const down = page.locator(`${stepper} [data-ui-step="-1"]`);
        const read = () => page.locator(field).inputValue();
        assert.equal(await read(), "1.07");
        await up.click();
        assert.equal(await read(), "1.1");
        await up.click();
        assert.equal(await read(), "1.15");
        await up.click();
        assert.equal(await read(), "1.2");
        assert.equal(await up.getAttribute("aria-disabled"), "true", "past the bound is unavailable");
        await up.click({ force: true });
        assert.equal(await read(), "1.2", "the bound holds");
        await down.click();
        assert.equal(await read(), "1.15");
        assert.equal(await up.getAttribute("aria-disabled"), "false");
        for (let n = 0; n < 30; n += 1) await down.click({ force: true });
        assert.equal(await read(), "0", "stops at the minimum");
        assert.equal(await down.getAttribute("aria-disabled"), "true");
        await page.done();
      });

      test(`the buttons of ${at} are reached by the keyboard and named`, async () => {
        const page = await open(at);
        await page.locator(`${stepper} [data-ui-step="-1"]`).focus();
        assert.equal(await page.evaluate(() => document.activeElement.getAttribute("aria-label")), "Lower the price by 5 cents");
        await page.keyboard.press("Enter");
        assert.equal(await page.locator(field).inputValue(), "1.05");
        await page.keyboard.press("Tab");
        assert.equal(await page.evaluate(() => document.activeElement.name), "proof-price", "the value is next");
        await page.keyboard.press("ArrowUp");
        assert.equal(await page.locator(field).inputValue(), "1.1", "the field's own arrow keys step as well");
        await page.keyboard.press("Tab");
        assert.equal(await page.evaluate(() => document.activeElement.getAttribute("aria-label")), "Raise the price by 5 cents");
        await page.done();
      });

      test(`a derived field of ${at} has its label and help tied to the number and the buttons beside it`, async () => {
        const page = await open(at);
        const tied = await page.evaluate(() => {
          const input = document.querySelector("[data-proof=stepper-form] [data-slot=number-stepper] input");
          const label = document.querySelector(`label[for="${input.id}"]`);
          const help = document.getElementById(input.getAttribute("aria-describedby").split(" ")[0]);
          return { label: label?.textContent, help: help?.textContent, buttons: input.closest("[data-slot=number-stepper]").querySelectorAll("button").length };
        });
        assert.deepEqual(tied, { label: "Price per hour", help: "In dollars, in steps of five cents.", buttons: 2 });
        await page.done();
      });

      test(`the stepper of ${at} reads its mode: a 2 px ring on the value and a border the field has none of`, async () => {
        const page = await open(at);
        await page.locator(field).focus();
        const ring = await styles(page, field, ["outline-width", "border-top-color", "background-color"]);
        assert.equal(ring["outline-width"], "2px");
        assert.equal(ring["border-top-color"], null);
        assert.equal(ring["background-color"], null);
        await page.done();
      });
    }
  }

  test("a script-less page draws the number alone, typed into", async () => {
    const page = await open("/details/plain?mode=light", { javaScriptEnabled: false });
    const shown = await page.evaluate(() => [...document.querySelectorAll("[data-proof=stepper] [data-ui-step]")].map((button) => getComputedStyle(button).display));
    assert.deepEqual(shown, ["none", "none"]);
    assert.equal(await page.locator(field).inputValue(), "1.07");
    await page.done();
  });

  for (const width of WIDTHS) {
    test(`the stepper at ${width} px: axe clean, no sideways scroll`, async () => {
      const page = await open("/details?mode=light", { width });
      assert.deepEqual(await axe(page), []);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      assert.ok(over <= 0, `sideways scroll ${over}`);
      await page.done();
    });
  }
});
