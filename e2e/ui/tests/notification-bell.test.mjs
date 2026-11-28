// The notification bell's panel in a real browser, against the proof app's `/details` (a theme
// that sets the steps and the padding it reads) and `/details/plain` (the built-in one), light
// and dark: the sizes and colours the browser computes for its head, its title, a notification's
// link, words and time, the unread dot and the empty line, each the theme's where the theme sets
// one and the toolkit's where it does not. The panel's markup is the one `NotificationBell`
// writes, in this app written out with the same slots.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/notification-bell.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, WIDTHS, axe, commonSuite, near, px } from "./support/common-page.mjs";

const PAGES = ["/details", "/details/plain"];

commonSuite("notification bell", ({ open, styles, token }) => {
  for (const path of PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/details";
      const bell = "[data-proof=bell] [data-slot=notification-bell]";

      test(`the head of the panel in ${at}: the title in the card title's step, the count and the button beside it`, async () => {
        const page = await open(at);
        const title = await styles(page, `${bell} [data-slot=notification-title]`, ["font-size", "font-weight", "margin-top"]);
        assert.equal(title["font-size"], "14px");
        assert.equal(title["font-weight"], "600");
        const head = await page.evaluate((bell) => {
          const row = document.querySelector(`${bell} [data-slot=notification-head]`);
          const kids = [...row.children].map((child) => child.getBoundingClientRect());
          return { display: getComputedStyle(row).display, kids: kids.map((r) => [Math.round(r.left), Math.round(r.right)]) };
        }, bell);
        assert.equal(head.display, "flex");
        assert.ok(head.kids[0][1] <= head.kids[1][0] && head.kids[1][1] <= head.kids[2][0], `in a row: ${JSON.stringify(head.kids)}`);
        await page.done();
      });

      test(`a notification in ${at}: its link, its words and its time in the theme's steps`, async () => {
        const page = await open(at);
        const item = `${bell} [data-slot=notification][data-unread]`;
        const link = await styles(page, `${item} [data-slot=notification-link]`, ["font-size", "font-weight", "text-decoration-line"]);
        assert.equal(link["font-size"], "14px");
        assert.equal(link["font-weight"], "500");
        assert.equal(link["text-decoration-line"], "none");
        const words = await styles(page, `${item} [data-slot=notification-message]`, ["font-size", "font-weight"]);
        assert.equal(words["font-size"], shaped ? "14px" : "13px", "the small step");
        assert.equal(words["font-weight"], shaped ? "500" : "400");
        const time = await styles(page, `${item} > time`, ["font-size", "font-weight", "font-variant-numeric"]);
        assert.equal(time["font-size"], shaped ? "11px" : "12px", "the caption step");
        assert.equal(time["font-weight"], shaped ? "600" : "400");
        assert.match(time["font-variant-numeric"], /tabular-nums/);
        await page.done();
      });

      test(`the padding of ${at}'s panel is the card's, and a row has a line above it`, async () => {
        const page = await open(at);
        const row = await styles(page, `${bell} [data-slot=notification]`, ["padding-left", "padding-top", "border-top-width", "display", "flex-direction"]);
        assert.equal(px(row["padding-left"]), 16);
        assert.equal(row["border-top-width"], "1px");
        assert.equal(row["flex-direction"], "column");
        const head = await styles(page, `${bell} [data-slot=notification-head]`, ["padding-left"]);
        assert.equal(px(head["padding-left"]), 16);
        await page.done();
      });

      test(`only the unread notification of ${at} has a dot, in the accent`, async () => {
        const page = await open(at);
        const dots = await page.evaluate((bell) =>
          [...document.querySelectorAll(`${bell} [data-slot=notification]`)].map((row) => {
            const link = row.querySelector("[data-slot=notification-link]");
            const style = getComputedStyle(link, "::before");
            return { content: style.content, width: style.width };
          }), bell);
        assert.equal(dots[0].content, '""');
        assert.equal(px(dots[0].width), 7);
        assert.ok(dots[1].content === "none" || dots[1].content === "normal", `the read one has none: ${dots[1].content}`);
        const colour = await page.evaluate((bell) => getComputedStyle(document.querySelector(`${bell} [data-unread] [data-slot=notification-link]`), "::before").backgroundColor, bell);
        assert.ok(colour && colour !== "rgba(0, 0, 0, 0)");
        await page.done();
      });

      test(`the empty panel of ${at} says so, centred in the small step`, async () => {
        const page = await open(at);
        const line = await styles(page, "[data-proof=bell-empty] [data-slot=notification-empty]", ["text-align", "font-size", "padding-top"]);
        assert.equal(line["text-align"], "center");
        assert.equal(line["font-size"], shaped ? "14px" : "13px");
        assert.equal(px(line["padding-top"]), 24);
        await page.done();
      });

      test(`the words and times of ${at} read on the card in both modes`, async () => {
        const page = await open(at);
        const words = await styles(page, `${bell} [data-slot=notification-message]`, ["color"]);
        assert.ok(near(words.color, await token(page, `${bell} [data-slot=notification-message]`, "--fg-2")));
        const time = await styles(page, `${bell} [data-unread] > time`, ["color"]);
        assert.ok(near(time.color, await token(page, `${bell} [data-unread] > time`, "--fg-3")));
        await page.done();
      });
    }
  }

  for (const width of WIDTHS) {
    test(`the panel at ${width} px: axe clean, no sideways scroll`, async () => {
      const page = await open("/details?mode=light", { width });
      assert.deepEqual(await axe(page), []);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      assert.ok(over <= 0, `sideways scroll ${over}`);
      await page.done();
    });
  }
});
