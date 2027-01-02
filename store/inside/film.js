// Pipnotch launch film "Inside the icon", 25 s. The whole film happens inside the app icon: night sky, three waves and
// one yellow ball. The notch never leaves the centre. The ball starts the film, hides behind the notch, becomes the record,
// then the 25 minute timer, then the orbit of copies, and at the end it lands on Pip's antenna. Then the camera pulls back.
// draw(t) paints the picture at second t and keeps no memory, so any frame can be drawn alone. 120 BPM: a beat is 0.5 s.
const DUR = 25, TALL = typeof location !== 'undefined' && new URLSearchParams(location.search).get('f') === 'tall';
const W = TALL ? 1080 : 1920, H = TALL ? 1920 : 1080, CX = W / 2, CY = TALL ? 960 : 570, TAU = Math.PI * 2;
// Colours: straight from design/logo/logo.svg, plus the olive and ink of the app's own clipboard cards.
const C = { night: '#2a2440', deep: '#17132a', violet: '#4a3a78', coral: '#e0708a', peach: '#ffb27a', sun: '#ffc94d', cream: '#fbf4ea', ink: '#24212c', olive: '#b4ad6c', shell: '#050506' };
// When things happen. sound.py reads the same list (node film.js).
const Q = { hit: .5, open: 3, media: 4.5, next: 5.5, timer: 7, run: [7.5, 9.25], clip: 9.5, pick: 10.75, phone: 12, fly: [12.45, 12.7, 12.95], land: .45, tools: 14, pdf: 14.75, page: 15, ask: 16, allow: 17, done: 17.5, pals: 18.5, gather: 20.1, pip: 20.5, ball: 21.1, back: 21.6, name: 22.2 };
const HEAD = [   // the words above the notch: in, out, text, size, radius of the curve (450 = same centre as the record)
  [.62, 2.4, 'Your PC got a notch.', 124, 1100], [2.95, 4.4, 'Hover. It opens.', 104, 900], [4.6, 6.85, 'Play your music.', 92, 450], [7.1, 9.35, 'Stay focused.', 92, 450], [9.6, 11.85, 'Find what you copied.', 100, 1000],
  [12.1, 13.85, 'Get photos off your phone.', 92, 1100], [14.1, 15.85, 'Make them one PDF.', 100, 1000], [16.1, 18.3, 'Answer your AI.', 92, 450], [18.6, 20.25, 'Pick a buddy.', 108, 900]];
const BUDDIES = ['duckling', 'puff', 'octo', 'bitbit', 'acorn', 'dot', 'sprout', 'disk', 'moo', 'shelly', 'stack', 'fuzz'];

const cl = (x) => Math.max(0, Math.min(1, x)), lerp = (a, b, k) => a + (b - a) * k;
const out = (x) => { x = cl(x); return x === 1 ? 1 : 1 - Math.pow(2, -10 * x); }, inn = (x) => cl(x) ** 3;      // lands fast, settles slowly / leaves faster and faster
const io = (x) => { x = cl(x); return x < .5 ? 8 * x ** 4 : 1 - (-2 * x + 2) ** 4 / 2; }, soft = (x) => { x = cl(x); return x * x * (3 - 2 * x); };
const pop = (x) => x <= 0 ? 0 : 1 - Math.exp(-7 * x) * Math.cos(8 * x);                                            // a small overshoot
const P = (t, a, d, e = out) => e((t - a) / d), beat = (t) => Math.exp(-((t % .5) / .5) * 4);

