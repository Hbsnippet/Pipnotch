// MEET: the pill, huge. Pip looks at you, the pill stretches and its name comes out with it. Then a cursor touches it...
const INK = '#2b2540', PH = 300, LU = PH / 268, W1 = 1200, W2 = 1330 * LU, IN = B(4) - F(5), OUT = B(5) - F(5), TOUCH = B(6.5), SQ = TOUCH + F(4), CALM = B(7.48), END = B(8);
// the name lockup is the one from the end scene (pill 1330 x 268), scaled by LU to this pill
const PIPC = 960 - W2 / 2 + 172 * LU, NX = 960 - W2 / 2 + 300.9 * LU, NS = 196 * LU, PS = 236 * LU / 22, WD = 132; // middle of Pip, start of the name, its size, scale of Pip, letter width
let pipX = -30, nameW, nat, timeAt; const io = (p) => p < .5 ? 8 * p ** 4 : 1 - (-2 * p + 2) ** 4 / 2, E = (n) => gsap.parseEase(n);
// small push in the pill each time something lands on it: [time, pixels]
const dents = [0, 1, 2, 3].map((i) => [B(1) + F(i * 3), 9]).concat([[B(3) + F(6), 12], [TOUCH, 16]]);
const dent = (t) => dents.reduce((a, [at, px]) => { const k = t - at; return k < 0 ? a : a + px * Math.exp(-k * 13) * Math.cos(k * 34); }, 0);

