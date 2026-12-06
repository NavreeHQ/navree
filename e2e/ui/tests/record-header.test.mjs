// The record header (`AppPage::record`, `leading`, `meta`), `Shell::groups`, stacked
// `KeyValues`, `Grid::align`, `Button::inline`, `ToggleButton::post` and two-line table cells
// in real browsers, against `/record` (a shaped theme) and `/record/plain` (the built-in
// theme), light and dark, at 1440 and 390 px, with axe clean and no sideways scroll.
//
//   cargo run -p ui-proof -- serve          # UI_PROOF_URL, default http://127.0.0.1:8090
//   UI_BROWSERS=chromium,firefox,webkit node --test --test-concurrency=1 tests/record-header.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, contrastOf, near } from "./support/common-page.mjs";

const RECORD_PAGES = ["/record", "/record/plain"];

commonSuite("record header and companion parts", ({ open, styles, token, noSidewaysScroll }) => {
  const header = "[data-slot=page-header][data-variant=record]";

  for (const path of RECORD_PAGES) {
    const shaped = path === "/record";
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;

      test(`record header on ${at} at 1440 px: card surface, leading slot, valid meta after subtitle, single-row actions`, async () => {
        const page = await open(at, { width: 1440 });

        // Surface, border, corner, padding and wide-breakpoint layout.
        const hdr = await styles(page, header, [
          "background-color",
          "border-top-width",
          "border-top-style",
          "border-top-color",
          "border-top-left-radius",
          "padding-top",
          "padding-left",
          "display",
          "align-items",
        ]);
        const surface = await token(page, header, shaped ? "--card" : "--ink-1");
        assert.ok(near(hdr["background-color"], surface), `header bg ${hdr["background-color"]}`);
        assert.equal(hdr["border-top-width"], "1px");
        assert.equal(hdr["border-top-style"], "solid");
        assert.ok(near(hdr["border-top-color"], await token(page, header, "--line")));
        assert.equal(hdr["border-top-left-radius"], shaped ? "16px" : "6px");
        assert.equal(hdr["padding-top"], "12px");
        assert.equal(hdr["padding-left"], "16px");
        assert.equal(hdr["display"], "grid");
        assert.equal(hdr["align-items"], "center");

        // Record title falls back to the page title step.
        const title = await styles(page, `${header} [data-slot=page-title]`, ["font-size", "color"]);
        assert.equal(title["font-size"], shaped ? "28px" : "20px");
        assert.ok(contrastOf(title.color, hdr["background-color"]) >= 4.5, "record title contrast");

        // Actions keep one row at the end of the title row, the subtitle and meta run the full
        // width under both, the leading sits before the title, and meta follows the subtitle as
        // valid HTML (never a `<ul>` inside `<p>`).
        const layout = await page.evaluate((sel) => {
          const root = document.querySelector(sel);
          const heading = root.querySelector(":scope > [data-slot=page-heading]");
          const actions = root.querySelector(":scope > [data-slot=page-actions]");
          const leading = heading.querySelector("[data-slot=page-leading]");
          const row = heading.querySelector("[data-slot=page-title-row]");
          const h1 = row.querySelector(":scope > [data-slot=page-title]");
          const subtitle = heading.querySelector("[data-slot=page-subtitle]");
          const meta = heading.querySelector("[data-slot=meta]");
          const box = (el) => {
            const r = el.getBoundingClientRect();
            return { x: r.x, y: r.y, w: r.width, h: r.height, right: r.right, bottom: r.bottom };
          };
          return {
            heading: { display: getComputedStyle(heading).display },
            row: box(row),
            actions: {
              ...box(actions),
              wrap: getComputedStyle(actions).flexWrap,
              children: [...actions.children].map((c) => box(c)),
            },
            leading: box(leading),
            h1: box(h1),
            subtitle: { ...box(subtitle), tag: subtitle.tagName },
            meta: {
              ...box(meta),
              tag: meta.tagName,
              insideP: Boolean(meta.closest("p")),
              items: meta.querySelectorAll(":scope > li").length,
            },
          };
        }, header);

        assert.equal(layout.heading.display, "contents", "the heading's parts take the grid's cells");
        assert.equal(layout.actions.wrap, "nowrap");
        assert.ok(layout.row.right <= layout.actions.x + 1, "title row before actions");
        const rowMid = layout.row.y + layout.row.h / 2;
        const actionsMid = layout.actions.y + layout.actions.h / 2;
        assert.ok(Math.abs(rowMid - actionsMid) <= 1, `actions centred on the title row: ${actionsMid} vs ${rowMid}`);
        assert.ok(layout.subtitle.right >= layout.actions.right - 1, "subtitle runs under the actions");
        assert.ok(layout.meta.right >= layout.actions.right - 1, "meta runs under the actions");
        assert.ok(layout.subtitle.y >= layout.actions.bottom - 1, "subtitle under the actions");
        assert.ok(Math.abs(layout.subtitle.x - layout.h1.x) <= 1, "subtitle starts under the title");
        for (const child of layout.actions.children) {
          assert.ok(Math.abs(child.y - layout.actions.children[0].y) <= 6, "actions stay on one row");
        }
        assert.ok(layout.leading.right <= layout.h1.x + 1, "leading before title");
        const leadingMid = layout.leading.y + layout.leading.h / 2;
        const titleMid = layout.h1.y + layout.h1.h / 2;
        assert.ok(Math.abs(leadingMid - titleMid) <= 5, `leading centred on title: ${leadingMid} vs ${titleMid}`);
        assert.equal(layout.subtitle.tag, "P");
        assert.equal(layout.meta.tag, "UL");
        assert.equal(layout.meta.insideP, false, "meta ul is never inside subtitle p");
        assert.equal(layout.meta.items, 3);
        assert.ok(layout.meta.y >= layout.subtitle.bottom - 1, "meta comes after subtitle");

        // Sidebar received both groups via `Shell::groups`.
        const groupLabels = await page
          .locator("[data-slot=sidebar] [data-slot=sidebar-group-label]")
          .allTextContents();
        assert.deepEqual(groupLabels, ["Sales", "Views"]);

        await page.done();
      });

      test(`stacked key-values, grid align, inline link, toggle post and two-line cells on ${at}`, async () => {
        const page = await open(at, { width: 1440 });

        // Stacked KeyValues: 3 equal columns on desktop, key over value, start-aligned value.
        const kv = "[data-proof=kv-stacked-3] [data-slot=key-values]";
        const kvGrid = await styles(page, kv, ["display", "column-gap", "row-gap"]);
        assert.equal(kvGrid.display, "grid");
        assert.equal(kvGrid["column-gap"], "12px");
        const kvLayout = await page.evaluate((sel) => {
          const pairs = [...document.querySelectorAll(`${sel} > [data-slot=key-value]`)];
          const first = pairs[0];
          return {
            tops: pairs.slice(0, 4).map((p) => Math.round(p.getBoundingClientRect().top)),
            dtBottom: first.querySelector("dt").getBoundingClientRect().bottom,
            ddTop: first.querySelector("dd").getBoundingClientRect().top,
          };
        }, kv);
        assert.ok(Math.abs(kvLayout.tops[0] - kvLayout.tops[1]) <= 1 && Math.abs(kvLayout.tops[1] - kvLayout.tops[2]) <= 1, `3 columns: ${kvLayout.tops}`);
        assert.ok(kvLayout.tops[3] > kvLayout.tops[0] + 20, `row 2 wraps: ${kvLayout.tops}`);
        assert.ok(kvLayout.ddTop >= kvLayout.dtBottom - 1, "key stacked above value");
        const ddStyle = await styles(page, `${kv} dd`, ["font-size", "font-weight", "text-align", "color"]);
        assert.equal(ddStyle["font-size"], "14px");
        assert.equal(ddStyle["font-weight"], "500");
        assert.equal(ddStyle["text-align"], "start");
        assert.ok(near(ddStyle.color, await token(page, kv, "--fg")));

        // Grid::align(Align::Start): cards keep their own heights rather than stretching.
        const gridStyle = await styles(page, "[data-proof=grid-align] [data-slot=grid]", ["align-items"]);
        assert.equal(gridStyle["align-items"], "flex-start");

        // Button::inline(): no control box, start-aligned.
        const inlineLink = await styles(page, "[data-proof=inline-link] [data-slot=button][data-inline]", [
          "padding-top",
          "padding-left",
          "border-top-width",
          "text-align",
          "align-self",
        ]);
        assert.equal(inlineLink["padding-top"], "0px");
        assert.equal(inlineLink["padding-left"], "0px");
        assert.equal(inlineLink["border-top-width"], "0px");
        assert.equal(inlineLink["text-align"], "start");
        assert.equal(inlineLink["align-self"], "flex-start");

        // ToggleButton::post: a ghost button posting through the page's one post form, which carries the token.
        const headerToggle = `${header} button[data-slot=button][data-toggle][data-variant=ghost]`;
        assert.equal(await page.locator(headerToggle).getAttribute("aria-pressed"), "false");
        assert.equal(await page.locator(headerToggle).getAttribute("form"), "ui-post");
        assert.equal(await page.locator(headerToggle).getAttribute("formmethod"), "post");
        assert.equal(await page.locator("form#ui-post[method=post]").count(), 1);
        assert.equal(await page.locator(`${header} form`).count(), 0);

        // Two-line cells in both Table and DataTable: stacked, sub muted in caption step, ellipsis.
        for (const scope of ["[data-proof=table-cell-lines]", "[data-proof=data-table-cell-lines]"]) {
          const cell = `${scope} [data-slot=cell-lines]`;
          const lines = await page.evaluate((sel) => {
            const root = document.querySelector(sel);
            const main = root.querySelector("[data-slot=cell-main]");
            const sub = root.querySelector("[data-slot=cell-sub]");
            return {
              mainBottom: main.getBoundingClientRect().bottom,
              subTop: sub.getBoundingClientRect().top,
            };
          }, cell);
          assert.ok(lines.subTop >= lines.mainBottom - 1, `${scope}: sub under main`);
          const subStyle = await styles(page, `${cell} [data-slot=cell-sub]`, [
            "font-size",
            "color",
            "overflow-x",
            "text-overflow",
          ]);
          assert.equal(subStyle["font-size"], "12px");
          assert.ok(near(subStyle.color, await token(page, cell, "--fg-2")));
          assert.equal(subStyle["text-overflow"], "ellipsis");
        }

        await page.done();
      });

      test(`pressed toggle button on ${at}&starred=1: aria-pressed true and readable pressed surface`, async () => {
        const page = await open(`${at}&starred=1`, { width: 1440 });
        const btn = `${header} button[data-slot=button][data-toggle][aria-pressed=true]`;
        assert.equal(await page.locator(btn).count(), 1);
        const pressed = await styles(page, btn, ["background-color", "color"]);
        assert.ok(near(pressed["background-color"], await token(page, header, "--ink-2")));
        assert.ok(near(pressed.color, await token(page, header, "--fg")));
        assert.ok(contrastOf(pressed.color, pressed["background-color"]) >= 4.5);
        await page.done();
      });

      for (const width of WIDTHS) {
        test(`${at} at ${width} px: stacked details collapse cleanly on phones, no sideways scroll, axe clean`, async () => {
          const page = await open(at, { width });
          if (width === 390) {
            const tops = await page.evaluate(() =>
              [...document.querySelectorAll("[data-proof=kv-stacked-3] [data-slot=key-value]")]
                .slice(0, 2)
                .map((el) => el.getBoundingClientRect()),
            );
            assert.ok(tops[1].top >= tops[0].bottom - 1, "stacked key-values collapse to 1 column at 390 px");
          }
          assert.ok(await noSidewaysScroll(page));
          assert.deepEqual(await axe(page), []);
          await page.done();
        });
      }
    }
  }
});
