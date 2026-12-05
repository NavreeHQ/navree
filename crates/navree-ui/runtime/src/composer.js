// A composer, for the activity module. A form drawn in an activity composer's look submits on
// Ctrl+Enter or Cmd+Enter from any of its fields, as its foot's hint says, and its mention button puts an
// `@` at the caret in the form's text, with a space before it when the word before needs one.
// It is delegated from `document`, so a morph needs no wiring.
import { all, closest, on } from "./dom.js";

on(document, "keydown", (e) => {
  if (e.key !== "Enter" || !(e.ctrlKey || e.metaKey) || e.defaultPrevented || e.isComposing) return;
  const form = /** @type {HTMLFormElement | null} */ (closest(e.target, "form[data-composer]"));
  if (!form) return;
  e.preventDefault();
  HTMLFormElement.prototype.requestSubmit.call(form);
});

on(document, "click", (e) => {
  const button = closest(e.target, "[data-composer-mention]");
  const form = button && closest(button, "form[data-composer]");
  const area = /** @type {HTMLTextAreaElement | undefined} */ (form ? all(form, "textarea")[0] : undefined);
  if (!area) return;
  const start = area.selectionStart ?? area.value.length;
  const end = area.selectionEnd ?? start;
  const before = area.value.slice(0, start);
  area.setRangeText(before && !/\s$/.test(before) ? " @" : "@", start, end, "end");
  area.focus();
  area.dispatchEvent(new Event("input", { bubbles: true }));
});
