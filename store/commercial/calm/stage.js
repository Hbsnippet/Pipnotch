// Draws the calm version. draw(t, o) is a plain function of time: the same second always gives the same picture.
(() => {
  const { E, cl, kf, TEXTS, wordAt, LOOK, INK, HOT, panel, WINS, gap, uiAt, PILL_IN, CHIPS, CLICKS, DRAG, FLY, FLYDUR, PDF, GULP, PASTE } = T;
  const $ = (q) => document.querySelector(q), mix = (a, b, x) => a + (b - a) * x;
  const set = (e, tf, op = 1) => { e.style.transform = tf; e.style.opacity = op; e.style.visibility = op <= .002 ? 'hidden' : 'visible'; };
  const el = (cls, html, to) => { const e = document.createElement('div'); e.className = 'a ' + cls; e.innerHTML = html; to.append(e); return e; };
  const hop = (t, amp) => t < 0 ? 0 : Math.exp(-5 * t) * Math.sin(t * 11) * amp;
  const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)), mixc = (a, b, x) => { const A = rgb(a), B = rgb(b); return `rgb(${A.map((v, i) => mix(v, B[i], x).toFixed(1)).join(',')})`; };
  const wins = WINS.map((w) => el('win', `<img class="s" src="/a/win-calm/${w.id}.png"><img class="o" src="/a/win-calm/${w.id}-soft.png">`, $('#wins')));
  const photos = FLY.map(([, c]) => { const e = el('ph', '', $('#photos')); e.style.backgroundImage = `url(/w/${c}.jpg)`; return e; });
  const chips = CHIPS.map(() => el('chip', '', $('#chips')));
  const END = [{ t: 31.75, lines: ['Pipnotch'], x: 960, y: 670, size: 150, step: .1 }, { t: 32.2, lines: ['Free for Windows 10 and 11'], x: 960, y: 800, size: 48, step: .06, dim: true }].map((l) => ({ ...l, out: 99 }));
  const all = [...TEXTS, ...END].map((l) => ({ ...l, el: el('t', '', $('#texts')) }));

  // Words are measured once with real kerning, then each word is its own piece.
  window.measure = () => { for (const l of all) { l.words = []; let n = 0; const e = l.el; e.style.fontSize = '100px'; e.style.letterSpacing = l.dim ? '-.02em' : ''; const W = [];
      l.lines.forEach((line, row) => { e.textContent = line; const node = e.firstChild, r = document.createRange(), x0 = e.getBoundingClientRect().left; r.selectNodeContents(e); const w = r.getBoundingClientRect().width / 100; W.push(w); let p = 0;
        for (const word of line.split(' ')) { r.setStart(node, 0); r.setEnd(node, p); l.words.push({ word, row, i: n++, x: p ? (r.getBoundingClientRect().right - x0) / 100 : 0 }); p += word.length + 1; } }); l.w = W; e.textContent = '';
      for (const w of l.words) { w.el = document.createElement('b'); if (l.room && w.i === 3) { w.letters = [...w.word].map((c) => { const s = document.createElement('span'); s.textContent = c; s.style.display = 'inline-block'; w.el.append(s); return s; }); } else w.el.textContent = w.word; e.append(w.el); } }
    const doc = $('#ui iframe').contentDocument; chips.forEach((c, i) => { const s = doc.querySelector(`.tabs [data-tab="${CHIPS[i][0]}"] svg`); if (s) c.innerHTML = s.outerHTML; }); };

  function drawTexts(t) { for (const l of all) { const on = t > l.t - .02 && t < l.out + .4; l.el.style.visibility = on ? 'visible' : 'hidden'; if (!on) continue;
      let S = l.size, cx = l.x, cy = l.y, k = 1; if (l.gap) { const g = gap(t); cx = (g.l + g.r) / 2; k = Math.min(1, (g.r - g.l - 96) / (Math.max(...l.w) * S), (g.b - g.t - 40) / S); if (t > 4) cx = mix(cx, 960, cl((t - 6.3) / .5)); cy = t < 6.2 ? (Math.max(0, g.t) + Math.min(1080, g.b)) / 2 : 540; }
      const q = E.in((t - l.out) / .34), age = (t - l.t); l.el.style.fontSize = S + 'px'; const drift = l.gap ? 1 : 1 + .012 * cl(age / 3), room = l.room ? E.glide((t - 29.95) / 1.7) : 0;
      set(l.el, `translate(${cx}px,${cy - q * 26}px) scale(${k * drift})`, 1 - q); l.el.style.filter = q > .01 ? `blur(${q * 12}px)` : 'none';
      for (const w of l.words) { const a = t - wordAt(l, w.i), p = E.out(a / .62), hot = 1 - E.soft((a - .12) / .6), rows = l.lines.length; const x = (l.left ? 0 : -l.w[w.row] / 2) * S + w.x * S - (room ? room * 74 : 0) + (l.room && w.i === 3 ? room * 34 : 0), y = (w.row - (rows - 1) / 2) * S * 1.06 - S * .56 + (1 - p) * S * .26;
        w.el.style.transform = `translate(${x.toFixed(2)}px,${y.toFixed(2)}px)`; w.el.style.opacity = a < 0 ? 0 : cl(a / .22) * (l.dim ? .72 : 1); w.el.style.filter = p < .97 ? `blur(${((1 - p) * S * .13).toFixed(2)}px)` : 'none'; w.el.style.color = mixc(INK, HOT, hot);
        if (w.letters) w.letters.forEach((s, i) => { s.style.transform = `translateX(${room * Math.min(3, i) * 30}px)`; }); } } }

  // The paper: a pale gradient with a halftone of small dots shaped like the hills of the app icon. They breathe slowly; events send a soft swell through them.
  const SWELL = [[PILL_IN + .1, 960, 40, 1], [7.4, 960, 60, .7], [10.95, 960, 60, .8], [12.5, 1300, 500, .6], [15.6, 1590, 540, .7], [18.6, 735, 400, .5], [19.1, 735, 400, .5], [22.25, 1280, 600, .7], [24.5, 1290, 560, 1.1], [28.6, 960, 60, .8], [29.6, 1300, 540, 1.3], [31.6, 960, 400, 1.2]], cv = $('#bg').getContext('2d');
  function paper(t, p) { let i = LOOK.length - 1; while (LOOK[i][0] > t) i--; const n = LOOK[Math.min(i + 1, LOOK.length - 1)], x = E.soft((t - LOOK[i][0]) / Math.max(.01, n[0] - LOOK[i][0])), g = cv.createLinearGradient(0, 0, 260, 1080); g.addColorStop(0, mixc(LOOK[i][1], n[1], x)); g.addColorStop(1, mixc(LOOK[i][2], n[2], x)); cv.globalAlpha = 1; cv.fillStyle = g; cv.fillRect(0, 0, 1920, 1080);
    const live = SWELL.filter((s) => t > s[0] && t < s[0] + 2.2), hill = (X, k) => [690, 800, 920][k] + Math.sin(X / [310, 260, 340][k] + t * [.16, -.2, .13][k] + k * 2) * [52, 44, 34][k] + Math.sin(X / 730 + k) * 40; const B = [new Path2D(), new Path2D(), new Path2D(), new Path2D()];
    for (let X = 9; X < 1920; X += 18) { const h = [hill(X, 0), hill(X, 1), hill(X, 2)]; for (let Y = 9; Y < 1080; Y += 18) { let r = .6; for (let k = 0; k < 3; k++) if (Y > h[k]) r = [3.4, 2.9, 3.9][k] * Math.max(.3, 1 - (Y - h[k]) / 170); let m = 0; for (const [k, sx, sy, A] of live) { const a = t - k, d = Math.hypot(X - sx, Y - sy); m += Math.exp(-(((d - a * 820) / 150) ** 2)) * A * (1 - a / 2.2); } r += m * 1.7; const b = B[m > .25 ? 3 : r > 2.4 ? 2 : r > 1.2 ? 1 : 0]; b.moveTo(X + r, Y); b.arc(X, Y, r, 0, 7); } }
    cv.fillStyle = HOT; [.13, .16, .2, .3].forEach((a, k) => { cv.globalAlpha = a; cv.fill(B[k]); }); cv.globalAlpha = 1;
    set($('#panel'), 'none', p.r - p.l > 2 ? 1 : 0); $('#panel').style.left = p.l + 'px'; $('#panel').style.width = Math.max(0, p.r - p.l) + 'px'; }

  window.place = (t) => { const u = uiAt(t); $('#ui').style.transform = `translate(${u.x - 280 * u.k}px,${u.y - 8 * u.k}px) scale(${u.k})`; };

  window.draw = (t, o) => {
    paper(t, panel(t)); drawTexts(t); const u = uiAt(t), g = gap(Math.min(t, 6));

    // --- windows drift in from all sides, go out of focus behind the question, then slip into the notch
    const soft = kf([0, [3.95, .6, 1, 'soft'], [5.6, .5, 0, 'soft']], t), push = kf([1, [3.9, 2, 1.07, 'soft'], [5.8, .7, 1, 'soft']], t);
    WINS.forEach((w, n) => { const e = wins[n], a = t - w.t, S = w.side; if (a < 0 || t > w.out + GULP) { e.style.visibility = 'hidden'; return; }
      const fx = /l/.test(S) ? -1 : /r/.test(S) ? 1 : 0, fy = /t/.test(S) ? -1 : /b/.test(S) ? 1 : 0, k = E.glide(a / 1.1), s = w.s, hw = 360 * s, hh = 225 * s;
      let x = fx < 0 ? g.l - hw + (fy ? 70 : 0) : fx > 0 ? g.r + hw - (fy ? 70 : 0) : 960 + w.d, y = fy < 0 ? g.t - hh - (fx ? 44 : 0) : fy > 0 ? g.b + hh + (fx ? 44 : 0) : 540 + w.d; x += fx * (1 - k) * 620; y += fy * (1 - k) * 460 + Math.sin(t * .9 + n * 1.7) * 6; x = 960 + (x - 960) * push; y = 540 + (y - 540) * push;
      let sc = s * push, op = cl(a / .3); const q = (t - w.out) / GULP; if (q > 0) { const p = E.soft(q) * .45 + E.io(q) * .55, v = 1 - p, mx = mix(x, 960, .35), my = Math.max(y, 330); x = v * v * x + 2 * v * p * mx + p * p * 960; y = v * v * y + 2 * v * p * my + p * p * 50; sc = s * mix(1, .06, p); op = 1 - cl((q - .86) * 7); }
      set(e, `translate(${x - 360}px,${y - 225}px) perspective(1800px) rotateY(${(1 - k) * -fx * 18}deg) rotateX(${(1 - k) * fy * 14}deg) scale(${sc})`, op); e.children[0].style.opacity = 1 - soft; e.children[1].style.opacity = soft; });

    // --- the app, its soft shadow and halo
    let gulp = 0; WINS.forEach((w) => { gulp += hop(t - w.out - GULP + .05, .11); }); FLY.forEach(([k]) => { gulp += hop(t - k - FLYDUR, .012); }); if (t >= 26.4 && t < 28) gulp += hop((t - 26) % T.BUDDY_STEP, .03);
    const K = u.k * (1 + gulp), show = t < PILL_IN - .5 ? 0 : 1 - cl((t - 31.86) / .14), dy = (u.k - K) * 12; set($('#ui'), `translate(${u.x - 280 * K}px,${u.y - 8 * K + dy}px) scale(${K})`, show);
    const nt = $('#ui iframe').contentDocument.querySelector('#notch'), cs = nt && $('#ui iframe').contentWindow.getComputedStyle(nt), sh = $('#shade'); if (cs) { const w = parseFloat(cs.getPropertyValue('--w')) * K, h = parseFloat(cs.height) * K; sh.style.width = w + 'px'; sh.style.height = h + 'px'; sh.style.borderRadius = parseFloat(cs.getPropertyValue('--r')) * K + 'px'; sh.style.boxShadow = '0 40px 90px rgba(84,62,170,.34), 0 10px 26px rgba(50,34,110,.20)'; set(sh, `translate(${u.x - w / 2}px,${u.y + dy}px)`, show);
      const hl = kf([0, [7.7, .9, 1, 'soft'], [9.4, .6, 0, 'soft'], [23.1, .8, .8, 'soft'], [24.9, .8, .5, 'soft'], [25.9, .8, 1, 'soft'], [27.8, .6, 0, 'soft'], [31.3, .9, .8, 'soft']], t); set($('#halo'), `translate(${u.x}px,${u.y + (t > 31 ? 170 : h / 2)}px) scale(${1 + .03 * Math.sin(t * 1.4)})`, hl); }

    // --- chips come out of the notch, float, and go back in
    chips.forEach((e, i) => { const a = t - 8.05 - i * .06, k = E.spring(a / .85), b = E.io((t - 9.3 - i * .025) / .48), [, X, Y] = CHIPS[i], y0 = 540; const p = k * (1 - b); set(e, `translate(${mix(960, X, p) + Math.sin(t * 1.1 + i * 2) * 7}px,${mix(y0, Y, p) - Math.sin(cl(p) * Math.PI) * 50 + Math.cos(t * .9 + i) * 7}px) scale(${.3 + .7 * p})`, a < 0 ? 0 : cl(p * 4)); });

    // --- a click lights the room for a moment instead of repainting it
    const h = o.hits.filter((h) => t >= h[0] && t < h[0] + .9).pop(); if (h) { const a = (t - h[0]) / .9, big = h[0] === 24.5; set($('#glow'), `translate(${h[1]}px,${h[2]}px) scale(${(big ? .5 : .2) + E.out(a) * (big ? 2.6 : 1.1)})`, (1 - a) ** 1.6 * (big ? .9 : .65) * cl(a * 12)); } else set($('#glow'), 'none', 0);

    // --- copied note travels to the text field
    const f = $('#field'), fo = E.in((t - 16.95) / .3); const fi = E.out((t - PASTE + .06) / .45); set(f, `translate(1360px,${432 + (1 - fi) * 24 - fo * 20}px)`, t < PASTE - .06 ? 0 : cl(fi * 2) * (1 - fo)); f.children[0].style.opacity = .2 * (1 - E.soft((t - PASTE - .25) / .5));
    const cq = (t - 15.27) / .34; if (cq > 0 && cq < 1 && o.card) { const p = E.io(cq) * .6 + E.soft(cq) * .4; set($('#clone'), `translate(${mix(o.card[0], 1600, p)}px,${mix(o.card[1], 540, p) - Math.sin(p * 3.14) * 70}px) scale(${mix(.85, 1.3, p)}) rotate(${Math.sin(p * 3.14) * 4}deg)`, 1 - cl((cq - .74) * 4)); } else set($('#clone'), 'none', 0);

    // --- phone, photos, PDF
    const py = kf([1140, [17.25, 1.1, 170], [19.45, .55, 1160, 'in']], t); set($('#phone'), `translate(1440px,${py + Math.sin(t * 1.2) * 5}px) rotate(${kf([7, [17.25, 1.1, 2]], t)}deg)`, t > 17.2 && t < 20.05 ? 1 : 0);
    photos.forEach((e, n) => { const f = (t - FLY[n][0]) / FLYDUR; let x = 0, y = 0, s = 1, r = 0, op = 0;
      if (f > 0 && f < 1) { const p = E.soft(f) * .6 + E.io(f) * .4; x = mix(1636, 800, p); y = mix(560, 400, p) - Math.sin(p * 3.14) * 190; s = .7 + .62 * Math.sin(p * 3.14) - .25 * p; r = 6 - 12 * p; op = cl(f * 7) * (1 - cl((f - .84) * 7)); }
      if (t > DRAG.show && t < DRAG.drop + .24) { const a = E.glide((t - DRAG.show - n * .06) / .6), d = cl((t - DRAG.grab) / .12), q = E.in((t - DRAG.drop + .06) / .28), hx = 236 + [-34, 30, 0][n], hy = 850 + [-60, -10, 40][n], fan = 1 - .5 * d; x = mix(-240, hx, a); y = hy; r = [-9, 6, -2][n]; if (d > 0) { x = o.pos.x + [-34, 30, 0][n] * fan + 20; y = o.pos.y + [-60, -10, 40][n] * fan + 20; } s = 1 - .22 * d - .55 * q; op = 1 - q; }
      set(e, `translate(${x}px,${y}px) rotate(${r}deg) scale(${s})`, op); });
    const pf = E.glide((t - PDF) / .95), pd = E.in((t - 22.95) / .36); set($('#pdf'), `translate(${mix(1100, 330, pf)}px,${mix(640, 830, pf) - Math.sin(pf * 3.14) * 60 + pd * 40}px) rotate(${mix(10, -5, pf)}deg) scale(${mix(.35, 1, pf)})`, t > PDF && t < 23.35 ? cl((t - PDF) * 8) * (1 - pd) : 0);

    // --- mouse
    const press = CLICKS.reduce((s, k) => Math.max(s, t > k - .07 && t < k + .16 ? 1 - Math.abs(t - k - .02) / .14 : 0), 0) || (t > DRAG.grab && t < DRAG.drop ? .7 : 0); set($('#cur'), `translate(${o.pos.x - 10}px,${o.pos.y - 5}px) scale(${1.1 - .16 * cl(press)})`, t > 10.2 && t < 25.9 ? 1 : 0);

    // --- the end: the notch comes down and turns out to be the notch of the app icon
    const li = E.glide((t - 31.56) / .7); $('#logo').style.transformOrigin = '150px 20px'; set($('#logo'), `translate(810px,${246 + (1 - li) * 10}px) scale(${.5 + .5 * li})`, cl((t - 31.56) / .2)); $('#logo').style.zIndex = 0;
  };
})();