// ---- The notch: [second, app picture, scale]. Every change is the same black shape changing size.
const V = TALL ? .92 : 1, NOTCH = [[.5, 'pill', 5.2], [Q.open, 'home', 2.25], [Q.media, 'media1', 2.15], [Q.next, 'media2', 2.15], [Q.timer, 'timer', 2.15], [Q.clip, 'clip', 2], [Q.phone, 'phone0', 2.15], ...Q.fly.map((f, i) => [f + Q.land, 'phone' + (i + 1), 2.15]), [Q.tools, 'tools1', 2.15], [Q.page, 'tools2', 2.15], [Q.ask, 'ask', 2.15], [Q.allow + .06, 'pill-pip', 4.4], [Q.done, 'done', 3], [Q.pals, 'pill-pip', 5.2]].map(([t, n, k]) => [t, n, k * V]);
let g, S = {}, IMG = {};
const size = (n) => S[n === 'timer' ? 'timer0' : n], runAt = (t) => soft((t - Q.run[0]) / (Q.run[1] - Q.run[0])) * .5 + cl((t - Q.run[0]) / (Q.run[1] - Q.run[0])) * .5;
function notchAt(t) { let v = null; for (const [a, n, k] of NOTCH) { if (t < a) break; const s = size(n), to = [s.w * k, s.h * k, Math.min(s.h / 2, 28) * k, k]; if (!v) { const q = pop((t - a) / .5); v = [to[0] * q, to[1] * Math.min(1, q * 1.6), to[2], to[3]]; } else { const q = P(t, a, .5), h = pop((t - a) / .55); v = [lerp(v[0], to[0], h), lerp(v[1], to[1], q), lerp(v[2], to[2], q), lerp(v[3], to[3], q)]; } } return v; }
const spot = (n, key) => { const s = size(n), k = NOTCH.find((x) => x[1] === n)[2], r = s[key]; return [CX + (r[0] + r[2] / 2 - s.w / 2) * k, CY + (r[1] + r[3] / 2 - s.h / 2) * k]; };
function rr(x, y, w, h, r, col, a = 1) { if (a <= .004 || w <= 0 || h <= 0) return; g.save(); g.globalAlpha *= a; g.beginPath(); g.roundRect(x - w / 2, y - h / 2, w, h, Math.max(0, Math.min(r, w / 2, h / 2))); g.fillStyle = col; g.fill(); g.restore(); }
function picture(n, t, k, top, a) { if (a <= .004) return; let f = n; if (n === 'timer') f = 'timer' + (t < Q.run[0] ? 0 : Math.max(1, Math.min(24, Math.ceil(runAt(t) * 24)))); if (n === 'pill-pip' && t > Q.pals + .15 && t < Q.gather) f = 'pill-' + BUDDIES[Math.floor((t - Q.pals - .15) / .1875) % 12]; const s = S[f]; g.save(); g.globalAlpha *= a; g.drawImage(IMG[f], CX - s.w * k / 2, top, s.w * k, s.h * k); g.restore(); }
function notch(t) {
  if (t < Q.hit || t > Q.pip) return; const [w, h, r, k] = notchAt(t), y = CY - h / 2;
  g.save(); g.shadowColor = 'rgba(23,19,42,.5)'; g.shadowBlur = 50; g.shadowOffsetY = 18; rr(CX, CY, w, h, r, C.shell); g.restore();
  g.save(); g.beginPath(); g.roundRect(CX - w / 2, y, w, h, Math.min(r, h / 2, w / 2)); g.clip(); let i = NOTCH.length - 1; while (NOTCH[i][0] > t) i--; const [a, n] = NOTCH[i], prev = NOTCH[i - 1], same = prev && size(prev[1]).w === size(n).w && size(prev[1]).h === size(n).h;
  const old = same ? 1 : 1 - cl((t - a) / .1), now = same ? cl((t - a) / .1) : soft((t - a - .04) / .18); if (prev && old > 0) picture(prev[1], Math.min(t, a - .001), k, y, old); picture(n, t, k, y, i ? now : soft((t - a - .15) / .25)); g.restore();
  g.save(); g.strokeStyle = 'rgba(251,244,234,.10)'; g.lineWidth = 2; g.beginPath(); g.roundRect(CX - w / 2 + 1, y + 1, Math.max(0, w - 2), Math.max(0, h - 2), Math.min(r, h / 2, w / 2)); g.stroke(); g.restore();
}

// ---- Words on a curve. They swing in along it from the left and leave along it to the right.
const font = (s, w = 800) => `${w} ${s}px Gab`, wc = {};
const wid = (s, z, w = 800) => { const k = s + z + w; if (!(k in wc)) { g.save(); g.font = font(z, w); wc[k] = g.measureText(s).width; g.restore(); } return wc[k]; };
function arc(s, cx, cy, r, mid, z, col, { w = 800, a = (i) => 1, sh = (i) => 0 } = {}) { let at = -wid(s, z, w) / 2; g.save(); g.font = font(z, w); g.textAlign = 'center'; g.fillStyle = col; const A = g.globalAlpha; for (let i = 0; i < s.length; i++) { const x = at + (wid(s.slice(0, i + 1), z, w) + wid(s.slice(0, i), z, w)) / 2, al = a(i); if (al <= .004) continue; const an = mid + x / r + sh(i); g.save(); g.globalAlpha = A * al; g.translate(cx + r * Math.cos(an), cy + r * Math.sin(an)); g.rotate(an + Math.PI / 2); g.fillText(s[i], 0, 0); g.restore(); } g.restore(); }
function heads(t) { for (const [a, z, s, px, R] of HEAD) { if (t < a || t > z + .3) continue; const ring = R === 450, r = ring ? 448 : R, size = px * (TALL ? .82 : 1), base = ring ? CY - 448 : TALL ? (a < 1 ? 620 : a > 18 ? 420 : 400) : a < 1 ? 330 : 190, sw = 420 / r;
    arc(s, CX, base + r, r + 2 * (t - a), -Math.PI / 2 + (t - a - .8) * .012, size, C.cream, { a: (i) => cl((t - a - i * .012) / .16) * (1 - cl((t - z - (s.length - i) * .004) / .16)), sh: (i) => -sw * (1 - P(t, a + i * .012, .62)) + sw * .8 * inn((t - z - (s.length - i) * .004) / .24) }); } }

