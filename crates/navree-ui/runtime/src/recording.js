// A recording, for the activity module: an `<audio preload="none">` with the toolkit's own
// controls beside it, a play button, a track and the time. This plays and pauses the audio
// from the button, keeps one recording playing at a time, and moves the track's fill, the
// time and the button's pressed state as the audio plays. With no script the browser's own
// player shows instead. It is delegated from `document`, so a morph needs no wiring.
import { all, attr, closest, every, on, set } from "./dom.js";

const BOX = "[data-slot=recording]";

/** `seconds` as people read a duration: "6:12", "1:02:45". @param {number} seconds */
function clock(seconds) {
  const whole = Math.max(0, Math.floor(seconds || 0));
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const rest = String(whole % 60).padStart(2, "0");
  return hours ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}` : `${minutes}:${rest}`;
}

/** The recording's audio, or null. @param {Element} box @returns {HTMLAudioElement | null} */
const audioOf = (box) => /** @type {HTMLAudioElement | null} */ (all(box, "audio")[0] ?? null);

on(document, "click", (e) => {
  const button = closest(e.target, "[data-slot=recording-play]");
  const box = button && closest(button, BOX);
  const audio = box && audioOf(box);
  if (!audio) return;
  if (!audio.paused && !audio.ended) return audio.pause();
  // One recording at a time: any other that is playing stops.
  for (const other of every(`${BOX} audio`)) {
    const playing = /** @type {HTMLAudioElement} */ (other);
    if (playing !== audio && !playing.paused) playing.pause();
  }
  audio.play().catch(() => {});
});

/** Shows where `audio` is: the button's state, the track's fill and the time. @param {EventTarget | null} target */
function show(target) {
  if (!(target instanceof HTMLAudioElement)) return;
  const box = closest(target, BOX);
  if (!box) return;
  const [button] = all(box, "[data-slot=recording-play]");
  const [track] = all(box, "[data-slot=recording-track]");
  const [fill] = all(box, "[data-slot=recording-fill]");
  const [at] = all(box, "[data-slot=recording-at]");
  const total = Number.isFinite(target.duration) && target.duration > 0 ? target.duration : Number(track && attr(track, "data-seconds")) || 0;
  if (button) set(button, "aria-pressed", String(!target.paused && !target.ended));
  if (fill instanceof HTMLElement) fill.style.width = total ? `${Math.min(100, (target.currentTime / total) * 100)}%` : "0%";
  if (at) at.textContent = clock(target.currentTime);
}

// Media events don't bubble: they are caught on their way down.
for (const type of ["play", "pause", "ended", "timeupdate", "seeked", "loadedmetadata"]) on(document, type, (e) => show(e.target), true);
