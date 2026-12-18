// Windows may publish the browser icon first, then the actual thumbnail.
// Only a validated image for the current song can replace a cached cover.
const covers = new Map();
let artRevision = 0, coverTimer, lastCandidate;
function cacheCover(key, src) {
  covers.delete(key);
  covers.set(key, src);
  while (covers.size > 6) covers.delete(covers.keys().next().value);
  state.art = { [key]: src };
  clearTimeout(coverTimer);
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
    artRevision++;
    clearTimeout(coverTimer);
    lastCandidate = null;
    state.art = covers.has(key) ? { [key]: covers.get(key) } : {};
    if (key && !state.art[key] && tauri && state.settings.cover_search && state.settings.show_music) {
      coverTimer = setTimeout(async () => {
        const src = await invoke("cover_search", { trackId: key }).catch(() => null);
        if (src && music()?.track_id === key && !state.art[key] && state.settings.cover_search && await validCover(src)) {
          if (music()?.track_id === key && !state.art[key] && state.settings.cover_search) cacheCover(key, src);
        }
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
