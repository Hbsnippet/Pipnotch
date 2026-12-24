// Little Companion at rest (the idle/line pill). The look comes from companions.js (13 SVGs),
// the motion is CSS only (companion-motion.css): breathe, blink, a small eye glance.
// No orbit, no rotation (design pack 04). This file only picks WHICH companion is shown and
// its mood class on the wrapper:
//   is-idle     default
//   is-working  something runs: timer/stopwatch, a file conversion
//   is-done     one happy hop when a timer, conversion or Claude finishes (900 ms, then back)
//   is-sleepy   nobody touched the notch for 10 minutes
// It moves in short moments (10 s, class `moving`) and then sits still for 15-25 s: an
// animation that never ends makes the browser redraw 60 times a second, all day. Each moment
// starts and ends in the neutral pose, so nothing jumps. No JS animation loop, only this timer.
// Settings → Appearance → "Companion animation" off = class `still`: never moves.
const companion = (() => {
  const wrap = document.querySelector(".companion-wrap");
  const SLEEP_MS = 10 * 60 * 1000;
  const MOVE_MS = 10200; // = the durations in styles.css (3 breaths of 3.4 s)
  let shown = null, working = false, done = false, doneTimer = 0, lastPoke = Date.now();
  let motion = true, momentTimer = 0;

  function moment(on) {
    clearTimeout(momentTimer);
    wrap.classList.toggle("moving", on);
    momentTimer = setTimeout(() => moment(!on), on ? MOVE_MS : 15000 + Math.random() * 10000);
  }
  moment(true);

  function mood() {
    const sleepy = !working && !done && Date.now() - lastPoke > SLEEP_MS;
    wrap.classList.toggle("is-working", working && !done);
    wrap.classList.toggle("is-done", done);
    wrap.classList.toggle("is-sleepy", sleepy);
    wrap.classList.toggle("is-idle", !working && !done && !sleepy);
  }
  setInterval(mood, 60 * 1000); // notice "sleepy" without any fast timer

  return {
    // Settings → Appearance → Companion (Settings.companion, default "pip").
    show(id) {
      id = companionId(id);
      if (id === shown) return;
      shown = id;
      wrap.innerHTML = companionSvg(id);
      wrap.dataset.id = id;
    },
    setMotion(on) {
      if (on === motion) return;
      motion = on;
      wrap.classList.toggle("still", !on);
      if (on) moment(true);
      else {
        clearTimeout(momentTimer);
        wrap.classList.remove("moving");
      }
    },
    setWorking(on) {
      if (on === working) return;
      working = on;
      mood();
    },
    hop() {
      clearTimeout(doneTimer);
      done = false;
      mood();
      void wrap.offsetWidth; // restart the hop if one is already playing
      done = true;
      mood();
      doneTimer = setTimeout(() => { done = false; mood(); }, 900);
    },
    // The mouse came by: wake up.
    poke() {
      lastPoke = Date.now();
      mood();
    },
  };
})();
companion.show("pip"); // until settings arrive
