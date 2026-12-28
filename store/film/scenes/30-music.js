// MUSIC (the drop): the squeezed pill bursts open into Home, the album art becomes the whole world, lyrics as giant karaoke type,
// then the cursor drags the real song bar and the sun follows it: day, sunset, night.
// The landscape is the album cover (store/media/assets/cover.png) redrawn as layers, in the cover's own 900 x 900 units.
const f = (t) => t * 60, cl = H.clamp, mix = H.lerp, at = (n, a, b, e) => H.at(n, a, b, e); // n, a, b in frames
const PS = 2.9, PX = 960, PY = 84, PAN = H.rect(PX, PY, 460 * PS, 244 * PS, 36 * PS), P0 = H.rect(960, 70, 504, 110), LS = 110 / 24, LYR = H.rect(960, 70, 252 * LS, 110);
const ART = { x: PX + (94 - 300) * PS, y: PY + 64 * PS, s: 92 * PS }; // where the album art sits on the stage
const S1 = 1, TIP = { x: 436, y: 209 }, END = { x: 960, y: 496 }; // the main peak's tip: cover units -> stage. It ends below the words.
const BS = 6, BAR = H.rect(960, 780, 1380, 264, 100), BX0 = 960 - 96 * BS, BW = 192 * BS, BY = 780 + 42 + 11 * BS; // the big song bar: left end, length
const CLICK = 98, LIFT = 101, GRAB = 245, DROP = 308, WHIP = 324;

// ---------- the landscape ----------
const pts = (a) => a.map((p, i) => (i ? 'L' : 'M') + p[0].toFixed(1) + ' ' + p[1].toFixed(1)).join('') + 'Z';
const poly = (a, fill, o = '') => `<path d="${pts(a)}" fill="${fill}" ${o}/>`;
const streaks = (list) => list.map((a) => poly(a, 'var(--streak)', 'opacity=".62"')).join('');
// One faceted mountain: lit left face, shaded right face, two-tone snow cap. l / r = outline points below the cap, down to the base.
const mount = (tip, capL, capR, jag, ridge, l, r, st = []) => { const mid = ridge[0], capMid = jag.findIndex((p) => p[0] >= mid[0]);
  return poly([tip, capL, ...l, ridge[ridge.length - 1], ...ridge.slice().reverse()], 'url(#LIT)') + poly([tip, capR, ...r, ridge[ridge.length - 1], ...ridge.slice().reverse()], 'url(#SHADE)') + streaks(st)
    + poly([tip, capL, ...jag.slice(0, capMid), mid], 'var(--cap1)') + poly([tip, mid, ...jag.slice(capMid), capR], 'var(--cap2)'); };
// More mountains of the same family for the part of the world the cover never showed.
const auto = (x, y, hw, seed, base = 875) => { const R = H.rand(seed), h = base - y, c = h * .22, cw = hw * .2, side = (d, w) => [.38, .52, .68, .84, 1].map((k) => [x + d * w * (k * .9 + k * k * .1) + (R() - .5) * hw * .05, y + h * k]), n = 9;
  const jag = Array.from({ length: n - 1 }, (_, i) => [x - cw + (2 * cw * (i + 1)) / n, y + c + (R() - .1) * c * .2]), rx = x - hw * .03;
  return mount([x, y], [x - cw, y + c], [x + cw * 1.05, y + c], jag, [[rx, y + c * 1.12], [rx - hw * .04, y + h * .5], [rx - hw * .02, y + h * .75], [rx - hw * .05, base]], side(-1, hw * 1.05), side(1, hw * .98), [[[x - hw * .13, y + h * .32], [x - hw * .05, y + h * .37], [x - hw * .2, y + h * .62], [x - hw * .27, y + h * .6]], [[x - hw * .3, y + h * .62], [x - hw * .22, y + h * .67], [x - hw * .38, y + h * .92], [x - hw * .46, y + h * .92]]]); };
