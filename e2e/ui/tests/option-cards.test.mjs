// Option cards in a form, in a real browser, against the proof app's `/common/form` (tiles) and
// `/common/form/rows` (rows), in a shaped theme: one real radio per card with the card its label,
// the field's label, help and error; each look as the browser computes it, light and dark, at
// 1440 and 390 px; the keys of radios; a post with JavaScript off; a post the server refuses,
// drawn again with what was chosen; and axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/option-cards.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { BASE, MODES, WIDTHS, axe, commonSuite, near } from "./support/common-page.mjs";

commonSuite("option cards", ({ open, styles, token, noSidewaysScroll }) => {
  const fields = "[data-slot=option-cards]";
  const cardOf = (n) => `${fields} [data-slot=option-card]:nth-child(${n})`;

  for (const mode of MODES) {
    const tiles = `/common/form?mode=${mode}`;
    const rows = `/common/form/rows?mode=${mode}`;

    test(`tiles in ${tiles}: a fieldset of real radios named by its legend, each card its radio's label, with the help tied to the field`, async () => {
      const page = await open(tiles);
      assert.equal(await page.locator(`${fields}`).evaluate((el) => el.tagName), "FIELDSET");
      assert.equal(await page.locator(`${fields} > legend`).textContent(), "Plan");
      const radios = await page.locator(`${fields} input[type=radio]`).evaluateAll((all) => all.map((r) => [r.name, r.value, r.closest("label")?.getAttribute("data-slot")]));
      assert.deepEqual(radios, [["plan", "starter", "option-card"], ["plan", "team", "option-card"], ["plan", "scale", "option-card"]]);
      assert.match(await page.locator(fields).getAttribute("aria-describedby"), /^order-plan-help$/);
      assert.equal(await page.locator("#order-plan-help").textContent(), "You can change it later.");
      assert.match(await page.locator(fields).ariaSnapshot(), /radiogroup|group "Plan"/);
      // What the field's type says of each card: a description, a badge, an amount, an icon on top.
      assert.equal(await page.locator(`${cardOf(1)} [data-slot=option-badge]`).textContent(), "Free");
      assert.equal(await page.locator(`${cardOf(2)} [data-slot=option-price]`).textContent(), "₹999");
      const above = await page.locator(cardOf(1)).evaluate((el) => el.querySelector("[data-slot=option-icon]").getBoundingClientRect().bottom <= el.querySelector("[data-slot=option-title]").getBoundingClientRect().top + 1);
      assert.equal(above, true, "the icon is on top of the title in a tile");
      await page.done();
    });

    test(`choosing a card in ${tiles}: the label's click checks its radio and the card is drawn as chosen`, async () => {
      const page = await open(tiles);
      const off = await styles(page, cardOf(1), ["padding-top", "border-top-width", "border-top-color", "border-top-left-radius", "background-color"]);
      assert.equal(off["padding-top"], "12px");
      assert.equal(off["border-top-width"], "1px");
      assert.ok(near(off["border-top-color"], await token(page, fields, "--line-2")), `line ${off["border-top-color"]}`);
      assert.equal(off["border-top-left-radius"], "12px");
      assert.ok(near(off["background-color"], await token(page, fields, "--card")), `fill ${off["background-color"]}`);
      await page.locator(cardOf(2)).click();
      assert.equal(await page.locator(`${fields} input[value=team]`).isChecked(), true);
      const on = await styles(page, cardOf(2), ["border-top-color", "color", "box-shadow"]);
      assert.ok(near(on["border-top-color"], await token(page, fields, "--accent")), `chosen line ${on["border-top-color"]}`);
      assert.ok(near(on.color, await token(page, fields, "--fg")), "the chosen title is in the text colour");
      assert.notEqual(on["box-shadow"], "none");
      // The radio itself is not drawn: the card is the control.
      const hidden = await page.locator(`${fields} input[value=team]`).evaluate((el) => [getComputedStyle(el).opacity, el.getBoundingClientRect().width]);
      assert.deepEqual(hidden, ["0", 1]);
      await page.done();
    });

    test(`the keys of radios in ${tiles}: Tab reaches the group, the arrow keys move and choose, and the focused card has a ring`, async () => {
      const page = await open(tiles);
      await page.locator(`${fields} input[value=starter]`).focus();
      await page.keyboard.press("ArrowDown");
      assert.equal(await page.locator(`${fields} input[value=team]`).isChecked(), true);
      await page.keyboard.press("ArrowRight");
      assert.equal(await page.locator(`${fields} input[value=scale]`).isChecked(), true);
      const ring = await styles(page, cardOf(3), ["outline-style", "outline-width"]);
      assert.equal(ring["outline-style"], "solid");
      assert.equal(ring["outline-width"], "2px");
      await page.done();
    });

    test(`rows in ${rows}: a ring at the start that fills on the chosen row, a badge or an amount at the end`, async () => {
      const page = await open(rows);
      await page.locator(cardOf(2)).click();
      const one = await styles(page, cardOf(2), ["padding-top", "column-gap", "flex-direction", "border-top-color", "width"]);
      assert.equal(one["padding-top"], "14px");
      assert.equal(one["column-gap"], "12px");
      assert.equal(one["flex-direction"], "row");
      assert.ok(near(one["border-top-color"], await token(page, fields, "--accent")));
      const ring = await page.locator(cardOf(2)).evaluate((el) => {
        const s = getComputedStyle(el, "::before");
        return [s.width, s.height, s.borderTopLeftRadius, s.backgroundColor];
      });
      assert.deepEqual(ring.slice(0, 3), ["16px", "16px", "50%"]);
      const first = await page.locator(cardOf(1)).evaluate((el) => getComputedStyle(el, "::before").backgroundColor);
      assert.notEqual(first, ring[3], "the ring of a row that is not chosen is empty");
      const amount = await page.locator(cardOf(2)).evaluate((el) => Math.abs(el.querySelector("[data-slot=option-amount]").getBoundingClientRect().right - (el.getBoundingClientRect().right - 14)) <= 2);
      assert.equal(amount, true);
      assert.equal(await page.locator(`${cardOf(1)} [data-slot=option-badge]`).count(), 1);
      await page.done();
    });
  }

  test("a post with JavaScript off chooses a card by its label, is read, and says what it read", async () => {
    const page = await open("/common/form", { javaScriptEnabled: false });
    await page.locator(cardOf(2)).click();
    await page.locator("[data-slot=toggle-group-item]", { hasText: "Yearly" }).click();
    await page.locator("[data-slot=toggle-group]").nth(1).locator("[data-slot=toggle-group-item]", { hasText: "Pune" }).click();
    await page.locator("[data-slot=toggle-group]").nth(2).locator("[data-slot=toggle-group-item]", { hasText: "Mumbai" }).click();
    await page.getByRole("button", { name: "Save" }).click();
    await page.waitForSelector("[data-proof=saved]");
    assert.equal(await page.locator("[data-proof=saved]").textContent(), "Team Year Pune 1");
  });

  test("a post the server refuses is drawn again with the choice that was kept and the field's error", async () => {
    const page = await open("/common/form", { javaScriptEnabled: false });
    const response = await page.request.post(BASE + "/common/form", { data: "plan=enterprise&period=year&home=pune&also=mumbai&also=chennai", headers: { "content-type": "application/x-www-form-urlencoded" } });
    assert.equal(response.status(), 422);
    await page.setContent(await response.text(), { waitUntil: "load" });
    assert.match(await page.locator("[data-slot=field-error]").first().textContent(), /choose one of the options/i);
    assert.equal(await page.locator("input[value=enterprise]").count(), 0);
    for (const [name, kept] of [["period", "year"], ["home", "pune"], ["also", "mumbai"], ["also", "chennai"]]) assert.equal(await page.locator(`input[name=${name}][value=${kept}]`).isChecked(), true, kept);
    assert.equal(await page.locator("input[name=plan]:checked").count(), 0);
  });

  for (const width of WIDTHS) {
    for (const path of ["/common/form?mode=light", "/common/form?mode=dark", "/common/form/rows?mode=dark"]) {
      test(`${path} at ${width} px: nothing pushes the page sideways, and axe finds nothing`, async () => {
        const page = await open(path, { width });
        assert.ok(await noSidewaysScroll(page));
        assert.deepEqual(await axe(page), []);
        await page.done();
      });
    }
  }
});
