// A meter in a card that has a title of its own, in a real browser, against the proof app's `/more`
// and `/more/plain`: pill ends, a segment in a soft mix of its colour and its key in the legend, and
// no title or "Show table" switch of its own with the table kept for assistive technology, light and
// dark.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/meter-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("meter looks", ({ open, styles }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;

      test(`a soft segment in ${at} is half its colour mixed into the surface, and so is its key`, async () => {
        const page = await open(at);
        const design = "[data-proof=meter-design]";
        const read = await page.evaluate((design) => {
          const canvas = document.createElement("canvas");
          canvas.width = canvas.height = 1;
          const ctx = canvas.getContext("2d", { willReadFrequently: true });
          const rgb = (value) => {
            ctx.clearRect(0, 0, 1, 1);
            ctx.fillStyle = value;
            ctx.fillRect(0, 0, 1, 1);
            const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
            return [r, g, b];
          };
          const rects = [...document.querySelectorAll(`${design} [data-slot=seg]`)];
          const keys = [...document.querySelectorAll(`${design} [data-slot=chart-key]`)];
          const expected = (element) => {
            const probe = document.createElement("div");
            probe.style.setProperty("--c", getComputedStyle(element).getPropertyValue("--c"));
            probe.style.background = "color-mix(in oklab,var(--c) 50%,var(--surface,var(--ink-0)))";
            element.closest("[data-slot=chart]").append(probe);
            const value = getComputedStyle(probe).backgroundColor;
            probe.remove();
            return rgb(value);
          };
          return {
            full: rgb(getComputedStyle(rects[0]).fill),
            soft: rgb(getComputedStyle(rects[1]).fill),
            softExpected: expected(rects[1]),
            fullKey: rgb(getComputedStyle(keys[0]).backgroundColor),
            softKey: rgb(getComputedStyle(keys[1]).backgroundColor),
            softKeyExpected: expected(keys[1]),
          };
        }, design);
        assert.notDeepEqual(read.full, read.soft, "the soft segment is not the full colour");
        assert.ok(near(read.soft, read.softExpected, 2), `segment ${read.soft} against ${read.softExpected}`);
        assert.notDeepEqual(read.fullKey, read.softKey, "the key is soft too");
        assert.ok(near(read.softKey, read.softKeyExpected, 2), `key ${read.softKey} against ${read.softKeyExpected}`);
        await page.done();
      });

      test(`a pill meter in ${at}: the bar is clipped to pill ends 12 px high, and the plain one has square corners`, async () => {
        const page = await open(at);
        const pill = await styles(page, "[data-proof=meter-design] [data-slot=seg-bar]", ["clip-path", "height"]);
        assert.match(pill["clip-path"], /99px/);
        assert.equal(pill.height, "12px");
        const plain = await styles(page, "[data-proof=meter-plain] [data-slot=seg-bar]", ["clip-path", "height"]);
        assert.doesNotMatch(plain["clip-path"], /99px/);
        assert.equal(plain.height, "24px");
        await page.done();
      });

      test(`a meter with no title or switch in ${at} draws neither, keeps its table for a screen reader and the card's title stands`, async () => {
        const page = await open(at);
        const design = "[data-proof=meter-design]";
        assert.equal(await page.locator(`${design} [data-slot=chart-table-switch]`).count(), 0);
        assert.equal(await page.locator(`${design} [data-slot=chart-table-label]`).count(), 0);
        // The chart's own title is there for assistive technology and takes no room.
        const header = await styles(page, `${design} [data-slot=chart-header]`, ["width", "height", "overflow"]);
        assert.ok(Number.parseFloat(header.width) <= 1 && Number.parseFloat(header.height) <= 1, `visually hidden: ${header.width} x ${header.height}`);
        assert.equal(await page.locator(`${design} [data-slot=chart-table] table`).count(), 1, "the table is in the page");
        assert.ok((await page.locator(`${design} [data-slot=chart-table] table`).innerText()).includes("Maintenance"));
        // The toolkit's own meter keeps both.
        assert.equal(await page.locator("[data-proof=meter-plain] [data-slot=chart-table-switch]").count(), 1);
        assert.ok(await page.locator("[data-proof=meter-plain] [data-slot=chart-title]").isVisible());
        await page.done();
      });
    }
  }
});