const MAIN = mount([436, 209], [376, 358], [498, 357], [[386, 358], [397, 363], [405, 361], [413, 366], [418, 374], [425, 380], [431, 385], [445, 390], [454, 386], [461, 391], [470, 381], [480, 372], [487, 361], [493, 359]], [[430, 384], [435, 420], [421, 535], [418, 600], [417, 760], [419, 868]],
  [[362, 384], [340, 420], [330, 435], [312, 480], [290, 530], [262, 575], [235, 612], [214, 655], [200, 690], [184, 740], [170, 785], [147, 868]], [[512, 395], [545, 470], [572, 520], [597, 572], [620, 635], [650, 690], [690, 755], [710, 805], [740, 868]],
  [[[403, 388], [423, 406], [398, 500], [362, 607], [352, 598], [384, 500]], [[392, 520], [410, 545], [352, 740], [338, 728], [370, 610]], [[330, 652], [350, 676], [322, 770], [298, 868], [280, 868], [305, 740]], [[270, 785], [289, 808], [272, 868], [250, 868]]]);
const LEFT = mount([55, 390], [17, 500], [91, 501], [[25, 496], [33, 494], [42, 490], [50, 497], [58, 505], [66, 503], [73, 507], [82, 503]], [[54, 500], [48, 560], [50, 690], [42, 760], [45, 800], [39, 880]], [[2, 548], [-24, 620], [-58, 720], [-92, 880]], [[103, 520], [119, 556], [126, 606], [140, 690], [160, 768], [172, 783], [196, 880]], [[[34, 526], [48, 543], [18, 690], [4, 676]], [[14, 630], [28, 650], [12, 720], [0, 700]], [[2, 735], [20, 750], [8, 800], [-10, 790]], [[6, 830], [18, 850], [10, 880], [-8, 880]]]);
const RIGHT = mount([747, 569], [707, 645], [802, 652], [[720, 655], [730, 668], [745, 672], [755, 676], [770, 670], [775, 672], [782, 665], [790, 663], [796, 656]], [[752, 675], [762, 715], [757, 770], [759, 820], [759, 880]], [[690, 650], [680, 645], [661, 685], [642, 740], [620, 880]], [[822, 660], [855, 700], [875, 708], [900, 740], [942, 790], [985, 880]], [[[712, 668], [728, 682], [700, 765], [688, 752]], [[714, 742], [731, 757], [716, 800], [702, 788]]]);
const bump = (y, amp, seed, x0 = -1100, x1 = 2500, step = 42) => { const R = H.rand(seed), a = [[x0, 1700]]; for (let x = x0; x <= x1; x += step * (.6 + R() * .8)) a.push([x, y + (R() - .5) * amp + Math.sin(x / 190 + seed) * amp * .8]); a.push([x1, 1700]); return a; };
const GROUND = [[-1100, 1700], ...bump(866, 14, 5, -1100, -20).slice(1, -1), [0, 868], [30, 872], [80, 872], [112, 877], [145, 862], [170, 858], [190, 848], [240, 840], [262, 845], [300, 848], [335, 852], [360, 862], [400, 864], [440, 862], [480, 868], [530, 864], [565, 855], [640, 844], [700, 848], [740, 852], [800, 857], [850, 860], [900, 864], ...bump(862, 14, 9, 940, 2500).slice(1)];
const pine = (x, y, s) => [[0, -1], [.2, -.62], [.11, -.62], [.3, -.3], [.17, -.3], [.38, 0], [-.38, 0], [-.17, -.3], [-.3, -.3], [-.11, -.62], [-.2, -.62]].map((p, i) => (i ? 'L' : 'M') + (x + p[0] * s).toFixed(1) + ' ' + (y + p[1] * s).toFixed(1)).join('') + 'Z';
const NEAR = (() => { const g = bump(935, 26, 13, -1100, 2700, 60), R = H.rand(77); let d = pts(g); for (let x = -1050; x < 2650; x += 16 + R() * 46) { if (Math.sin(x / 210) > .15) d += pine(x, 946 + Math.sin(x / 190 + 13) * 20, 44 + R() * 46); } return `<path d="${d}" fill="var(--near)"/>`; })();
const FAR = [[-1100, 1000], ...bump(706, 26, 3, -1100, 100, 60).slice(1, -1), [142, 692], [165, 692], [182, 686], [203, 692], ...bump(700, 28, 8, 230, 2500, 60).slice(1, -1), [2500, 1000]];
const TOWN = (() => { const R = H.rand(31); return Array.from({ length: 70 }, () => { const x = -500 + R() * 2100, y = 878 + R() * 34; return [x, y, 3.5 + R() * 3.5, .55 + R() * .4]; }); })();
const STARS = (() => { const R = H.rand(12); return Array.from({ length: 90 }, () => [R() * 1920, 14 + R() * 640, 1.6 + R() * 3.2, .62 + R() * .36]); })();
const cloud = (x, y, w, h) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${h / 2}"/>`;
const CLOUDS = `<g fill="var(--cloud)">${cloud(-60, 402, 190, 34)}${cloud(-190, 428, 230, 26)}${cloud(980, 250, 330, 34)}${cloud(1090, 224, 190, 40)}${cloud(1240, 500, 240, 24)}${cloud(-470, 180, 270, 36)}${cloud(-400, 154, 140, 40)}${cloud(1500, 330, 260, 34)}${cloud(1900, 210, 300, 36)}</g>`;
const DEFS = `<defs><linearGradient id="LIT" x1="0" y1="0" x2="0" y2="1"><stop offset=".2" style="stop-color:var(--lit1)"/><stop offset=".8" style="stop-color:var(--lit2)"/></linearGradient><linearGradient id="SHADE" x1="0" y1="0" x2="0" y2="1"><stop offset=".2" style="stop-color:var(--sh1)"/><stop offset=".8" style="stop-color:var(--sh2)"/></linearGradient></defs>`;
// Layers, back to front: [id, depth, picture]. Depth 0 = the main peak; the camera swings around it, so farther layers (< 0) go one way and nearer ones the other.
const layer = (id, body) => `<svg class="ly" id="${id}" width="900" height="900" viewBox="0 0 900 900">${DEFS.replace(/LIT|SHADE/g, (m) => m + id)}${body.replace(/#LIT|#SHADE/g, (m) => m + id)}</svg>`;
const RISE = { l1: -150, l2: -110, l3: -110, l6: -130, l7: -165 }; // these come up around the peak while the art opens
const DEPTH = { l0: -.62, l1: -.42, l2: -.3, l3: -.16, l5: 0, l6: .3, l7: 1.05 };