// ---- The world of the icon, seen through a camera. Units are the icon's own 512 x 512.
const WAVES = [[[0, 250, 90, 210, 160, 300, 270, 255], [270, 255, 370, 215, 430, 250, 512, 225], C.violet, 245, 20, .0125, 7], [[0, 330, 110, 290, 190, 360, 300, 320], [300, 320, 400, 285, 450, 320, 512, 300], C.coral, 322, 17, .0145, -9], [[0, 410, 120, 380, 220, 430, 330, 400], [330, 400, 420, 378, 470, 395, 512, 385], C.peach, 402, 14, .0135, 11]];
const bez = (b, q) => [0, 1].map((i) => (1 - q) ** 3 * b[i] + 3 * (1 - q) ** 2 * q * b[2 + i] + 3 * (1 - q) * q * q * b[4 + i] + q ** 3 * b[6 + i]);
for (const w of WAVES) { const pts = [0, 1].flatMap((n) => [...Array(41).keys()].map((i) => bez(w[n], i / 40))); w.real = (x) => { if (x <= 0) return pts[0][1]; for (let i = 1; i < pts.length; i++) if (pts[i][0] >= x && pts[i][0] > pts[i - 1][0]) return lerp(pts[i - 1][1], pts[i][1], (x - pts[i - 1][0]) / (pts[i][0] - pts[i - 1][0])); return pts[pts.length - 1][1]; }; }
const sine = (w, u, t, i) => w[4] * Math.sin(u * w[5] + t * w[6] * .05 + i * 1.7) + w[4] * .35 * Math.sin(u * w[5] * 2.3 - t * .5 + i);
const ICON = TALL ? { s: 470, y: 720 } : { s: 400, y: 340 };
function cam(t) { const k = P(t, Q.back, .95, io), z0 = (TALL ? 4.4 * (1 - .24 * soft((t - Q.pip + .1) / .8)) : 2.75 * (1 - .08 * soft((t - Q.pip) / 1))), y0 = (TALL ? 640 : 350) - 250 * z0, z1 = ICON.s / 512; const z = Math.exp(lerp(Math.log(z0), Math.log(z1), k)), cy = lerp(y0 + 256 * z0, ICON.y, k); return { z, k, x: CX - 256 * z, y: cy - 256 * z, cy }; }
const KICKS = [Q.hit, Q.open, Q.media, Q.timer, Q.clip, Q.phone, Q.tools, Q.ask, Q.pals];
function world(t) {
  const c = cam(t); if (c.k > 0) { const s = ICON.s / 2, hw = lerp(W / 2 + 60, s, c.k), hh = lerp(H / 2 + 60, s, c.k), my = lerp(H / 2, ICON.y, c.k); g.beginPath(); g.roundRect(CX - hw, my - hh, hw * 2, hh * 2, lerp(0, 112 * c.z, soft(c.k * 1.4))); g.clip(); }
  g.fillStyle = C.night; g.fillRect(0, 0, W, H);
  g.fillStyle = C.cream; const spin = t * .012 + KICKS.reduce((s, a) => s + .05 * soft((t - a + .2) / .9), 0); for (let i = 0; i < 130; i++) { const r = 130 + (i * 97.3) % 1050, a = i * 2.39996 + spin; g.globalAlpha = (.16 + .22 * (.5 + .5 * Math.sin(t * 1.3 + i * 2))) * (1 - c.k); g.beginPath(); g.arc(CX + r * Math.cos(a), CY + r * Math.sin(a), 1.2 + (i * 7 % 5) * .4, 0, 7); g.fill(); } g.globalAlpha = 1;
  const m = soft((t - Q.pip) / (Q.back - Q.pip)), push = KICKS.reduce((s, a) => s + (t > a ? 16 * Math.exp(-(t - a) * 3.2) * Math.sin((t - a) * 7) : 0), 0);
  WAVES.forEach((w, i) => { const rise = (1 - pop((t - Q.hit - i * .07) / .9)) * (TALL ? 200 : 190), [, , col, y0] = w; g.fillStyle = col; g.beginPath(); g.moveTo(-10, H + 900); for (let x = -10; x <= W + 10; x += 10) { const u = (x - c.x) / c.z, film = y0 + sine(w, u, t, i) + push * (.5 + i * .25) * Math.cos((u - 256) * .012), edge = Math.max(0, Math.min(512, u)), icon = w.real(u) + (u === edge ? 0 : sine(w, u, t, i) - sine(w, edge, t, i)), y = lerp(film, icon, m); g.lineTo(x, c.y + (y + rise) * c.z); } g.lineTo(W + 10, H + 900); g.fill(); });
  return c;
}

