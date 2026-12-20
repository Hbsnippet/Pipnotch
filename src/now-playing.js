// Once lyrics load, keep one width even during instrumental gaps.
// Its cover, meter, padding and gaps use 81px. Allow a little extra for shaping.
const LYRIC_WIDTH = 252;
const measurePhrase = document.createElement("canvas").getContext("2d");
function splitLyric(line) {
  const text = line.trim().replace(/\s+/gu, " ");
  if (!text) return [];
  const style = getComputedStyle(phraseBox);
  measurePhrase.font = style.fontWeight + " " + style.fontSize + " " + style.fontFamily;
  const width = s => measurePhrase.measureText(s).width;
  const room = LYRIC_WIDTH - 85;
  const total = width(text);
  if (total <= room) return [text];

  // Use real word boundaries even for scripts without spaces. Split an oversized
  // word only between graphemes so accents and emoji stay with their base.
  const words = new Intl.Segmenter(undefined, { granularity: "word" });
  const chars = new Intl.Segmenter(undefined, { granularity: "grapheme" });
  const target = total / Math.ceil(total / room);
  const parts = [];
  let part = "";
  function add(token) {
    const joined = part + token;
    if (part && (width(joined.trim()) > room ||
        (width(part.trim()) >= target * .9 && width(joined) > target * 1.17 && !/^\p{P}/u.test(token)))) {
      parts.push(part.trim());
      part = "";
    }
    part = (part + token).trimStart();
  }
  for (const { segment } of words.segment(text)) {
    if (width(segment) <= room) add(segment);
    else for (const unit of chars.segment(segment)) add(unit.segment);
  }
  if (part.trim()) parts.push(part.trim());
  return parts;
}

const phraseBox = document.querySelector(".phrase");
let phraseLine = null, phrases = [], phraseIndex = -1;
function resetPhrase() {
  phraseLine = null;
  phrases = [];
  phraseIndex = -1;
  phraseBox.replaceChildren();
}

function showPhrase(song, line, next, time) {
  // Some LRC files omit blank markers for a long instrumental outro.
  if (line && time - line.ms > 12000) line = null;
  if (line !== phraseLine) {
    phraseLine = line;
    phrases = line ? splitLyric(line.text) : [];
    phraseIndex = -1;
  }
  // LRC gives line timestamps. Derive short phrase slots from the playback
  // clock rather than timers so pausing and seeking work in either direction.
  let index = 0;
  if (phrases.length > 1) {
    const duration = (next?.ms ?? song.duration_ms) - line.ms;
    const span = Math.min(duration, phrases.length * 3500);
    index = Math.min(phrases.length - 1, Math.floor((time - line.ms) * phrases.length / Math.max(1, span)));
  }
  if (index === phraseIndex) return;
  phraseIndex = index;
  const text = phrases[index] || song.title || song.artist || "♪";
  const old = phraseBox.lastElementChild;
  if (old?.textContent === text && old.classList.contains("song-name") === !phrases.length) return;
  if (old) {
    phraseBox.querySelector(".leaving")?.remove();
    old.classList.add("leaving");
    setTimeout(() => old.remove(), 220);
  }
  const span = document.createElement("span");
  span.dir = "auto";
  span.textContent = text;
  span.classList.toggle("song-name", !phrases.length);
  phraseBox.append(span);
  fitMarquee(span);
}

// Text too long for the pill (a long song title, or a lyric phrase wider than we guessed):
// instead of cutting it off with "…", it glides slowly to the left so you can read it to
// the end, waits, and glides back (owner's wish). Both edges fade softly (styles.css
// ".phrase .marquee"). Only transform moves = cheap. Re-measured when the pill's width
// changes (it grows open, so the first measurement can be too small).
const MARQUEE_SPEED = 28; // px per second
function fitMarquee(span) {
  if (!span || span.classList.contains("leaving")) return;
  const text = span.textContent;
  span.classList.remove("marquee");
  span.textContent = text;
  const room = span.clientWidth;
  if (!room) return; // pill not showing yet: the ResizeObserver below calls again
  const over = span.scrollWidth - room;
  if (over <= 1) return;
  const inner = document.createElement("b");
  inner.textContent = text;
  span.replaceChildren(inner);
  span.classList.add("marquee");
  const shift = over + 32; // past the end by the fade width (16 px padding each side)
  span.style.setProperty("--shift", -shift + "px");
  span.style.setProperty("--dur", Math.max(2.2, shift / MARQUEE_SPEED) + "s");
}
let marqueeWidth = 0;
new ResizeObserver(() => {
  const w = phraseBox.clientWidth;
  if (w === marqueeWidth) return;
  marqueeWidth = w;
  fitMarquee(phraseBox.querySelector("span:not(.leaving)"));
}).observe(phraseBox);