// ---------- colours of the day, 0 = noon (exactly the cover) .. 1 = night ----------
const DAY = [0, .3, .6, 1], PAL = { sky1: ['#fbbccb', '#f58d86', '#6a4196', '#151232'], sky2: ['#fdcdca', '#ffae7c', '#d9608a', '#2a2560'], sky3: ['#ffe2c9', '#ffd894', '#ffa873', '#5b4691'], lit1: ['#ffe9d7', '#ffdca6', '#f58f86', '#6c5ca8'], lit2: ['#ffdac9', '#ffb78c', '#cf5f8c', '#473a80'], sh1: ['#d696c5', '#c473ae', '#87479a', '#352b69'], sh2: ['#cf94c6', '#b468ab', '#653a88', '#262054'],
  cap1: ['#fffdfb', '#fff3da', '#ffd3bb', '#d5cef2'], cap2: ['#f7eef6', '#f2d0d6', '#c288bd', '#9187cb'], streak: ['#fff6ef', '#ffe9c4', '#ffb49c', '#8778c0'], ground: ['#cf95c7', '#b265a6', '#5a3482', '#1f1a45'], near: ['#a56fb4', '#84458f', '#3b2563', '#12102a'], far: ['#f8c1cb', '#f69a8c', '#ab5088', '#39306f'], cloud: ['#fddbd9', '#ffd0a4', '#e87f92', '#3a3372'], sun: ['#fff6e2', '#fff0c0', '#ffc27a', '#ff9a63'] };
const rgb = Object.fromEntries(Object.entries(PAL).map(([k, v]) => [k, v.map((c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)))]));
const colour = (k, p) => { let i = 0; while (i < DAY.length - 2 && p > DAY[i + 1]) i++; const u = cl((p - DAY[i]) / (DAY[i + 1] - DAY[i])), a = rgb[k][i], b = rgb[k][i + 1]; return `rgb(${a.map((x, j) => Math.round(mix(x, b[j], u))).join(',')})`; };

// ---------- the opening hills (app icon colours); a shock wave runs through them ----------
const HILLS = [[C.coral, 640, 46, 300, .6, 1.3], [C.rose, 742, 40, 260, 2.4, 1], [C.indigo, 866, 26, 420, 4.1, .7]];
const hill = ([, y, amp, len, ph, k], t) => { let d = ''; for (let x = -60; x <= 1980; x += 30) { const dist = (Math.hypot(x - 960, 170) - 170) / 1000, tt = t - .1 - dist * .42, shock = tt > 0 ? -150 * k * Math.exp(-5.2 * tt) * Math.sin(15 * tt) : 0; d += (d ? 'L' : 'M') + x + ' ' + (y + Math.sin(x / len + ph) * amp + shock).toFixed(1); } return d + 'V1500H-60Z'; };

