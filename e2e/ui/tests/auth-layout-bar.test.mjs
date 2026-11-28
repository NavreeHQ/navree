// A bar across the top of an auth layout, a wide form column, a panel lined up at its top with a
// foot pinned to its bottom, and the page's own text in the theme's steps for it, in a real
// browser, against the proof app's `/auth-layouts?case=bar` (the steps asked for) and
// `?case=bar-off` (the same layout in the same theme without them), light and dark, at 1440 px
// and at 390 px where the panel is hidden, axe clean with no sideways scroll.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/auth-layout-bar.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, px } from "./support/common-page.mjs";

const box = (page, selector) =>
  page.evaluate((selector) => {
    const found = document.querySelector(selector);
    if (!found) return null;
    const r = found.getBoundingClientRect();
    return { x: r.left, y: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height, shown: getComputedStyle(found).display !== "none" && r.width > 0 };
  }, selector);

commonSuite("auth layout bar", ({ open, styles }) => {
  for (const mode of MODES) {
    const at = (name) => `/auth-layouts?case=${name}&mode=${mode}`;

    test(`the bar of ${mode} mode spans the window above the form and the panel`, async () => {
      const page = await open(at("bar"));
      const bar = await box(page, "[data-slot=auth-header]");
      const aside = await box(page, "[data-slot=auth-aside]");
      const main = await box(page, "[data-slot=auth-main]");
      assert.equal(Math.round(bar.x), 0);
      assert.equal(Math.round(bar.width), 1440);
      assert.ok(bar.bottom <= aside.y + 0.5 && bar.bottom <= main.y + 0.5, `bar ${bar.bottom}, panel ${aside.y}, form ${main.y}`);
      assert.ok(aside.bottom >= main.bottom - 1 && Math.abs(aside.bottom - main.bottom) < 1, "the form's row and the panel's are as tall as each other");
      const root = await box(page, "[data-slot=auth-layout]");
      assert.ok(root.height >= 900 - 1, `the layout fills the window: ${root.height}`);
      await page.done();
    });

    test(`the form column of ${mode} mode is 560 px wide`, async () => {
      const page = await open(at("bar"));
      const body = await box(page, "[data-slot=auth-body]");
      assert.equal(Math.round(body.width), 560);
      await page.done();
    });

    test(`the panel of ${mode} mode lines its content up at its top and pins its foot to its bottom`, async () => {
      const page = await open(at("bar"));
      const aside = await box(page, "[data-slot=auth-aside]");
      const first = await page.evaluate(() => {
        const r = document.querySelector("[data-slot=auth-aside]").firstElementChild.getBoundingClientRect();
        return { top: r.top, bottom: r.bottom };
      });
      const foot = await box(page, "[data-slot=auth-aside-foot]");
      const padding = await styles(page, "[data-slot=auth-aside]", ["padding-top", "padding-bottom"]);
      assert.ok(Math.abs(first.top - (aside.y + px(padding["padding-top"]))) < 1, `content top ${first.top}, panel ${aside.y}`);
      assert.ok(Math.abs(foot.bottom - (aside.bottom - px(padding["padding-bottom"]))) < 1, `foot bottom ${foot.bottom}, panel ${aside.bottom}`);
      assert.ok(foot.y > first.bottom + 40, "the foot is far below the content");
      await page.done();
    });

    test(`the page text of ${mode} mode in the theme's steps, and in the toolkit's when they are not asked for`, async () => {
      for (const [name, steps] of [["bar", true], ["bar-off", false]]) {
        const page = await open(at(name));
        const brand = await styles(page, "[data-slot=auth-brand]", ["font-size", "font-weight"]);
        const heading = await styles(page, "[data-slot=page-title]", ["font-size", "font-weight", "line-height"]);
        const lead = await styles(page, "[data-slot=text][data-variant=muted]", ["font-size", "line-height"]);
        const input = await styles(page, "[data-slot=input]", ["font-size"]);
        const link = await styles(page, "[data-slot=auth-body] [data-slot=button]", ["font-size"]);
        assert.equal(brand["font-size"], steps ? "20px" : "17px", `${name} brand`);
        assert.equal(brand["font-weight"], steps ? "600" : "650");
        assert.equal(heading["font-size"], steps ? "32px" : "20px", `${name} heading`);
        assert.equal(heading["font-weight"], "600");
        if (steps) assert.equal(px(heading["line-height"]), 35.2);
        assert.equal(lead["font-size"], steps ? "15px" : "13px", `${name} lead`);
        assert.equal(input["font-size"], steps ? "15px" : "14px", `${name} input`);
        // The links under the form are buttons here: their own text, whatever the step says.
        assert.equal(link["font-size"], "14px");
        await page.done();
      }
    });
  }

  for (const width of WIDTHS) {
    for (const mode of MODES) {
      test(`the bar layout at ${width} px in ${mode} mode: axe clean, no sideways scroll`, async () => {
        for (const name of ["bar", "bar-off"]) {
          const page = await open(`/auth-layouts?case=${name}&mode=${mode}`, { width });
          const violations = await axe(page);
          assert.deepEqual(violations, [], `${name}: ${violations}`);
          const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          assert.ok(over <= 0, `${name} sideways scroll ${over}`);
          if (width === 390) {
            const aside = await box(page, "[data-slot=auth-aside]");
            assert.equal(aside.shown, false, "the panel is hidden on a phone");
            const bar = await box(page, "[data-slot=auth-header]");
            assert.equal(Math.round(bar.width), 390);
          }
          await page.done();
        }
      });
    }
  }
});
