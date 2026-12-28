// "alt / tab / alt / tab / Enough." The shape is the key you keep hitting, and every press throws the next window at you.
const big = (x, y, w, h, body, o = {}) => M.window({ x, y, w, h, title: o.title, url: o.url, body: `<div class="slide" style="position:absolute;inset:0">${body}</div>`, css: `rotate:${o.rot || 0}deg` });
// Same window, same place, other content: that is what switching feels like. Its inside slides, the frame stays.
const bump = (tl, $, id) => { tl.from($(id), { y: 10, duration: 0.14, ease: 'snap' }, 0); if (id !== '#k1') tl.from($('.slide'), { x: 420, duration: 0.2, ease: 'snap' }, 0); };
scene('alt1', {
  from: 0, to: 1, bg: C.plum, ink: C.cream,
  html: big(960, 520, 1500, 900, M.rows([{ icon: 'mail', title: 'Invoice 2026-014', sub: 'Mia, 09:12', right: 'now' }, { icon: 'mail', title: 'Re: Re: Re: the logo', sub: 'Jonas, 09:04' }, { icon: 'mail', title: 'Lunch?', sub: 'Priya, 08:51' }, { icon: 'mail', title: 'Your parcel is late', sub: 'Post, 08:30' }, { icon: 'mail', title: 'Standup notes', sub: 'Team, 08:15' }], { css: 'padding:26px;font-size:44px' }), { title: 'Inbox (214)' }),
  inside: keyword('k1', 'alt', C.lav), build(tl, $) { bump(tl, $, '#k1'); },
});
scene('tab1', {
  from: 1, to: 2, bg: C.rose, ink: C.cream, enter: 'cut', hero: [{ at: 1, w: 820, h: 326, r: 163, dur: 9, ease: 'snap' }],
  html: big(960, 520, 1500, 900, `<div style="position:absolute;inset:40px;display:flex;flex-direction:column;gap:26px">${M.bubble('did you see my message?')}${M.bubble('which one', { me: true, css: 'align-self:flex-end' })}<div style="height:300px"></div>${M.bubble('the one in the other app')}</div>`, { title: 'Chat' }),
  inside: keyword('k2', 'tab', C.rose), build(tl, $) { bump(tl, $, '#k2'); },
});
scene('alt2', {
  from: 2, to: 3, bg: C.lav, ink: C.ink, enter: 'cut', hero: [{ at: 2, w: 820, h: 326, r: 163, dur: 9, ease: 'snap' }],
  html: big(960, 520, 1500, 900, `<div style="position:absolute;inset:40px">${M.code(['# build', '~cargo~ test --workspace', 'running 214 tests', '', '', '', '', '', '', 'waiting for your answer...'], { css: 'font-size:46px!important' })}</div>`, { title: 'Terminal' }),
  inside: keyword('k3', 'alt', C.lav), build(tl, $) { bump(tl, $, '#k3'); },
});
scene('tab2', {
  from: 3, to: 4, bg: C.peach, ink: C.ink, enter: 'cut', hero: [{ at: 3, w: 820, h: 326, r: 163, dur: 9, ease: 'snap' }],
  html: big(960, 520, 1500, 900, `<div style="position:absolute;inset:40px;display:grid;grid-template-columns:repeat(4,1fr);gap:26px">${['#ffe0e6', '#e9e1ff', '#fff0c9', '#dbf5ea', '#ffe6dc', '#e9e1ff', '#fff0c9', '#ffe0e6'].map((c, i) => `<div style="background:${c};border-radius:26px;height:${i > 3 ? 330 : 350}px;display:flex;align-items:center;justify-content:center;color:#5a4590">${H.icon(['music', 'disc-3', 'mic', 'headphones', 'radio', 'music-2', 'guitar', 'drum'][i], 110, 'currentColor', 1.8)}</div>`).join('')}</div>`, { title: 'Music' }),
  inside: keyword('k4', 'tab', C.coral), build(tl, $) { bump(tl, $, '#k4'); },
});
scene('enough', {
  from: 4, to: 5, bg: C.cream, ink: C.ink, enter: 'open', hero: [{ at: 4, x: 960, y: 540, w: 1560, h: 480, r: 240, dur: 20, ease: 'pop' }],
  inside: H.type('en', 'Enough.', { x: 0, y: -22, size: 300, color: C.cream, wdth: 118, wght: 900 }),
  build(tl, $) { tl.fromTo($('#en'), { '--wdth': 40 }, { '--wdth': 118, duration: 0.4, ease: 'pop' }, 0).fromTo($('#en'), { scale: 0.9 }, { scale: 1, duration: 0.2, ease: 'snap' }, 0); },
});
