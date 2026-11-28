// A brand's mark for a dark surface, in a real browser, against the proof app's
// `/auth-layouts?case=marks`: the brand over the form and the one in the inverse panel, each with
// a mark for a light surface and one for a dark one. In a page that is light, dark, or follows the
// device (the device asking for light and for dark), the mark that shows is the one that suits the
// surface the brand stands on, and the panel, on the inverse surface, shows the other of the two.
//
//   PORT=8151 cargo run -p ui-proof -- serve
//   UI_PROOF_URL=http://127.0.0.1:8151 node --test --test-concurrency=1 tests/brand-marks.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { axe, commonSuite } from "./support/common-page.mjs";

/** Which mark of each brand shows: `[over the form, in the panel]`, by the scheme it is for. */
const showing = (page) =>
  page.evaluate(() => {
    const shown = (root) =>
      ["light", "dark"].filter((scheme) => {
        const mark = root.querySelector(`[data-mark=${scheme}]`);
        const wrapper = mark.closest("[data-slot=brand-mark-scheme]");
        return mark.getBoundingClientRect().width > 0 && getComputedStyle(wrapper).display !== "none";
      });
    return [shown(document.querySelector("[data-slot=auth-brand]")), shown(document.querySelector("[data-slot=auth-aside-foot]"))];
  });

commonSuite("brand marks", ({ open }) => {
  const cases = [
    // The page's mode, the device's own choice, what shows over the form and what in the panel.
    ["light", "light", ["light"], ["dark"]],
    ["light", "dark", ["light"], ["dark"]],
    ["dark", "light", ["dark"], ["light"]],
    ["dark", "dark", ["dark"], ["light"]],
    ["system", "light", ["light"], ["dark"]],
    ["system", "dark", ["dark"], ["light"]],
  ];
  for (const [mode, device, form, panel] of cases) {
    test(`a page in ${mode} mode on a ${device} device shows the ${form} mark over the form and the ${panel} one in the panel`, async () => {
      const page = await open(`/auth-layouts?case=marks&mode=${mode}`, { colorScheme: device });
      assert.deepEqual(await showing(page), [form, panel]);
      await page.done();
    });
  }

  test("the default look, which writes no mode, is dark whatever the device says", async () => {
    for (const device of ["light", "dark"]) {
      const page = await open("/auth-layouts?case=marks&mode=dark", { colorScheme: device });
      assert.equal(await page.evaluate(() => document.documentElement.hasAttribute("data-mode")), false, "no mode is written");
      assert.deepEqual(await showing(page), [["dark"], ["light"]], device);
      await page.done();
    }
  });

  test("the marks are hidden from a screen reader and the brand is named once, axe clean in both modes", async () => {
    for (const mode of ["light", "dark"]) {
      const page = await open(`/auth-layouts?case=marks&mode=${mode}`);
      const names = await page.evaluate(() => [...document.querySelectorAll("[data-slot=site-brand-mark]")].map((mark) => mark.getAttribute("aria-hidden")));
      assert.deepEqual(names, ["true", "true"]);
      assert.deepEqual(await axe(page), [], mode);
      await page.done();
    }
  });
});
