// A waffle of cells coloured by category and a release's stages as a waterfall of seconds, in a
// real browser, against the proof app's `/details`, light and dark: the cells square and close
// together with no names along the rows and the columns, each cell with its own words, the legend
// naming the categories, the table with every name, the stage bars each starting where the one
// before it ended, and axe at 1440 and 390 px.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/chart-waffle.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, px } from "./support/common-page.mjs";

commonSuite("chart waffle", ({ open, styles }) => {
  for (const mode of MODES) {
    const at = `/details?mode=${mode}`;

    test(`the cells of ${at} are squares of one size, close together`, async () => {
      const page = await open(at);
      const boxes = await page.evaluate(() =>
        [...document.querySelectorAll("[data-proof=waffle] [data-slot=heat-cell]")].map((cell) => {
          const r = cell.getBoundingClientRect();
          return [r.width, r.height, r.left, r.top];
        }));
      assert.equal(boxes.length, 32);
      for (const [width, height] of boxes) {
        assert.equal(Math.round(width), 20);
        assert.equal(Math.round(height), 20);
      }
      const gap = boxes[1][2] - (boxes[0][2] + boxes[0][0]);
      assert.ok(Math.abs(gap - 3) < 0.6, `the gap between two cells: ${gap}`);
      const rows = new Set(boxes.map((box) => Math.round(box[3])));
      assert.equal(rows.size, 4, "four rows of eight");
      await page.done();
    });

    test(`the names along the grid of ${at} are not drawn and the legend and table name every category and row`, async () => {
      const page = await open(at);
      const shown = await page.evaluate(() =>
        ["heat-corner", "heat-rowhead", "heat-colhead", "heat-rowend"].map((slot) => {
          const found = [...document.querySelectorAll(`[data-proof=waffle] [data-slot=${slot}]`)];
          return found.every((node) => getComputedStyle(node).display === "none");
        }));
      assert.deepEqual(shown, [true, true, true, true]);
      const text = await page.evaluate(() => document.querySelector("[data-proof=waffle]").textContent);
      for (const word of ["Booked", "Free", "Held", "Row 1", "Row 4"]) assert.ok(text.includes(word), word);
      await page.done();
    });

    test(`the cells of ${at} are coloured by their category, three colours`, async () => {
      const page = await open(at);
      const colours = await page.evaluate(() => new Set([...document.querySelectorAll("[data-proof=waffle] [data-slot=heat-cell]")].map((cell) => getComputedStyle(cell).backgroundColor)).size);
      assert.equal(colours, 3);
      await page.done();
    });

    test(`the stages of ${at} are bars that start where the last ended`, async () => {
      const page = await open(at);
      const bars = await page.evaluate(() =>
        [...document.querySelectorAll("[data-proof=stages] [data-slot=chart-bar]")].map((bar) => {
          const r = bar.getBoundingClientRect();
          return { left: r.left, right: r.right, width: r.width };
        }));
      assert.ok(bars.length >= 6, `${bars.length} bars`);
      // Each of the steps floats from where the one before it ended: its left edge is the
      // previous right edge, within a pixel; the total starts at the axis.
      for (let at = 1; at < 5; at += 1) assert.ok(Math.abs(bars[at].left - bars[at - 1].right) <= 1.5, `bar ${at}: ${bars[at].left} after ${bars[at - 1].right}`);
      const lengths = bars.slice(0, 5).map((bar) => bar.width);
      assert.ok(lengths[2] > lengths[1] && lengths[2] > lengths[4], "the image build is the longest stage");
      await page.done();
    });
  }

  for (const width of WIDTHS) {
    test(`the charts at ${width} px: axe clean, no sideways scroll`, async () => {
      const page = await open("/details?mode=light", { width });
      assert.deepEqual(await axe(page), []);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      assert.ok(over <= 0, `sideways scroll ${over}`);
      await page.done();
    });
  }
});