scene('meet', { at: B(8), to: B(16),
  css: `#sky{inset:0;background:${C.indigo}} .disc{position:absolute;border-radius:50%} #cam{inset:0;transform-origin:0 0} .hill{left:-600px;width:3120px;bottom:-60px;height:460px} #meet{transform-origin:50% 100%} #name{transform-origin:0 50%} #ui-pill{z-index:2} #name{z-index:1} #name .c{font-variation-settings:'opsz' 144,'wdth' var(--wdth),'wght' var(--wght)}`,
  html: `<div class="a" id="sky"></div><div class="a" id="cam"><div class="disc" id="d2" style="background:${C.rose}"></div><div class="disc" id="d1" style="background:${C.coral}"></div>
    <svg class="a hill" id="h1" viewBox="0 0 3120 460" preserveAspectRatio="none"><path fill="#8f4579" d="M0 150C300 40 640 40 960 120S1500 240 1860 150S2660 20 3120 130V460H0Z"/></svg><svg class="a hill" id="h2" viewBox="0 0 3120 460" preserveAspectRatio="none"><path fill="#43306a" d="M0 250C360 130 800 170 1180 250S1900 330 2280 220S2900 170 3120 220V460H0Z"/></svg><svg class="a hill" id="h3" viewBox="0 0 3120 460" preserveAspectRatio="none"><path fill="${C.plum}" d="M0 330C420 280 760 300 1260 350S2100 390 2500 320S2960 300 3120 320V460H0Z"/></svg>
    ${H.type('meet', 'Meet', { y: 348, size: 236, wdth: 151, wght: 900, color: INK })}${H.pill('p', H.rect(960, 483.3, 520, 113.45), H.ui('pill', 520 / 110) + H.type('name', 'Pipnotch', { x: 400, y: PH / 2, size: NS, wdth: WD, wght: 840 }))}${H.cursor('cur', 92)}</div>`,
  build(tl, $, $$) {
    const svg = $('.companion-wrap svg'), body = $('.c-body'), eyes = $('.c-eyes'), name = $('#name'), chars = $$('#name .c');
    pipX = (H.mid(svg).x - 960) / (520 / 110); const ct = H.mid($('.compact-time')); timeAt = 960 + (ct.x - ct.w / 2 - 960) * W1 / 520; name.style.transform = 'none'; nat = [25, 45, 65, 85, 100, 116, WD].map((w) => { name.style.setProperty('--wdth', w); return [w, name.offsetWidth]; }); nameW = nat[6][1];
    // Meet: four letters drop and land on the pill one after the other, then bounce up and rest just above it
    $$('#meet .c').forEach((c, i) => { const at = B(1) + F(i * 3); gsap.set(c, { transformOrigin: '50% 86%' }); tl.fromTo(c, { y: -620, scaleY: 1.5, scaleX: .8 }, { y: 24, duration: F(13), ease: 'power2.in' }, at - F(13)).to(c, { scaleY: .72, scaleX: 1.12, duration: F(2), ease: 'none' }, at).to(c, { y: 0, scaleY: 1, scaleX: 1, duration: F(20), ease: 'jelly' }, at + F(2)); });
    // and jump off when it squeezes
    $$('#meet .c').forEach((c, i) => tl.to(c, { scaleY: .7, scaleX: 1.1, duration: F(4), ease: 'power2.out' }, SQ - F(3) + F(i * 1.5)).to(c, { y: -760, scaleY: 1.6, scaleX: .8, duration: F(12), ease: 'power2.out' }, SQ + F(1) + F(i * 1.5)));
    // Pip: grows, blinks, looks up at "Meet", pushes the name out, hops, looks at you, sees the cursor, hides
    const O = { transformOrigin: '50% 100%' }, look = (at, x, y, d = 5) => tl.to(eyes, { x, y, duration: F(d), ease: 'power3.out' }, at), blink = (at) => tl.to(eyes, { scaleY: .08, transformOrigin: '50% 50%', duration: F(3), ease: 'power2.in' }, at).to(eyes, { scaleY: 1, duration: F(5), ease: 'power2.out' }, at + F(4));
    const hop = (at, h) => tl.to(body, { scaleX: 1.12, scaleY: .84, duration: F(5), ease: 'power2.out', ...O }, at - F(5)).to(body, { y: -h, scaleX: .94, scaleY: 1.08, duration: F(6), ease: 'power2.out' }, at).to(body, { y: 0, duration: F(6), ease: 'power2.in' }, at + F(6)).to(body, { scaleX: 1.12, scaleY: .86, duration: F(2), ease: 'none' }, at + F(12)).to(body, { scaleX: 1, scaleY: 1, duration: F(18), ease: 'jelly' }, at + F(14));
    blink(B(.3)); look(B(.62), 1, -3.2); look(B(1.55), 3.4, 0); tl.to(body, { scaleX: .86, scaleY: 1.1, duration: F(6), ease: 'power2.out', ...O }, B(2) - F(7)).to(body, { scaleX: 1.14, scaleY: .9, duration: F(3), ease: 'none' }, B(2) - F(1)).to(body, { scaleX: 1, scaleY: 1, duration: F(20), ease: 'jelly' }, B(2) + F(2));
    look(B(2.7), 0, 0); hop(B(3) - F(6), 2.8); blink(B(3.62)); look(B(4.18), 3.4, .3, 4); look(B(4.45), -.2, 0, 4); blink(B(4.62)); look(B(5.35), 3.4, 2.6, 6); tl.to(eyes, { scaleX: 1.18, scaleY: 1.18, transformOrigin: '50% 50%', duration: F(4) }, TOUCH);
    tl.to(body, { scaleX: 1.2, scaleY: .72, duration: F(5), ease: 'power2.out', ...O }, SQ).to(body, { y: 70, scaleX: .9, scaleY: 1.1, duration: F(8), ease: 'power2.in' }, SQ + F(9)).set(svg, { opacity: 0 }, CALM);
    tl.fromTo($$('.hill'), { y: 520 }, { y: 0, duration: F(34), stagger: F(4), ease: 'snap' }, 0).to($$('.hill'), { y: 560, duration: F(16), stagger: -F(2), ease: 'power3.in' }, SQ);
    chars.forEach((c, i) => tl.to(c, { y: 330, duration: F(8), ease: 'power2.in' }, SQ + F(9 + i * .6))); // ...and falls through the floor with Pip
    chars.forEach((c, i) => tl.fromTo(c, { '--wdth': 25 }, { '--wdth': WD, duration: F(20), ease: 'pop' }, B(2) - F(4) + F(i * 1.2)));
  },
  draw(t, $, $$) {
    const z = t < OUT ? H.at(t, IN, IN + F(11)) : 1 - H.at(t, OUT, OUT + F(12)), zz = io(z); // 1 = camera right on Pip's face (the name slides out of the way)
    const g = 1 - (1 - H.clamp(t / F(41))) ** 4, st = t < B(2) - F(5) ? 0 : E('jelly')(H.clamp((t - B(2) + F(5)) / F(30))), q = H.at(t, SQ, SQ + F(17), 'power3.inOut'), q2 = H.at(t, SQ + F(17), END - F(5), 'power1.inOut'), k = H.clamp((t - CALM) / (END - F(6) - CALM));
    const shiver = k > 0 && k < 1 ? Math.sin(t * 60 * 2.1) * 5 * k * k : 0; // it can hardly hold itself
    let w = H.lerp(H.lerp(520, W1, g), W2, st), h = H.lerp(w * 24 / 110, PH, Math.min(1, st * 1.5)), cy = H.lerp(H.lerp(540, 606, g), 540, q); if (t < B(2) - F(5)) h = w * 24 / 110;
    w = H.lerp(w, H.lerp(940, 880, q2), q); h = H.lerp(h, H.lerp(212, 192, q2), q); const dy = dent(t) * (1 - q), x = 960 - w / 2 + shiver, top = cy - h / 2 + dy;
    Object.assign($('#p').style, { left: x + 'px', top: top + 'px', width: w + 'px', height: h + 'px', borderRadius: h / 2 + 'px' });
    const s = H.lerp(H.lerp(520, W1, g) / 110, PS, st), pipAt = H.lerp(960 + pipX * s, PIPC, st); $('#ui-pill').style.transform = `translate(-50%,${(h - 24 * s) / 2 - 4.5 * st * (1 - q)}px) scale(${s})`; // stays in the middle of the pill's height
    $('.companion-wrap').style.transform = `translateX(${(H.lerp((pipAt - 960) / s - pipX, (960 - w / 2 + 190 - 960) / s - pipX, q)).toFixed(3)}px)`; 
    // the name hangs on Pip's right side; when the pill squeezes, its wall pushes the letters together
    const n = $('#name'), on = t > B(2) - F(4); n.style.display = on && t < CALM ? '' : 'none'; n.style.left = NX - x + zz * 75 + 'px'; n.style.top = h / 2 + 10 + 'px'; const show = H.clamp((t - B(2) + F(4)) / F(7)); let sx = .1 + .9 * E('snap')(show);
    if (q > 0) { const left = H.lerp(NX - x, 322, q), want = Math.min(nameW, w - left - 64), i = nat.findIndex((z) => z[1] >= want), a = nat[Math.max(0, i - 1)], b = nat[i < 0 ? 6 : i], wd = want <= nat[0][1] ? 25 : H.lerp(a[0], b[0], (want - a[1]) / (b[1] - a[1] || 1)); n.style.left = left + 'px'; $$('#name .c').forEach((c) => c.style.setProperty('--wdth', wd)); sx = Math.min(1, want / nat[0][1]); }
    n.style.transform = `translateY(-50%) scaleX(${sx.toFixed(4)})`;
    // the clock gets shoved out through the end of the pill by the name's last letter
    const tm = $('.compact-time'), push = on ? Math.max(0, NX + n.offsetWidth * sx + 26 - timeAt) + H.at(t, B(2) - F(4), B(2) + F(1), 'power1.in') * 300 : 0; tm.style.transform = `translateX(${push / s}px)`; tm.style.opacity = t > B(2) + F(2) ? 0 : 1; $('#meet').style.transform = `translate(-50%,-50%) translateY(${cy - h / 2 - 456 + dy}px)`;
    // the sun: keeps growing out of the cut, floods everything when the pill squeezes
    const fl = H.at(t, SQ, CALM, 'power3.inOut'), r1 = H.lerp(H.lerp(300, 560, 1 - (1 - H.clamp(t / F(23))) ** 4), 0, H.at(t, SQ, SQ + F(16), 'power3.in')), r2 = H.lerp(H.lerp(520, 820, 1 - (1 - H.clamp(t / F(20))) ** 4), 1700, fl); [['#d1', r1], ['#d2', r2]].forEach(([e, r]) => Object.assign($(e).style, { left: 960 - r + 'px', top: H.lerp(540, 610, g) - r + 'px', width: 2 * r + 'px', height: 2 * r + 'px' }));
    [1, 2, 3].forEach((i) => $('#h' + i).style.left = -600 - t * 22 * i + 'px');
    // the hand of the user comes in, touches, rides the squeeze and stays ON the pill across the cut: tip at 1120,470 (the music scene starts there)
    const c1 = H.at(t, B(5.2), TOUCH, 'power3.inOut'), c2 = H.at(t, SQ, SQ + F(19), 'power3.inOut'), nu = 7 * Math.sin(Math.PI * H.clamp((t - F(217)) / F(5))) ** 2, cur = $('#cur'); cur.style.display = c1 > 0 ? '' : 'none';
    const tx = H.lerp(H.lerp(1815, 1345, c1) - Math.sin(c1 * Math.PI) * 60, 1120, c2) + nu * .7, ty = H.lerp(H.lerp(1138, 724, c1), 470, c2) + nu; cur.style.transform = `translate(${(tx - 15.3).toFixed(2)}px,${(ty - 7.7).toFixed(2)}px) scale(${1 - .14 * Math.max(0, 1 - Math.abs(t - TOUCH) / F(5))})`;
    // camera: jumps right up to Pip's face for one beat, then back
    const zoom = Math.exp(Math.log(4.1) * zz), fx = 372, fy = 602; $('#cam').style.transform = zz > 0 ? `translate(${H.lerp(0, 960 - fx * zoom, (1 - 1 / zoom) / (1 - 1 / 4.1))}px,${H.lerp(0, 540 - fy * zoom, (1 - 1 / zoom) / (1 - 1 / 4.1))}px) scale(${zoom})` : 'none';
  },
  cues: [...[0, 1, 2, 3].map((i) => [B(1) + F(i * 3), 'thud', { gain: .5 + (i === 0 ? .2 : 0), pan: -.2 + i * .13 }]), [B(2) - F(4), 'stretch'], [B(2), 'pop'], [B(3) + F(6), 'thud', { gain: .4, pan: -.4 }], [IN, 'flick', { gain: .6 }], [B(4.62), 'blink'], [OUT, 'flick', { gain: .6 }], [TOUCH, 'tick'], [SQ, 'gulp'], [SQ + F(2), 'whoosh', { gain: .5 }], [B(5.5), 'riser', { to: B(7.4) }]],
});
