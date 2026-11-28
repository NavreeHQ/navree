// A segmented choice and chips in a form, in a real browser, against the proof app's
// `/common/form`: joined segments on a track with the chosen one raised, chips with the chosen
// ones filled, real radios and checkboxes underneath, as the browser computes them in light
// and dark at 1440 and 390 px, with the keys of radios, the label and the group's name, and
// axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/segments.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

commonSuite("segments and chips", ({ open, styles, token, noSidewaysScroll }) => {
  const segments = "[data-slot=toggle-group][data-variant=segmented]";
  const chips = "[data-slot=toggle-group][data-variant=chips]";

  for (const mode of MODES) {
    const at = `/common/form?mode=${mode}`;

    test(`segments in ${at}: real radios named by the field's label, joined on a track`, async () => {
      const page = await open(at);
      assert.equal(await page.locator(segments).getAttribute("role"), "radiogroup");
      assert.equal(await page.locator(segments).getAttribute("aria-label"), "Billed");
      assert.equal(await page.locator("[data-slot=label]", { hasText: "Billed" }).count(), 1);
      assert.deepEqual(await page.locator(`${segments} input`).evaluateAll((all) => all.map((i) => [i.type, i.name, i.value])), [["radio", "period", "month"], ["radio", "period", "quarter"], ["radio", "period", "year"]]);
      const track = await styles(page, segments, ["padding-top", "column-gap", "background-color", "border-top-left-radius", "display"]);
      assert.equal(track["padding-top"], "3px");
      assert.equal(track["column-gap"], "2px");
      assert.ok(near(track["background-color"], await token(page, segments, "--segment-track"), 2), `track ${track["background-color"]}`);
      assert.equal(track["border-top-left-radius"], "999px");
      const item = await styles(page, `${segments} > [data-slot=toggle-group-item]`, ["height", "padding-left", "font-size", "font-weight", "color", "background-color"]);
      assert.equal(item.height, "30px");
      assert.equal(item["padding-left"], "12px");
      assert.equal(item["font-size"], "13px");
      assert.equal(item["font-weight"], "500");
      assert.ok(near(item.color, await token(page, segments, "--fg-2")), `unchosen ink ${item.color}`);
      await page.done();
    });

    test(`choosing a segment in ${at}: it is raised on the track in the segment colour, with its text in the text colour`, async () => {
      const page = await open(at);
      await page.locator(`${segments} [data-slot=toggle-group-item]`, { hasText: "Quarterly" }).click();
      assert.equal(await page.locator(`${segments} input[value=quarter]`).isChecked(), true);
      const on = await styles(page, `${segments} > [data-slot=toggle-group-item]:nth-child(2)`, ["background-color", "color", "box-shadow"]);
      assert.ok(near(on["background-color"], await token(page, segments, "--segment-on"), 2), `raised ${on["background-color"]}`);
      assert.ok(near(on.color, await token(page, segments, "--fg")));
      assert.notEqual(on["box-shadow"], "none");
      assert.ok(contrastOf(on.color, on["background-color"]) >= 4.5);
      const off = await styles(page, `${segments} > [data-slot=toggle-group-item]:nth-child(1)`, ["background-color", "box-shadow"]);
      assert.equal(off["background-color"], null);
      assert.equal(off["box-shadow"], "none");
      await page.done();
    });

    test(`the keys of radios in ${at}: the arrow keys move between segments and choose`, async () => {
      const page = await open(at);
      await page.locator(`${segments} input[value=month]`).focus();
      await page.keyboard.press("ArrowRight");
      assert.equal(await page.locator(`${segments} input[value=quarter]`).isChecked(), true);
      await page.keyboard.press("ArrowRight");
      assert.equal(await page.locator(`${segments} input[value=year]`).isChecked(), true);
      assert.equal((await styles(page, `${segments} > [data-slot=toggle-group-item]:nth-child(3)`, ["outline-style"]))["outline-style"], "solid");
      await page.done();
    });

    test(`chips in ${at}: each a pill with a line round it, the chosen ones filled with the accent, one chip or many`, async () => {
      const page = await open(at);
      assert.equal(await page.locator(chips).count(), 2);
      assert.deepEqual(await page.locator(`${chips}`).nth(0).locator("input").evaluateAll((all) => all.map((i) => i.type)), ["radio", "radio", "radio"]);
      assert.deepEqual(await page.locator(`${chips}`).nth(1).locator("input").evaluateAll((all) => all.map((i) => i.type)), ["checkbox", "checkbox", "checkbox"]);
      const chip = await styles(page, `${chips} > [data-slot=toggle-group-item]`, ["height", "padding-left", "border-top-width", "border-top-color", "border-top-left-radius", "background-color", "color", "font-size"]);
      assert.equal(chip.height, "32px");
      assert.equal(chip["padding-left"], "12px");
      assert.equal(chip["border-top-width"], "1px");
      assert.ok(near(chip["border-top-color"], await token(page, chips, "--line-2")), `line ${chip["border-top-color"]}`);
      assert.equal(chip["border-top-left-radius"], "999px");
      assert.ok(near(chip["background-color"], await token(page, chips, "--card")), `fill ${chip["background-color"]}`);
      assert.ok(near(chip.color, await token(page, chips, "--fg-1")));
      assert.equal(chip["font-size"], "13px");
      assert.equal((await styles(page, `${chips}`, ["column-gap"]))["column-gap"], "8px");
      // Choosing one of one: filled. Choosing two of many: both filled, and one can be unchosen.
      await page.locator(`${chips}`).nth(0).locator("[data-slot=toggle-group-item]", { hasText: "Pune" }).click();
      const filled = await styles(page, `${chips} > [data-slot=toggle-group-item]:nth-child(2)`, ["background-color", "color", "border-top-color"]);
      assert.ok(near(filled["background-color"], await token(page, chips, "--accent")), `filled ${filled["background-color"]}`);
      assert.ok(near(filled.color, await token(page, chips, "--accent-ink")));
      assert.ok(contrastOf(filled.color, filled["background-color"]) >= 4.5);
      const many = page.locator(`${chips}`).nth(1);
      await many.locator("[data-slot=toggle-group-item]", { hasText: "Mumbai" }).click();
      await many.locator("[data-slot=toggle-group-item]", { hasText: "Chennai" }).click();
      assert.deepEqual(await many.locator("input").evaluateAll((all) => all.map((i) => i.checked)), [true, false, true]);
      await many.locator("[data-slot=toggle-group-item]", { hasText: "Mumbai" }).click();
      assert.deepEqual(await many.locator("input").evaluateAll((all) => all.map((i) => i.checked)), [false, false, true]);
      await page.done();
    });
  }

  for (const width of WIDTHS) {
    test(`/common/form at ${width} px: nothing pushes the page sideways, and axe finds nothing`, async () => {
      const page = await open("/common/form?mode=dark", { width });
      assert.ok(await noSidewaysScroll(page));
      assert.deepEqual(await axe(page), []);
      await page.done();
    });
  }

  test("a page with segments links their sheet and the menus module's, and a plain toggle group does not link the segments", async () => {
    const page = await open("/common/form");
    const sheets = await page.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(sheets.some((href) => /\/segments-[0-9a-f]{12}\.css$/.test(href)), sheets.join(" "));
    const plain = await open("/menus");
    const others = await plain.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(!others.some((href) => /\/segments-/.test(href)), others.join(" "));
  });
});
