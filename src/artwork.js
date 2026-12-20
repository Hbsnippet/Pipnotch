// Windows may publish the browser icon first, then the actual thumbnail.
// Only a validated image for the current song can replace a cached cover.
const covers = new Map();
let artRevision = 0, coverTimer, lastCandidate;
// On a song change we keep showing the previous picture for up to HOLD_MS while the new
// one loads, instead of flashing the vinyl placeholder (that flash looked like a jump).
// Same album = same picture, so usually nothing visibly changes until the new art is ready.
const HOLD_MS = 2000;
let heldArt = null, holdUntil = 0, holdTimer;

// The picture to show for song `m`: its own art, else the held one (briefly), else the vinyl.
function artFor(m) {
  if (!m) return NO_ART;
  return state.art[m.track_id] || (Date.now() < holdUntil && heldArt) || NO_ART;
}
function cacheCover(key, src) {
  covers.delete(key);
  covers.set(key, src);
  while (covers.size > 12) covers.delete(covers.keys().next().value);
  state.art = { [key]: src };
  clearTimeout(coverTimer);
  clearTimeout(holdTimer); // the real picture is here (already decoded by validCover)
  heldArt = null;
  holdUntil = 0;
  render();
}

async function validCover(src) {
  const img = new Image();
  img.src = src;
  try {
    await img.decode();
    if (img.width !== img.height) return true;
    // Chrome-family placeholder icons have transparent padding. Real video
    // thumbnails are wide or opaque, including letterboxed images.
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 16;
    const ctx = canvas.getContext("2d");
    ctx.drawImage(img, 0, 0, 16, 16);
    const pixels = ctx.getImageData(0, 0, 16, 16).data;
    let transparent = 0;
    for (let i = 3; i < pixels.length; i += 4) if (pixels[i] < 100) transparent++;
    return transparent < 40;
  } catch { return false; }
}

function updateArtwork(m, reset) {
  const key = m?.track_id;
  if (reset) {
    // Remember what was on screen (also while already holding, for fast skips).
    const shown = Object.values(state.art)[0] || (Date.now() < holdUntil ? heldArt : null);
    artRevision++;
    clearTimeout(coverTimer);
    lastCandidate = null;
    state.art = covers.has(key) ? { [key]: covers.get(key) } : {};
    clearTimeout(holdTimer);
    if (!state.art[key] && shown && shown !== NO_ART) {
      heldArt = shown;
      holdUntil = Date.now() + HOLD_MS;
      holdTimer = setTimeout(() => { heldArt = null; render(); }, HOLD_MS); // no art came: vinyl
    } else {
      heldArt = null;
      holdUntil = 0;
    }
    if (key && !state.art[key] && tauri && state.settings.cover_search && state.settings.show_music) {
      // Still the same song, still no art, still allowed? Checked again after each await.
      const wanted = () => music()?.track_id === key && !state.art[key] && state.settings.cover_search;
      coverTimer = setTimeout(async () => {
        const src = await invoke("cover_search", { trackId: key }).catch(() => null);
        if (src && wanted() && await validCover(src) && wanted()) cacheCover(key, src);
      }, 3500);
    }
  }
  if (!m?.art || m.art === lastCandidate) return;
  lastCandidate = m.art;
  const revision = ++artRevision;
  validCover(m.art).then(ok => {
    if (ok && revision === artRevision && state.media?.track_id === key) cacheCover(key, m.art);
  });
}