// ---------- giant karaoke words: two per line, each stretches away from the space between them; the finished line is centred (build) ----------
const word = (id, text, side, size, y = 332) => `<div class="kw ${side}" id="${id}" style="font-size:${size}px;top:${y - size / 2}px"><span class="b">${[...text].map((c) => `<span class="c">${c}</span>`).join('')}</span><span class="f">${[...text].map((c) => `<span class="c">${c}</span>`).join('')}</span></div>`;

scene('music', { at: B(16), to: B(28),
  css: `#base{inset:0;background:${C.rose}} .disc{left:960px;top:540px;width:2px;height:2px;border-radius:50%} #hills{left:0;top:0;width:1920px;height:1080px}
    #world{inset:0;z-index:5;overflow:hidden;visibility:hidden} #sky{inset:0} #move{inset:0} .ly{position:absolute;left:0;top:0;overflow:visible;transform-origin:0 0} #heav{left:0;top:0;overflow:visible}
    #p{z-index:4} #cur{z-index:20} #bar{z-index:6} #card{left:16px;top:16px;right:16px;bottom:16px;border-radius:84px;background:#b3a295} #bin{position:absolute;left:50%;top:42px;width:200px;margin-left:-100px;transform-origin:50% 0;transform:scale(${BS})}
    .kw{position:absolute;white-space:pre;line-height:1;font-family:Flex;font-variation-settings:'opsz' 144,'wdth' var(--wdth),'wght' var(--wght);letter-spacing:-.03em;--wdth:80;--wght:860;color:var(--ink)} .kw .c{display:inline-block} .kw .b{opacity:.24} .kw .f{position:absolute;inset:0} .kw.R .b,.kw.R .f{transform-origin:0 50%}
    .pg{pointer-events:none}`,
  html: `<div class="a" id="base"></div><i class="a disc" id="d1" style="background:${C.coral}"></i><i class="a disc" id="d2" style="background:${C.peach}"></i><i class="a disc" id="d3" style="background:${C.sun};opacity:.5"></i><i class="a disc" id="d4" style="background:${C.sun}"></i>
    <svg class="a" id="hills" viewBox="0 0 1920 1080">${HILLS.map((h, i) => `<path id="h${i}" fill="${h[0]}"/>`).join('')}</svg>
    ${H.type('t1', 'Hover.', { x: 560, y: 956, size: 150, wdth: 140 })}${H.type('t2', 'It opens.', { x: 1200, y: 956, size: 150, wdth: 140 })}
    ${H.pill('p', H.rect(960, 444, 880, 192), H.ui('home', PS, 'uh') + H.ui('pill-lyric', LS, 'ul').replace('Under city lights', '<b id="phr" style="font-weight:inherit">City lights falling slow</b>'))}
    <div class="a" id="world"><div class="a" id="sky"></div>
      <div class="a" id="move"><svg class="a" id="heav" width="1920" height="1080" viewBox="0 0 1920 1080"><g id="stars" fill="#fcf5ea">${STARS.map((s) => `<circle cx="${s[0].toFixed(1)}" cy="${s[1].toFixed(1)}" r="${s[2].toFixed(2)}"/>`).join('')}</g>
        <g id="moon"><circle r="62" fill="#efe6ff"/><circle cx="-18" cy="-14" r="13" fill="#d8cbf3"/><circle cx="20" cy="16" r="18" fill="#d8cbf3"/><circle cx="22" cy="-26" r="7" fill="#d8cbf3"/></g>
        <g id="sun" fill="var(--sun)"><circle r="190" opacity=".22"/><circle r="134" opacity=".4"/><circle r="84"/></g></svg>
        ${layer('l0', CLOUDS)}${layer('l1', poly(FAR, 'var(--far)'))}${layer('l2', auto(-262, 520, 210, 4) + auto(1118, 470, 250, 6) + auto(1500, 600, 190, 9) + auto(1880, 440, 260, 15) + auto(-640, 430, 240, 21))}${layer('l3', LEFT + RIGHT)}
        <div class="a" id="words" style="inset:0">${word('k1', 'City', 'L', 258)}${word('k2', 'lights', 'R', 258)}${word('k3', 'falling', 'L', 258)}${word('k4', 'slow', 'R', 258)}${word('k5', 'Live', 'L', 258)}${word('k6', 'lyrics.', 'R', 258)}</div>
        ${layer('l5', MAIN)}${layer('l6', poly(GROUND, 'var(--ground)') + `<g id="town" fill="${C.amber}">${TOWN.map((w) => `<rect x="${w[0].toFixed(1)}" y="${w[1].toFixed(1)}" width="${w[2].toFixed(1)}" height="${(w[2] * 1.25).toFixed(1)}" rx="1"/>`).join('')}</g>`)}${layer('l7', NEAR)}
        ${H.pill('bar', BAR, '<div class="a" id="card"></div><div id="bin"></div>')}
      </div></div>
    ${H.cursor('cur', 92)}`,
  build(tl, $, $$) {
    const T = (n) => n / 60; // frames -> seconds
    // The real song bar out of the real Music screen
    const tmp = document.createElement('div'); tmp.innerHTML = H.ui('music', 1); $('#bin').append(tmp.querySelector('.progress'), tmp.querySelector('.times'));
    // words side by side, each stretching around its own middle
    const w1 = $('#t1').offsetWidth, w2 = $('#t2').offsetWidth, gap = 44, x0 = 960 - (w1 + gap + w2) / 2; $('#t1').style.left = x0 + w1 / 2 + 'px'; $('#t2').style.left = x0 + w1 + gap + w2 / 2 + 'px';
    // ---- burst
    tl.fromTo($('#p'), H.rect(960, 444, 880, 192), { ...PAN, duration: T(30), ease: 'pop' }, 0);
    [['#d1', 1300, 0, 11], ['#d2', 1300, 3, 13]].forEach(([q, r, a, d]) => tl.fromTo($(q), { scale: 0 }, { scale: r, duration: T(d), ease: 'power2.out' }, T(a)));
    tl.fromTo($('#d3'), { scale: 0 }, { scale: 860, duration: T(34), ease: 'pop' }, T(7)).fromTo($('#d4'), { scale: 0 }, { scale: 660, duration: T(34), ease: 'pop' }, T(10));
    // cards land on 16ths
    const u = $('#uh'), g = (q) => u.querySelector(q), land = (els, n, y = 70) => tl.fromTo(els, { y, scale: .5, opacity: 0 }, { y: 0, scale: 1, opacity: 1, duration: T(20), ease: 'pop' }, T(n));
    tl.fromTo(g('.header'), { y: -40, opacity: 0 }, { y: 0, opacity: 1, duration: T(14), ease: 'snap' }, T(6));
    land(g('.w-music'), 4); land(g('.w-battery'), 11); [...u.querySelectorAll('.radio-cell')].forEach((e, i) => land(e, 18 + i * 7, 40)); land(g('.recent'), 32, 40);
    tl.fromTo(g('.wb-level'), { scaleX: .1, transformOrigin: '0 50%' }, { scaleX: 1, duration: T(24), ease: 'power3.out' }, T(18));
    // "Hover." "It opens."
    [['#t1', 2], ['#t2', 28]].forEach(([q, n]) => { tl.fromTo($(q), { '--wdth': 25, opacity: 0 }, { '--wdth': 140, duration: T(26), ease: 'pop' }, T(n)); tl.to($(q), { opacity: 1, duration: T(3) }, T(n)); });
    // Bluetooth goes on (beat 2)
    const sw = g('[data-switch=bluetooth]'), [trk, knob] = sw.querySelectorAll('span'), sm = [...u.querySelectorAll('.radio-cell small')][1]; this.sm = sm;
    tl.fromTo(knob, { x: 0, backgroundColor: '#9a98a3' }, { x: 11, backgroundColor: '#1b1c1e', duration: T(10), ease: 'pop' }, T(56)).fromTo(trk, { backgroundColor: '#3a3a40' }, { backgroundColor: '#b9addf', duration: T(5) }, T(56));
    // art pressed, panel collapses up into the small pill
    tl.to(g('.wm-art'), { scale: .9, duration: T(3), ease: 'power2.out' }, T(CLICK)).set(g('.wm-art'), { visibility: 'hidden' }, T(LIFT)).set($('#world'), { visibility: 'visible' }, T(LIFT));
    tl.to($('#p'), { ...LYR, duration: T(10), ease: 'power3.inOut' }, T(LIFT)).to(u, { opacity: 0, duration: T(5) }, T(LIFT)).set($('#p'), { zIndex: 12 }, T(112));
    tl.to([$('#t1'), $('#t2')], { y: 260, duration: T(11), ease: 'power3.in', stagger: T(1) }, T(103)).to($('#hills'), { y: 420, duration: T(18), ease: 'power2.in' }, T(105)).to([$('#d3'), $('#d4')], { y: -160, duration: T(20), ease: 'power2.in' }, T(103));
    tl.fromTo($('#ul'), { opacity: 0 }, { opacity: 1, duration: T(4) }, T(113)).fromTo($('#p'), { scaleX: 1 }, { scaleX: 1, duration: T(1) }, 0);
    tl.fromTo($('#p'), { y: 0 }, { keyframes: [{ y: -14, duration: T(4), ease: 'power2.out' }, { y: 0, duration: T(16), ease: 'pop' }] }, T(111));
    // ---- lyrics
    const kw = (q) => $(q), fill = (q, a, b) => tl.fromTo($(q + ' .f'), { clipPath: 'inset(-20% 100% -20% 0%)' }, { clipPath: 'inset(-20% -4% -20% 0%)', duration: T(b - a), ease: 'power1.inOut' }, T(a));
    [['#k1', 92, '#k2', 128], ['#k3', 92, '#k4', 151], ['#k5', 128, '#k6', 112]].forEach(([a, wa, b, wb]) => { const m = (q, w) => { const e = kw(q); e.style.setProperty('--wdth', w); const x = e.offsetWidth; e.style.removeProperty('--wdth'); return x; }, A = m(a, wa), Z = m(b, wb), sp = 62, left = 960 - (A + sp + Z) / 2; kw(a).style.right = 1920 - left - A + 'px'; kw(b).style.left = left + A + sp + 'px'; });
    tl.set([kw('#k1'), kw('#k2'), kw('#k3'), kw('#k4'), kw('#k5'), kw('#k6')], { visibility: 'hidden' }, 0);
    tl.set([kw('#k1'), kw('#k2')], { visibility: 'visible' }, T(118)).fromTo([kw('#k1'), kw('#k2')], { y: 640 }, { y: 0, duration: T(24), ease: 'settle', stagger: T(3) }, T(118));
    tl.fromTo(kw('#k1'), { '--wdth': 60 }, { '--wdth': 151, duration: T(12), ease: 'pop' }, T(126)).to(kw('#k1'), { '--wdth': 92, duration: T(12), ease: 'pop' }, T(140)); fill('#k1', 126, 139);
    tl.fromTo(kw('#k2'), { '--wdth': 60 }, { '--wdth': 128, duration: T(14), ease: 'pop' }, T(140)); fill('#k2', 140, 156);
    tl.to([kw('#k1'), kw('#k2')], { y: -420, duration: T(9), ease: 'whipIn' }, T(163)).set([kw('#k1'), kw('#k2')], { visibility: 'hidden' }, T(172));
    tl.set(kw('#k3'), { visibility: 'visible', '--wdth': 92 }, T(166)); [...$$('#k3 .b .c')].forEach((c, i) => tl.fromTo([c, $$('#k3 .f .c')[i]], { y: -520 }, { y: 0, duration: T(16), ease: 'pop' }, T(166 + i * 2))); fill('#k3', 172, 190);
    tl.set(kw('#k4'), { visibility: 'visible' }, T(186)).fromTo(kw('#k4'), { '--wdth': 25, opacity: 0 }, { opacity: 1, duration: T(3) }, T(186)).to(kw('#k4'), { '--wdth': 151, duration: T(30), ease: 'power1.out' }, T(186)); fill('#k4', 188, 214);
    tl.to([kw('#k3'), kw('#k4')], { y: 760, duration: T(10), ease: 'whipIn', stagger: T(1) }, T(213)).set([kw('#k3'), kw('#k4')], { visibility: 'hidden' }, T(224));
    [['#k5', 222, 128], ['#k6', 225, 112]].forEach(([q, n, w]) => { tl.set(kw(q), { visibility: 'visible' }, T(n)).fromTo(kw(q), { '--wdth': 25 }, { '--wdth': w, duration: T(22), ease: 'pop' }, T(n)); });
    // ---- song bar rises (beat 8), and the pill empties before the whip
    tl.fromTo($('#bar'), { y: 420 }, { y: 0, duration: T(24), ease: 'pop' }, T(224));
    tl.to($('#ul'), { opacity: 0, duration: T(4) }, T(314)).to($('#p'), { ...P0, duration: T(12), ease: 'power3.out' }, T(316));
    tl.to($('#move'), { x: -700, duration: T(12), ease: 'whipIn' }, T(WHIP));
  },
  draw(t, $, $$) { const n = f(t);
    HILLS.forEach((h, i) => { const e = $('#h' + i); if (n < 134) { e.setAttribute('d', hill(h, t)); e.setAttribute('transform', `translate(0 ${(1 - gsap.parseEase('pop')(cl((n - 1 - i * 3) / 30))) * 620})`); } });
    this.sm.textContent = n < 56 ? 'Off' : 'Headphones';
    // ---- song position: plays by itself, then the cursor drags it
    const drag = at(n, GRAB, DROP, 'sine.inOut'), bp = mix(.288 + cl((n - 112) / 133) * .006, .86, drag), p = cl((bp - .294) / .566), kx = BX0 + bp * BW;
    const el = $('#bin .elapsed'), pr = $('#bin .progress'), [bf, kn] = [...pr.children].filter((e) => e.dataset.p); const wpx = bp * 192; el.style.width = wpx + 'px'; el.style.right = 'auto'; el.firstElementChild.style.width = wpx + 'px'; bf.style.left = wpx + 8 + 'px'; bf.style.width = 192 - wpx - 8 + 'px';
    kn.style.left = wpx + 'px'; kn.style.right = 'auto'; const held = at(n, 242, 247, 'power2.out') - at(n, DROP, DROP + 8, 'power2.out'); kn.style.scale = 1 + .35 * held;
    const sec = Math.round(214 * bp); $('#bin .pos').textContent = `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, '0')}`;
    $('#phr').textContent = n < 224 ? 'City lights falling slow' : p < .3 ? 'Engine humming low' : p < .75 ? 'We ride until the morning' : 'Hold on to the night';
    $$('#ul .bars i').forEach((b, i) => { b.style.transformOrigin = '50% 50%'; b.style.transform = `scaleY(${(.55 + .75 * Math.abs(Math.sin(n / 28 * Math.PI + i * 1.1)) * (.6 + .4 * Math.sin(i * 2.3 + n / 9))).toFixed(3)})`; });
    if (n < LIFT) { const c = cur(n); place(c); return; }
    // ---- the album art opens into the world
    const w = $('#world'), u = cl((n - LIFT) / 33), e = u < .35 ? .35 * (u / .35) ** 3 : 1 - .65 * (1 - (u - .35) / .65) ** 3, ex = (a, b) => a * (b / a) ** e;
    const a0 = ART.s * .9, W = ex(a0, 2700), Hh = ex(a0, 1620), cx = mix(ART.x + ART.s / 2, 960, e), cy = mix(ART.y + ART.s / 2, 540, e), R = mix(13 * PS, 0, cl(e * 1.15)) * (1 + 3 * e * (1 - e));
    w.style.clipPath = e >= 1 ? 'none' : `inset(${(cy - Hh / 2).toFixed(2)}px ${(1920 - cx - W / 2).toFixed(2)}px ${(1080 - cy - Hh / 2).toFixed(2)}px ${(cx - W / 2).toFixed(2)}px round ${R.toFixed(1)}px)`;
    const zoom = 1 + .05 * at(n, 134, 330, 'sine.inOut'), s = ex(a0 / 900, S1), ax = mix(450, TIP.x, e), ay = mix(450, TIP.y + (540 - END.y) / S1, e), tx = cx - ax * s, ty = cy - ay * s, tipx = tx + TIP.x * s, tipy = ty + TIP.y * s;
    // camera: swings around the peak; follows the drag
    const cam = 120 * at(n, 108, 160, 'power2.out') + 150 * at(n, 128, 250, 'sine.inOut') - 430 * drag;
    for (const [id, d] of Object.entries(DEPTH)) { const z = s * (1 + (zoom - 1) * (1 + d) + 1.5 * d * e * (1 - e)), up = (d > .9 ? (1 - at(n, 108, 140, 'power3.out')) * 260 : 0) + (RISE[id] || 0) * e - (id === 'l6' ? 460 * e * (1 - e) : 0); $('#' + id).style.transform = `translate(${(tipx - TIP.x * z + cam * d).toFixed(2)}px,${(tipy - TIP.y * z + up).toFixed(2)}px) scale(${z.toFixed(5)})`; }
    // sun: always right above the knob
    const sun = $('#sun'), sy = 236 + 1000 * p ** 1.6, sk = gsap.parseEase('pop')(cl((n - 116) / 24)); sun.setAttribute('transform', `translate(${kx} ${sy}) scale(${sk * (1 + .25 * p)})`);
    const mk = gsap.parseEase('pop')(cl((p - .82) / .18)); $('#moon').setAttribute('transform', `translate(190 ${254 - 90 * mk}) scale(${mk})`);
    const st = $('#stars'); st.style.display = p > .6 ? '' : 'none'; if (p > .6) [...st.children].forEach((c, i) => c.setAttribute('r', STARS[i][2] * gsap.parseEase('jelly')(cl((p - STARS[i][3]) / .12))));
    const tw = $('#town'); tw.style.display = p > .5 ? '' : 'none'; if (p > .5) [...tw.children].forEach((c, i) => { c.style.opacity = p > TOWN[i][3] ? 1 : 0; });
    for (const k in rgb) if (!k.startsWith('sky')) w.style.setProperty('--' + k, colour(k, p)); $('#sky').style.background = `linear-gradient(${colour('sky1', p)},${colour('sky2', p)} 52%,${colour('sky3', p)} 86%)`;
    const ink = at(p, .52, .565); w.style.setProperty('--ink', `rgb(${[58, 28, 80].map((x, i) => Math.round(mix(x, [252, 245, 234][i], ink))).join(',')})`);
    place(cur(n, kx));
    function place(c) { $('#cur').style.transform = `translate(${(c.x - 15.3 - (n > WHIP ? 700 * ((n - WHIP) / 12) ** 4 : 0)).toFixed(2)}px,${(c.y - 7.7).toFixed(2)}px) scale(${c.k})`; }
    function cur(n, kx) { // path of the pointer: on the pill (same spot as the last frame of `meet`), Bluetooth switch, album art, song bar
      const BT = [PX + (359 + 6 - 300) * PS, PY + 199 * PS], AR = [ART.x + ART.s * .62, ART.y + ART.s * .62], KN = [BX0 + .2945 * BW, BY], go = (a, b, k, bow = 0) => ({ x: mix(a[0], b[0], k), y: mix(a[1], b[1], k) - Math.sin(k * Math.PI) * bow });
      const press = (x) => 1 - .16 * (at(n, x - 3, x, 'power2.out') - at(n, x + 1, x + 8, 'power2.out')); let q;
      if (n < 57) q = go([1120, 470], BT, at(n, 26, 52, 'power3.inOut'), 0); else if (n < 104) q = go(BT, AR, at(n, 62, 94, 'power3.inOut'), 40); else if (n < 224) q = go(AR, [AR[0] - 60, 1230], at(n, 104, 122, 'power2.in')); else if (n < GRAB) q = go([430, 1230], KN, at(n, 224, 241, 'power3.out'), 20); else q = { x: kx, y: BY + 14 * Math.sin(drag * Math.PI) }; if (n > DROP + 2) q = go([kx, BY], [kx + 96, BY - 150], at(n, DROP + 2, DROP + 16, 'power2.inOut'));
      return { ...q, k: press(56) * press(98) * (1 - .12 * held) }; }
  },
  cues: [[0, 'boom'], [F(4), 'stretch'], [F(8), 'pop'], [F(15), 'pop', { pan: .3 }], [F(22), 'pop', { pan: -.3 }], [F(29), 'pop'], [F(36), 'pop', { pan: .3 }], [F(56), 'click', { pan: .2 }], [F(98), 'click', { pan: -.4 }], [F(100), 'swell'], [F(112), 'boom', { gain: .8 }], [F(126), 'shimmer', { gain: .5 }], [F(163), 'whoosh', { gain: .6 }],
    ...[0, 1, 2, 3, 4, 5, 6].map((i) => [F(172 + i * 2), 'tick', { gain: .5 }]), [F(186), 'stretch', { pan: .3 }], [F(213), 'whoosh', { gain: .5 }], [F(224), 'pop'], [F(245), 'click', { pan: -.2 }], [F(248), 'swell'], [F(300), 'shimmer'], [F(308), 'click', { gain: .6, pan: .3 }], [F(326), 'whip']],
});
