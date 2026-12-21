// The small "playing" pill with lyrics: cover + lyric phrase + sound meter.
// Once lyrics load it keeps this width, even during instrumental gaps. Long lines are
// split into phrases that fit (cover, meter, padding and gaps take ~85 px).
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

// Text too long for the pill (a long title, or a phrase wider than we guessed) glides
// slowly left, waits, and glides back instead of being cut off with "…". Both edges fade
// (styles.css ".phrase .marquee"). Only transform moves, so it's cheap. Re-measured when
// the pill's width changes (it grows open, so the first measurement can be too small).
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

// Progress bar: filled waves above the played part. Soft crests (~26 px apart) roll toward
// the playhead, each swelling a little on its own, tapering to zero at both ends. They roll
// faster and grow when it's loud, and every beat sends a ripple from the playhead back
// along the played part (`ripples`: px from the left + strength, moved in paintProgress).
// px = width of the played part in pixels, so the crest spacing stays the same whatever
// the song position (the SVG itself is stretched to that width).
const WAVE_H = 13; // SVG height in px (= viewBox height): room for loud crests
function ribbon(phase, amplitude, offset, px, spacing, ripples) {
  const waves = Math.max(1, px / spacing);
  const k = (waves * 2 * Math.PI) / 100; // radians per viewBox unit
  const edge = Math.min(40, (14 / Math.max(px, 1)) * 100); // ~14 px fade at each end
  const step = Math.max(0.4, 100 / (waves * 16)); // ~16 points per crest
  const toPx = px / 100;
  let d = `M0 ${WAVE_H}`;
  for (let x = 0; ; x += step) {
    if (x > 100) x = 100;
    const env = Math.min(1, x / edge, (100 - x) / edge);
    const swell = 0.72 + 0.28 * Math.sin(phase * 0.4 + x * 0.09 + offset);
    const crest = 0.5 + 0.5 * Math.sin(k * x - phase + offset);
    let boost = 1;
    for (const r of ripples) { const dx = (x * toPx - r.x) / 16; boost += r.a * Math.exp(-dx * dx); }
    const y = Math.min(WAVE_H, amplitude * env * env * swell * crest * boost);
    d += ` L${x.toFixed(2)} ${(WAVE_H - y).toFixed(2)}`;
    if (x === 100) break;
  }
  return d + ` L100 ${WAVE_H} Z`;
}

let progressTrack = null, trackWidth = 0, lastFrame = 0, lastPaint = 0, lastFraction, amplitude = 0;
// Beat tracking for the waves: wavePhase rolls the crests (faster when loud), avgLoud is
// a slow average; a jump above it = a beat = a new ripple from the playhead.
let wavePhase = 0, avgLoud = 0, lastBeat = 0, ripples = [];
function selectProgress(view) {
  const track = view === "expanded" ? $(".progress") : view === "home" ? $(".wm-bar") : null;
  if (progressTrack === track) return;
  progressTrack = track;
  trackWidth = 0;
  lastFraction = undefined;
  // `.elapsed` must stay the FIRST child (paintProgress reads it that way); the seek
  // drag (main.js) may add `.seek-hit` / `.seek-tip` after it.
  if (track && !track.querySelector(".elapsed")) {
    track.insertAdjacentHTML("afterbegin", '<div class="elapsed"><svg viewBox="0 0 100 13" preserveAspectRatio="none"><path/><path/></svg></div>');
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
  // Height follows the loudness quickly (fast up, a bit slower down).
  const target = moving
    ? Math.min(WAVE_H, 2.4 + 10 * loudness) * Math.min(1, fraction * 6) : 0;
  amplitude += (target - amplitude) * (target > amplitude ? .6 : .28);
  if (amplitude < .08) amplitude = 0;
  if (!trackWidth) trackWidth = progressTrack.clientWidth; // 0 while hidden: read again
  const px = trackWidth * (fraction || 0);
  const dt = Math.min(0.1, (now - (lastPaint || now)) / 1000);
  lastPaint = now;
  // Rolls faster when it's loud (2.6 → 7 rad/s).
  if (moving) wavePhase += dt * (2.6 + 4.4 * loudness);
  // Beat: loudness jumps clearly above its recent average, at most ~4 per second.
  avgLoud += (loudness - avgLoud) * 0.06;
  if (moving && loudness - avgLoud > 0.09 && now - lastBeat > 240) {
    lastBeat = now;
    ripples.push({ x: px, a: Math.min(1.1, 0.45 + (loudness - avgLoud) * 4) });
  }
  // Ripples travel back from the playhead (120 px/s) and fade out.
  for (const r of ripples) { r.x -= dt * 120; r.a *= Math.pow(0.25, dt); }
  ripples = ripples.filter((r) => r.a > 0.05 && r.x > -20);
  const svg = progressTrack.firstElementChild.firstElementChild;
  // Two layers with different spacing: where they cross, crests grow and shrink,
  // so the ripple never looks like a fixed pattern sliding along.
  svg.firstChild.setAttribute("d", amplitude ? ribbon(wavePhase, amplitude, 0, px, 26, ripples) : "");
  svg.lastChild.setAttribute("d", amplitude ? ribbon(wavePhase * 1.35, amplitude * .78, 2.7, px, 19, ripples) : "");
}
