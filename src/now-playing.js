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
}

// Filled waves above a solid played segment, as in the supplied phone clip.
// Each crest moves independently and tapers to zero at both ends.
function ribbon(t, amplitude, phase) {
  const peak = 50 + 21 * Math.sin(t * 2.8 + phase);
  const height = 10 - amplitude * (.78 + .22 * Math.sin(t * 5 + phase));
  const shoulder = 10 - amplitude * (.25 + .2 * Math.cos(t * 3 - phase));
  return `M0 10 C12 10 ${peak - 22} ${shoulder} ${peak - 17} ${shoulder}
    C${peak - 10} ${shoulder} ${peak - 9} ${height} ${peak} ${height}
    C${peak + 12} ${height} ${peak + 18} 10 100 10 Z`;
}

let progressTrack = null, lastFrame = 0, lastFraction = undefined, amplitude = 0;
function selectProgress(view) {
  const track = view === "expanded" ? $(".progress") : view === "home" ? $(".wm-bar") : null;
  if (progressTrack === track) return;
  progressTrack = track;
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
  const target = moving
    ? (2 + 7 * loudness) * Math.min(1, fraction * 6) : 0;
  amplitude += (target - amplitude) * (target > amplitude ? .48 : .3);
  if (amplitude < .08) amplitude = 0;
  const svg = progressTrack.firstElementChild.firstElementChild;
  svg.firstChild.setAttribute("d", amplitude ? ribbon(now / 1000, amplitude, 0) : "");
  svg.lastChild.setAttribute("d", amplitude ? ribbon(now / 1000, amplitude * .8, 2.7) : "");
}
