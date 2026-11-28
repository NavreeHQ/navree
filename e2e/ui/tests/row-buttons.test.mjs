// A row action drawn as a button in the row, in a real browser, against the proof app's `/more`
// and `/more/plain`: a ghost link, a destructive outline post, the menu beside them or none, light
// and dark, and the row no taller for them.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/row-buttons.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];
const table = "[data-proof=table-actions]";

commonSuite("row buttons", ({ open, styles, token }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;

      test(`a link in the row in ${at} is a small ghost link named for its row, and its row has no menu`, async () => {
        const page = await open(at);
        const view = `${table} tbody tr:nth-child(1) [data-slot=row-buttons] a`;
        assert.equal(await page.locator(view).getAttribute("aria-label"), "View lease-01");
        assert.equal(await page.locator(view).getAttribute("href"), "/more/lease/1");
        const look = await styles(page, view, ["background-color", "color", "height", "display"]);
        assert.equal(look["background-color"], null, "no fill until hovered");
        assert.ok(near(look.color, await token(page, view, "--ghost-fg")) || near(look.color, await token(page, view, "--fg-2")), `ghost colour ${look.color}`);
        const small = await styles(page, `${table} [data-slot=button][data-size=sm]`, ["height"]);
        assert.equal(look.height, small.height);
        assert.equal(await page.locator(`${table} tbody tr:nth-child(1) [popovertarget]`).count(), 0, "no menu");
        await page.hover(view);
        const hovered = await styles(page, view, ["background-color"]);
        assert.ok(hovered["background-color"], "a ground on hover");
        await page.done();
      });

      test(`a destructive post in the row in ${at} is a destructive outline button in a form, with the menu after it`, async () => {
        const page = await open(at);
        const row = `${table} tbody tr:nth-child(2)`;
        const end = `${row} [data-slot=row-buttons] form button`;
        assert.equal(await page.locator(end).getAttribute("type"), "submit");
        assert.equal(await page.locator(`${row} [data-slot=row-buttons] form`).getAttribute("action"), "/more/lease/2/end");
        assert.equal(await page.locator(`${row} [data-slot=row-buttons] form input[type=hidden]`).count() >= 1, true, "the table's token travels");
        assert.equal(await page.locator(end).getAttribute("data-variant"), "destructive-outline");
        const look = await styles(page, end, ["color", "background-color", "border-top-color"]);
        assert.ok(near(look.color, await token(page, end, "--danger")), `danger colour ${look.color}`);
        assert.equal(look["background-color"], null);
        // The buttons come first, and the menu holds the one action left.
        const order = await page.evaluate((row) => {
          const cell = document.querySelector(`${row} [data-slot=cell-actions]`);
          return [...cell.children].map((child) => child.getAttribute("data-slot") || child.tagName.toLowerCase());
        }, row);
        assert.equal(order[0], "row-buttons", JSON.stringify(order));
        assert.equal(await page.locator(`${row} [popovertarget]`).count(), 1);
        assert.equal(await page.locator(`${row} [data-slot=menu-item]`).count(), 1);
        await page.done();
      });

      test(`a row with only a menu in ${at} keeps its menu button, and the rows are as tall as each other to a pixel`, async () => {
        const page = await open(at);
        assert.equal(await page.locator(`${table} tbody tr:nth-child(3) [data-slot=row-buttons]`).count(), 0);
        assert.equal(await page.locator(`${table} tbody tr:nth-child(3) [popovertarget]`).count(), 1);
        const heights = await page.evaluate((table) => [...document.querySelectorAll(`${table} tbody tr`)].map((row) => Math.round(row.getBoundingClientRect().height)), table);
        assert.ok(Math.max(...heights) - Math.min(...heights) <= 1, `every row is as tall: ${heights}`);
        // The buttons sit on the row's line.
        const [row, button] = await page.evaluate((table) => {
          const tr = document.querySelector(`${table} tbody tr:nth-child(2)`).getBoundingClientRect();
          const b = document.querySelector(`${table} tbody tr:nth-child(2) [data-slot=row-buttons] a`).getBoundingClientRect();
          return [tr.toJSON(), b.toJSON()];
        }, table);
        assert.ok(Math.abs(row.top + row.height / 2 - (button.top + button.height / 2)) <= 2, "centred in the row");
        await page.done();
      });

      test(`the link in the row in ${at} follows with Enter`, async () => {
        const page = await open(at);
        await page.focus(`${table} tbody tr:nth-child(1) [data-slot=row-buttons] a`);
        const [response] = await Promise.all([page.waitForResponse((r) => r.url().includes("/more/lease/1")), page.keyboard.press("Enter")]);
        assert.ok(response.url().endsWith("/more/lease/1"));
        await page.close();
      });
    }
  }
});
