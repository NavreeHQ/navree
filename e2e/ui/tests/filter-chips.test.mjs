// Filter chips in real browsers, against the proof app's `/record` (a shaped theme) and
// `/record/plain` (the built-in theme): a named nav of real links with optional tone dots,
// counts, the current chip marked and a non-link total chip at the end, as the browser
// computes them in light and dark at 1440 and 390 px, by keyboard and with JavaScript off,
// its stylesheet linked only where used, and axe.
//
//   cargo run -p ui-proof -- serve          # UI_PROOF_URL, default http://127.0.0.1:8090
//   UI_BROWSERS=chromium,firefox,webkit node --test --test-concurrency=1 tests/filter-chips.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const RECORD_PAGES = ["/record", "/record/plain"];

commonSuite("filter chips", ({ open, styles, token, noSidewaysScroll }) => {
  const nav = "[data-proof=filter-chips] [data-slot=filter-chips]";

  for (const path of RECORD_PAGES) {
    const shaped = path === "/record";
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;

      test(`filter chips on ${at}: landmark, real links, tone dots, counts, active state, total, contrast`, async () => {
        const page = await open(at);
        assert.equal(await page.locator(nav).evaluate((el) => el.tagName), "NAV");
        assert.equal(await page.locator(nav).getAttribute("aria-label"), "Filter deals by stage");

        const links = page.locator(`${nav} > a[data-slot=filter-chip]`);
        assert.equal(await links.count(), 4);
        assert.deepEqual(
          await links.evaluateAll((all) =>
            all.map((a) => [
              a.getAttribute("aria-current"),
              a.querySelector("[data-tone]")?.getAttribute("data-tone"),
              a.querySelector("[data-slot=filter-chip-count]")?.textContent,
            ]),
          ),
          [
            ["true", "info", "12"],
            [null, "success", "9"],
            [null, "warning", "4"],
            [null, "danger", "2"],
          ],
        );

        // The total chip sits at the end and is not a link.
        const total = page.locator(`${nav} > [data-slot=filter-chip][data-total]`);
        assert.equal(await total.count(), 1);
        assert.equal(await total.evaluate((el) => el.tagName), "SPAN");
        assert.equal(await total.locator("[data-slot=filter-chip-count]").textContent(), "27");

        // Computed geometry, corners and colours on an idle chip.
        const idleSel = `${nav} > a[data-slot=filter-chip]:nth-child(2)`;
        const idle = await styles(page, idleSel, [
          "height",
          "padding-left",
          "padding-right",
          "border-top-width",
          "border-top-left-radius",
          "border-top-color",
          "background-color",
          "color",
          "font-size",
          "font-weight",
        ]);
        assert.equal(idle.height, "24px");
        assert.equal(idle["padding-left"], "8px");
        assert.equal(idle["padding-right"], "10px");
        assert.equal(idle["border-top-width"], "1px");
        assert.equal(idle["border-top-left-radius"], "999px");
        assert.equal(idle["font-size"], "12px");
        assert.equal(idle["font-weight"], "500");
        const idleSurface = await token(page, nav, shaped ? "--card" : "--ink-1");
        assert.ok(near(idle["background-color"], idleSurface), `idle bg ${idle["background-color"]}`);
        assert.ok(near(idle["border-top-color"], await token(page, nav, "--line-2")));
        assert.ok(near(idle.color, await token(page, nav, "--fg")));
        assert.ok(contrastOf(idle.color, idle["background-color"]) >= 4.5, "idle chip contrast");

        // The active chip stands out on `--ink-3` with `--line-3` border and readable count.
        const currentSel = `${nav} > a[data-slot=filter-chip][aria-current=true]`;
        const current = await styles(page, currentSel, [
          "background-color",
          "border-top-color",
          "color",
        ]);
        assert.ok(near(current["background-color"], await token(page, nav, "--ink-3")));
        assert.ok(near(current["border-top-color"], await token(page, nav, "--line-3")));
        assert.ok(near(current.color, await token(page, nav, "--fg")));
        assert.ok(contrastOf(current.color, current["background-color"]) >= 4.5, "current chip contrast");

        const countStyle = await styles(page, `${currentSel} [data-slot=filter-chip-count]`, [
          "font-weight",
          "font-variant-numeric",
          "color",
        ]);
        assert.equal(countStyle["font-weight"], "600");
        assert.match(countStyle["font-variant-numeric"], /tabular-nums/);
        assert.ok(contrastOf(countStyle.color, current["background-color"]) >= 4.5, "current count contrast");

        // Tone dot: 6x6 round mark in the tone's colour.
        const dot = await styles(page, `${nav} [data-tone=info] [data-slot=badge-dot]`, [
          "width",
          "height",
          "border-top-left-radius",
          "background-color",
        ]);
        assert.equal(dot.width, "6px");
        assert.equal(dot.height, "6px");
        assert.equal(dot["border-top-left-radius"], "50%");
        assert.ok(near(dot["background-color"], await token(page, nav, "--info")));

        await page.done();
      });

      test(`following a chip on ${at}: moves aria-current and keeps focus outline`, async () => {
        const page = await open(at);
        const won = page.locator(`${nav} > a[data-slot=filter-chip]`, { hasText: "Won" });
        await won.focus();
        await page.keyboard.press("Tab");
        await page.keyboard.press("Shift+Tab");
        const focused = await styles(page, `${nav} > a[data-slot=filter-chip]:focus-visible`, ["outline-style"]);
        assert.equal(focused["outline-style"], "solid");
        await Promise.all([page.waitForURL(`**${path}?mode=${mode}&stage=won`), page.keyboard.press("Enter")]);
        assert.deepEqual(
          await page.locator(`${nav} > a[data-slot=filter-chip]`).evaluateAll((all) => all.map((a) => a.getAttribute("aria-current"))),
          [null, "true", null, null],
        );
        await page.done();
      });

      for (const width of WIDTHS) {
        test(`${at} at ${width} px: no sideways scroll and axe clean`, async () => {
          const page = await open(at, { width });
          assert.ok(await noSidewaysScroll(page));
          assert.deepEqual(await axe(page), []);
          await page.done();
        });
      }
    }
  }

  test("chips work as plain links with JavaScript off", async () => {
    const page = await open("/record/plain?mode=light", { javaScriptEnabled: false });
    await Promise.all([
      page.waitForURL("**/record/plain?mode=light&stage=at-risk"),
      page.locator(`${nav} > a[data-slot=filter-chip]`, { hasText: "At risk" }).click(),
    ]);
    assert.deepEqual(
      await page.locator(`${nav} > a[data-slot=filter-chip]`).evaluateAll((all) => all.map((a) => a.getAttribute("aria-current"))),
      [null, null, "true", null],
    );
    await page.done();
  });

  test("a page with filter chips links their sheet, and a page without them does not", async () => {
    const page = await open("/record/plain");
    const sheets = await page.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(sheets.some((href) => /\/filter-chips-[0-9a-f]{12}\.css$/.test(href)), sheets.join(" "));
    const plain = await open("/common/plain");
    const others = await plain.locator("link[rel=stylesheet]").evaluateAll((all) => all.map((link) => link.getAttribute("href")));
    assert.ok(!others.some((href) => /\/filter-chips-/.test(href)), others.join(" "));
  });
});
