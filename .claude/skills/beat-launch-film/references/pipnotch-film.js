// EXAMPLE ONLY: look up how an effect is drawn. Do not copy the clock at the bottom (BEAT, DROP, SYNC, QUIET...): those numbers belong to that
// film's own song. New films get theirs from the user's song through scripts/song.py.
// Pipnotch launch film: the 18 beats. Times are in seconds and sit on the 60 fps grid. Nothing here keeps state between frames.
const FPS = 60, DUR = 1090 / 60;
const UI = ['idle', 'pill-claude', 'pill-codex', 'approval', 'agents', 'needs', 'done', 'question', 'reply', 'edits', 'usage', 'counting', 'music', 'pill-lyric', 'timer', 'clip', 'phone', 'tools', 'tools-done', 'home'];
const WIN = ['w01', 'w02', 'w03', 'w04', 'w05', 'w06', 'w07', 'w08', 'w09', 'w10', 'w11'], SRF = ['s01', 's02', 's03', 's04', 's05', 's06', 's07', 's08'];
const IMG = {}; let INK = {}, BARS = []; // BARS = the real song, 48 bars for every frame (music.py)
const load = (src) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(Error('image ' + src)); i.src = src; });
async function loadAll() {
  await Promise.all([['Inter', 'assets/fonts/inter.woff2', { weight: '100 900' }], ['GeistMono', 'assets/fonts/geist-mono.woff2', { weight: '500' }]].map(async ([n, u, d]) => { const f = new FontFace(n, `url(${u})`, d); await f.load(); document.fonts.add(f); }));
  INK = window.SURFACE_INK; BARS = await (await fetch('assets/bars.json')).json();
  const jobs = [...UI.map((n) => [n, `assets/ui/${n}.png`]), ...[...WIN, ...SRF].map((n) => [n, `assets/win/${n}.png`])].map(async ([n, u]) => { IMG[n] = await load(u); });
  const svg = (id, m) => { let s = COMPANIONS.find((c) => c.id === id).svg.replace('<svg ', '<svg width="1024" height="1024" '); return 'data:image/svg+xml,' + encodeURIComponent(m ? s.replace('<g class="c-eyes">', `<g transform="${m}">`) : s); };
  for (const c of ['pip', 'puff', 'octo', 'duckling', 'sprout', 'stack', 'moo', 'bitbit']) jobs.push(load(svg(c)).then((i) => { IMG['c-' + c] = i; }));
  jobs.push(load(svg('pip', 'translate(0 38) scale(1 .12) translate(0 -38)')).then((i) => { IMG['pip-shut'] = i; }), load(svg('pip', 'translate(0 38) scale(1 .5) translate(0 -38)')).then((i) => { IMG['pip-half'] = i; }), load(svg('pip', 'translate(0 -3.4)')).then((i) => { IMG['pip-up'] = i; }));
  await Promise.all(jobs);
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
const LIGHT = '#ececed', INKK = '#141416', RED = '#d8435f', GREEN = '#25e04a', CYAN = '#4fd6cf';
// 7 x 12 dot letters, doubled strokes, for "look" and "a".
const DOTS = {
  l: ['.####..', '.####..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '...##..', '.######', '.######'],
  o: ['', '', '', '', '..####..', '.######.', '##....##', '##....##', '##....##', '##....##', '##....##', '##....##', '##....##', '.######.', '..####..'],
  k: ['##......', '##......', '##......', '##......', '##...##.', '##..###.', '##.###..', '#####...', '####....', '#####...', '##.###..', '##..###.', '##...##.', '##...###', '##....##'],
  a: ['', '', '', '', '..#####..', '.#######.', '##....##.', '......##.', '..######.', '.#######.', '##....##.', '##....##.', '##...###.', '.####.###', '..###..##'],
};
function dotLetter(c, ch, x, y, s, mode = 'sq', col = '#f2f2f2', fr = 0) { c.fillStyle = col; DOTS[ch].forEach((row, j) => [...row].forEach((v, i) => { if (v !== '#') return; const X = x + i * s, Y = y + j * s, g = s * .80;
  if (mode === 'sq') c.fillRect(X, Y, g, g); else if (mode === 'line') c.fillRect(X, Y + s * .2, s * 1.01, s * .5); else if (mode === 'tri') { c.beginPath(); c.moveTo(X + g / 2, Y); c.lineTo(X + g, Y + g); c.lineTo(X, Y + g); c.fill(); } else { c.font = `500 ${s * .92}px GeistMono`; c.letterSpacing = '0px'; c.textAlign = 'left'; c.fillText('PIN0'[Math.floor(hash(i * 7 + j * 13 + Math.floor(fr / 3)) * 4)], X, Y + g); } })); }

// The window switcher: every window at once, and the marker runs through them too fast to find anything.
function switcher(c, T) { const p = out(at(T, 5.05, .07)), k = Math.max(0, Math.floor((T - 5.05) / .0517 + 1e-3)), all = ['w04', 'w06', 'w07', 'w03', 'w02', 'w08', 'w09', 'w05', 'w10', 'w01', 'w11', 's07'], tw = 372, th = 232, gx = 30, x0 = 960 - (4 * tw + 3 * gx) / 2, y0 = 172;
  c.save(); c.globalAlpha = p; c.fillStyle = 'rgba(12,12,16,.55)'; c.fillRect(0, 0, W, H); c.fillStyle = 'rgba(30,30,36,.96)'; pill(c, x0 - 44, y0 - 44, 4 * tw + 3 * gx + 88, 3 * (th + 36) + 68, 26); c.fill();
  all.forEach((n, i) => { const x = x0 + (i % 4) * (tw + gx), y = y0 + Math.floor(i / 4) * (th + 36); c.save(); pill(c, x, y, tw, th, 10); c.clip(); c.drawImage(IMG[n], x, y, tw, tw * IMG[n].height / IMG[n].width); c.restore(); if (i === (k * 5 + 1) % 12) { c.strokeStyle = '#fff'; c.lineWidth = 7; pill(c, x - 11, y - 11, tw + 22, th + 22, 16); c.stroke(); } }); c.restore(); }
// Pip looks in from the bottom edge long before anyone says its name.
const peek = (c, x, y, s, n) => c.drawImage(IMG[n], x, y, s, s);
// The song, drawn as bars growing up from y (both = also down).
function bars(c, fr, x, y, w, h, col, both, from = 0) { const v = BARS[fr].slice(from), n = v.length, g = w / n; c.fillStyle = col; v.forEach((q, i) => { const k = Math.max(4, q / 99 * h); c.fillRect(x + i * g, y - k, g * .62, both ? k * 2 : k); }); }

// ---- the beats: [start, name, draw(S, O, t, k, fr)]  t = seconds since the beat began. Returns the shader settings.
const CUTS3 = [1.45, 1.5667, 1.6667, 1.7667, 1.9, 2, 2.1, 2.2, 2.3, 2.4333, 2.6333, 2.7333, 2.8333, 2.9333, 3.0333];
const ORDER3 = ['s01', 's02', 's03', 's04', 's05', 's06', 's07', 's08', 's01', 's03', 's04', 's07', 's02', 's05', 's08'];
const CUTS9 = [7.7333, 7.9, 8.05, 8.1667, 8.3167, 8.4667, 8.6 - .0333];
const LINE1 = 'Where did that window go?', LINE2 = 'Music here. Timer there. Agents somewhere.';
const PILE = [ // name, x, y, width, tilt, pops in at
  ['w04', -90, -30, 560, -.05, 4.2333], ['w06', -40, 95, 640, .03, 4.2333], ['w07', 500, 20, 620, -.02, 4.3354], ['w03', 935, 95, 620, .035, 4.4375], ['w02', 1290, 330, 640, .02, 4.4375], ['w08', 1560, 270, 560, -.03, 4.5396], ['w09', 1500, 610, 600, .03, 4.6417], ['w06', 460, 900, 620, .02, 4.7438], ['w05', 900, 840, 640, -.02, 4.7438],
  ['w10', -120, 700, 700, -.02, 4.8459], ['w01', 220, 210, 760, -.03, 4.948], ['w02', 730, 330, 900, .012, 4.948]];
function pile(c, t) { for (const [n, x, y, w, r, s] of PILE) { if (t < s) continue; const p = out(at(t, s, .30)), i = IMG[n], h = w * i.height / i.width, z = mix(.86, 1, p); c.save(); c.translate(x + w / 2, y + h / 2 + (1 - p) * 40); c.rotate(r * (2 - p)); c.scale(z, z); c.shadowColor = 'rgba(10,10,20,.45)'; c.shadowBlur = 34; c.shadowOffsetY = 14; c.drawImage(i, -w / 2, -h / 2, w, h); c.restore(); } }
const glow = (c, x, y, r, col, a = 1) => { const g = c.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, col); g.addColorStop(1, 'rgba(0,0,0,0)'); c.globalAlpha = a; c.fillStyle = g; c.fillRect(x - r, y - r, 2 * r, 2 * r); c.globalAlpha = 1; };
// The notch as a lamp: a white pill with two eyes, light falling out of it.
function lampNotch(c, x, y, w, h, col, beam, blink, look = 0) {
  const g = c.createLinearGradient(0, y + h, 0, y + h + beam); g.addColorStop(0, col); g.addColorStop(1, 'rgba(0,0,0,0)'); c.save(); c.filter = 'blur(26px)'; c.fillStyle = g; c.beginPath(); c.moveTo(x - w * .44, y + h * .7); c.lineTo(x + w * .44, y + h * .7); c.lineTo(x + w * .52 + beam * .55, y + h + beam); c.lineTo(x - w * .52 - beam * .55, y + h + beam); c.fill(); c.restore();
  c.save(); c.shadowColor = col; c.shadowBlur = 90; c.fillStyle = '#fff'; pill(c, x - w / 2, y, w, h); c.fill(); c.shadowBlur = 40; c.fill(); c.restore();
  c.fillStyle = '#000'; const ew = h * .20, eh = h * .42 * (1 - blink * .8), d = h * .46; for (const s of [-1, 1]) { c.beginPath(); c.ellipse(x + s * d + look * h * .35, y + h * .5, ew, eh * .62, 0, 0, 7); c.fill(); }
}
const BEATS = [
  [0, 'tab', (S, O, t, fr) => { fill(S, LIGHT); const px = 318, x = 470, y = 654; const a = typed('Tab 2', t, 0, .26); say(S, a, x, y, px, INKK, 500);
    const wx = wide(S, 'Tab 2', px, 500), dw = wide(S, '6', px, 500);
    if (t >= .25) { const v = 3 + [.33, .41, .49, .57].reduce((s, q) => s + out(at(t, q, .075)) * .75, 0); S.save(); S.beginPath(); S.rect(x + wx - 10, 200, dw + 40, 760); S.clip(); font(S, px, 500); S.fillStyle = INKK;
      for (let d = 1; d <= 7; d++) { const yy = y + (d - v) * 330; if (yy < 60 || yy > 1300) continue; S.fillText(d, x + wx + 2, yy); } S.restore();
      for (const [y0, y1] of [[180, 405], [980, 690]]) { const g = S.createLinearGradient(0, y0, 0, y1); g.addColorStop(0, LIGHT); g.addColorStop(.45, 'rgba(236,236,237,.93)'); g.addColorStop(1, 'rgba(236,236,237,0)'); S.fillStyle = g; S.fillRect(x + wx - 20, Math.min(y0, y1), dw + 50, Math.abs(y1 - y0)); } }
    const cx = x + (t < .25 ? wide(S, a, px, 500) : wx + dw) + 34; if (t > .04) { S.fillStyle = INKK; S.fillRect(cx, y - 22, 150, 20); }
    return { lens: { k: .09, zoom: 1 + t * .05, c: [0, 0] }, crt: { lines: .036, vig: .5, dirt: 3 } }; }],
  [.6333, 'track', (S, O, t, fr) => { fill(S, '#000'); const px = 318, y = 640, x0 = 452, str = 'Tab 26', f2 = t > .3667; const boxes = []; let x = x0; const roll = 1 - out(at(t, 0, .2));
    for (let i = 0; i < str.length; i++) { const ch = str[i], w = wide(S, ch, px, 540), dy = i === 5 ? roll * 210 : 0; if (ch !== ' ') { const m = S.measureText(ch); boxes.push([x - m.actualBoundingBoxLeft - 8, y + dy - m.actualBoundingBoxAscent - 12, m.actualBoundingBoxRight + m.actualBoundingBoxLeft + 16, m.actualBoundingBoxAscent + m.actualBoundingBoxDescent + 24, ch, x, y + dy]); } x += w; }
    if (!f2) { say(S, 'Tab 2', x0, y, px, '#fff', 540); S.save(); S.beginPath(); S.rect(boxes[4][0] - 6, 300, 400, 356 + 30); S.clip(); S.fillText('6', boxes[4][5], boxes[4][6]); S.restore(); }
    else { const k = 26, tmp = new OffscreenCanvas(W / k | 0, H / k | 0), q = tmp.getContext('2d'); q.fillStyle = '#000'; q.fillRect(0, 0, 99, 99); q.scale(1 / k, 1 / k); say(q, str, x0, y, px, '#fff', 640); const d = q.getImageData(0, 0, tmp.width, tmp.height).data; S.fillStyle = '#fff'; for (let j = 0; j < tmp.height; j++) for (let i = 0; i < tmp.width; i++) if (d[(j * tmp.width + i) * 4] > 118) S.fillRect(i * k, j * k, k + .5, k + .5);
      const n = boxes.length; for (let i = 0; i < n; i++) { const [a, b, w, h] = boxes[i]; const cut = .35 + hash(i + 3) * .3; boxes[i] = [a, b, w, h * cut - 6]; boxes.push([a + w * .12, b + h * cut + 6, w * .8, h * (1 - cut) - 6]); } }
    const mid = boxes.map((b) => [b[0] + b[2] / 2, b[1] + b[3] / 2]); O.lineWidth = 2.4; O.strokeStyle = RED; boxes.forEach((b, i) => { if (t < i * .008) return; O.strokeRect(b[0], b[1], b[2], b[3]); coord(O, b[0] + 2, b[1], 19); });
    for (let i = 0; i < mid.length; i++) { const j = (i + 1) % mid.length; orbit(O, mid[i], mid[j], j ? 46 + 20 * hash(i) : -210, at(t, .02 + i * .02, .16), '#d6d6da', 1.8, fr); } orbit(O, mid[1], mid[4], 250 + 40 * Math.sin(t * 5), at(t, .08, .2), '#d6d6da', 1.8, fr); mid.forEach((m) => dot(O, ...m, 7, GREEN));
    const p = out(at(t, 0, .22)); return { lens: { bend: mix(1.05, .62, p), fan: -.34, k: 0, zoom: mix(1.62, 1.42, p) - t * .08, c: [0, .02], off: [0, .045] }, crt: { lines: .03, bloom: .10 } }; }],
  [1.1, 'shatter', (S, O, t, fr) => { if (t < .1167) { S.drawImage(IMG.w11, -t * 300, -60 - t * 200, 2180, 1226); return { glyph: { cell: [30, 30], gain: .80, cut: .16 }, lens: { k: .05, zoom: 1.04 }, crt: { bloom: .25 } }; }
    if (t < .2167) { S.drawImage(IMG.s07, 0, 0); return { lens: { k: .16, zoom: 1.12 + t * .2, tR: 60, tx: [.45, 1.1] }, crt: { lines: .07, vig: .5 } }; }
    S.drawImage(IMG.s02, -40, -20, 2000, 1125); const p = at(t, .2167, .1333); return { glyph: { cell: [33, 33], gain: mix(2.4, .9, p), cut: .10, white: .6 }, lens: { zoom: 1.05 }, crt: { bloom: .3 } }; }],
  [1.45, 'where', (S, O, t, fr) => { const T = t + 1.45, i = step(T, CUTS3), n = ORDER3[i], last = T > 3.0333; S.drawImage(IMG[n], 0, 0); say(S, typed(LINE1, T, 1.45, 1.12), 530, 545, 74, INK[n].ink, 480);
    if (last) { const p = at(T, 3.0333, .1); return { glyph: { cell: [33, 33], gain: mix(3, 1.4, p), cut: .10, white: .7 }, lens: { k: .10, zoom: 1.12 }, crt: { bloom: .35, lines: .05 } }; }
    const s = T - CUTS3[i]; return { lens: { k: .17, zoom: 1.02 + t * .035 + .05 * Math.exp(-s * 26), rot: -.012, c: [-.12, 0], off: [.02 + t * .012, 0], tR: 62, tx: [.50, 1.02], ty: [.30, .62], band: [.505, .05] }, crt: { lines: .085, vig: .62, dirt: 3, bloom: .06 } }; }],
  [3.1333, 'wall', (S, O, t, fr) => { fill(S, t < .28 ? '#e9e6ee' : LIGHT); const x = 150 + t * 8;
    if (t < .28) { glow(S, 500, 300, 900, 'rgba(190,160,220,.75)', .8); glow(S, 1500, 800, 900, 'rgba(240,170,170,.7)', .8); glow(S, 1100, 260, 700, 'rgba(160,190,240,.7)', .7); }
    say(S, typed(LINE2, t, .12, .76), x, 568, 78, INKK, 500);
    if (t >= .28) bars(S, fr, 150, 1080, 1620, 330 * out(at(t, .28, .25)), INKK);
    if (t < .28) return { glyph: { cell: [33, 33], gain: mix(1.0, 1.16, at(t, 0, .25)), cut: .05, seed: Math.floor(fr / 5) }, crt: { lines: .02 } };
    if (t >= 1) { const p = at(t, 1, .1); return { glyph: { cell: [16, 16], gain: .98, cut: .05, seed: fr }, lens: { k: mix(.1, .75, p), zoom: mix(1, 1.25, p) }, crt: { lines: .02 } }; }
    return { lens: { zoom: 1 + .02 * io(at(t, .28, .8)) }, crt: { lines: .036, dirt: 1 } }; }],
  [4.2333, 'pile', (S, O, t, fr) => { const T = t + 4.2333; fill(S, LIGHT); say(S, LINE2, 158, 568, 78, INKK, 500); pile(S, T); const pan = out(at(T, 4.2333, 1.3));
    const A = [1245, 210], B = [1800, 760], C = [585, 640], q = (s, d = .25) => out(at(T, s, d));
    if (T > 4.5) { const z = q(4.5, .2); brackets(O, 935 - 14, 95 - 14, 648, 292, CYAN, 3, .3 * z); coord(O, 925, 78, 22, '#111', 925 + pan * 40, 78 + pan * 60); dot(O, ...A, 8, '#fff'); }
    if (T > 4.75) { orbit(O, A, B, 150, q(4.75), '#fff', 2.6, fr); if (T > 4.85) { brackets(O, B[0] - 60, B[1] - 26, 120, 52, CYAN, 3); coord(O, B[0] - 70, B[1] - 34, 22, '#fff', 1686 + pan * 21, 719 + pan * 6); dot(O, ...B, 8, '#fff'); } }
    if (T > 4.86) { orbit(O, B, C, 330, q(4.86, .2), '#fff', 2.6, fr); orbit(O, C, A, -240, q(4.89, .2), '#fff', 2.6, fr); if (T > 4.88) { brackets(O, C[0] - 74, C[1] - 22, 148, 44, CYAN, 3); coord(O, C[0] - 74, C[1] - 30, 22, '#fff', 259 + pan * 230, 680 - pan * 78); dot(O, ...C, 8, '#fff'); } }
    peek(S, 1530, 1080 - 345 * out(at(T, 4.45, .2)), 300, T > 4.8 ? 'pip-up' : 'c-pip'); if (T > 5.05) { O.clearRect(0, 0, W, H); switcher(S, T); }
    const e = at(T, 5.36, .1067); return { lens: { k: .20, zoom: 1.02 + .05 * io(at(T, 4.23, 1.23)) + inn(e) * .5, rot: .015 - t * .02 - inn(e) * .25, off: [.03 - t * .05, .02 - t * .035] }, crt: { lines: .04, vig: .12 } }; }],
  [5.4667, 'but', (S, O, t, fr) => { fill(S, '#000'); const p = out(at(t, 0, .45)), clean = t >= .4333; say(S, 'BUT', 960 - wide(S, 'BUT', 850, 640) / 2, 848, 850, '#fff', 640);
    if (!clean) { S.strokeStyle = '#fff'; S.lineWidth = 3; O.lineWidth = 2; orbit(O, [420, 560], [960, 800], 160, 1, '#444', 3, fr); O.strokeStyle = '#4fb8a4'; O.strokeRect(330, 390, 230, 130); O.strokeRect(330, 600, 250, 130); dot(O, 960, 480, 9, '#a31bb0'); dot(O, 445, 660, 9, '#a31bb0'); coord(O, 340, 590, 26, '#333');
      return { glyph: { cell: [mix(64, 24, p), mix(64, 24, p)], gain: mix(.42, 1.05, at(t, 0, .24)), cut: mix(.12, .04, p), seed: Math.floor(fr / 4), white: 1 }, lens: { zoom: mix(2.7, 1.0, io(at(t, .06, .38))), rot: mix(.55, 0, io(at(t, .06, .38))), k: mix(.5, 0, p), off: [mix(-.18, 0, p), mix(.05, 0, p)], th: mix(9, 6, p) }, crt: { lines: 0 } }; }
    return { glyph: { cell: [22.5, 22.5], gain: 1, cut: .06, seed: 0, white: 1 }, lens: { zoom: 1 + .03 * (t - .43) }, crt: { bloom: .16, lines: .02 } }; }],
  [6.3167, 'eyes', (S, O, t, fr) => { const T = t + 6.3167; fill(S, '#e8e4d8'); S.save(); S.translate(W / 2, H / 2); S.scale(1.12, 1.12); S.translate(-W / 2, -H / 2); pile(S, 6); S.restore(); say(O, typed('You only have two eyes.', T, 6.4, .26), 424, 560, 98, '#e8e6ea', 600);
    const z = mix(1.7, 1.12, out(at(t, 0, .8))), blink = T < 6.68 ? 1 : mix(.35, 1, out(at(T, 6.68, .14))), eye = { zoom: z, open: T > 6.62 && T < 6.7 ? .55 : blink, look: [-.02 + .02 * t, .01], pos: [-.04, -.01], refl: .70 };
    if (T < 6.6333) return { top: 1, eye: { ...eye, zoom: z * 1.12, pos: [-.10, .04] }, glyph: { cell: [23, 23], gain: mix(1.35, 1.0, at(t, 0, .2)), cut: .09, seed: Math.floor(fr / 6) }, crt: { bloom: .15 } };
    if (T < 6.7333) return { top: 1, eye: { ...eye, open: .35, zoom: z * 1.3, pos: [.1, 0] }, glyph: { cell: [16, 16], gain: .85, cut: .06 }, crt: { bloom: .15 } };
    if (T < 6.95) return { top: 1, eye: { ...eye, dark: .16 }, lens: { blur: mix(46, 4, out(at(T, 6.7333, .2))) }, crt: { lines: .06, bloom: .12, vig: .25, rgb: 3 } };
    return { top: 1, eye: { ...eye, dark: mix(.25, .85, at(T, 6.95, .15)) }, glyph: { cell: [20, 20], gain: .9, cut: .07, seed: fr >> 2 }, crt: { bloom: .2 } }; }],
  [7.1, 'look', (S, O, t, fr) => { const T = t + 7.1, n = step(T, [7.2, 7.3, 7.4167, 7.5667]) + 1, s = 32, y = 300, xs = [330, 640, 965, 1290]; const flash = T >= 7.6333 && T < 7.6667, asc = (T >= 7.45 && T < 7.55) || flash; fill(S, '#000');
    for (let i = 0; i < n; i++) { dotLetter(S, 'look'[i], xs[i], y, s, asc ? 'asc' : 'sq', '#f4f4f4', fr); if (!asc && (i === 1 || i === 2)) { const up = T > 7.66 ? 1.6 : 0; S.fillStyle = '#25e04a'; S.fillRect(xs[i] + (3 + (T < 7.6 ? 0 : 0)) * s, y + (9 - up) * s, s * 1.8, s * 1.8); } }
    if (!asc) { O.strokeStyle = 'rgba(190,190,200,.55)'; O.lineWidth = 1.6; for (let i = 0; i < n; i++) { const bx = xs[i] - 14, by = y + (i === 1 || i === 2 ? 4 : 0) * s - 14; brackets(O, bx, by, 8 * s + 24, (i === 1 || i === 2 ? 11 : 15) * s + 22, 'rgba(200,200,210,.6)', 1.8, .22); coord(O, bx, by - 2, 17, '#b9b9c2'); if (i) orbit(O, [xs[i - 1] + 120, y + 330], [xs[i] + 120, y + 330], i % 2 ? 130 : -150, 1, '#8d8d96', 1.6, fr); }
      if (T > 7.6667) { orbit(O, [450, 400], [1420, 400], -190, 1, '#8d8d96', 1.6, fr); orbit(O, [450, 700], [1420, 700], 170, 1, '#8d8d96', 1.6, fr); } }
    return { lens: { k: .16, fit: 1, zoom: 1.20 + t * .06, fan: .02 }, crt: { inv: flash ? 1 : 0, lines: flash ? .02 : .02, bloom: .12 } }; }],
  [7.7333, 'everything', (S, O, t, fr) => { const T = t + 7.7333, i = step(T, CUTS9), s = T - CUTS9[i]; fill(S, '#000');
    // a real page of the app each time, close up: [cutout, width on screen, x, y]
    const [n, w, x, y] = [['music', 1900, 150, 250], ['timer', 2300, 90, -40], ['phone', 2300, 60, 130], ['clip', 2700, 60, -260], ['tools', 2500, 70, 60], ['usage', 2100, 90, 130], ['home', 2500, 60, 80]][i]; const hh = img(S, n, x, y, w); S.strokeStyle = 'rgba(255,255,255,.20)'; S.lineWidth = 7; pill(S, x, y, w, hh, 104 * w / 1840); S.stroke();
    const g = S.createLinearGradient(560, 0, 985, 0); g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(.6, 'rgba(0,0,0,.72)'); g.addColorStop(1, '#000'); S.fillStyle = g; S.fillRect(560, 0, 1400, H);
    say(O, 'everything you need', 950, 565, 86, '#f0eff2', 560);
    return { lens: { k: .13, zoom: 1.0 + .05 * Math.exp(-s * 22) + t * .015, tR: 34, ty: [.27, .56] }, crt: { lines: .10, dirt: 2, vig: .25, bloom: .10 } }; }],
  [8.65, 'lives', (S, O, t, fr) => { const T = t + 8.65, i = step(T, [8.65, 8.8167, 8.9667]); fill(S, '#000'); S.save();
    if (i === 0) { S.translate(960, 560); S.scale(1 + t, 1 + t); S.drawImage(IMG['c-puff'], -1200, -1560, 2400, 2400); S.globalCompositeOperation = 'multiply'; fill2(S, '#7f92ff'); } else if (i === 1) { S.translate(960, 540); S.scale(1 + t * .5, 1 + t * .5); S.drawImage(IMG['c-octo'], -1200, -1500, 2400, 2400); S.globalCompositeOperation = 'multiply'; fill2(S, '#ffa9bd'); } else S.drawImage(IMG.w11, 0, 0);
    S.restore(); S.save(); S.filter = 'blur(26px)'; S.fillStyle = '#000'; S.fillRect(-60, 455, W + 120, 225); S.restore();
    const px = 236, str = 'lives in', x = 960 - wide(O, str, px, 640) / 2, y = 625; say(O, str, x, y, px, '#f5f4f7', 640); const pts = [0, 1, 4, 6].map((k) => [x + wide(O, str.slice(0, k), px, 640) + 30, y - 74]); pts.forEach((p, k) => { O.strokeStyle = 'rgba(120,110,255,.8)'; O.lineWidth = 1.6; O.strokeRect(p[0] - 32, p[1] - 28, 64, 56); dot(O, ...p, 6, '#ff3b4e'); coord(O, p[0] - 36, p[1] - 34, 19); if (k) orbit(O, pts[k - 1], p, 34, at(t, k * .04, .1), '#fff', 1.8, fr); }); orbit(O, pts[3], pts[0], -110, at(t, .1, .15), '#fff', 1.8, fr);
    return { glyph: { cell: [15, 21], set: 1, gain: i === 2 ? .95 : .85, cut: .13, seed: Math.floor(fr / 4), white: .25 }, lens: { bend: .30, k: .16, zoom: 1.02 + t * .10, c: [0, .02], off: [0, .01] }, crt: { bloom: .35, lines: .03 } }; }],
  [9.1333, 'a', (S, O, t, fr) => { const T = t + 9.1333, dive = T >= 9.4667; fill(S, dive ? '#000' : '#19191b');
    if (!dive) { const k = step(T, [9.1333, 9.2333, 9.3333]), s = [10, 23, 38][k] * (1 + (T - [9.1333, 9.2333, 9.3333][k]) * (k === 2 ? 1.2 : 2)); dotLetter(S, 'a', 960 - 4.4 * s, 540 - 9.5 * s, s, ['tri', 'line', 'sq'][k], '#f1f1f1'); return { lens: { k: .04 }, crt: { lines: .012, grain: .012 } }; }
    const p = at(T, 9.4667, .15); if (p < .62) dotLetter(S, 'a', 960 - 4.4 * 46 - p * 60, 540 - 9.5 * 46, 58, 'sq', '#fff'); else { say(S, 'Tiny', 380, 640, 170, '#fff', 700); pill(S, 1120, 380, 520, 210); S.fillStyle = '#fff'; S.fill(); }
    return { glyph: { cell: [30, 30], set: 3, gain: 1, cut: 0, seed: 2 }, lens: { swirl: mix(.35, -.7, p), zoom: mix(1.05, 1.5, p), k: .35, rot: mix(0, .12, p) }, crt: { lines: 0, bloom: .1 } }; }],
  [9.6167, 'tiny', (S, O, t, fr) => { fill(S, '#06050c'); const i = expo(at(t, .03, .45)), bl = Math.max(0, 1 - Math.abs(t - .52) / .07); const wash = S.createLinearGradient(0, 0, 0, H); wash.addColorStop(0, '#17122a'); wash.addColorStop(1, '#08070e'); S.fillStyle = wash; S.fillRect(0, 0, W, H);
    lampNotch(S, 1330, mix(180, 372, i), mix(230, 380, i) + 6 * Math.sin(t * 5), 148, '#5b3df0', 620, bl, -.5 * out(at(t, .25, .2)));
    say(O, 'Tiny', 440, 590, 138, '#fff', 620); const sw = 1 - i, fl = t < .0334;
    return { glyph: { cell: [21, 21], gain: 1.05, cut: .10, seed: Math.floor(fr / 7), keep: .55 }, lens: { k: sw * .5, fan: sw * .9, rot: sw * -.28, swirl: sw * .9, zoom: mix(1.02, 1, i) + t * .022, blur: fl ? 26 : 0, edge: [.05, .04, .09] }, crt: { tone: fl ? 1 : 0, inv: fl ? 1 : 0, tint: fl ? [1.1, 1.1, 1.1] : [1, 1, 1], bloom: fl ? 0 : .45, lines: .03 } }; }],
  [10.5333, 'notch', (S, O, t, fr) => { fill(S, '#050202'); const p = expo(at(t, 0, .55)), q = io(at(t, .5, .42)), bl = Math.max(0, 1 - Math.abs(t - .42) / .07);
    lampNotch(S, 585, mix(330, 300, q), mix(380, 760, p) + q * 70, mix(148, 230, p) + q * 24, '#f0420f', 640, bl, .55 * out(at(t, .2, .2)));
    say(O, 'Notch', 1180, 590, 138, '#fff', 620); return { glyph: { cell: [21, 21], gain: 1.05, cut: .10, seed: Math.floor(fr / 7), keep: .5 }, lens: { zoom: 1.03 + .03 * Math.exp(-t * 14) - t * .018 }, crt: { bloom: .45, lines: .03 } }; }],
  [11.6667, 'agents', (S, O, t, fr) => { const T = t + 11.6667, i = step(T, [11.6667, 12.3333, 12.3667 + .0333, 12.6333]), flash = i === 1; fill(S, '#000'); const str = 'and all your AI agents', tx = 960 - wide(O, str, 107, 560) / 2;
    const eye2 = (cx, cy, rx, ry, a, b) => { const g = S.createLinearGradient(0, cy - ry, 0, cy + ry); g.addColorStop(0, a); g.addColorStop(1, b); S.fillStyle = g; S.beginPath(); S.ellipse(cx, cy, rx, ry, 0, 0, 7); S.fill(); };
    S.save(); S.filter = 'blur(10px)';
    if (i <= 1) { const g = .22 + .78 * io(at(T, 11.6667, .36)), b = Math.max(0, 1 - Math.abs(T - 12.22) / .06), ry = 300 * g * (1 - .8 * b) + 4; eye2(560, 540, 330, ry, '#ff2ec4', '#3a49ff'); eye2(1360, 540, 330, ry, '#e02cff', '#3a49ff'); const lx = 60 * Math.sin((T - 11.7) * 5); S.fillStyle = '#000'; S.globalAlpha = g * .9; for (const c of [560, 1360]) { S.beginPath(); S.ellipse(c + lx, 540, 105, 140 * (1 - .8 * b), 0, 0, 7); S.fill(); } S.globalAlpha = 1; eye2(520 + lx, 430, 60, 60 * g, '#ffe14a', '#ff8a3a'); eye2(1320 + lx, 430, 60, 60 * g, '#ffe14a', '#ff8a3a'); }
    else if (i === 2) { S.lineWidth = 92; for (let k = 0; k < 26; k++) { const a = k / 26 * 6.283 + (T - 12.4) * 2.2, h = (k / 26); S.strokeStyle = `hsl(${mix(185, 262, h)} 95% ${mix(62, 22, h)}%)`; S.beginPath(); S.ellipse(960, 545, 800, 400, 0, a, a + .17); S.stroke(); } }
    else { S.filter = 'none'; [['octo', 'pip', 'sprout', 'puff'], ['stack', 'moo', 'duckling', 'bitbit']].forEach((row, r) => row.forEach((c, k) => { const hop = Math.abs(Math.sin((T - 12.63) * 9 + k * .9 + r)) * 34; S.drawImage(IMG['c-' + c], (r ? -90 : 0) + k * 490 - (T - 12.63) * (r ? -60 : 60), (r ? 600 : -40) - hop, 520, 520); })); S.globalCompositeOperation = 'multiply'; const g = S.createLinearGradient(0, 200, 0, 760); g.addColorStop(0, '#a99bff'); g.addColorStop(1, '#4fe0ff'); S.fillStyle = g; S.fillRect(0, 0, W, H); }
    S.restore(); if (T < 12.12) { if (T > 11.95) say(S, str, tx, 580, 107, '#cfd4ff', 560); } else say(T < 12.32 || i > 1 ? O : S, str, tx, 580, 107, '#e9e8f0', 560);
    if (flash) return { glyph: { cell: [12, 22], set: 2, gain: 3, cut: 0 }, lens: { th: 7, bend: -.35, k: .2, zoom: 1.12 }, crt: { inv: 1, lines: 0 } };
    const early = at(T, 11.7, .42); return { glyph: { cell: i === 0 && T < 12.1 ? [mix(44, 14, early), mix(30, 22, early)] : i === 3 ? [10, 17] : [13, 21], set: 2, gain: 1.15, cut: .05 + .25 * (1 - early), seed: i === 0 ? fr >> 1 : fr >> 3, white: i === 0 && T < 12.12 ? 0 : .55 }, lens: { k: .07, zoom: 1 + .04 * at(T, 11.7, 1.3) }, crt: { rgb: i === 0 ? mix(12, 2, early) : 1.5, bloom: mix(.95, .5, early), lines: .03 } }; }],
  [12.95, 'report', (S, O, t, fr) => { fill(S, '#000'); say(O, typed('report to', t, .03, .26), 1120, 575, 112, '#e2e0e6', 560); return { eye: { zoom: 1.12 - t * .12, open: mix(.45, .95, out(at(t, 0, .3))), look: [-.02 + .02 * io(at(t, .2, .25)), .03 + .05 * io(at(t, .2, .25))], pos: [-.46, .04], refl: 0, dark: mix(.80, .46, at(t, 0, .3)), cool: .5 }, glyph: { cell: [16, 16], gain: 1.15, cut: .075, seed: 1 }, crt: { bloom: .5, lines: .02 } }; }],
  [13.4667, 'pill', (S, O, t, fr) => { const T = t + 13.4667, i = Math.min(12, Math.floor((t + 1e-4) / .13333)), s = t - i * .13333; fill(S, '#0a0a0c'); glow(S, 1400, 540, 900, 'rgba(70,60,110,.6)', .5);
    // The last card stays: the question that was buried in the window pile, answered with one click.
    const list = ['pill-claude', 'edits', 'pill-codex', 'needs', 'agents', 'counting', 'question', 'pill-lyric', 'usage', 'approval', 'approval', 'approval', 'approval'], hold = i >= 9, n = list[i], im = IMG[n]; const w = im.height < 100 ? im.width * .78 : 860, h = w * im.height / im.width, x = 1390 - w / 2, y = 540 - h / 2, press = Math.max(0, 1 - Math.abs(t - 1.44) / .06), z = hold ? 1 + .05 * Math.exp(-(t - 1.2) * 30) : 1 + .05 * Math.exp(-s * 40);
    O.save(); O.translate(1390, 540); O.scale(z, z); O.translate(-1390, -540); O.shadowColor = 'rgba(150,130,255,.55)'; O.shadowBlur = 60; O.fillStyle = '#000'; pill(O, x + 1, y + 1, w - 2, h - 2, Math.min(h / 2, 74)); O.fill(); O.shadowBlur = 0; O.drawImage(im, x, y, w, h); O.strokeStyle = 'rgba(255,255,255,.16)'; O.lineWidth = 2; pill(O, x, y, w, h, Math.min(h / 2, 74)); O.stroke();
    if (hold) { const bx = x + w * .862, by = y + h * .74, m = out(at(t, 1.2, .2)), q = at(t, 1.44, .22); if (press || q > 0) { O.strokeStyle = `rgba(205,190,255,${.9 * (1 - q)})`; O.lineWidth = 5; const g = 26 * out(q); pill(O, bx - 94 - g, by - 34 - g, 188 + 2 * g, 68 + 2 * g); O.stroke(); }
      O.save(); O.translate(mix(1960, bx + 14, m), mix(960, by + 6, m)); O.scale(2.5 * (1 - .14 * press), 2.5 * (1 - .14 * press)); O.fillStyle = '#fff'; O.strokeStyle = '#111'; O.lineWidth = 1.6; O.lineJoin = 'round'; O.shadowColor = 'rgba(0,0,0,.6)'; O.shadowBlur = 14; O.beginPath(); O.moveTo(0, 0); O.lineTo(0, 22); O.lineTo(5.4, 17.2); O.lineTo(9, 25); O.lineTo(12.6, 23.4); O.lineTo(9.2, 15.8); O.lineTo(16.2, 15.4); O.closePath(); O.fill(); O.shadowBlur = 0; O.stroke(); O.restore(); }
    O.restore();
    O.save(); O.shadowColor = 'rgba(255,255,255,.55)'; O.shadowBlur = 26; say(O, typed('one small pill', t, .02, .34), 190, 575, 104, '#dcdbe2', 560); O.restore();
    return { glyph: { cell: [16, 16], gain: .9, cut: .01, seed: i }, lens: { zoom: 1 + t * .012 }, crt: { bloom: .12, lines: .03 } }; }],
  [15.1667, 'meet', (S, O, t, fr) => { fill(S, '#000'); const px = 132, A = 'meet ', B = 'Pipnotch', wA = wide(O, A, px, 600), wB = wide(O, B, px, 600), x = 960 - (wA + wB) / 2, s = typed(A + B, t, .04, .34), y = 584; say(O, s, x, y, px, '#fff', 600);
    if (t > .16) { const part = s.slice(5), w = t < .43 ? wide(O, part || 'i', px, 600) : wB, p = out(at(t, .43, .2)), pd = mix(26, 12, p), x0 = x + wA - pd, y0 = y - 102 - pd, x1 = x + wA + w + pd, y1 = y + 32 + pd * .6; O.strokeStyle = RED; O.lineWidth = 2.4; O.strokeRect(x0, y0, x1 - x0, y1 - y0); dot(O, x1, y1, 6, GREEN); coord(O, x0 + 1, y0, 20, '#e9e9ee', x0, y0 + 3 * t); }
    if (t > .3) bars(O, fr, x + wA, 790, wB, 74 * out(at(t, .3, .3)), 'rgba(216,67,95,.85)', true, 14);   // the singer, alone
    if (t < .12) glow(S, 1700, 400, 900, 'rgba(120,120,130,.5)', 1 - t / .12); return { glyph: { cell: [12, 12], gain: .9, cut: .01 }, lens: { zoom: 1 + .03 * t }, crt: { lines: .015, bloom: .06 } }; }],
  [16.4667, 'end', (S, O, t, fr) => { fill(S, '#fff'); const pop = expo(at(t, 0, .5)), T = t; // soft printed rings behind, light falling from the notch
    if (true) { const f = 1 - at(t, 1.0, .5) * .75; S.strokeStyle = `rgba(150,140,170,${.34 * f})`; S.lineWidth = 2; for (const cx of [-160, 2080]) for (let r = 60; r < 760; r += 9) { S.beginPath(); S.ellipse(cx + 10 * Math.sin(r * .02 + t * 2), 560, r * 1.02, r * 1.4, .25 * (cx < 0 ? 1 : -1), 0, 7); S.stroke(); } const g = S.createRadialGradient(960, 540, 420, 960, 540, 1080); g.addColorStop(0, '#fff'); g.addColorStop(.45, 'rgba(255,255,255,.85)'); g.addColorStop(1, 'rgba(255,255,255,0)'); S.fillStyle = g; S.fillRect(0, 0, W, H); }
    const z = mix(.80, 1, pop) * (1 + t * .055), s = 560 * z, look = T > .62 ? 'pip-up' : 'c-pip', b = [.533, .883].some((q) => Math.abs(T - q - .03) < .026) ? 'pip-shut' : [.533, .883].some((q) => Math.abs(T - q - .03) < .06) ? 'pip-half' : look;
    S.drawImage(IMG[b], 960 - s / 2, 590 - s * .60, s, s);
    const d = out(at(t, .52, .5)), pw = 420, ph = pw * IMG.idle.height / IMG.idle.width; S.save(); S.shadowColor = 'rgba(30,20,50,.28)'; S.shadowBlur = 40; S.shadowOffsetY = 14; if (t > .52) img(S, 'idle', 960 - pw / 2, mix(-130, 44, d), pw); S.restore();
    const cap = 'Free for Windows 10 and 11', cp = out(at(t, .33, .12)); if (cp > 0) { S.globalAlpha = cp; say(S, cap, 960 - wide(S, cap, 58, 550) / 2, 962 + (1 - cp) * 18, 58, '#1b1820', 550); S.globalAlpha = 1; }
    return { lens: { zoom: 1 }, crt: { lines: .006, grain: .01 } }; }],
];
function fill2(c, col) { c.setTransform(1, 0, 0, 1, 0, 0); c.fillStyle = col; c.fillRect(0, 0, W, H); }
// ---- The song. Every beat above is written on the reference clip's clock; this table bends that clock so each cut lands on the music.
// [song beat, time in the film above]. -7 = the first frame, 0 = the drop, 8 / 16 / 24 = new phrases, 28 = everything stops but the singer, 32 = it all
// comes back, 33 = the last kick. A quarter = one sixteenth note. music.py cuts the song to the same BEAT and DROP.
const BEAT = .44153, DROP = 3.1, QUIET = 28, BACK = 32, LAST = 33;
const SYNC = [[-6, .6333], [-5, 1.1], [-4.75, 1.2167], [-4.5, 1.3167], ...CUTS3.map((c, i) => [-4 + i / 4, c]), [0, 3.1333], [.5, 3.4133], [1.8, 4.1333], [2, 4.2333], [4, 5.05], [4.75, 5.36],
  [5, 5.4667], [6, 5.9], [7, 6.3167], [7.7, 6.6333], [8, 6.7333], [8.2, 6.95], [8.53, 7.1], [8.75, 7.2], [9, 7.3], [9.25, 7.4167], [9.5, 7.5667], ...CUTS9.map((c, i) => [i ? 10.25 + i / 4 : 10, c]),
  [12, 8.65], [12.5, 8.8167], [12.75, 8.9667], [13, 9.1333], [13.25, 9.2333], [13.5, 9.3333], [13.67, 9.4667], [14, 9.6167], [15, 10.1367], [16, 10.5333], [17, 10.9533], [19, 11.6667],
  [20.25, 12.3333], [20.4, 12.4], [21, 12.6333], [21.85, 12.95], [22, 13], ...[...Array(10)].map((_, i) => [24 + i / 4, 13.4667 + i * .13333]), [27, 14.9067], [28, 15.1667], [29, 15.5967], [30, 16.4667], [31, 16.8167], [31.62, 16.9867], [32, 17.2667]]
  .map(([b, f]) => [Math.round((DROP + b * BEAT) * FPS) / FPS, f]);
SYNC.unshift([0, 0]); SYNC.push([DUR, DUR]);
function songClock(t) { let i = 1; while (i < SYNC.length - 1 && t >= SYNC[i][0] - 1e-6) i++; const [a, fa] = SYNC[i - 1], [b, fb] = SYNC[i]; return fa + (fb - fa) * (t - a) / (b - a); }
const BIG = [0, 8, 10, 14, 16, 22, 24, 32], NEGATIVE = [-2, -1, 3];   // colours tear apart on the big hits; three beats show the picture as a negative for 3 frames
function drawFilm(fx, time) {
  const fr = Math.round(cl(time, 0, DUR - 1 / FPS) * FPS), t = songClock(fr / FPS) + 1e-5; let b = BEATS[0]; for (const x of BEATS) if (t >= x[0] - .002) b = x;
  for (const c of [fx.S, fx.O]) { c.reset(); c.clearRect(0, 0, W, H); } const f = b[2](fx.S, fx.O, Math.max(0, t - b[0]), fr);
  // On every kick the whole picture jumps a little closer and settles. It stands still while the song is quiet.
  const n = (fr / FPS - DROP) / BEAT + .02, k = Math.floor(n), age = (n - k) * BEAT, kick = (n > QUIET && n < BACK) || k > LAST ? 0 : Math.exp(-age * 15), big = BIG.includes(k);
  f.lens = { ...f.lens, zoom: (f.lens?.zoom ?? 1) * (1 + (big ? .035 : .018) * kick) }; f.crt = { ...f.crt, rgb: (f.crt?.rgb || 0) + (big ? (k === BACK ? 16 : 34) : 6) * kick * (kick > .04) };
  if (NEGATIVE.includes(k) && age < .055) f.crt.inv = 1;
  if (k === 16 && n < 16.42) wipe(fx.O, at(n, 16, .42), '#f0420f');
  fx.draw(fr, f); return b[1];
}
// A flat sheet of colour with a white-hot edge, pulled off the picture to the right.
function wipe(c, p, col) { const x = W * io(p) * 1.1 - 60; c.save(); c.fillStyle = col; c.fillRect(x, 0, W * 1.2, H); c.shadowColor = '#fff'; c.shadowBlur = 60; c.fillStyle = '#fff'; c.fillRect(x - 9, -60, 18, H + 120); c.restore(); }
