// Plain mono text and medium text in a real browser, against the proof app's `/more` (a shaped
// theme) and `/more/plain` (the built-in one): the face, the size and the colour the browser
// computes, light and dark, and that nothing is drawn behind the mono text, as a chip is.
//
//   cargo run -p ui-proof -- serve
//   node --test --test-concurrency=1 tests/text-looks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { MODES, commonSuite, near } from "./support/common-page.mjs";

export const MORE_PAGES = ["/more", "/more/plain"];

commonSuite("text looks", ({ open, styles, token }) => {
  for (const path of MORE_PAGES) {
    for (const mode of MODES) {
      const at = `${path}?mode=${mode}`;
      const shaped = path === "/more";

      test(`mono text in ${at}: the mono face, the size and colour of the words around it, nothing behind it`, async () => {
        const page = await open(at);
        const card = "[data-proof=text-mono]";
        const around = await styles(page, `${card} p:first-child`, ["font-size", "color", "font-family"]);
        const id = await styles(page, `${card} p:first-child [data-mono]`, ["font-family", "font-size", "color", "background-color", "padding-top", "padding-left", "border-top-left-radius", "border-top-width"]);
        assert.match(id["font-family"], /monospace/);
        assert.doesNotMatch(around["font-family"], /monospace/);
        assert.equal(id["font-size"], around["font-size"], "the size of the sentence");
        assert.deepEqual(id.color, around.color, "the colour of the sentence");
        assert.equal(id["background-color"], null, "no ground");
        assert.equal(id["padding-top"], "0px");
        assert.equal(id["padding-left"], "0px");
        assert.equal(id["border-top-left-radius"], "0px");
        assert.equal(id["border-top-width"], "0px");
        await page.done();
      });

      test(`mono text in a muted line in ${at} keeps the muted size and colour`, async () => {
        const page = await open(at);
        const card = "[data-proof=text-mono]";
        const around = await styles(page, `${card} p[data-variant=muted]`, ["font-size", "color"]);
        const id = await styles(page, `${card} p[data-variant=muted] [data-mono]`, ["font-size", "color", "font-family"]);
        assert.equal(around["font-size"], "13px");
        assert.equal(id["font-size"], "13px");
        assert.ok(near(id.color, await token(page, card, "--fg-2")), `muted colour ${id.color}`);
        assert.match(id["font-family"], /monospace/);
        await page.done();
      });

      test(`the code chip in ${at} is still a chip: a ground, a corner and the mono face`, async () => {
        const page = await open(at);
        const chip = await styles(page, "[data-proof=text-mono] [data-slot=code]", ["background-color", "padding-left", "font-family", "font-size"]);
        assert.ok(chip["background-color"], "a ground");
        assert.notEqual(chip["padding-left"], "0px");
        assert.match(chip["font-family"], /monospace/);
        assert.equal(chip["font-size"], "12px");
        await page.done();
      });

      test(`a page's subtitle in ${at} holds mono text in its own size and colour`, async () => {
        const page = await open(at);
        const line = "[data-slot=page-subtitle]";
        const around = await styles(page, line, ["font-size", "color", "font-family"]);
        const id = await styles(page, `${line} [data-mono]`, ["font-size", "color", "font-family", "background-color"]);
        assert.match(id["font-family"], /monospace/);
        assert.doesNotMatch(around["font-family"], /monospace/);
        assert.equal(id["font-size"], around["font-size"]);
        assert.deepEqual(id.color, around.color);
        assert.equal(id["background-color"], null);
        await page.done();
      });

      test(`a page title in the mono face in ${at}: ${shaped ? "the theme's 26 px at 500" : "the page title's own size and weight"}`, async () => {
        const page = await open(at);
        const title = await styles(page, "[data-slot=page-title]", ["font-family", "font-size", "font-weight"]);
        assert.match(title["font-family"], /monospace/);
        const rem = await page.evaluate(() => Number.parseFloat(getComputedStyle(document.documentElement).fontSize));
        if (shaped) {
          assert.equal(title["font-size"], "26px");
          assert.equal(title["font-weight"], "500");
        } else {
          assert.equal(title["font-size"], `${1.25 * rem}px`);
          assert.equal(title["font-weight"], "600");
        }
        await page.done();
      });

      test(`medium text in ${at}: weight 500, and the colour it had`, async () => {
        const page = await open(at);
        const card = "[data-proof=text-strong]";
        const name = await styles(page, `${card} [data-slot=text]:nth-of-type(1)`, ["font-weight", "color"]);
        assert.equal(name["font-weight"], "500");
        assert.ok(near(name.color, await token(page, card, "--fg-1")), `text colour ${name.color}`);
        const figure = await styles(page, `${card} [data-slot=text]:nth-of-type(2)`, ["font-weight", "font-family"]);
        assert.equal(figure["font-weight"], "500");
        assert.match(figure["font-family"], /monospace/);
        const muted = await styles(page, `${card} [data-slot=text]:nth-of-type(3)`, ["font-weight", "color"]);
        assert.equal(muted["font-weight"], "500");
        assert.ok(near(muted.color, await token(page, card, "--fg-2")), `muted colour ${muted.color}`);
        // Text with no flag keeps the weight of the page.
        const plain = await styles(page, "[data-proof=text-mono] p:first-child", ["font-weight"]);
        assert.equal(plain["font-weight"], "400");
        await page.done();
      });
    }
  }
});