// ---- Yellow ball -> record -> timer -> orbit.
const disc = (r, col, a = 1, x = CX, y = CY) => { if (r <= 0 || a <= .004) return; g.save(); g.globalAlpha *= a; g.fillStyle = col; g.beginPath(); g.arc(x, y, r, 0, 7); g.fill(); g.restore(); };
function ballIn(t) { if (t > 1.5) return; const r = TALL ? 30 : 26; if (t < Q.hit) { const q = t / Q.hit, y = lerp(-60, CY, q * q), st = 1 + q * .35; g.save(); g.translate(CX, y); g.scale(1 / Math.sqrt(st), st); disc(r, C.sun, 1, 0, 0); g.restore(); } else { const q = (t - Q.hit) / .85; if (q < 1) disc(r, C.sun, 1, CX, CY - 4 * q * (1 - q) * (TALL ? 190 : 150)); } }
const ring = (t, a, r0, r1, col = C.sun, d = .6, wd = 10, x = CX, y = CY) => { const q = (t - a) / d; if (q <= 0 || q >= 1) return; g.save(); g.globalAlpha = (1 - q) ** 1.5; g.strokeStyle = col; g.lineWidth = wd * (1 - q) + 1; g.beginPath(); g.arc(x, y, lerp(r0, r1, out(q)), 0, 7); g.stroke(); g.restore(); };
const RD = 400;
function grooves(r, ang, name, a) { g.save(); g.globalAlpha *= a; g.strokeStyle = C.night; g.lineWidth = 2; for (let i = 0; i < 9; i++) { g.globalAlpha = a * .2; g.beginPath(); g.arc(CX, CY, r * (.97 - i * .055 - (i > 1 ? .09 : 0)), 0, 7); g.stroke(); } g.globalAlpha = a * .3; g.fillStyle = '#fff'; for (const d of [-.95, 2.19]) { g.beginPath(); g.moveTo(CX, CY); g.arc(CX, CY, r, d - .16, d + .16); g.fill(); } g.globalAlpha = a; const s = name, n = Math.max(1, Math.round(TAU * RD * .815 / wid(s, 46, 700))), z = TAU * r * .815 / n / wid(s, 46, 700) * 46;   /* whole number of repeats, no gap */ for (let i = 0; i < n; i++) arc(s, CX, CY, r * .815, ang + i * TAU / n, z, C.night, { w: 700 }); g.restore(); }
function record(t) {
  if (t < Q.media || t > Q.timer + .4) return; const r1 = RD * pop((t - Q.media) / .6), r2 = RD * pop((t - Q.next) / .6), ang = (t - Q.media) * 1.5 + 1.6 * P(t, Q.next, .8), bye = 1 - soft((t - Q.timer) / .3);
  const bars = P(t, Q.media + .15, .5) * bye; for (let i = 0; i < 61; i++) { const a = lerp(.12, Math.PI - .12, i / 60), e = Math.sin((i / 60) * Math.PI), v = .5 + .5 * Math.sin(i * 1.9 + t * 9) * Math.cos(i * .7 - t * 6), len = (10 + e * 84 * (.35 + .65 * v) * (.45 + .55 * beat(t))) * bars; g.strokeStyle = C.cream; g.lineCap = 'round'; g.lineWidth = 9; g.globalAlpha = cl(bars * 2); g.beginPath(); g.moveTo(CX + 424 * Math.cos(a), CY + 424 * Math.sin(a)); g.lineTo(CX + (424 + len) * Math.cos(a), CY + (424 + len) * Math.sin(a)); if (len > 1) g.stroke(); } g.globalAlpha = 1;
  if (t < Q.next + .5) { disc(r1, C.cream); grooves(r1, ang, 'Midnight Drive  •  Neon Harbour  •  ', 1); }
  if (t > Q.next) { disc(r2, C.sun); grooves(r2, ang, 'After Hours  •  Paper Lanterns  •  ', bye); }
}
function dial(t) {
  if (t < Q.timer || t > Q.clip + .1) return; const p = runAt(t), k = P(t, Q.timer, .6), up = -Math.PI / 2, out1 = 1 - soft((t - Q.clip) / .1);
  g.save(); g.globalAlpha = out1; disc(RD, C.sun, .2); g.fillStyle = C.sun; g.beginPath(); g.moveTo(CX, CY); g.arc(CX, CY, RD, up + TAU * p, up + TAU); if (p < .999) g.fill();
  for (let i = 0; i < 60; i++) { const a = up + i / 60 * TAU, big = i % 5 === 0, gone = i / 60 < p; g.strokeStyle = gone ? C.sun : C.night; g.lineWidth = big ? 8 : 4; g.lineCap = 'round'; const q = cl(k * 2.2 - i / 60), l = (big ? 40 : 22) * q; if (q <= 0) continue; g.beginPath(); g.moveTo(CX + 380 * Math.cos(a), CY + 380 * Math.sin(a)); g.lineTo(CX + (380 - l) * Math.cos(a), CY + (380 - l) * Math.sin(a)); g.stroke(); }
  const a = up + TAU * p; g.strokeStyle = C.cream; g.lineWidth = 8; g.beginPath(); g.moveTo(CX, CY); g.lineTo(CX + RD * Math.cos(a) * k, CY + RD * Math.sin(a) * k); g.stroke(); disc(17 * k, C.cream, 1, CX + RD * Math.cos(a), CY + RD * Math.sin(a)); g.restore(); ring(t, Q.run[1], RD, RD + 130, C.sun, .6, 14);
}
// A track that is a circle (timer, agent) or an ellipse (copies, buddies), with 60 dots travelling on it.
const EL = { clip: TALL ? [390, 480, 50] : [800, 300, 52], pals: TALL ? [400, 400, 20] : [680, 292, 46] };
function track(t, a, z, el, from = 380) { if (t < a || t > z + .35) return; const k = P(t, a, .7), e = inn((t - z) / .35), rx = lerp(from, el[0], k), ry = lerp(from, el[1], k), s = (t - a) * .32; for (let i = 0; i < 60; i++) { const q = -Math.PI / 2 + i / 60 * TAU + s; g.globalAlpha = (1 - e) * lerp(.35, .9, .5 + .5 * Math.sin(q)); disc(i % 5 ? 4 : 7, C.cream, 1, CX + rx * (1 - e) * Math.cos(q), CY + el[2] * k + ry * (1 - e) * Math.sin(q)); } g.globalAlpha = 1; }

