// The details of the shell and of a segmented group a theme sets, in a real browser, against the
// proof app's `/details` (a theme that sets them) and `/details/plain` (the built-in one): the
// sidebar's group label, its links at rest and the current one, the person's row and its
// avatar, a card in the foot slot, a breadcrumb's separator, and a segmented group's track,
// labels and current segment, light and dark.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/shell-details.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];

commonSuite("shell details", ({ open, styles, token }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";
      const dark = mode === "dark";

      test(`the group label in ${at} is the theme's height, space and step`, async () => {
        const page = await open(at);
        const label = await styles(page, "[data-slot=sidebar-group-label]", ["height", "padding-bottom", "padding-left", "font-size", "font-weight"]);
        assert.equal(px(label.height), shaped ? 20 : 32);
        assert.equal(px(label["padding-bottom"]), shaped ? 6 : 0);
        assert.equal(px(label["padding-left"]), shaped ? 10 : 8);
        assert.equal(label["font-size"], "12px");
        assert.equal(label["font-weight"], shaped ? "500" : "400");
        await page.done();
      });

      test(`a link in ${at} has the theme's sides, gap and text colour, the current one its own`, async () => {
        const page = await open(at);
        const rest = "[data-slot=sidebar-item]:not([aria-current])";
        const link = await styles(page, rest, ["padding-left", "column-gap", "color", "height"]);
        assert.equal(px(link["padding-left"]), shaped ? 10 : 8);
        assert.equal(px(link["column-gap"]), shaped ? 10 : 8);
        assert.equal(px(link.height), 32, "the height is the link's own");
        const current = await styles(page, "[data-slot=sidebar-item][aria-current=page]", ["color", "font-weight"]);
        assert.equal(current["font-weight"], "500");
        if (shaped) {
          assert.ok(near(link.color, dark ? [214, 214, 210] : [61, 61, 58]), `rest ${link.color}`);
          assert.ok(near(current.color, dark ? [255, 255, 255] : [10, 10, 10]), `current ${current.color}`);
        } else {
          assert.ok(near(link.color, await token(page, rest, "--fg-2")), `rest ${link.color}`);
          assert.ok(near(current.color, await token(page, rest, "--fg")), `current ${current.color}`);
        }
        await page.done();
      });

      test(`the person's row in ${at}: the theme's height, sides and gap, and an avatar of the theme's size`, async () => {
        const page = await open(at);
        const row = await styles(page, "[data-slot=sidebar-user]", ["height", "padding-left", "column-gap"]);
        assert.equal(px(row.height), shaped ? 44 : 40.5, "the row is its content high without a height");
        assert.equal(px(row["padding-left"]), shaped ? 8 : 4);
        assert.equal(px(row["column-gap"]), shaped ? 10 : 8);
        const avatar = await styles(page, "[data-slot=sidebar-user] [data-slot=avatar]", ["width", "height"]);
        assert.equal(px(avatar.width), shaped ? 30 : 32);
        assert.equal(px(avatar.height), shaped ? 30 : 32);
        await page.done();
      });

      test(`a card in the foot slot in ${at}: ${shaped ? "the theme's corner and padding" : "as any card"}`, async () => {
        const page = await open(at);
        const card = await styles(page, "[data-slot=sidebar-footer-slot] [data-slot=card]", ["border-top-left-radius"]);
        const pad = await styles(page, "[data-slot=sidebar-footer-slot] [data-slot=card-content]", ["padding-top", "padding-left"]);
        const other = await styles(page, "[data-proof=badges] [data-slot=card]", ["border-top-left-radius"]);
        const otherPad = await styles(page, "[data-proof=badges] [data-slot=card-content]", ["padding-top", "padding-left"]);
        if (shaped) {
          assert.equal(px(card["border-top-left-radius"]), 14);
          assert.equal(px(pad["padding-top"]), 14);
          assert.equal(px(pad["padding-left"]), 14);
          assert.notEqual(other["border-top-left-radius"], card["border-top-left-radius"], "a card elsewhere keeps the card's corner");
          assert.equal(px(otherPad["padding-top"]), 16, "a card elsewhere keeps the card's padding");
        } else {
          assert.equal(card["border-top-left-radius"], other["border-top-left-radius"]);
          assert.deepEqual(pad, otherPad);
        }
        await page.done();
      });

      test(`the breadcrumb's separator in ${at}`, async () => {
        const page = await open(at);
        const colour = await page.evaluate(() => {
          const crumb = document.querySelector("[data-slot=breadcrumb] li + li");
          const rgb = getComputedStyle(crumb, "::before").color.match(/\d+(\.\d+)?/g).slice(0, 3).map(Number);
          return rgb;
        });
        if (shaped) {
          assert.ok(near(colour, dark ? [74, 74, 71] : [196, 196, 191]), `separator ${colour}`);
        } else {
          assert.ok(near(colour, await token(page, "[data-slot=breadcrumb]", "--fg-3")), `separator ${colour}`);
        }
        await page.done();
      });

      test(`a segmented group in ${at}: ${shaped ? "40" : "36"} px high, its labels in the theme's step`, async () => {
        const page = await open(at);
        const group = "[data-proof=segments] [data-slot=button-group]";
        const track = await styles(page, group, ["height"]);
        assert.equal(px(track.height), shaped ? 40 : 36);
        const label = await styles(page, `${group} > [data-slot=button]`, ["font-size", "font-weight"]);
        assert.equal(label["font-size"], shaped ? "13px" : "14px");
        assert.equal(label["font-weight"], "500");
        await page.done();
      });

      test(`the current segment of ${at} keeps its line, and a flat group's has none`, async () => {
        const page = await open(at);
        const current = "[data-slot=button-group] > [data-slot=button][aria-current]";
        const kept = await styles(page, `[data-proof=segments] ${current}`, ["border-top-width", "border-top-color"]);
        assert.equal(kept["border-top-width"], "1px");
        assert.ok(kept["border-top-color"], "a line");
        const flat = await styles(page, `[data-proof=segments-flat] ${current}`, ["border-top-width", "border-top-color", "background-color"]);
        assert.equal(flat["border-top-color"], null, "no line");
        assert.ok(flat["background-color"], "the fill stays");
        await page.done();
      });
    }
  }
});
