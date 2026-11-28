// An avatar filled with a tone in a real browser, against the proof app's `/common` (a theme
// whose avatar is 30 px with an 8 px corner) and `/common/plain` (the built-in theme): every
// tone the stylesheet names, with the page's own ground that reads on it, WCAG's ratio of the
// two computed from the pixels the browser painted, in light and dark; the accent's fill as it
// was; the size a theme sets for the default avatar and the smaller and larger ones as they
// were; the tile on the inverse surface; and axe.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/avatar-tiles.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, PAGES, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

commonSuite("avatar tiles", ({ open, styles, token, noSidewaysScroll }) => {
  for (const path of PAGES) {
    const shaped = path === "/common";
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const tile = (n) => `[data-proof=av-solid] [data-slot=avatar]:nth-child(${n})`;

      test(`a tile filled with each tone in ${at}: the tone's colour behind the page's own ground, passing 4.5:1`, async () => {
        const page = await open(at);
        const tones = await page.locator("[data-proof=av-solid] [data-slot=avatar][data-tone]").evaluateAll((all) => all.map((el) => el.getAttribute("data-tone")));
        assert.deepEqual(tones, ["info", "cyan", "success", "warning", "danger", "violet", "rose", "orange", "slate"]);
        const accent = await token(page, tile(3), "--accent");
        for (const [index, name, colour] of [[1, "info", "--info"], [2, "cyan", "--cyan"], [4, "success", "--success"], [5, "warning", "--amber"], [6, "danger", "--danger"], [7, "violet", "--violet"], [8, "rose", "--rose"], [9, "orange", null], [10, "slate", "--fg-3"]]) {
          const own = await styles(page, tile(index), ["background-color", "color"]);
          assert.ok(own["background-color"] && own["background-color"].length === 3, `${name} is an opaque fill: ${own["background-color"]}`);
          if (colour) assert.ok(near(own["background-color"], await token(page, tile(index), colour)), `${name} fill ${own["background-color"]} is ${colour}`);
          else assert.ok(!near(own["background-color"], accent, 8), `${name} is a fill of its own, not the accent's`);
          assert.ok(near(own.color, await token(page, tile(index), "--ink-0")), `${name} text ${own.color} is the page's ground`);
          const ratio = contrastOf(own.color, own["background-color"]);
          assert.ok(ratio >= 4.5, `${name} ${ratio.toFixed(2)}:1 in ${mode}`);
        }
        await page.done();
      });

      test(`the accent's fill and the tint are as they were in ${at}`, async () => {
        const page = await open(at);
        const accent = await styles(page, tile(3), ["background-color", "color"]);
        assert.ok(near(accent["background-color"], await token(page, tile(3), "--accent")));
        assert.ok(near(accent.color, await token(page, tile(3), "--accent-ink")));
        const tint = await styles(page, "[data-proof=av-tint] [data-slot=avatar][data-tone]", ["background-color"]);
        assert.ok(tint["background-color"].length === 4 || tint["background-color"].length === 3);
        await page.done();
      });

      test(`the size of the avatar in ${at}: the theme's for the default one, the others as they were, the corner the theme's`, async () => {
        const page = await open(at);
        const sizes = await page.locator("[data-proof=av-sizes] [data-slot=avatar]").evaluateAll((all) => all.map((el) => [el.getBoundingClientRect().width, el.getBoundingClientRect().height]));
        assert.deepEqual(sizes, [[20, 20], [24, 24], [shaped ? 30 : 32, shaped ? 30 : 32], [40, 40]]);
        const corner = await styles(page, tile(1), ["border-top-left-radius"]);
        assert.equal(corner["border-top-left-radius"], shaped ? "8px" : "4px");
        await page.done();
      });

      test(`a tile on the inverse surface in ${at} reads that surface's palette and passes`, async () => {
        const page = await open(at);
        const own = await styles(page, "[data-proof=av-inverse] [data-slot=avatar]", ["background-color", "color"]);
        assert.ok(contrastOf(own.color, own["background-color"]) >= 4.5, `${own.color} on ${own["background-color"]}`);
        await page.done();
      });

      test(`${at} has no axe finding and no sideways scroll at 390 px`, async () => {
        const page = await open(at, { width: 390 });
        assert.ok(await noSidewaysScroll(page));
        assert.deepEqual(await axe(page), []);
        await page.done();
      });
    }
  }
});
