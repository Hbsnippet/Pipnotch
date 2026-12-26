// FILES: three photo prints are thrown at the notch, it eats them one by one, and hands back one PDF.
// Layers inside the pill box (#pw): back (1) < mouth (2) < photos and pages (3) < upper lip (4) < the real Convert screen (5).
// So a photo really goes INTO the mouth and disappears behind the lip.
const P0 = H.rect(960, 70, 504, 110), S = 3.2, PANEL = H.rect(960, 70, 460 * S, 188 * S, 36 * S);
// from x, y, scale, turn -> resting x, y, scale, turn
const PX = 1160, GULP = [28, 42, 56], SHOTS = [['rose', 1700, 470, 2.1, 24, PX, 640, .95, 5], ['mint', 860, 1560, 1.7, -24, PX, 640, .95, -5], ['lavender', 1500, 1640, 2.3, 18, PX, 640, .95, 4]];
const OPEN = 60, CLICK = 112, FOLD = 128; // the real Convert screen: opens, a tile is picked, folds up
const OUT = [140, 147, 154], PAGES = ['rose', 'mint', 'lavender'], DOC = { x: 953, y: 557, w: 436, h: 612, dx: 30, dy: 19 }; // one document: three pages lying squarely on each other
const WD = 110, word = (id, t, x, size) => H.type(id, t, { x, y: 640, size, wdth: WD, wght: 900, color: C.ink });
scene('files', { at: B(28), to: B(36),
  css: `#base{inset:0;background:${C.cream}}#world{inset:0}#hills{left:-1300px;top:0;width:4600px;height:1080px}.ring{border-radius:50%}
    #pw{position:absolute}.back,.lip{position:absolute;background:${C.black};left:0;width:100%;border-radius:inherit}.back{top:0;height:100%;z-index:1}.lip{top:0;z-index:4}
    .mouth{position:absolute;left:9%;width:82%;bottom:0;height:0;z-index:2;background:${C.rose};border-radius:70px 70px 0 0;overflow:hidden}.mouth i{position:absolute;left:18%;width:64%;bottom:-34px;height:76px;border-radius:50%;background:${C.coral}}
    #clip{position:absolute;inset:0;border-radius:inherit;overflow:hidden;z-index:5}
    .shot{z-index:3;width:660px;height:384px;margin:-192px 0 0 -330px;left:0;top:0;background:#fff;border-radius:16px;padding:16px}.shot i{display:block;width:100%;height:100%;border-radius:6px;background-size:cover;background-position:center}
    .page{z-index:3;left:0;top:0;width:${DOC.w}px;height:${DOC.h}px;margin:-${DOC.h / 2}px 0 0 -${DOC.w / 2}px;background:#fff;border-radius:12px;box-shadow:0 0 0 2px #e6d3bd,0 18px 34px rgba(43,37,64,.16)}.page i{position:absolute;left:28px;right:28px;top:28px;bottom:150px;border-radius:4px;background-size:cover;background-position:62% 50%}
    .page b{position:absolute;left:28px;bottom:30px;height:90px;padding:0 24px;border-radius:18px;background:${C.rose};color:#fff;font:850 58px/90px Inter;letter-spacing:.01em}.page u{position:absolute;right:30px;bottom:30px;font:700 42px/90px Inter;letter-spacing:-.02em;color:${C.ink};text-decoration:none}
    .type{z-index:0}#note{font-family:Inter;font-weight:650;letter-spacing:-.02em}#cur{z-index:9}`,
  html: `<div class="a" id="base"></div><div class="a" id="world">
      ${[[1010, '#fff0d4'], [700, '#ffe8c0'], [420, '#ffdfaa']].map(([r, c]) => `<i class="a ring" style="left:${960 - r}px;top:${125 - r}px;width:${2 * r}px;height:${2 * r}px;background:${c}"></i>`).join('')}
      <svg class="a" id="hills" viewBox="0 0 4600 1080"><path class="h1" transform="translate(0 -50)" fill="#ffd9ad" d="M0 900C500 800 900 820 1400 900S2300 960 2800 880S3900 800 4600 910V1500H0Z"/><path class="h2" transform="translate(0 -84)" fill="#fdbf97" d="M0 1000C400 960 900 1040 1500 1010S2500 940 3000 1000S4000 1040 4600 980V1500H0Z"/></svg>
      ${word('w1', 'Photos', 415, 170)}${word('w2', 'in.', 1705, 170)}</div>
    ${word('w3', 'PDF', 352, 200)}${word('w4', 'out.', 1561, 200)}
    <div class="type" id="note" style="left:960px;top:974px;font-size:68px;color:${C.ink}">Nothing leaves your PC.</div>
    ${[...SHOTS].reverse().map((s) => `<div class="a shot"><i style="background-image:url(assets/${s[0]}.jpg)"></i></div>`).join('')}
    ${PAGES.map((p, i) => `<div class="a page"><i style="background-image:url(assets/${p}.jpg)"></i>${i === 2 ? '<b>PDF</b><u>3 pages</u>' : ''}</div>`).join('')}
    <div id="pw" style="${H.css(P0)}"><div class="back"></div><div class="mouth"><i></i></div><div class="lip"></div><div id="clip">${H.ui('tools-staged', S)}</div></div>${H.cursor()}`,
  build(tl, $, $$) {
    $('.ts-text b').textContent = '3 files'; const pw = $('#pw'), box = H.rect;
    gsap.set($$('.type'), { xPercent: -50, yPercent: -50, x: 0, y: 0 }); tl.fromTo($('#world'), { x: 1167 }, { x: 0, duration: F(20), ease: 'whipOut' }, 0);
    // One gulp: the mouth opens as the photo comes, shuts on the beat, the pill is squeezed wide, then springs back a little fatter.
    const open = (f, w, h, n = 9) => { tl.to(pw, { ...box(960, 62, w, h, 74), duration: F(n), ease: 'power2.out' }, F(f - n)).fromTo($('.mouth'), { height: 0 }, { height: '60%', duration: F(n), ease: 'power2.out', immediateRender: false }, F(f - n)).set($('.lip'), { height: '42%', borderRadius: '74px 74px 0 0' }, F(f - Math.min(4, n - 1))); };
    const shut = (f, w, h, o = 1) => { tl.to($('.lip'), { height: '100%', duration: F(3), ease: 'power1.in' }, F(f - 2)).set($('.lip'), { borderRadius: 'inherit' }, F(f)).set($('.mouth'), { height: 0 }, F(f + 1)).set($('.lip'), { height: 0 }, F(f + 2)).to(pw, { ...box(960, 78, w + 150 * o, h * .72), duration: F(3), ease: 'power2.out' }, F(f)); };
    [[504, 110], [548, 120], [596, 132]].forEach(([w, h], i) => { const f = GULP[i]; open(f, w * .98, h + 118, i ? 6 : 9); shut(f, w, h);
      if (i < 2) tl.to(pw, { ...box(960, 70, w + 44, h + 10), duration: F(5), ease: 'pop' }, F(f + 3));
      $$('.ring').forEach((r, k) => tl.fromTo(r, { scale: 1 }, { scale: 1.07 - k * .012, duration: F(4), ease: 'power2.out', immediateRender: false }, F(f + 1 + (2 - k) * 2)).to(r, { scale: 1, duration: F(8), ease: 'power2.inOut' }, F(f + 5 + (2 - k) * 2)));
      tl.fromTo($('#hills'), { y: 0 }, { y: 16, duration: F(3), ease: 'power2.out', immediateRender: false }, F(f)).to($('#hills'), { y: 0, duration: F(10), ease: 'pop' }, F(f + 3)); });
    // Full: it opens into the real Convert screen and knocks the two words out of the picture.
    tl.to(pw, { ...PANEL, duration: F(24), ease: 'pop' }, F(OPEN)).fromTo($('.ui'), { opacity: 0 }, { opacity: 1, duration: F(4) }, F(OPEN + 1))
      .fromTo($('.header'), { y: -40 }, { y: 0, duration: F(14), ease: 'snap' }, F(OPEN + 2)).fromTo($$('.tool-grid > *'), { scale: 0 }, { scale: 1, duration: F(16), ease: 'pop', stagger: F(1) }, F(OPEN + 2)).fromTo($('.tool-status'), { y: 30, opacity: 0 }, { y: 0, opacity: 1, duration: F(10), ease: 'snap' }, F(OPEN + 7));
    tl.to($('#w1'), { x: -1000, duration: F(9), ease: 'power2.in' }, F(OPEN)).to($('#w2'), { x: 900, duration: F(9), ease: 'power2.in' }, F(OPEN)).fromTo($('#note'), { y: 190 }, { y: 0, duration: F(16), ease: 'snap' }, F(OPEN + 10));
    // The cursor touches only the lower right corner of IMAGES -> PDF, so the label stays readable. Click: the others go dark, the chosen tile jumps up and carries the cursor on its corner.
    const tile = $('[data-tool=images]'), rest = $$('.tool-grid > *').filter((e) => e !== tile), cur = $('#cur');
    tl.fromTo(cur, { x: 1720, y: 1130 }, { x: 514, y: 332, duration: F(28), ease: 'power3.inOut' }, F(CLICK - 36)).to(cur, { scale: .84, transformOrigin: '15% 10%', duration: F(2) }, F(CLICK - 2)).to(cur, { scale: 1, x: 637, y: 403, duration: F(6), ease: 'pop' }, F(CLICK)).to(cur, { x: -140, y: 640, duration: F(9), ease: 'power2.in' }, F(FOLD))
      .set(tile, { transformOrigin: '15% 10%', zIndex: 3 }, F(CLICK - 3)).to(tile, { scale: .92, duration: F(2) }, F(CLICK - 2)).to(tile, { scale: 1.6, duration: F(6), ease: 'pop' }, F(CLICK)).to(rest, { opacity: .25, duration: F(3) }, F(CLICK));
    tl.to($('.ui'), { opacity: 0, duration: F(3) }, F(FOLD)).to(pw, { ...box(960, 74, 700, 104), duration: F(5), ease: 'power2.in' }, F(FOLD)).to(pw, { ...box(960, 66, 520, 138), duration: F(3), ease: 'sine.inOut' }, F(FOLD + 5));
    open(140, 760, 210, 4);
    OUT.forEach((f, i) => { const w = [720, 660, 600][i]; tl.to(pw, { ...box(960, 54, w - 90, 236, 74), duration: F(2), ease: 'power2.out' }, F(f)).to(pw, { ...box(960, 66, w, 176, 74), duration: F(5), ease: 'pop' }, F(f + 2)); });
    tl.to($('.mouth'), { height: '56%', duration: F(6) }, F(142)); shut(168, 520, 116, .35); tl.to(pw, { ...P0, duration: F(13), ease: 'jelly' }, F(171));
    // The first page pushes the two words apart.
    tl.fromTo($('#w3'), { x: 520, '--wdth': 25, opacity: 0 }, { x: 0, '--wdth': WD, opacity: 1, duration: F(18), ease: 'snap' }, F(142)).fromTo($('#w4'), { x: -520, '--wdth': 25, opacity: 0 }, { x: 0, '--wdth': WD, opacity: 1, duration: F(18), ease: 'snap' }, F(142));
    // Lights out: the notch swallows the whole picture.
    tl.set($('.lip'), { height: '100%' }, F(209)); // the front half must cover the pages while the notch swallows the frame
    tl.to(pw, { ...box(960, -1900, 5600, 4600, 1500), duration: F(14), ease: 'whipIn' }, F(210)).to([$('.back'), $('.lip')], { backgroundColor: C.night, duration: F(8) }, F(216));
  },
  draw(t, $, $$) { const f = t * 60;
    [...$$('.shot')].reverse().forEach((e, i) => { const [, x0, y0, s0, r0, x1, y1, s1, r1] = SHOTS[i], g = GULP[i], a = i ? H.at(f, g - 28, g - 8, 'snap') : 1, ride = i ? 0 : 1 - H.at(f, 0, 20, 'whipOut'), b = H.at(f, g - (i ? 11 : 13), g + 1, 'power3.in');
      if (f < g - 28 || f > g + 1) { e.style.opacity = 0; return; }
      const x = H.lerp(H.lerp(x0, x1, a), 960, b) + 1400 * ride, y = H.lerp(H.lerp(y0, y1, a), 190, b), s = H.lerp(H.lerp(s0, s1, a), .36, b) * (1 + .5 * ride), r = H.lerp(H.lerp(r0, r1, a), 0, b) + 12 * ride; // the first photo rides in with the whip, a bit closer to us
      e.style.opacity = 1; e.style.transform = `translate(${x}px,${y}px) rotate(${r}deg) scale(${s * (1 - .28 * b)},${s * (1 + .1 * b)})`; e.style.boxShadow = `0 ${30 * s}px 50px rgba(43,37,64,${.22 * (1 - b)})`; });
    // Every new page lands on top and pushes the stack one step back, so you can count: one, two, three.
    const over = (i) => OUT.slice(i + 1).reduce((q, o) => q + H.at(f, o + 4, o + 13, 'pop'), 0), all = over(0);
    $$('.page').forEach((e, i) => { const d = f - OUT[i]; if (d < 0) { e.style.opacity = 0; return; } const ky = H.at(d, 0, 16, 'settle'), s = H.at(d, 0, 12, 'power3.out'), k = over(i);
      e.style.opacity = 1; e.style.backgroundColor = `rgb(${255 - 9 * k},${255 - 19 * k},${255 - 31 * k})`; e.style.transform = `translate(${DOC.x + (k - all / 2) * DOC.dx}px,${H.lerp(180, DOC.y - (k - all / 2) * DOC.dy, ky)}px) rotate(${(i % 2 ? -5 : 5) * (1 - H.at(d, 0, 18, 'pop'))}deg) scale(${H.lerp(.42, 1, s)},${H.lerp(.2, 1, ky)})`; });
  },
  cues: [[0, 'whip'], [F(16), 'flick', { gain: .5 }], [F(28), 'gulp'], [F(42), 'gulp'], [F(56), 'gulp', { gain: 1.2 }], [F(OPEN), 'stretch'], [F(CLICK), 'click', { pan: -.35 }], [F(CLICK + 1), 'pop', { gain: .5 }], [F(140), 'paper'], [F(147), 'paper', { pan: .1 }], [F(154), 'paper'], [F(154), 'thud'], [F(210), 'swell']],
});