// ---- Copies. The same olive cards as in the app, circling the notch; the clicked one comes to the front.
const txt = (s, x, y, z, col, w = 700, al = 'left', a = 1) => { g.save(); g.globalAlpha *= a; g.font = font(z, w); g.fillStyle = col; g.textAlign = al; g.textBaseline = 'middle'; g.fillText(s, x, y); g.restore(); };
function photo(i, w, h) { const [sky, sun, sea, hill] = [[C.violet, C.peach, C.coral, C.night], [C.peach, C.cream, C.violet, C.coral], [C.coral, C.sun, C.night, C.violet]][i % 3]; rr(0, 0, w, h, 16, C.cream); g.save(); g.beginPath(); g.roundRect(-w / 2 + 9, -h / 2 + 9, w - 18, h - 18, 9); g.clip(); g.fillStyle = sky; g.fillRect(-w / 2, -h / 2, w, h); disc(h * .2, sun, 1, w * (.12 - i * .12), -h * .08); g.fillStyle = hill; g.beginPath(); g.moveTo(-w / 2, h * .12); g.quadraticCurveTo(-w * .2, -h * .12, w * .1, h * .16); g.quadraticCurveTo(w * .3, h * .02, w / 2, h * .1); g.lineTo(w / 2, h); g.lineTo(-w / 2, h); g.fill(); g.fillStyle = sea; g.beginPath(); g.moveTo(-w / 2, h * .26); g.quadraticCurveTo(-w * .1, h * .12, w * .15, h * .27); g.quadraticCurveTo(w * .35, h * .36, w / 2, h * .24); g.lineTo(w / 2, h); g.lineTo(-w / 2, h); g.fill(); g.restore(); }
const COPIES = [['Text', 'Gate B14, 6:40 pm'], ['Link', 'example.com/docs'], ['photo', 0], ['Code', 'npm run build'], ['Colour', '#ffb27a'], ['Text', 'Room moved to 3:30'], ['photo', 1], ['Link', 'example.com/map'], ['Text', 'Milk, eggs, coffee']];
function copies(t, front) {
  if (t < Q.clip || t > Q.phone + .4) return; const el = EL.clip, rot = Math.PI / 2 + (t - 11.1) * .34;
  const L = COPIES.map((c, i) => { const k = P(t, Q.clip + i * .03, .75), e = inn((t - Q.phone + .2 - i * .012) / .45), a = rot + i / 9 * TAU - (1 - k) * 2.2 + e * 2.2, d = Math.sin(a), hot = i ? 0 : pop((t - Q.pick) / .5) * (1 - e); return { c, i, k, e, d, hot, x: CX + el[0] * k * (1 - e) * Math.cos(a), y: lerp(CY + (el[2] + el[1] * d) * k, H - 60, e), z: lerp(.62, 1, .5 + .5 * d) * lerp(.3, 1, k) * (1 - .8 * e) * (1 + .3 * hot) * (TALL ? .84 : 1) }; }).filter((o) => (o.y - 68 * o.z > CY + 244 * V) === front).sort((a, b) => a.d - b.d);
  for (const { c, i, k, e, d, hot, x, y, z } of L) { g.save(); g.translate(x, y); g.scale(z, z); g.globalAlpha = cl(k * 2) * (1 - cl(e * 1.5 - .5)); if (c[0] === 'photo') photo(c[1], 220, 160); else { if (hot > 0) rr(0, 0, 350 + 14 * hot, 136 + 14 * hot, 31, C.sun); rr(0, 0, 350, 136, 24, hot > .5 ? C.cream : C.olive); txt(hot > .5 ? 'Copied' : c[0], -148, -36, 25, C.ink, 700, 'left', .62); txt(c[1], -148, 14, 33, C.ink, 700); if (c[0] === 'Colour') rr(126, -32, 48, 32, 10, C.peach); } g.restore(); }
}

