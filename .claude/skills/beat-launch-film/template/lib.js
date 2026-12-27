// The film clock, the loader and the drawing tools. Scenes live in film.js; you rarely need to change this file.
// Nothing here keeps state between frames: any frame can be drawn alone, which is what makes the render exact.
const FPS = 60, IMG = {}; let SONG, BARS;
const load = (src) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(Error('image ' + src)); i.src = src; });
async function loadAll() {
  [SONG, BARS] = await Promise.all(['song', 'bars'].map(async (n) => (await fetch(`assets/${n}.json`)).json()));
  await Promise.all([['Inter', 'fonts/inter.woff2', { weight: '100 900' }], ['GeistMono', 'fonts/geist-mono.woff2', { weight: '500' }]].map(async ([n, u, d]) => { const f = new FontFace(n, `url(${u})`, d); await f.load(); document.fonts.add(f); }));
  await Promise.all(Object.entries(IMAGES).map(async ([n, u]) => { IMG[n] = await load(u); }));
}
// ---- small tools
const cl = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), at = (t, s, d) => cl((t - s) / d), mix = (a, b, p) => a + (b - a) * p;
const out = (p) => 1 - Math.pow(1 - p, 4), expo = (p) => p >= 1 ? 1 : 1 - Math.pow(2, -10 * p), io = (p) => p < .5 ? 8 * p ** 4 : 1 - Math.pow(-2 * p + 2, 4) / 2, inn = (p) => p * p * p;
const hash = (n) => { const x = Math.sin(n * 127.1 + 311.7) * 43758.5453; return x - Math.floor(x); };
const step = (t, list) => { let k = -1; for (const s of list) if (t >= s - 1e-6) k++; return k; };
const font = (c, px, w = 500, f = 'Inter') => { c.font = `${w} ${px}px ${f}`; c.letterSpacing = f === 'Inter' ? `${(-px * .022).toFixed(2)}px` : '0px'; c.textBaseline = 'alphabetic'; c.textAlign = 'left'; };
const typed = (s, t, start, dur) => s.slice(0, Math.floor(cl((t - start) / dur) * s.length + 1e-4) + (t >= start ? 1 : 0));
const say = (c, s, x, y, px, col, w = 550) => { font(c, px, w); c.fillStyle = col; c.fillText(s, x, y); };
const wide = (c, s, px, w = 550) => { font(c, px, w); return c.measureText(s).width; };
const coord = (c, x, y, px = 17, col = '#e9e9ee', vx = x, vy = y) => { c.font = `400 ${px}px Inter`; c.letterSpacing = '1.1px'; c.textAlign = 'left'; c.fillStyle = col; c.fillText(`x: ${Math.round(vx)}  y: ${Math.round(vy)}`, x, y - px * .55); };
const dot = (c, x, y, r, col) => { c.fillStyle = col; c.beginPath(); c.arc(x, y, r, 0, 7); c.fill(); };
// Dashed path from a to b, bowed by h, drawn up to p, with an open arrow head in its middle.
function orbit(c, a, b, h, p = 1, col = '#cfcfd6', lw = 1.6, fr = 0) {
  if (p <= 0) return; const mx = (a[0] + b[0]) / 2, my = (a[1] + b[1]) / 2 + h * 2, q = (s) => [(1 - s) ** 2 * a[0] + 2 * (1 - s) * s * mx + s * s * b[0], (1 - s) ** 2 * a[1] + 2 * (1 - s) * s * my + s * s * b[1]];
  c.save(); c.strokeStyle = col; c.lineWidth = lw; c.setLineDash([10, 7]); c.lineDashOffset = -fr * .8; c.beginPath(); c.moveTo(...a); for (let i = 1; i <= 40; i++) c.lineTo(...q(p * i / 40)); c.stroke(); c.setLineDash([]);
  if (p > .5) { const m = q(.5), n = q(.52), an = Math.atan2(n[1] - m[1], n[0] - m[0]); c.translate(...m); c.rotate(an); c.beginPath(); c.moveTo(-15, -8); c.lineTo(0, 0); c.lineTo(-15, 8); c.stroke(); } c.restore();
}
// Corner brackets, like a tracker locked on something.
function brackets(c, x, y, w, h, col, lw = 2, f = .3) { c.strokeStyle = col; c.lineWidth = lw; const a = Math.min(w, h * 2.2) * f, b = h * f; c.beginPath(); for (const [px, py, sx, sy] of [[x, y, 1, 1], [x + w, y, -1, 1], [x, y + h, 1, -1], [x + w, y + h, -1, -1]]) { c.moveTo(px + a * sx, py); c.lineTo(px, py); c.lineTo(px, py + b * sy); } c.stroke(); }
const pill = (c, x, y, w, h, r = h / 2) => { c.beginPath(); c.roundRect(x, y, w, h, r); };
const fill = (c, col) => { c.fillStyle = col; c.fillRect(0, 0, W, H); };
const img = (c, n, x, y, w) => { const i = IMG[n]; c.drawImage(i, x, y, w, w * i.height / i.width); return w * i.height / i.width; };
const glow = (c, x, y, r, col, a = 1) => { const g = c.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, col); g.addColorStop(1, 'rgba(0,0,0,0)'); c.globalAlpha = a; c.fillStyle = g; c.fillRect(x - r, y - r, 2 * r, 2 * r); c.globalAlpha = 1; };
// A glowing white pill with two eyes, light falling out of it.
function lamp(c, x, y, w, h, col, beam, blink, look = 0) {
  const g = c.createLinearGradient(0, y + h, 0, y + h + beam); g.addColorStop(0, col); g.addColorStop(1, 'rgba(0,0,0,0)'); c.save(); c.filter = 'blur(26px)'; c.fillStyle = g; c.beginPath(); c.moveTo(x - w * .44, y + h * .7); c.lineTo(x + w * .44, y + h * .7); c.lineTo(x + w * .52 + beam * .55, y + h + beam); c.lineTo(x - w * .52 - beam * .55, y + h + beam); c.fill(); c.restore();
  c.save(); c.shadowColor = col; c.shadowBlur = 90; c.fillStyle = '#fff'; pill(c, x - w / 2, y, w, h); c.fill(); c.shadowBlur = 40; c.fill(); c.restore();
  c.fillStyle = '#000'; const ew = h * .20, eh = h * .42 * (1 - blink * .8), d = h * .46; for (const s of [-1, 1]) { c.beginPath(); c.ellipse(x + s * d + look * h * .35, y + h * .5, ew, eh * .62, 0, 0, 7); c.fill(); }
}
// Real blocks instead of letters: the text is drawn tiny, then every lit pixel becomes a square.
function blockText(c, str, x, y, px, k = 24, col = '#fff', w = 700) { const a = Math.ceil(W / k), b = Math.ceil(H / k), t = new OffscreenCanvas(a, b), q = t.getContext('2d'); q.fillStyle = '#000'; q.fillRect(0, 0, a, b); q.scale(1 / k, 1 / k); say(q, str, x, y, px, '#fff', w); const d = q.getImageData(0, 0, a, b).data; c.fillStyle = col; for (let j = 0; j < b; j++) for (let i = 0; i < a; i++) if (d[(j * a + i) * 4] > 110) c.fillRect(i * k, j * k, k * .84, k * .84); }
// Centred text. Shrinks to fit the width, so words never touch the edge.
function centre(c, str, y, px, col = '#fff', w = 620, max = W * .80, full = str) { const s = Math.min(1, max / wide(c, full, px, w)); say(c, str, W / 2 - wide(c, full, px * s, w) / 2, y, px * s, col, w); return px * s; }
// The song as bars growing up from y (both = also down). from = first bar (14 or so = the voice, without the bass).
function bars(c, fr, x, y, w, h, col, both, from = 0) { const v = BARS[fr].slice(from), n = v.length, g = w / n; c.fillStyle = col; v.forEach((q, i) => { const k = Math.max(4, q / 99 * h); c.fillRect(x + i * g, y - k, g * .62, both ? k * 2 : k); }); }
// A flat sheet of colour with a white-hot edge, pulled off the picture to the right.
function wipe(c, p, col) { const x = W * io(p) * 1.1 - 60; c.save(); c.fillStyle = col; c.fillRect(x, 0, W * 1.2, H); c.shadowColor = '#fff'; c.shadowBlur = 60; c.fillStyle = '#fff'; c.fillRect(x - 9, -60, 18, H + 120); c.restore(); }

