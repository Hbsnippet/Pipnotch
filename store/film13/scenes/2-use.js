// The pill goes where it lives, and opens into the real app: music, a timer, a question from the coding agent.
const U3 = 3.3, hang = (name, k = U3, top = 54) => { const z = H.size(name, k); return { x: 960, y: top + z.h / 2, w: z.w, h: z.h, r: z.r }; };
scene('up', {
  from: 5, to: 6, bg: C.lav, ink: C.ink, enter: 'open',
  hero: [{ at: 5, x: 960, y: 54 + 40, w: 363, h: 80, r: 40, dur: 20, ease: 'snap' }],
  html: H.type('lookup', 'Look up.', { y: 640, size: 420, color: C.ink, wdth: 105, wght: 900, fit: 1640, fitWdth: 125 }),
  build(tl, $) { tl.from($('#lookup'), { y: 260, duration: 0.3, ease: 'pop' }, 0).fromTo($('#lookup'), { '--wdth': 70 }, { '--wdth': 118, duration: 0.42, ease: 'pop' }, 0); },
});
scene('music', {
  from: 6, to: 7, bg: C.rose, ink: C.cream, enter: 'open', hero: [{ at: 6, ...hang('music'), dur: 26, ease: 'pop' }],
  html: `<div class="a" id="disc" style="left:360px;top:560px;width:1200px;height:1200px;border-radius:50%;background:repeating-radial-gradient(circle,#1c1830 0 10px,#2a2344 10px 14px)"><div class="a" style="left:400px;top:400px;width:400px;height:400px;border-radius:50%;background:${C.amber}"></div><div class="a" style="left:470px;top:440px;width:120px;height:26px;border-radius:20px;background:#fff;opacity:.8"></div><div class="a" style="left:574px;top:574px;width:52px;height:52px;border-radius:50%;background:${C.rose}"></div></div>`,
  inside: H.ui('music', U3), click: { 7: '[data-tab="timer"]' },
  build(tl, $) { tl.from($('#ui-music'), { scale: 2.2, opacity: 0, duration: 0.34, ease: 'pop' }, 0.02).from($('#disc'), { y: 620, duration: 0.5, ease: 'pop' }, 0); },
  draw(t, $) { $('#disc').style.rotate = `${t * 210}deg`; },
});
scene('timer', {
  from: 7, to: 8, bg: C.night, ink: C.cream, enter: 'push-left', hero: [{ at: 7, ...hang('timer'), dur: 24, ease: 'pop' }],
  html: H.type('five', '5 minutes', { y: 900, size: 260, color: C.lav, wdth: 100, wght: 900, fit: 1500, fitWdth: 120 }),
  inside: H.ui('timer', U3), click: { 8: '.tm-go' },
  build(tl, $) { tl.from($('#ui-timer'), { opacity: 0, x: 160, duration: 0.3, ease: 'snap' }, 0.02); H.rise(tl, $('#five'), 0.12, { dur: 20, stagger: 1 }); H.stretch(tl, $('#five'), 0.12, { from: [50, 900], to: [118, 900], dur: 34 }); },
  cues: [[0.2, 'tick', { pan: -0.2 }], [0.42, 'tick', { pan: 0.2 }]],
});
scene('ask', {
  from: 8, to: 9, bg: C.coral, ink: C.ink, enter: 'open',
  hero: [{ at: 8, x: 960, y: 94, w: 561, h: 80, r: 40, dur: 12, ease: 'snap' }, { at: [8, 13], ...hang('approval'), dur: 26, ease: 'jelly' }],
  html: H.type('asks', 'It asks first.', { y: 760, size: 330, color: C.ink, wdth: 90, wght: 900, fit: 1640, fitWdth: 112 }),
  inside: H.ui('counting', U3) + H.ui('approval', U3), click: { 9: '.allow' },
  build(tl, $) { tl.from($('#ui-counting'), { opacity: 0, duration: 0.1 }, 0.05).set($('#ui-counting'), { opacity: 0 }, F(13)).fromTo($('#ui-approval'), { opacity: 0, scale: 2.7 }, { opacity: 1, scale: U3, duration: 0.3, ease: 'pop' }, F(13)); H.rise(tl, $('#asks'), F(12), { dur: 22, stagger: 0.7 }); H.stretch(tl, $('#asks'), F(12), { from: [40, 900], to: [110, 900], dur: 34 }); },
  cues: [[F(13), 'ding', { gain: 1 }], [F(18), 'gulp']],
});