// ---- Phone: photos leave it on wide arcs and land in the notch. Then the same three photos become one PDF.
const PH = { top: CY + (TALL ? 330 : 262) }, side = [-1, 1, -1];
function phone(t) { if (t < Q.phone || t > Q.tools + .5) return; const k = pop((t - Q.phone - .08) / .6), e = inn((t - Q.tools + .1) / .4), y = PH.top + (1 - k) * 520 + e * 560, w = 330; g.save(); rr(CX, y + 340, w, 680, 54, C.shell); rr(CX, y + 340, w - 24, 656, 43, C.cream); rr(CX, y + 34, 92, 26, 13, C.shell); txt('Send to PC', CX, y + 84, 36, C.ink, 800, 'center'); Q.fly.forEach((f, i) => { if (t < f) { g.save(); g.translate(CX + (i - 1) * 94, y + 156); photo(i, 88, 74); g.restore(); } }); const n = Q.fly.filter((f) => t >= f + Q.land).length; rr(CX, y + 214, 270, 12, 6, 'rgba(36,33,44,.15)'); const fill = 270 * cl((t - Q.fly[0]) / (Q.fly[2] + Q.land - Q.fly[0])); if (fill > 12) rr(CX - 135 + fill / 2, y + 214, fill, 12, 6, C.coral); g.restore(); }
function flights(t) { const tx = CX + 90 * V, ty = CY + 20; Q.fly.forEach((f, i) => { const q = (t - f) / Q.land; if (q <= 0 || q >= 1) return; const k = soft(q) * .6 + q * .4, x0 = CX + (i - 1) * 94, y0 = PH.top + 156, mx = CX + side[i] * (TALL ? 560 : 900), my = lerp(y0, ty, .5), x = (1 - k) ** 2 * x0 + 2 * k * (1 - k) * mx + k * k * tx, y = (1 - k) ** 2 * y0 + 2 * k * (1 - k) * my + k * k * ty, z = lerp(.4, 1, Math.sin(Math.PI * Math.min(1, k * 1.15))) ; g.save(); g.translate(x, y); g.rotate(side[i] * Math.sin(k * Math.PI) * .35); g.scale(z, z); g.globalAlpha = 1 - cl((q - .88) / .12); photo(i, 230, 180); g.restore(); ring(t, f + Q.land, 30, 110, C.cream, .4, 6, tx, ty); }); }
function paper(t) { if (t < Q.tools || t > Q.ask + .3) return; const nb = CY + (t < Q.page ? 202 : lerp(202, 252, P(t, Q.page, .5))) * V, y = nb + (TALL ? 260 : 132), m = P(t, Q.pdf, .25, inn), e = inn((t - Q.ask + .12) / .28);
  if (t < Q.page) Q.fly.forEach((f, i) => { const k = pop((t - Q.tools - .05 - i * .06) / .6), sp = (i - 1) * (TALL ? 290 : 300) * k * (1 - m); g.save(); g.translate(CX + sp, lerp(CY, y + Math.abs(i - 1) * 16 * (1 - m), Math.min(1, k))); g.rotate((i - 1) * .13 * (1 - m * .4) + Math.sin(t * 2 + i) * .015); const z = lerp(.2, 1, k) * (TALL ? 1.2 : .92); g.scale(z * (1 - P(t, Q.page - .1, .1, inn) * .95), z); photo(i, 260, 190); g.restore(); });
  else { const k = pop((t - Q.page) / .55); g.save(); g.translate(CX, lerp(y, CY, e)); g.rotate(-.05 + .02 * Math.sin(t * 2)); const z = (TALL ? 1.35 : .82) * (1 - .6 * e); g.scale(z * Math.max(.05, k), z); for (const d of [2, 1, 0]) { rr(d * 11 * k, -d * 9 * k, 200, 244, 16, d ? ['', '#e6d9c6', '#d2c3ae'][d] : C.cream); } g.save(); g.translate(0, -36); photo(0, 168, 124); g.restore(); rr(-38, 78, 92, 44, 12, C.coral); txt('PDF', -38, 80, 30, C.cream, 800, 'center'); rr(52, 70, 56, 9, 4, 'rgba(36,33,44,.3)'); rr(44, 88, 40, 9, 4, 'rgba(36,33,44,.3)'); g.restore(); } }

// ---- Agent: a ring of dashes turns while it works, waits with the question, and closes into a circle when it is done.
function agent(t) { if (t < Q.ask || t > Q.pals + .1) return; const k = pop((t - Q.ask) / .6), go = soft((t - Q.allow) / .35), fin = soft((t - Q.done + .05) / .3), n = 30, rot = (t - Q.ask) * .25 + 3.2 * P(t, Q.allow, 1.3, soft), r = 380 * k; g.save(); g.lineWidth = lerp(16, 12, fin); g.lineCap = 'round'; for (let i = 0; i < n; i++) { const a = rot + i / n * TAU, hue = (i / n + t * .25) % 1; g.globalAlpha = lerp(lerp(.35, .95, .5 + .5 * Math.cos((i / n) * TAU - t * 5)), 1, Math.max(go * .5, fin)); g.strokeStyle = C.cream; g.beginPath(); g.arc(CX, CY, Math.max(0, r), a, a + TAU / n * lerp(.34, 1, fin)); g.stroke(); } g.restore(); ring(t, Q.done, 380, 520, C.cream, .7, 16); }
function pals(t, front) { if (t < Q.pals || t > Q.pip) return; const el = EL.pals; BUDDIES.map((c, i) => { const k = P(t, Q.pals + i * .025, .8), e = inn((t - Q.gather - i * .01) / .34), a = i / 12 * TAU + (t - Q.pals) * .62 - (1 - k) * 2 + e * 2, d = Math.sin(a); return { c, i, d, a: cl(k * 2) * (1 - cl(e * 4 - 3)), x: CX + lerp(380, el[0], k) * (1 - e) * Math.cos(a), y: CY + (el[2] + lerp(380, el[1], k) * d) * (1 - e), z: lerp(.66, 1.12, .5 + .5 * d) * lerp(.2, 1, k) * (1 - .8 * e) * (TALL ? 1.05 : 1) }; }).filter((o) => o.d > 0 === front).sort((a, b) => a.d - b.d).forEach(({ c, i, x, y, z, a }) => { const m = IMG['c-' + c], h = 150 * z, w = h * m.width / m.height, q = .025 * Math.sin(t * 9 + i * 2); g.save(); g.globalAlpha = a; g.drawImage(m, x - w * (1 + q) / 2, y + h / 2 - h * (1 - q), w * (1 + q), h * (1 - q)); g.restore(); }); }

