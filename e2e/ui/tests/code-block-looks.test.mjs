// A code block's looks in a real browser, against the proof app's `/more` and `/more/plain`: no
// header bar with a word on its copy button over the corner, long lines wrapped, plain text with no
// token colours, and the text in the inverse surface's own, light and dark, at 1440 and 390 px.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/code-block-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, commonSuite, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("code block looks", ({ open, styles, token, noSidewaysScroll }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      test(`the design's block in ${at}: no bar, a word on the button at the corner, plain text in the inverse text`, async () => {
        const page = await open(at);
        const block = "[data-proof=code-design] [data-slot=code-block]";
        assert.equal(await page.locator(`${block} [data-slot=code-block-bar]`).count(), 0, "no bar");
        assert.equal(await page.locator(`${block} [data-slot=code-block-language]`).count(), 0, "no caption");
        assert.equal(await page.locator(`${block} [data-t]`).count(), 0, "no token colours");
        const button = `${block} [data-slot=code-block-copy] [data-slot=button]`;
        assert.equal((await page.locator(button).innerText()).trim(), "Copy");
        assert.equal(await page.locator(button).getAttribute("aria-label"), "Copy code");
        // At the block's top corner, at the end of its line.
        const place = await page.evaluate(([block, button]) => {
          const b = document.querySelector(block).getBoundingClientRect();
          const c = document.querySelector(button).getBoundingClientRect();
          return { top: c.top - b.top, end: b.right - c.right, pre: document.querySelector(`${block} pre`).getBoundingClientRect().top - b.top };
        }, [block, button]);
        assert.ok(place.top >= 0 && place.top <= 16, `near the top: ${place.top}`);
        assert.ok(place.end >= 0 && place.end <= 16, `near the end: ${place.end}`);
        assert.ok(place.pre <= 4, `the code starts at the top: ${place.pre}`);
        // The text is the inverse surface's text role, not the page's.
        const text = (await styles(page, `${block} pre`, ["color"])).color;
        assert.ok(near(text, await token(page, `${block} pre`, "--fg-1")), `colour ${text}`);
        const code = (await styles(page, `${block} code`, ["color"])).color;
        assert.ok(near(code, text), "the code reads the block's colour");
        if (shaped) {
          const role = mode === "light" ? [255, 255, 255] : [10, 10, 10];
          assert.ok(near(text, role, 1), `the theme's inverse text ${role}: ${text}`);
        }
        await page.done();
      });

      test(`a block that wraps in ${at} never scrolls sideways, and one that does not does`, async () => {
        const page = await open(at);
        const scroll = (selector) => page.evaluate((selector) => {
          const pre = document.querySelector(selector);
          return [pre.scrollWidth, pre.clientWidth, getComputedStyle(pre).whiteSpace];
        }, selector);
        const [wide, shown, space] = await scroll("[data-proof=code-long] pre");
        assert.ok(wide > shown, "a long line scrolls");
        assert.equal(space, "pre");
        const [wrapWide, wrapShown, wrapSpace] = await scroll("[data-proof=code-wrapped] pre");
        assert.ok(wrapWide <= wrapShown, `a wrapped line fits: ${wrapWide} ${wrapShown}`);
        assert.equal(wrapSpace, "pre-wrap");
        await page.done();
      });

      test(`the toolkit's own block in ${at} is as it was: a bar with its language, colours, an icon to copy`, async () => {
        const page = await open(at);
        const block = "[data-proof=code-default] [data-slot=code-block]";
        assert.equal(await page.locator(`${block} [data-slot=code-block-bar]`).count(), 1);
        assert.equal((await page.locator(`${block} [data-slot=code-block-language]`).innerText()).trim(), "rust");
        assert.ok((await page.locator(`${block} [data-t]`).count()) > 0, "tokens are coloured");
        assert.equal(await page.locator(`${block} [data-slot=code-block-bar] [data-slot=button] svg`).count(), 1, "an icon");
        await page.done();
      });

      for (const width of WIDTHS) {
        test(`the design's block in ${at} at ${width} px keeps the page from scrolling sideways`, async () => {
          const page = await open(at, { width });
          assert.ok(await noSidewaysScroll(page), "no sideways scroll");
          const clear = await page.evaluate(() => {
            const block = document.querySelector("[data-proof=code-design] [data-slot=code-block]").getBoundingClientRect();
            return block.right <= window.innerWidth + 1;
          });
          assert.ok(clear, "inside the window");
          await page.done();
        });
      }
    }
  }
});
