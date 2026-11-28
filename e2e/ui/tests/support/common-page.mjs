// What the browser files of the parts every app draws share: a browser per engine, a page of the
// proof app with its console and content security reports kept, the computed styles of what a
// selector finds (each colour read back as `[r, g, b]`), the colour a theme token has where an
// element sits, WCAG's contrast ratio and axe.
//
//   cargo run -p ui-proof -- serve          # UI_PROOF_URL, default http://127.0.0.1:8090
//   UI_BROWSERS=chromium,firefox,webkit node --test --test-concurrency=1 tests/<file>.test.mjs
//
// UI_SHOTS=<dir> also saves a screenshot of every page opened.

import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { after, afterEach, before, describe } from "node:test";
import { chromium, firefox, webkit } from "playwright";
import { launch } from "./launch.mjs";

export const BASE = process.env.UI_PROOF_URL || "http://127.0.0.1:8090";
const require = createRequire(import.meta.url);
const axeSource = readFileSync(require.resolve("axe-core/axe.min.js"), "utf8");
const ENGINES = { chromium, firefox, webkit };
const NAMES = (process.env.UI_BROWSERS || "chromium").split(",").filter((n) => ENGINES[n]);
const SHOTS = process.env.UI_SHOTS;
if (SHOTS) mkdirSync(SHOTS, { recursive: true });

export const PAGES = ["/common", "/common/plain"];
export const MODES = ["light", "dark"];
export const WIDTHS = [1440, 390];

/** WCAG's ratio of two colours given as `[r, g, b]`. */
export const contrastOf = (a, b) => {
  const lum = ([r, g, bl]) => {
    const c = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
    return 0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(bl);
  };
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};

/** Whether two colours are within `by` of each other in every channel. */
export const near = (a, b, by = 2) => Boolean(a && b) && [0, 1, 2].every((i) => Math.abs(a[i] - b[i]) <= by);

/** Pixels, as a number: `"13px"` is 13. */
export const px = (value) => Number.parseFloat(value);

export async function axe(page) {
  await page.evaluate(axeSource);
  return page.evaluate(async () => {
    const out = await window.axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"] });
    return out.violations.map((v) => `${v.id}: ${v.nodes.slice(0, 3).map((n) => n.target.join(" ")).join(" | ")}`);
  });
}

/**
 * Runs `body` once for each engine asked for, with the helpers a case uses:
 * `open(path, options)`, `styles(page, selector, props)`, `token(page, selector, name)`,
 * `noSidewaysScroll(page)` and `shot(page, file)`.
 */
export function commonSuite(title, body) {
  for (const name of NAMES) {
    describe(`${title} (${name})`, { concurrency: false }, () => {
      let browser;
      before(async () => {
        browser = await launch(ENGINES[name]);
        const warm = await browser.newContext();
        await (await warm.newPage()).goto(BASE + "/common", { timeout: 120000 });
        await warm.close();
      });
      after(() => browser.close());
      const contexts = [];
      afterEach(async () => {
        for (const context of contexts.splice(0)) await context.close().catch(() => {});
      });

      /**
       * A page on the proof app. Console errors, page errors and content security policy reports
       * are kept in `page.problems`; `page.done()` asserts there are none.
       */
      async function open(path, options = {}) {
        const { width = 1440, ...rest } = options;
        const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: "reduce", ...rest });
        contexts.push(context);
        const page = await context.newPage();
        page.problems = [];
        page.on("console", (m) => {
          if (name === "webkit" && /Refused to apply a stylesheet/.test(m.text())) return;
          if (m.type() === "error" && !/Failed to load resource|404/.test(m.text())) page.problems.push(m.text());
        });
        page.on("pageerror", (e) => page.problems.push("pageerror: " + e.message));
        page.scripted = rest.javaScriptEnabled !== false;
        if (page.scripted) {
          await page.addInitScript(() => {
            document.addEventListener("securitypolicyviolation", (e) => {
              (window.__csp ||= []).push(e.violatedDirective + " " + e.blockedURI);
            });
          });
        }
        page.done = async () => {
          if (page.scripted) assert.deepEqual(await page.evaluate(() => window.__csp || []), [], "no content security policy report");
          assert.deepEqual(page.problems, [], "no console or page error");
        };
        await page.goto(BASE + path, { waitUntil: "load" });
        // Two frames, so what a sheet or a font changed on load has settled before anything is read.
        if (page.scripted) await page.evaluate(() => document.fonts.ready.then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))));
        if (SHOTS) await page.screenshot({ path: join(SHOTS, `${name}-${path.replace(/[^a-z0-9]+/gi, "_")}-${width}.png`), fullPage: true });
        return page;
      }

      /** The computed style of the first element `selector` finds; each colour is read back as `[r, g, b]`. */
      const styles = (page, selector, props) =>
        page.evaluate(
          async ([selector, props]) => {
            // Two frames first: what a click or a key just changed has finished changing.
            await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
            const found = document.querySelector(selector);
            if (!found) throw new Error(`no ${selector}`);
            const style = getComputedStyle(found);
            const canvas = document.createElement("canvas");
            canvas.width = canvas.height = 1;
            const ctx = canvas.getContext("2d", { willReadFrequently: true });
            const rgb = (value) => {
              ctx.clearRect(0, 0, 1, 1);
              ctx.fillStyle = "#000";
              ctx.fillStyle = value;
              ctx.fillRect(0, 0, 1, 1);
              const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
              if (a === 0) return null;
              return a === 255 ? [r, g, b] : [r, g, b, a / 255];
            };
            const out = {};
            for (const prop of props) {
              const value = style.getPropertyValue(prop);
              out[prop] = /color$/.test(prop) || prop === "background-color" ? rgb(value) : value;
            }
            return out;
          },
          [selector, props],
        );

      /** The colour a token (`--fg-2`) has where the first element `selector` finds sits, as `[r, g, b]`. */
      const token = (page, selector, name) =>
        page.evaluate(
          async ([selector, name]) => {
            await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
            const found = document.querySelector(selector);
            if (!found) throw new Error(`no ${selector}`);
            const probe = document.createElement("span");
            probe.style.color = `var(${name})`;
            found.append(probe);
            const value = getComputedStyle(probe).color;
            probe.remove();
            const canvas = document.createElement("canvas");
            canvas.width = canvas.height = 1;
            const ctx = canvas.getContext("2d", { willReadFrequently: true });
            ctx.fillStyle = value;
            ctx.fillRect(0, 0, 1, 1);
            const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
            return [r, g, b];
          },
          [selector, name],
        );

      const noSidewaysScroll = (page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1);

      body({ name, open, styles, token, noSidewaysScroll });
    });
  }
}