// ---- the clock. Scenes start on song beats; a cut is rounded to the nearest frame.
const frameOf = (beat) => Math.max(0, Math.round((SONG.zero + beat * SONG.beat) * FPS));
const beatOf = (fr) => (fr / FPS - SONG.zero) / SONG.beat;
const plan = () => SCENES.map(([b, name]) => ({ name, beat: b, frame: frameOf(b) }));
function drawFilm(fx, time) {
  const fr = Math.round(cl(time, 0, (SONG.frames - 1) / FPS) * FPS); let s = SCENES[0]; for (const x of SCENES) if (fr >= frameOf(x[0])) s = x;
  for (const c of [fx.S, fx.O]) { c.reset(); c.clearRect(0, 0, W, H); }
  // n = beats since the scene began (1 = one kick, .25 = a sixteenth note), t = the same in seconds.
  const t = (fr - frameOf(s[0])) / FPS + 1e-5, n = t / SONG.beat, f = s[2](fx.S, fx.O, n, t, fr) || {};
  // On every kick the picture jumps a little closer and settles; on BIG beats the colours also tear apart. Still while the song is quiet.
  const at0 = beatOf(fr) + .02, k = Math.floor(at0), age = (at0 - k) * SONG.beat, still = QUIET.some(([a, b]) => at0 >= a && at0 < b) || k > LAST_KICK, big = BIG.includes(k), kick = still ? 0 : Math.exp(-age * 15);
  f.lens = { ...f.lens, zoom: (f.lens?.zoom ?? 1) * (1 + (big ? .035 : .018) * kick) }; f.crt = { ...f.crt, rgb: (f.crt?.rgb || 0) + (big ? 30 : 6) * kick * (kick > .04) };
  if (NEGATIVE.includes(k) && age < .055) f.crt.inv = 1;
  fx.draw(fr, f); return s[1];
}
