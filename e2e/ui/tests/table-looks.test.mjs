// A data table's looks in a real browser, against the proof app's `/more` (a theme whose cards are
// white on a tinted page and which sets a table's row and cell sizes) and `/more/plain` (the
// built-in theme): the body on the card's surface, the sizes a theme gives rows, headings and cells,
// no toolbar and no footer on one page, light and dark.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/table-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near } from "./support/common-page.mjs";

const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("table looks", ({ open, styles, token }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      test(`the sizes of a table in ${at}: ${shaped ? "the theme's 46 px rows, 37 px heading and 12/16 px cells" : "the toolkit's own"}`, async () => {
        const page = await open(at);
        const rem = await page.evaluate(() => Number.parseFloat(getComputedStyle(document.documentElement).fontSize));
        const table = "[data-proof=table-default]";
        const geometry = await page.evaluate((table) => {
          const row = document.querySelector(`${table} tbody tr`).getBoundingClientRect().height;
          const head = document.querySelector(`${table} thead tr`).getBoundingClientRect().height;
          const cell = getComputedStyle(document.querySelector(`${table} tbody td`));
          const heading = getComputedStyle(document.querySelector(`${table} thead th`));
          return {
            row,
            head,
            cellX: [cell.paddingLeft, cell.paddingRight],
            cellY: [cell.paddingTop, cell.paddingBottom],
            headX: [heading.paddingLeft, heading.paddingRight],
            headY: heading.paddingTop,
          };
        }, table);
        if (shaped) {
          assert.ok(Math.abs(geometry.row - 46) <= 1, `a row is 46 px: ${geometry.row}`);
          assert.ok(Math.abs(geometry.head - 37) <= 1, `the heading is 37 px: ${geometry.head}`);
          assert.deepEqual(geometry.cellX, ["16px", "16px"]);
          assert.deepEqual(geometry.cellY, ["12px", "12px"]);
          assert.deepEqual(geometry.headX, ["16px", "16px"]);
          assert.equal(geometry.headY, "0px", "a heading's height is its own");
        } else {
          assert.ok(Math.abs(geometry.row - 3 * rem) <= 1, `a row is 3 rem: ${geometry.row} of ${rem}`);
          assert.ok(Math.abs(geometry.head - 2.75 * rem) <= 1, `the heading is 2.75 rem: ${geometry.head}`);
          assert.deepEqual(geometry.cellX, [`${0.75 * rem}px`, `${0.75 * rem}px`]);
          assert.deepEqual(geometry.cellY, ["0px", "0px"]);
        }
        await page.done();
      });

      test(`the body of a table on a card in ${at} is the card's colour, and one that is not is the page's`, async () => {
        const page = await open(at);
        const onCard = await styles(page, "[data-proof=table-bare] tbody td", ["background-color"]);
        const plain = await styles(page, "[data-proof=table-default] tbody td", ["background-color"]);
        // A theme that gives no card colour has the page's.
        const card = shaped ? "--card" : "--ink-1";
        assert.ok(near(onCard["background-color"], await token(page, "[data-proof=table-bare] tbody td", card)), `on the card: ${onCard["background-color"]}`);
        assert.ok(near(plain["background-color"], await token(page, "[data-proof=table-default] tbody td", "--ink-1")), `on the page: ${plain["background-color"]}`);
        // The headings keep the page's colour either way.
        const head = await styles(page, "[data-proof=table-bare] thead th", ["background-color"]);
        assert.ok(near(head["background-color"], await token(page, "[data-proof=table-bare] thead th", "--ink-1")), `heading: ${head["background-color"]}`);
        if (shaped && mode === "light") {
          assert.notDeepEqual(onCard["background-color"], plain["background-color"], "the card is white and the page tinted");
        }
        // A hovered row keeps its own ground.
        await page.hover("[data-proof=table-bare] tbody tr:nth-child(2) td");
        const hovered = await styles(page, "[data-proof=table-bare] tbody tr:nth-child(2) td", ["background-color"]);
        assert.ok(near(hovered["background-color"], await token(page, "[data-proof=table-bare] tbody td", "--ink-2")), `hovered: ${hovered["background-color"]}`);
        await page.done();
      });

      test(`a table with no toolbar and no footer on one page in ${at} draws neither, and the others still do`, async () => {
        const page = await open(at);
        const count = (selector) => page.locator(selector).count();
        assert.equal(await count("[data-proof=table-default] [data-slot=table-toolbar]"), 1);
        assert.equal(await count("[data-proof=table-default] [data-slot=table-footer]"), 1);
        assert.equal(await count("[data-proof=table-bare] [data-slot=table-toolbar]"), 0);
        assert.equal(await count("[data-proof=table-bare] [data-slot=table-footer]"), 0);
        assert.equal(await count("[data-proof=table-bare] [data-slot=table-search]"), 0);
        // The form is there, so a heading's filter has somewhere to go, and takes no room.
        assert.equal(await count("[data-proof=table-bare] form[data-slot=toolbar-form]"), 1);
        const form = await styles(page, "[data-proof=table-bare] form[data-slot=toolbar-form]", ["display"]);
        assert.equal(form.display, "contents");
        // Several pages keep the footer and its page links, with no toolbar.
        assert.equal(await count("[data-proof=table-paged] [data-slot=table-toolbar]"), 0);
        assert.equal(await count("[data-proof=table-paged] [data-slot=table-footer]"), 1);
        assert.ok((await count("[data-proof=table-paged] [data-slot=pagination]")) >= 1);
        // The card holds the table with nothing above it: the heading is the card's first line.
        const [cardTop, headTop] = await page.evaluate(() => {
          const card = document.querySelector("[data-proof=table-bare] [data-slot=card]");
          const head = document.querySelector("[data-proof=table-bare] thead");
          return [card.getBoundingClientRect().top, head.getBoundingClientRect().top];
        });
        assert.ok(headTop - cardTop < 40, `no toolbar's room above the heading: ${headTop - cardTop}`);
        await page.done();
      });
    }
  }
});