// ---- The mouse.
let CUR = null; const CLICKS = [Q.media, Q.next, Q.timer, Q.clip, Q.pick, Q.phone, Q.tools, Q.pdf, Q.allow];
function mouse(t) {
  CUR ||= [[2.2, .75, [CX + 60, CY + 24]], [3.75, .6, spot('home', 'media')], [4.75, .6, spot('media1', 'next')], [6.3, .6, spot('media1', 'timer')], [8.8, .6, spot('timer', 'clip')], [10.1, .55, spot('clip', 'c1')], [11.4, .5, spot('clip', 'phone')], [13.4, .5, spot('phone0', 'tools')], [14.2, .45, spot('tools1', 'pdf')], [16.3, .6, spot('ask', 'allow')], [17.3, .6, [W * .9, H + 90]]];
  if (t < 2.2 || t > 18) return; let p = [W * .82, H + 60]; for (const [a, d, to] of CUR) { if (t < a) break; const q = io((t - a) / d) * .6 + soft((t - a) / d) * .4; p = [lerp(p[0], to[0], q), lerp(p[1], to[1], q) + Math.sin(q * Math.PI) * 34]; }
  let dip = 0; for (const c of CLICKS) { dip = Math.max(dip, 1 - Math.abs(t - c) / .09); const at = clickAt(c); if (at) { ring(t, c, 8, 74, C.sun, .45, 9, at[0], at[1]); } }
  g.save(); g.translate(p[0], p[1]); const z = (TALL ? 2.3 : 2) * (1 - .16 * cl(dip)); g.scale(z, z); g.shadowColor = 'rgba(0,0,0,.4)'; g.shadowBlur = 10; g.shadowOffsetY = 4; g.beginPath(); g.moveTo(0, 0); g.lineTo(0, 24); g.lineTo(5.6, 18.8); g.lineTo(9.4, 27.4); g.lineTo(13.6, 25.6); g.lineTo(9.9, 17.2); g.lineTo(17.4, 17); g.closePath(); g.fillStyle = '#fff'; g.fill(); g.shadowColor = 'transparent'; g.lineWidth = 1.7; g.lineJoin = 'round'; g.strokeStyle = '#17132a'; g.stroke(); g.restore();
}
const clickAt = (c) => { const i = CLICKS.indexOf(c); return CUR[i + 1 + (0)][2]; };

// ---- The end: the notch goes up, Pip comes up, the ball lands on the antenna, and the world turns out to be the icon.
const BODY = typeof Path2D !== 'undefined' && new Path2D('M138 393.2C138 287.6 204 254.6 270 254.6C336 254.6 402 287.6 402 393.2C402 472.4 349.2 498.8 270 498.8C190.8 498.8 138 472.4 138 393.2Z');
function finale(t, c) {
  if (t < Q.pip) return; const k = pop((t - Q.pip - .22) / .55), land = t - Q.ball, sq = land > 0 ? .07 * Math.exp(-land * 7) * Math.cos(land * 22) : 0, blink = Math.max(...[21.35, 23.1, 24.3].map((b) => 1 - cl(Math.abs(t - b) / .09))), look = 3 * (soft((t - 22.2) / .3) - soft((t - 23.1) / .3)), br = .008 * Math.sin(t * 3);
  g.save(); g.translate(c.x, c.y); g.scale(c.z, c.z); g.translate(0, (1 - k) * 330);
  g.save(); g.translate(270, 498.8); g.scale(1 + sq + br, 1 - sq - br); g.translate(-270, -498.8);
  g.strokeStyle = '#efdcc8'; g.lineWidth = 13.2; g.lineCap = 'round'; g.beginPath(); g.moveTo(270, 195.2); g.lineTo(270, 261.2); g.stroke(); g.fillStyle = C.cream; g.fill(BODY);
  g.save(); g.clip(BODY); g.globalAlpha = .55; g.fillStyle = '#efdcc8'; g.beginPath(); g.ellipse(429.1, 504.7, 159.7, 115.5, 0, 0, 7); g.fill(); g.restore();
  for (const x of [223.8, 316.2]) { g.save(); g.translate(x + look, 369.4); g.scale(1, 1 - .9 * blink); g.fillStyle = C.ink; g.beginPath(); g.ellipse(0, 0, 20.5, 25.7, 0, 0, 7); g.fill(); g.fillStyle = '#fff'; g.beginPath(); g.arc(7.3, -10.5, 7.6, 0, 7); g.fill(); g.restore(); }
  g.globalAlpha = .7; g.fillStyle = '#ff8fa3'; for (const x of [200.7, 339.3]) { g.beginPath(); g.ellipse(x, 416.3, 18.5, 10.6, 0, 0, 7); g.fill(); } g.globalAlpha = 1; g.strokeStyle = C.ink; g.lineWidth = 9.2; g.beginPath(); g.moveTo(255.5, 416.4); g.quadraticCurveTo(270, 430.9, 284.5, 416.4); g.stroke();
  if (land >= 0) disc(21.1, C.sun, 1, 270, 185.3); g.restore(); g.restore();
  // the notch: from the centre to the top edge, and in the end exactly where the icon has it
  const s0 = [CX, CY, 110 * 5.2 * V, 24 * 5.2 * V], top = TALL ? 190 : 62, u = P(t, Q.pip, .42, io), ic = [c.x + 256 * c.z, c.y + 19 * c.z, 250 * c.z, 118 * c.z], b = soft(c.k), q = [0, 1, 2, 3].map((i) => lerp(lerp(s0[i], [CX, top, 420, 92][i], u), ic[i], b));
  rr(q[0], q[1], q[2], q[3], lerp(q[3] / 2, 39 * c.z, b), '#0a0a0d'); picture('pill-pip', 99, lerp(5.2 * V, 92 / 24, u), q[1] - lerp(5.2 * V, 92 / 24, u) * 12, 1 - cl(c.k * 6));
  const a = cl(c.k * 3 - 1.6); g.save(); g.globalAlpha = a; g.translate(c.x, c.y); g.scale(c.z, c.z); for (const [x, y, h, n] of [[216.5, 24, 20, 0], [232.5, 24, 32, 1], [248.5, 24, 16, 2]]) rr(x, y, 9, h * (1 + .22 * Math.sin(t * 8 + n * 2) * (1 - soft((t - 24) / .6))), 4.5, C.sun); disc(11, C.cream, 1, 300, 24); disc(2, C.ink, 1, 296, 23); disc(2, C.ink, 1, 304, 23); g.restore();
  // the ball leaves the notch, flies round and lands on the antenna
  const f = (t - Q.pip - .12) / (Q.ball - Q.pip - .12); if (f > 0 && f < 1) { const ex = c.x + 270 * c.z, ey = c.y + 185.3 * c.z, e = soft(f), an = -Math.PI / 2 + (1 - e) * 4.2, R = (1 - e) * (TALL ? 380 : 520); const go = soft(f / .4); disc(lerp(20, 21.1 * c.z, e), C.sun, 1, lerp(q[0], ex + R * Math.cos(an) * 1.1, go), lerp(q[1] + 30, ey + R * .55 * Math.sin(an) + (1 - e) * 120 - Math.sin(e * Math.PI) * 30, go)); }
  ring(t, Q.ball, 21.1 * c.z, 21.1 * c.z + 110, C.sun, .5, 9, c.x + 270 * c.z, c.y + 185.3 * c.z);
}
function titles(t) { if (t < Q.name) return; const y = TALL ? 1120 : 690, z = TALL ? 1.05 : 1, line = (s, a, dy, px, col, w) => { const k = P(t, a, .6); let x = CX - wid(s, px * z, w) / 2; [...s].forEach((ch, i) => { const q = P(t, a + i * .016, .55), cw = wid(s.slice(0, i + 1), px * z, w) - wid(s.slice(0, i), px * z, w); txt(ch, x + cw / 2, y + (dy + (1 - q) * 46) * z, px * z, col, w, 'center', cl(q * 1.4 - .2)); x += cw; }); };
  line('Pipnotch', Q.name, 0, 170, C.cream, 800); line('Free for Windows 10 and 11', Q.name + .25, 136, 56, C.cream, 600); line('On the Microsoft Store', Q.name + .5, 222, 46, C.sun, 600); }

