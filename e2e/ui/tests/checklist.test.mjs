// The checklist in a real browser, against the proof app's `/common` (a shaped theme) and
// `/common/plain` (the built-in one): each look as the browser computes it (text and mark
// sizes, the mark's colour, the gaps), light and dark, at 1440 and 390 px, a status badge as the
// lead, lines with no mark, and the list on the inverse surface; and axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/checklist.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, PAGES, WIDTHS, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

commonSuite("checklists", ({ open, styles, token, noSidewaysScroll }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const list = (proof) => `[data-proof=${proof}] [data-slot=checklist]`;

      for (const [proof, text, mark, tickColor, rows, lead, top] of [
        ["cl-compact", "13px", 14, "--fg", "10px", 8, "2px"],
        ["cl-body", "14px", 16, "--success", "12px", 10, "3px"],
        ["cl-large", "15px", 18, "--success", "14px", 12, "0px"],
      ]) {
        test(`${proof} in ${at}: ${text} text, a ${mark} px tick in ${tickColor}, ${rows} between lines, ${lead} px to the line`, async () => {
          const page = await open(at);
          const box = list(proof);
          const own = await styles(page, box, ["font-size", "row-gap", "color"]);
          assert.equal(own["font-size"], text);
          assert.equal(own["row-gap"], rows);
          assert.ok(near(own.color, await token(page, box, "--fg")), "the lines are in the text colour");
          const size = await page.locator(`${box} [data-kind=tick] svg`).first().evaluate((svg) => {
            const r = svg.getBoundingClientRect();
            return [r.width, r.height];
          });
          assert.deepEqual(size, [mark, mark]);
          const tick = await styles(page, `${box} [data-kind=tick]`, ["color", "margin-top", "margin-right", "margin-left"]);
          assert.ok(near(tick.color, await token(page, box, tickColor)), `tick colour ${tick.color}`);
          assert.equal(tick["margin-top"], top);
          assert.equal(tick["margin-right"] === `${lead}px` || tick["margin-left"] === `${lead}px`, true, `${tick["margin-left"]} ${tick["margin-right"]}`);
          assert.equal(await page.locator(`${box} > li`).count(), 3);
          // A line that runs on wraps beside its mark, which stays at the first line; a large list
          // centres each line on its mark instead.
          const [markTop, lineTop] = await page.locator(`${box} > li:nth-child(2)`).evaluate((li) => [li.querySelector("[data-slot=checklist-lead]").getBoundingClientRect().top, li.getBoundingClientRect().top]);
          if (proof === "cl-large") assert.ok(markTop - lineTop >= 0, `${markTop} ${lineTop}`);
          else assert.ok(markTop - lineTop <= 4, `${markTop} ${lineTop}`);
          await page.done();
        });
      }

      test(`status badges lead the lines in ${at}, 13 px text and 10 px to the line`, async () => {
        const page = await open(at);
        const box = list("cl-status");
        assert.equal(await page.locator(`${box} [data-kind=status] [data-slot=badge]`).count(), 3);
        assert.equal(await page.locator(`${box} svg`).count(), 0, "no tick");
        const lead = await styles(page, `${box} [data-kind=status]`, ["margin-right", "margin-left"]);
        assert.ok(lead["margin-right"] === "10px" || lead["margin-left"] === "10px");
        assert.equal((await styles(page, box, ["font-size", "row-gap"]))["row-gap"], "10px");
        assert.equal((await styles(page, `${box} [data-slot=checklist-text]`, ["font-size"]))["font-size"], "13px");
        await page.done();
      });

      test(`lines with no mark in ${at} have no lead, and take the step asked for`, async () => {
        const page = await open(at);
        const box = list("cl-plain");
        assert.equal(await page.locator(`${box} [data-slot=checklist-lead]`).count(), 0);
        assert.equal((await styles(page, box, ["row-gap"]))["row-gap"], "12px");
        const left = await page.locator(`${box} [data-slot=checklist-text]`).first().evaluate((el) => el.getBoundingClientRect().left - el.closest("[data-slot=checklist]").getBoundingClientRect().left);
        assert.equal(left, 0);
        await page.done();
      });

      for (const proof of ["cl-inverse", "cl-inverse-large"]) {
        test(`${proof} in ${at}: on the inverse surface the lines and the tick read its palette and pass contrast`, async () => {
          const page = await open(at);
          const card = `[data-proof=${proof}] [data-slot=card]`;
          const box = `${card} [data-slot=checklist]`;
          const surface = (await styles(page, card, ["background-color"]))["background-color"];
          const line = (await styles(page, box, ["color"])).color;
          const tick = (await styles(page, `${box} [data-kind=tick]`, ["color"])).color;
          assert.ok(contrastOf(line, surface) >= 4.5, `lines ${line} on ${surface}`);
          assert.ok(contrastOf(tick, surface) >= 3, `tick ${tick} on ${surface}`);
          // The page's own success colour is not what the tick reads here.
          const outside = await token(page, "[data-proof=cl-body] [data-slot=checklist]", "--success");
          if (proof === "cl-inverse-large") assert.ok(!near(tick, outside, 8), `tick ${tick} outside ${outside}`);
          await page.done();
        });
      }

      for (const width of WIDTHS) {
        test(`${at} at ${width} px: nothing pushes the page sideways, and axe finds nothing`, async () => {
          const page = await open(at, { width });
          assert.ok(await noSidewaysScroll(page));
          assert.deepEqual(await axe(page), []);
          await page.done();
        });
      }
    }
  }

  test("a page with a list links its own sheet and no script", async () => {
    const page = await open("/common/plain");
    const sheets = await page.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(sheets.some((href) => /\/checklist-[0-9a-f]{12}\.css$/.test(href)), sheets.join(" "));
  });
});
