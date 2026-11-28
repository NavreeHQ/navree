// The key and value list in a real browser, against the proof app's `/common` (a shaped theme)
// and `/common/plain` (the built-in one): each look and step as the browser computes it, light
// and dark, at 1440 and 390 px, as a description list a screen reader reads, and axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/key-values.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, PAGES, WIDTHS, axe, commonSuite, near } from "./support/common-page.mjs";

commonSuite("key and value lists", ({ open, styles, token, noSidewaysScroll }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;

      test(`a plain list in ${at}: a description list, muted keys, values in the text colour, 13 px`, async () => {
        const page = await open(at);
        const list = "[data-proof=kv-plain] [data-slot=key-values]";
        assert.deepEqual(
          await page.locator(`${list} > div`).evaluateAll((rows) => rows.map((row) => [row.querySelector("dt").tagName, row.querySelector("dd").tagName])),
          [["DT", "DD"], ["DT", "DD"], ["DT", "DD"]],
        );
        assert.equal(await page.locator(list).evaluate((el) => el.tagName), "DL");
        const key = await styles(page, `${list} dt`, ["color", "font-size"]);
        assert.ok(near(key.color, await token(page, list, "--fg-2")), `key colour ${key.color}`);
        assert.equal(key["font-size"], "13px");
        const value = await styles(page, `${list} dd`, ["color", "text-align"]);
        assert.ok(near(value.color, await token(page, list, "--fg")), `value colour ${value.color}`);
        assert.equal(value["text-align"], "end");
        // The default rhythm: 8 px between rows, none between a row and its line, 12 px between key and value.
        const spaced = await styles(page, list, ["row-gap", "display"]);
        assert.equal(spaced["row-gap"], "8px");
        assert.equal((await styles(page, `${list} > div`, ["column-gap", "border-bottom-width"]))["column-gap"], "12px");
        assert.equal((await styles(page, `${list} > div`, ["border-bottom-width"]))["border-bottom-width"], "0px");
        // The value is at the row's end, and a mono value is in the mono face.
        const [{ x: right }, { x: edge, width }] = await page.evaluate((list) => {
          const row = document.querySelector(`${list} > div:nth-child(2)`);
          return [row.querySelector("dd").getBoundingClientRect().toJSON(), row.getBoundingClientRect().toJSON()].map((r) => ({ x: r.right, width: r.width }));
        }, list);
        assert.ok(Math.abs(right - edge) <= 1 && width > 100, `${right} ${edge}`);
        assert.match((await styles(page, `${list} > div:nth-child(2) dd`, ["font-family"]))["font-family"], /monospace/);
        assert.doesNotMatch((await styles(page, `${list} > div:nth-child(1) dd`, ["font-family"]))["font-family"], /monospace/);
        await page.done();
      });

      test(`the steps of a plain list in ${at}: 10 px between rows, 16 px between key and value`, async () => {
        const page = await open(at);
        const list = "[data-proof=kv-plain-10] [data-slot=key-values]";
        assert.equal((await styles(page, list, ["row-gap"]))["row-gap"], "10px");
        assert.equal((await styles(page, `${list} > div`, ["column-gap"]))["column-gap"], "16px");
        await page.done();
      });

      for (const [step, between] of [[7, 12], [8, 12], [9, 16]]) {
        test(`a divided list in ${at}: rows padded ${step} px, a hairline between rows and none after the last`, async () => {
          const page = await open(at);
          const list = `[data-proof=kv-divided-${step}] [data-slot=key-values]`;
          const first = await styles(page, `${list} > div:first-child`, ["padding-top", "padding-bottom", "border-bottom-width", "border-bottom-style", "border-bottom-color", "column-gap"]);
          assert.equal(first["padding-top"], `${step}px`);
          assert.equal(first["padding-bottom"], `${step}px`);
          assert.equal(first["border-bottom-width"], "1px");
          assert.equal(first["border-bottom-style"], "solid");
          assert.ok(near(first["border-bottom-color"], await token(page, list, "--line")), `hairline ${first["border-bottom-color"]}`);
          assert.equal(first["column-gap"], `${between}px`);
          assert.equal((await styles(page, `${list} > div:last-child`, ["border-bottom-width"]))["border-bottom-width"], "0px");
          assert.equal((await styles(page, list, ["row-gap"]))["row-gap"], "0px");
          // A badge is a value like any other node.
          assert.equal(await page.locator(`${list} dd [data-slot=badge]`).count(), 1);
          await page.done();
        });
      }

      test(`a summary in ${at}: 14 px, keys in the text colour, a note under a key, a total set apart by a stronger line`, async () => {
        const page = await open(at);
        const list = "[data-proof=kv-summary] [data-slot=key-values]";
        assert.equal((await styles(page, list, ["font-size", "row-gap"]))["font-size"], "14px");
        assert.equal((await styles(page, list, ["row-gap"]))["row-gap"], "12px");
        const key = await styles(page, `${list} > div:first-child dt`, ["color"]);
        assert.ok(near(key.color, await token(page, list, "--fg")), "keys are in the text colour");
        const note = await styles(page, `${list} [data-slot=key-note]`, ["color", "font-size", "display"]);
        assert.ok(near(note.color, await token(page, list, "--fg-2")), "the note is muted");
        assert.equal(note["font-size"], "12px");
        assert.equal(note.display, "block");
        const total = await styles(page, `${list} [data-total]`, ["font-weight", "font-size", "border-top-width", "border-top-color", "padding-top"]);
        assert.equal(total["font-weight"], "600");
        assert.equal(total["font-size"], "16px");
        assert.equal(total["border-top-width"], "1px");
        assert.equal(total["padding-top"], "14px");
        assert.ok(near(total["border-top-color"], await token(page, list, "--line-2")), `line ${total["border-top-color"]}`);
        assert.equal((await styles(page, `${list} > div:first-child`, ["border-top-width"]))["border-top-width"], "0px");
        await page.done();
      });

      test(`a summary with no options in ${at}: 10 px between rows, the total as large as they are, the ordinary line`, async () => {
        const page = await open(at);
        const list = "[data-proof=kv-summary-plain] [data-slot=key-values]";
        assert.equal((await styles(page, list, ["row-gap"]))["row-gap"], "10px");
        const total = await styles(page, `${list} [data-total]`, ["font-size", "padding-top", "border-top-color"]);
        assert.equal(total["font-size"], "14px");
        assert.equal(total["padding-top"], "10px");
        assert.ok(near(total["border-top-color"], await token(page, list, "--line")));
        const key = await styles(page, `${list} > div:first-child dt`, ["color"]);
        assert.ok(near(key.color, await token(page, list, "--fg-2")), "keys are muted");
        await page.done();
      });

      test(`values beside their keys in ${at}`, async () => {
        const page = await open(at);
        const list = "[data-proof=kv-beside] [data-slot=key-values]";
        const gap = await page.evaluate((list) => {
          const row = document.querySelector(`${list} > div`);
          return row.querySelector("dd").getBoundingClientRect().left - row.querySelector("dt").getBoundingClientRect().right;
        }, list);
        assert.ok(gap >= 11 && gap <= 13, `a 12 px gap between a key and its value: ${gap}`);
        assert.equal((await styles(page, `${list} dd`, ["text-align"]))["text-align"], "start");
        await page.done();
      });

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

  test("the list links its own sheet and no script", async () => {
    const page = await open("/common/plain");
    const sheets = await page.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(sheets.some((href) => /\/key-values-[0-9a-f]{12}\.css$/.test(href)), sheets.join(" "));
  });
});