function draw(t, ctx = g) {
  g = ctx; g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = 1; g.fillStyle = C.deep; g.fillRect(0, 0, W, H);
  g.save(); const c = world(t); ballIn(t); ring(t, Q.hit, 40, 420, C.sun, .7, 10); record(t); dial(t); track(t, Q.clip, Q.phone - .2, EL.clip); copies(t, false); agent(t); track(t, Q.pals, Q.gather, EL.pals); pals(t, false); phone(t); paper(t); notch(t); copies(t, true); flights(t); pals(t, true); finale(t, c); g.restore(); heads(t); mouse(t); titles(t);
}
// One finished frame: n moments while the shutter is open (half a frame), averaged = motion blur. Then a little still grain.
let grain; function frame(i, n) { const t = i / 60; if (n < 2) return draw(t); if (!grain) { grain = new Float32Array(W * H); let q = 1; for (let p = 0; p < grain.length; p++) { q = (q * 16807) % 2147483647; grain[p] = (q / 2147483647 - .5) * 5; } } const sum = new Uint16Array(W * H * 4); let d; for (let j = 0; j < n; j++) { draw(t + (j + .5) / n / 120); d = g.getImageData(0, 0, W, H); const p = d.data; for (let q = 0; q < p.length; q++) sum[q] += p[q]; } const o = d.data; for (let q = 0, m = 0; q < sum.length; q += 4, m++) { const e = grain[m]; o[q] = sum[q] / n + e; o[q + 1] = sum[q + 1] / n + e; o[q + 2] = sum[q + 2] / n + e; } g.setTransform(1, 0, 0, 1, 0, 0); g.putImageData(d, 0, 0); }
if (typeof document !== 'undefined') {
  const cv = document.querySelector('canvas'); cv.width = W; cv.height = H; g = cv.getContext('2d', { willReadFrequently: true });
  var ready = (async () => { S = await (await fetch('assets/shots.json')).json(); await document.fonts.load('800 50px Gab'); const load = async (u) => { const m = new Image(); m.src = u; await m.decode(); return m; };
    await Promise.all([...Object.keys(S).map(async (n) => { const m = await load(`assets/${n}.png`); IMG[n] = S[n].h > 30 ? await createImageBitmap(m, { resizeWidth: Math.round(S[n].w * 2.6), resizeQuality: 'high' }) : m; }), ...BUDDIES.map(async (c) => { IMG['c-' + c] = await load(`assets/c-${c}.svg`); })]); })();
} else if (typeof module !== 'undefined' && require.main === module) console.log(JSON.stringify({ ...Q, dur: DUR, clicks: CLICKS, heads: HEAD.map((h) => h[0]) }));
