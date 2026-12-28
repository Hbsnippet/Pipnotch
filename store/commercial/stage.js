// Draws the whole commercial. draw(t, o) is a plain function of time: the same second always gives the same picture.
// o = { pos: mouse position, hits: [[time, x, y] of each click], card: where the copied card sat }
(() => {
  const { E, cl, kf, LINES, typeAt, lineX, lineY, PAGES, WINS, gap, uiAt, black, CLICKS, DRAG, FLY, FLYDUR, PDF, GULP, PILL_IN, RIPPLES } = T;
  const $ = (q) => document.querySelector(q), mix = (a, b, x) => a + (b - a) * x, set = (e, tf, op) => { e.style.transform = tf; if (op !== undefined) { e.style.opacity = op; e.style.visibility = op <= 0 ? 'hidden' : 'visible'; } };
  const hop = (t, amp) => { const d = Math.exp(-5 * t) * Math.sin(t * 14); return t < 0 ? 0 : d * amp; };
  const el = (cls, html, to) => { const e = document.createElement('div'); e.className = 'a ' + cls; e.innerHTML = html; to.append(e); return e; };
  const wins = WINS.map((w) => el('win', `<img src="/c/assets/win/${w.id}.png">`, $('#wins')));
  const photos = FLY.map(([, c]) => { const e = el('ph', '', $('#photos')); e.style.backgroundImage = `url(/w/${c}.jpg)`; return e; });
  $('#pip').innerHTML = COMPANIONS.find((c) => c.id === 'pip').svg;
  const pipSvg = $('#pip svg'); pipSvg.style.cssText = 'width:380px;height:380px;overflow:visible;display:block'; const pipEyes = pipSvg.querySelector('.c-eyes'); pipEyes.style.transformOrigin = '32px 38px';
  $('#name').innerHTML = [...'Pipnotch'].map((c) => `<span class="w">${c}</span>`).join('');

  // --- Letters: measured once with real kerning, then placed one by one so each can move alone.
  const meas = document.createElement('div'); meas.className = 'line'; meas.style.cssText = 'position:absolute;visibility:hidden;font-size:100px'; document.body.append(meas);
  window.measure = () => { for (const l of LINES) { meas.textContent = l.text; const n = meas.firstChild, r = document.createRange(), x0 = meas.getBoundingClientRect().left;
    l.x = [...l.text].map((_, i) => { r.setStart(n, 0); r.setEnd(n, i); return i ? (r.getBoundingClientRect().right - x0) / 100 : 0; }); l.w = (meas.getBoundingClientRect().width) / 100 + .045; } };
  const pages = [$('#pa'), $('#pb')].map((p) => ({ el: p, line: p.querySelector('.line'), cx: p.querySelector('canvas').getContext('2d') }));

  function drawLine(p, pg, t) {
    const n = LINES.findIndex((l, i) => t >= l.t - (l.paste ? .12 : .16) && (i === LINES.length - 1 || t < LINES[i + 1].t - (LINES[i + 1].paste ? .12 : .16)));
    // While the new line is about to start, the old one is still there, selected.
    let l = LINES[Math.max(0, n)], sel = 0; if (n > 0 && t < l.t) { sel = E.out((t - (l.t - .16)) / .1); l = LINES[n - 1]; }
    const S = l.size, g = gap(t); let sx = 1, sy = 1, cx = lineX(t), cy = lineY(t);
    if (t < 7.7) { const W = l.w * S, aw = g.r - g.l - 84, ah = g.b - g.t - 18; cx = (g.l + g.r) / 2; cy = (Math.max(0, g.t) + Math.min(1080, g.b)) / 2;
      if (l.squash) { sx = Math.min(1, aw / W); sy = Math.min(1, ah / (S * 1.12)); sy = Math.max(sy, .5); } else { sx = sy = Math.min(1, aw / W, ah / S); cy = 540; } }
    let extra = 0, ex = () => 0; if (l.room) { const k = E.spring((t - 29.98) / 1.5); extra = k * 140; ex = (i) => i < 17 ? 0 : (38 + Math.min(3, i - 17) * 34) * k; }
    const W = l.w * S + extra, x0 = cx - W * sx / 2, bob = l.squash ? WINS.reduce((s, w) => s + hop(t - w.t - .04, /t/.test(w.side) ? 10 : /b/.test(w.side) ? -10 : 0), 0) : 0;
    p.line.style.fontSize = S + 'px'; p.line.style.color = pg.ink; set(p.line, `translate(${x0}px,${cy + bob}px) scale(${sx},${sy})`, t > 31.45 ? 0 : 1);
    let h = '', caret = 0, last = -9;
    [...l.text].forEach((c, i) => { const a = t - typeAt(l, i); if (a < 0) return; const k = l.paste ? 1 : E.out(a / .16), hot = 1 - E.soft((a - .05) / .42); last = Math.max(last, typeAt(l, i));
      const x = l.x[i] * S + ex(i); caret = (i + 1 < l.x.length ? l.x[i + 1] : l.w - .045) * S + ex(i);
      if (c !== ' ') h += `<b style="transform:translate(${x.toFixed(2)}px,${(-S * .56 + (1 - k) * S * .16).toFixed(2)}px);opacity:${k.toFixed(3)};color:color-mix(in srgb,${pg.hot} ${(hot * 100).toFixed(0)}%,${pg.ink})">${c}</b>`; });
    const pasteSel = l.paste ? 1 - E.soft((t - l.t - .12) / .3) : 0, s = Math.max(sel, pasteSel);
    if (s > 0) h = `<i style="left:${-S * .05}px;top:${-S * .56}px;height:${S * 1.16}px;width:${(caret + S * .1) * (sel ? sel : 1)}px;background:${pg.hot};opacity:${.32 * s}"></i>` + h;
    const on = t - last < .35 || ((t - last - .35) % 1) > .5 || (t > 3.4 && t < 4.6);
    if (on && !sel) h += `<i style="left:${caret + S * .035}px;top:${-S * .5}px;height:${S * 1.02}px;width:${Math.max(6, S * .06) / Math.max(.45, sx)}px;background:${pg.hot}"></i>`;
    p.line.innerHTML = h;
  }

  function drawDots(p, pg, t) { const c = p.cx; c.fillStyle = pg.bg; c.fillRect(0, 0, 1920, 1080); c.fillStyle = pg.ink;
    const live = RIPPLES.filter((r) => t > r[0] && t < r[0] + 1.3);
    for (let y = 30; y < 1080; y += 51) for (let x = 24; x < 1920; x += 52) { let dx = 0, dy = 0, m = 0;
      for (const [k, X, Y, A] of live) { const a = t - k, vx = x - X, vy = y - Y, d = Math.hypot(vx, vy) || 1, w = Math.exp(-(((d - a * 1500) / 170) ** 2)) * (1 - a / 1.3); dx += vx / d * w * A; dy += vy / d * w * A; m += w * A / 26; }
      c.globalAlpha = Math.min(.6, .15 + m * .38); const r = 2.1 + Math.min(4, m * 3.4); c.beginPath(); c.arc(x + dx, y + dy, r, 0, 7); c.fill(); }
    c.globalAlpha = 1; }

  // Only puts the app where it belongs (cheap): for the seconds the renderer skips over.
  window.place = (t) => { const u = uiAt(t); set($('#ui'), `translate(${u.x - 280 * u.k}px,${u.y - 8 * u.k}px) scale(${u.k})`); };

  window.draw = (t, o) => {
    // --- paper, with the click that opens the next colour
    let i = PAGES.length - 1; while (PAGES[i].t > t) i--; const pg = PAGES[i], age = t - pg.t, hit = o.hits.find((h) => Math.abs(h[0] - pg.t) < .02), from = hit ? [hit[1], hit[2]] : [960, 60];
    const flood = i > 0 && !pg.cut && age < .85, big = Math.hypot(Math.max(from[0], 1920 - from[0]), Math.max(from[1], 1080 - from[1])) + 60, R = (d) => big * kf([0, [0, .8, 1, 'io']], Math.max(0, age - d + .16) * .86);
    if (flood) { drawDots(pages[0], PAGES[i - 1], t); drawLine(pages[0], PAGES[i - 1], t); $('#ringA').style.background = pg.hot; $('#ringA').style.clipPath = `circle(${R(0)}px at ${from[0]}px ${from[1]}px)`; }
    pages[0].el.style.visibility = $('#ringA').style.visibility = flood ? 'visible' : 'hidden';
    pages[1].el.style.clipPath = flood ? `circle(${R(.07)}px at ${from[0]}px ${from[1]}px)` : 'none'; drawDots(pages[1], pg, t); drawLine(pages[1], pg, t);

    // --- the windows that take the room, and the shake of each hit
    const g = gap(Math.min(t, 6)), W = 720, H = 450; let shx = 0, shy = 0; const zoom = kf([1, [4, .4, 1.72, 'out'], [4.4, 1.3, 1.84, 'lin'], [5.68, .34, 1, 'io']], t), dim = kf([0, [4, .25, 1, 'out'], [5.68, .34, 0, 'io']], t);
    WINS.forEach((w, n) => { const e = wins[n], a = t - w.t + .1, s = w.s, hw = W * s / 2, hh = H * s / 2, S = w.side, k = E.spring(a * 1.9), fx = /l/.test(S) ? -1 : /r/.test(S) ? 1 : 0, fy = /t/.test(S) ? -1 : /b/.test(S) ? 1 : 0;
      if (a < 0 || t > w.out + GULP) { e.style.visibility = 'hidden'; return; }
      let x = fx < 0 ? g.l - hw + (fy ? 60 : 0) : fx > 0 ? g.r + hw - (fy ? 60 : 0) : 960 + w.d, y = fy < 0 ? g.t - hh - (fx ? 40 : 0) : fy > 0 ? g.b + hh + (fx ? 40 : 0) : 540 + w.d;
      x += fx * (1 - k) * 1000 + (fx && fy ? 0 : 0); y += fy * (1 - k) * 760; let rot = w.r + (1 - k) * fx * 9, sx = s, sy = s, op = 1;
      const q = (t - w.out) / GULP; // swallowed: it bends toward the notch, thins out and disappears inside
      if (q > 0) { const p = E.in(q) * .55 + E.soft(q) * .45, mx = mix(x, 960, .55) + (x - 960) * .25, my = Math.max(y, 250) + 60; const u = 1 - p; const nx = u * u * x + 2 * u * p * mx + p * p * 960, ny = u * u * y + 2 * u * p * my + p * p * 46;
        x = nx; y = ny; sx = s * mix(1, .1, p ** .8); sy = s * mix(1, .09, p ** 1.6); rot = rot * u + (x - 960) / 1920 * 30 * Math.sin(p * Math.PI); }
      shx += hop(t - w.t - .02, -fx * 13); shy += hop(t - w.t - .02, -fy * 11);
      set(e, `translate(${x - W / 2}px,${y - H / 2}px) perspective(1600px) rotateY(${(1 - k) * -fx * 34}deg) rotateX(${(1 - k) * fy * 30}deg) rotate(${rot}deg) scale(${sx},${sy})`, op); e.style.filter = dim > .01 ? `brightness(${1 - dim * .5}) saturate(${1 - dim * .35})` : 'none'; });
    shy += hop(t - PILL_IN, 16);
    const zy = 540; set($('#world'), `translate(${960 - 960 * zoom + shx}px,${540 - zy * zoom + shy}px) scale(${zoom})`);

    // --- the app
    const u = uiAt(t); let gulp = 0; WINS.forEach((w) => { gulp += hop(t - w.out - GULP + .03, .3); }); FLY.forEach(([k]) => { gulp += hop(t - k - FLYDUR, .02); }); gulp += hop(t - PDF, .02); if (t >= 26 && t < 28) gulp += hop((t - 26) % .25, .07);
    const K = u.k * (1 + gulp), land = hop(t - PILL_IN, .25); set($('#ui'), `translate(${u.x - 280 * K}px,${u.y - 8 * K + (t < 26 ? 0 : (u.k - K) * 12)}px) scale(${K * (1 + land)},${K * (1 - land)})`, t < PILL_IN - .2 ? 0 : 1);
    if (land) $('#ui').style.transform = `translate(${u.x - 280 * K * (1 + land)}px,${u.y - 8 * K}px) scale(${K * (1 + land)},${K * (1 - land)})`;
    // Soft shadow of the notch: a shape of its own under it, same size as the real notch (a CSS filter on the app would make every frame 4x slower).
    const nt = $('#ui iframe').contentDocument.querySelector('#notch'), cs = nt && $('#ui iframe').contentWindow.getComputedStyle(nt), sh = $('#shade');
    if (cs && t > PILL_IN - .2) { const w = parseFloat(cs.getPropertyValue('--w')) * K * (1 + land), h = parseFloat(cs.height) * K * (1 - land), dark = pg.bg === '#3b2e66'; sh.style.width = w + 'px'; sh.style.height = h + 'px'; sh.style.borderRadius = parseFloat(cs.getPropertyValue('--r')) * K + 'px';
      sh.style.boxShadow = dark ? '0 10px 70px rgba(200,186,245,.42)' : '0 24px 50px rgba(35,20,45,.34), 0 6px 14px rgba(35,20,45,.2)'; set(sh, `translate(${u.x - w / 2}px,${u.y + (t < 26 ? 0 : (u.k - K) * 12)}px)`, 1); } else set(sh, 'none', 0);

    // --- copied card flies down and becomes the text
    const c = $('#clone'), cq = (t - 15.27) / .25; if (cq > 0 && cq < 1 && o.card) { const p = E.in(cq) * .6 + E.soft(cq) * .4; set(c, `translate(${mix(o.card[0], 960, p)}px,${mix(o.card[1], 868, p) - Math.sin(p * 3.14) * 40}px) scale(${mix(1, 1.9, p)},${mix(1, .5, p)}) rotate(${Math.sin(p * 3.14) * -5}deg)`, 1 - cl((cq - .8) * 5)); } else set(c, 'none', 0);

    // --- phone and photos
    const py = kf([1120, [17.25, .8, 190, 'spring'], [19.3, .42, 1140, 'in']], t); set($('#phone'), `translate(1450px,${py}px) rotate(${kf([9, [17.25, .8, 2.5, 'spring']], t)}deg)`, t > 17.2 && t < 19.8 ? 1 : 0);
    photos.forEach((e, n) => { const f = (t - FLY[n][0]) / FLYDUR; let x, y, s, r, op = 0;
      if (f > 0 && f < 1) { const p = E.soft(f) * .5 + E.in(f) * .5; x = mix(1640, 735, p); y = mix(560, 300, p) - Math.sin(p * 3.14) * 210; s = .8 + .9 * Math.sin(p * 3.14) - .3 * p; r = 8 - 22 * p; op = cl(f * 9) * (1 - cl((f - .88) * 9)); }
      if (t > DRAG.show && t < DRAG.drop + .2) { const a = E.spring((t - DRAG.show - n * .06) * 1.6), d = cl((t - DRAG.grab) / .12), q = E.in((t - DRAG.drop + .06) / .22), hx = 236 + [-34, 30, 0][n], hy = 812 + [-60, -10, 40][n]; const fan = 1 - .5 * d;
        x = mix(-260, hx, a); y = hy; r = [-11, 7, -3][n]; if (d > 0) { x = o.pos.x + ([-34, 30, 0][n]) * fan + 20; y = o.pos.y + ([-60, -10, 40][n]) * fan + 20; } s = 1 - .22 * d - .6 * q; op = 1 - q; }
      set(e, `translate(${x || 0}px,${y || 0}px) rotate(${r || 0}deg) scale(${s || 1})`, op); });
    const f = E.spring((t - PDF) * 1.5), pd = E.in((t - 22.92) / .34); set($('#pdf'), `translate(${mix(1330, 1690, f) + pd * 500}px,${mix(420, 800, f)}px) rotate(${mix(-14, 7, f) + pd * 14}deg) scale(${mix(.35, 1.02, f)})`, t > PDF && t < 23.4 ? 1 : 0);

    // --- mouse
    const press = CLICKS.reduce((s, k) => Math.max(s, t > k - .07 && t < k + .16 ? 1 - Math.abs(t - k - .02) / .14 : 0), 0) || (t > DRAG.grab && t < DRAG.drop ? .7 : 0); set($('#cur'), `translate(${o.pos.x - 10}px,${o.pos.y - 5}px) scale(${1.12 - .2 * cl(press)})`, t > 10.25 && t < 25.8 ? 1 : 0);
    const h = o.hits.filter((h) => t >= h[0] && t < h[0] + .45).pop(); if (h) { const a = (t - h[0]) / .45; $('#ring').style.borderColor = '#fff'; set($('#ring'), `translate(${h[1]}px,${h[2]}px) scale(${.2 + E.out(a) * 1.1})`, (1 - a) * .9); } else set($('#ring'), 'none', 0);

    // --- the notch grows until it is the whole screen
    const b = black(t), pw = 55 * u.k, ph = 24 * u.k, B = $('#black'); if (b > 0) { const x0 = mix(u.x - pw, -70, b), x1 = mix(u.x + pw, 1990, b), y1 = mix(u.y + ph, 1150, E.in(b) * .5 + b * .5), y0 = mix(u.y, -70, b); B.style.left = x0 + 'px'; B.style.top = y0 + 'px'; B.style.width = x1 - x0 + 'px'; B.style.height = y1 - y0 + 'px'; B.style.borderRadius = Math.min((y1 - y0) / 2, mix(ph / 2, 120, b)) + 'px'; } B.style.visibility = b > 0 ? 'visible' : 'hidden';

    const c1 = t > 7.99 && t < 9.95; $('#card').style.visibility = c1 ? 'visible' : 'hidden'; for (const e of $('#card').querySelectorAll('.w,.sub,#pip')) e.style.visibility = 'inherit';
    if (c1) { const a = t - 8, up = E.spring(a * 1.5), ex = E.in((t - 9.55) / .24), v = Math.exp(-5 * a) * Math.sin(a * 13) * .16, blink = Math.min(1, Math.abs(t - 9.1) / .07) * Math.min(1, Math.abs(t - 9.32) / .06);
      $('#pip').style.transformOrigin = '190px 340px'; $('#pip').style.transform = `translate(770px,${mix(1090, 190, up) - ex * 330}px) scale(${(1 - v) * (1 - ex * .8)},${(1 + v) * (1 - ex * .8)})`; $('#pip').style.opacity = 1 - cl((ex - .8) * 5); pipEyes.style.transform = `translate(${kf([0, [8.62, .16, -2, 'io'], [8.9, .16, 0, 'io']], t)}px,0) scaleY(${Math.max(.08, blink)})`;
      $('#card').querySelectorAll('.w').forEach((e, n) => { const k = E.out((a - .12 - n * .16) / .42); e.style.transform = `translateY(${(1 - k) * 90 - ex * 60}px)`; e.style.opacity = k * (1 - ex); e.style.filter = k < .98 ? `blur(${(1 - k) * 14}px)` : 'none'; });
      const k = E.out((a - .62) / .5), s = $('#card .sub'); s.style.transform = `translateY(${(1 - k) * 34 - ex * 40}px)`; s.style.opacity = k * (1 - ex); }

    const c2 = t > 31.2; $('#end').style.visibility = c2 ? 'visible' : 'hidden';
    if (c2) { const a = t - 31.36, k = E.spring(a * 1.35), v = Math.exp(-5 * a) * Math.sin(a * 12) * .1; $('#logo').style.transformOrigin = '125px 250px'; $('#logo').style.opacity = a > 0 ? 1 : 0; $('#logo').style.transform = `translate(835px,${mix(-300, 250, k)}px) scale(${1 + v},${1 - v})`;
      document.querySelectorAll('#name .w').forEach((e, n) => { const q = E.out((a - .22 - n * .035) / .5); e.style.transform = `translateY(${(1 - q) * 110}px)`; e.style.opacity = q; e.style.filter = q < .98 ? `blur(${(1 - q) * 12}px)` : 'none'; });
      const q = E.out((a - .8) / .6), s = $('#end .sub'); s.style.transform = `translateY(${(1 - q) * 30}px)`; s.style.opacity = q; }
  };
})();
