// Little Companion at rest (the idle/line pill). The look comes from companions.js (13 SVGs),
// the motion is CSS only (companion-motion.css): breathe, blink, a small eye glance.
// No orbit, no rotation (design pack 04). This file only picks WHICH companion is shown and
// its mood class on the wrapper:
//   is-idle     default
//   is-working  something runs: timer/stopwatch, a file conversion
//   is-done     one happy hop when a timer, conversion or Claude finishes (900 ms, then back)
//   is-sleepy   nobody touched the notch for 10 minutes
// No JS animation loop: the browser runs the CSS animations, and pauses them while the
// companion isn't on screen (styles.css), so idle CPU stays near zero.
const companion = (() => {
  const wrap = document.querySelector(".companion-wrap");
  const SLEEP_MS = 10 * 60 * 1000;
  let shown = null, working = false, done = false, doneTimer = 0, lastPoke = Date.now();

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