// Filled waves above a solid played segment, as in the supplied phone clip.
// Several soft crests (~26 px apart) roll toward the playhead like a ripple, each one
// swelling and settling a little on its own. They taper to zero at both ends.
// px = width of the played part in pixels, so the crest spacing stays the same
// whatever the song position (the SVG itself is stretched to that width).
function ribbon(t, amplitude, phase, px, spacing, speed) {
  const waves = Math.max(1, px / spacing);
  const k = (waves * 2 * Math.PI) / 100; // radians per viewBox unit
  const edge = Math.min(40, (14 / Math.max(px, 1)) * 100); // ~14 px fade at each end
  const step = Math.max(0.4, 100 / (waves * 16)); // ~16 points per crest
  let d = "M0 10";
  for (let x = 0; ; x += step) {
    if (x > 100) x = 100;
    const env = Math.min(1, x / edge, (100 - x) / edge);
    const swell = 0.72 + 0.28 * Math.sin(t * 1.3 + x * 0.09 + phase);
    const crest = 0.5 + 0.5 * Math.sin(k * x - t * speed + phase);
    d += ` L${x.toFixed(2)} ${(10 - amplitude * env * env * swell * crest).toFixed(2)}`;
    if (x === 100) break;
  }
  return d + " L100 10 Z";
}

let progressTrack = null, trackWidth = 0, lastFrame = 0, lastFraction = undefined, amplitude = 0;
function selectProgress(view) {
  const track = view === "expanded" ? $(".progress") : view === "home" ? $(".wm-bar") : null;
  if (progressTrack === track) return;
  progressTrack = track;
  trackWidth = 0;
  lastFraction = undefined;
  if (track && !track.firstChild) {
    track.innerHTML = '<div class="elapsed"><svg viewBox="0 0 100 10" preserveAspectRatio="none"><path/><path/></svg></div>';
  }
}

function paintProgress(now, fraction, playing, loudness) {
  if (!progressTrack) return;
  const moving = playing && fraction > 0 && fraction < 1;
  if (fraction === lastFraction && !moving && !amplitude) return;
  if (now - lastFrame < 30 && lastFraction !== undefined) return;
  lastFrame = now;
  if (fraction !== lastFraction) {
    progressTrack.classList.toggle("timed", fraction !== null);
    progressTrack.style.setProperty("--played", (fraction || 0) * 100 + "%");
    lastFraction = fraction;
  }
  // Ease the crest down to the flat line on pause. No movement for live
  // streams without a duration or when the playhead reaches the end.
  // A little taller than before (owner: "just a lil more").
  const target = moving
    ? Math.min(10, 2.6 + 7.4 * loudness) * Math.min(1, fraction * 6) : 0;
  amplitude += (target - amplitude) * (target > amplitude ? .48 : .3);
  if (amplitude < .08) amplitude = 0;
  const svg = progressTrack.firstElementChild.firstElementChild;
  if (!trackWidth) trackWidth = progressTrack.clientWidth; // 0 while hidden: read again
  const px = trackWidth * (fraction || 0), t = now / 1000;
  // Two layers with different spacing and speed: where they cross, crests grow and
  // shrink, so the ripple never looks like a fixed pattern sliding along.
  svg.firstChild.setAttribute("d", amplitude ? ribbon(t, amplitude, 0, px, 26, 3.2) : "");
  svg.lastChild.setAttribute("d", amplitude ? ribbon(t, amplitude * .78, 2.7, px, 19, 4.4) : "");
}
