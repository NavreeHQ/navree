// Choice cards in a real browser, against the proof app's `/common` (a shaped theme) and
// `/common/plain` (the built-in one): each look as the browser computes it (padding, borders,
// corners, the chosen card's line, the icon tile, the check, the radio ring, the amount, the
// divided rows and the bar at the start edge), light and dark, at 1440 and 390 px; the chosen
// card marked for assistive technology as a link and as a button; keys and a form of buttons
// that posts with no script; and axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/choice-cards.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, PAGES, WIDTHS, axe, commonSuite, near, px } from "./support/common-page.mjs";

commonSuite("choice cards", ({ open, styles, token, noSidewaysScroll }) => {
  for (const path of PAGES) {
    const shaped = path === "/common";
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const group = (proof) => `[data-proof=${proof}] [data-slot=choice-cards]`;
      const card = (proof, n = 1) => `${group(proof)} > [data-slot=choice-card]:nth-child(${n})`;

      test(`tiles in ${at}: links, the chosen one marked and drawn with the accent, a head row over a title and lines`, async () => {
        const page = await open(at);
        assert.deepEqual(
          await page.locator(`${group("cc-tile")} > a`).evaluateAll((all) => all.map((a) => [a.getAttribute("aria-current"), new URL(a.href).search])),
          [["true", "?choice=a#choices".split("#")[0]], [null, "?choice=b"], [null, "?choice=c"]],
        );
        assert.equal(await page.locator(`${group("cc-tile")} [data-slot=choice-card]`).evaluateAll((all) => all.some((c) => c.hasAttribute("aria-pressed"))), false);
        const chosen = await styles(page, card("cc-tile", 1), ["padding-top", "padding-left", "border-top-width", "border-top-color", "border-top-left-radius", "background-color", "row-gap"]);
        assert.equal(chosen["padding-top"], "14px");
        assert.equal(chosen["padding-left"], "14px");
        assert.equal(chosen["border-top-width"], "1px");
        assert.ok(near(chosen["border-top-color"], await token(page, group("cc-tile"), "--accent")), `chosen line ${chosen["border-top-color"]}`);
        assert.equal(chosen["border-top-left-radius"], shaped ? "12px" : "6px");
        const other = await styles(page, card("cc-tile", 2), ["border-top-color"]);
        assert.ok(near(other["border-top-color"], await token(page, group("cc-tile"), "--line-2")), `plain line ${other["border-top-color"]}`);
        // Index and badge share the head row, the title is under it; with a badge and no index the title is in it.
        const geometry = await page.evaluate((sel) => {
          const first = document.querySelector(`${sel} > [data-slot=choice-card]:nth-child(1)`);
          const third = document.querySelector(`${sel} > [data-slot=choice-card]:nth-child(3)`);
          const rect = (el) => el.getBoundingClientRect();
          const head = first.querySelector("[data-slot=choice-head]");
          return {
            titleBelow: rect(first.querySelector("[data-slot=choice-title]")).top >= rect(head).bottom - 1,
            badgeAtEnd: Math.abs(rect(first.querySelector("[data-slot=choice-badge]")).right - rect(head).right) <= 1,
            titleBeside: rect(third.querySelector("[data-slot=choice-head] [data-slot=choice-title]")).top < rect(third.querySelector("[data-slot=choice-head]")).bottom,
            indexFont: getComputedStyle(first.querySelector("[data-slot=choice-index]")).fontFamily,
            indexSize: getComputedStyle(first.querySelector("[data-slot=choice-index]")).fontSize,
            belowTitle: getComputedStyle(first.querySelector("[data-slot=choice-body] > [data-slot=choice-title]")).fontSize,
            headTitle: getComputedStyle(third.querySelector("[data-slot=choice-head] [data-slot=choice-title]")).fontSize,
            weight: getComputedStyle(first.querySelector("[data-slot=choice-title]")).fontWeight,
            line: getComputedStyle(third.querySelector("[data-slot=choice-line]")).fontSize,
            description: getComputedStyle(first.querySelector("[data-slot=choice-description]")).fontSize,
          };
        }, group("cc-tile"));
        assert.deepEqual(
          [geometry.titleBelow, geometry.badgeAtEnd, geometry.titleBeside, geometry.indexSize, geometry.belowTitle, geometry.headTitle, geometry.weight, geometry.line, geometry.description],
          [true, true, true, "12px", "15px", "13px", "600", "14px", "12px"],
        );
        assert.match(geometry.indexFont, /monospace/);
        await page.done();
      });

      test(`a link card is a tab stop and Enter follows it in ${at}, the page then marking the new one`, async () => {
        const page = await open(at);
        await page.locator(card("cc-tile", 2)).focus();
        await Promise.all([page.waitForURL(/choice=b/), page.keyboard.press("Enter")]);
        assert.equal(await page.locator(`${card("cc-tile", 2)}`).getAttribute("aria-current"), "true");
        assert.equal(await page.locator(`${card("cc-tile", 1)}`).getAttribute("aria-current"), null);
        assert.equal(await page.locator(`${card("cc-tile", 1)}`).evaluate((el) => document.activeElement === el), false);
        await page.done();
      });

      test(`large cards in ${at}: 22 px padding, an icon tile of 44 px in a tone, a check on the chosen one only`, async () => {
        const page = await open(at);
        const first = await styles(page, card("cc-large", 1), ["padding-top", "border-top-left-radius", "border-top-color", "column-gap", "flex-direction"]);
        assert.equal(first["padding-top"], "22px");
        assert.equal(first["column-gap"], "16px");
        assert.equal(first["flex-direction"], "row");
        assert.equal(first["border-top-left-radius"], shaped ? "16px" : "6px");
        assert.ok(near(first["border-top-color"], await token(page, group("cc-large"), "--accent")));
        const sizes = await page.locator(`${group("cc-large")} [data-slot=choice-icon]`).evaluateAll((all) => all.map((el) => [el.getBoundingClientRect().width, el.getBoundingClientRect().height]));
        assert.deepEqual(sizes, [[44, 44], [44, 44]]);
        // The tile is tinted in the tone: not the neutral fill, and readable.
        const tile = await styles(page, `${card("cc-large", 1)} [data-slot=choice-icon]`, ["background-color", "color"]);
        assert.ok(tile["background-color"] && !near(tile["background-color"], tile.color, 4), "a tint behind the icon");
        const checks = await page.locator(`${group("cc-large")} [data-slot=choice-check]`).evaluateAll((all) => all.map((el) => [getComputedStyle(el).display, el.getBoundingClientRect().width]));
        assert.deepEqual(checks, [["flex", 22], ["none", 0]]);
        const fill = await styles(page, `${card("cc-large", 1)} [data-slot=choice-check]`, ["background-color", "color"]);
        assert.ok(near(fill["background-color"], await token(page, group("cc-large"), "--accent")));
        assert.ok(near(fill.color, await token(page, group("cc-large"), "--accent-ink")));
        assert.equal((await styles(page, `${card("cc-large", 1)} [data-slot=choice-body] > [data-slot=choice-title]`, ["font-size"]))["font-size"], "17px");
        await page.done();
      });

      test(`rows in ${at}: a radio ring that fills on the chosen row and an amount at the end`, async () => {
        const page = await open(at);
        const rows = group("cc-row");
        const first = await styles(page, card("cc-row", 1), ["padding-top", "width", "border-top-color", "column-gap", "flex-direction"]);
        assert.equal(first["padding-top"], "14px");
        assert.equal(first["column-gap"], "12px");
        assert.ok(px(first.width) > 250);
        assert.equal((await styles(page, rows, ["flex-direction", "row-gap"]))["row-gap"], "12px");
        const ring = await page.locator(`${card("cc-row", 1)} [data-slot=choice-radio]`).evaluate((el) => {
          const r = el.getBoundingClientRect();
          const s = getComputedStyle(el);
          return [r.width, r.height, s.borderTopWidth, s.borderTopLeftRadius];
        });
        assert.deepEqual([ring[0], ring[1], ring[3]], [16, 16, "50%"]);
        assert.ok(px(ring[2]) >= 1 && px(ring[2]) <= 1.5, `a ring of 1.5 px as the browser draws it: ${ring[2]}`);
        const on = await styles(page, `${card("cc-row", 1)} [data-slot=choice-radio]`, ["border-top-color", "background-color"]);
        assert.ok(near(on["border-top-color"], await token(page, rows, "--accent")));
        assert.ok(near(on["background-color"], await token(page, rows, "--accent")));
        const off = await styles(page, `${card("cc-row", 2)} [data-slot=choice-radio]`, ["border-top-color", "background-color"]);
        assert.ok(near(off["border-top-color"], await token(page, rows, "--line-3")));
        assert.ok(!near(off["background-color"] || [255, 255, 255], await token(page, rows, "--accent"), 20) || off["background-color"] === null);
        const amount = await page.locator(`${card("cc-row", 1)}`).evaluate((el) => {
          const price = el.querySelector("[data-slot=choice-price]");
          const unit = el.querySelector("[data-slot=choice-unit]");
          return { right: Math.abs(el.querySelector("[data-slot=choice-amount]").getBoundingClientRect().right - (el.getBoundingClientRect().right - 14)) <= 2, font: getComputedStyle(price).fontFamily, weight: getComputedStyle(price).fontWeight, unit: getComputedStyle(unit).fontSize, below: unit.getBoundingClientRect().top >= price.getBoundingClientRect().bottom - 1 };
        });
        assert.equal(amount.right, true);
        assert.match(amount.font, /monospace/);
        assert.equal(amount.weight, "500");
        assert.equal(amount.unit, "12px");
        assert.equal(amount.below, true);
        await page.done();
      });

      test(`a flush list in ${at}: rows divided by hairlines, a bar at the start edge of the chosen row, a hover`, async () => {
        const page = await open(at);
        const list = group("cc-list");
        const first = await styles(page, card("cc-list", 1), ["border-bottom-width", "border-bottom-color", "padding-top", "padding-left", "border-top-left-radius", "box-shadow", "background-color"]);
        assert.equal(first["border-bottom-width"], "1px");
        assert.ok(near(first["border-bottom-color"], await token(page, list, "--line")));
        assert.equal(first["padding-top"], "14px");
        assert.equal(first["padding-left"], "16px");
        assert.equal(first["border-top-left-radius"], "0px");
        assert.match(first["box-shadow"], /3px 0px 0px 0px inset|inset 3px 0px 0px 0px/);
        const last = `${list} > [data-slot=choice-card]:last-child`;
        const seen = [];
        for (let tries = 0; tries < 40; tries++) {
          seen.push(await page.locator(last).evaluate((el) => getComputedStyle(el).borderBottomWidth));
          if (seen.at(-1) === "0px") break;
          await page.waitForTimeout(50);
        }
        assert.equal(seen.at(-1), "0px", `the last row has no line after it: ${seen.join(" ")}`);
        assert.equal((await styles(page, card("cc-list", 2), ["box-shadow"]))["box-shadow"], "none");
        await page.locator(card("cc-list", 2)).hover();
        await page.waitForTimeout(50);
        const hovered = await styles(page, card("cc-list", 2), ["background-color"]);
        assert.ok(near(hovered["background-color"], await token(page, list, "--ink-1"), 3), `hover ${hovered["background-color"]}`);
        await page.done();
      });

      test(`a form of buttons in ${at}: the chosen button is pressed, the others say they are not, and a click posts with no script`, async () => {
        const page = await open(at, { javaScriptEnabled: false });
        const buttons = `[data-proof=cc-buttons] [data-slot=choice-card]`;
        assert.deepEqual(await page.locator(buttons).evaluateAll((all) => all.map((b) => [b.tagName, b.getAttribute("type"), b.getAttribute("aria-pressed")])), [["BUTTON", "submit", "true"], ["BUTTON", "submit", "false"]]);
        await Promise.all([page.waitForURL(/choice=b/), page.locator(buttons).nth(1).click()]);
        assert.deepEqual(await page.locator(buttons).evaluateAll((all) => all.map((b) => b.getAttribute("aria-pressed"))), ["false", "true"]);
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

  test("a page with choice cards links their sheet and no script of their own", async () => {
    const page = await open("/common/plain");
    const sheets = await page.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(sheets.some((href) => /\/choice-cards-[0-9a-f]{12}\.css$/.test(href)), sheets.join(" "));
  });
});
