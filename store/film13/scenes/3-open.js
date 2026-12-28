// It runs, everything else it holds, the thirteen companions, the promise, the name.
const tests = ['agents::reply', 'media::seek', 'clip::history', 'pdf::merge', 'phone::upload', 'usage::limits', 'timer::rings', 'hooks::codex', 'mcp::ask_user', 'hover::zone', 'guard::fullscreen', 'notes::save'];
scene('run', {
  from: 9, to: 10, bg: C.mint, ink: C.ink, enter: 'open',
  hero: [{ at: 9, x: 960, y: 94, w: 363, h: 80, r: 40, dur: 18, ease: 'snap' }, { at: [9, 44], x: 960, y: 290, w: 1450, h: 120, r: 60, dur: 26, ease: 'jelly' }],
  css: `.t{display:flex;align-items:center;gap:26px;font:600 50px/1 ui-monospace,"DejaVu Sans Mono",monospace;color:#12382c;white-space:nowrap;height:92px}.ok{width:58px;height:58px;border-radius:50%;background:#12382c;color:${C.mint};display:flex;align-items:center;justify-content:center}`,
  html: `<div class="a" style="left:190px;top:430px;width:1540px;display:grid;grid-template-columns:1fr 1fr 1fr;column-gap:40px;row-gap:14px">${tests.map((t) => `<div class="t"><span class="ok">${H.icon('check', 38, 'currentColor', 3.4)}</span><span style="font-size:36px">${t}</span></div>`).join('')}</div>`,
  inside: H.ui('done', 5),
  build(tl, $, $$) { $$('.t').forEach((e, i) => tl.from(e, { opacity: 0, x: -40, duration: 0.16, ease: 'snap' }, 0.06 + i * 0.05).from(e.firstChild, { scale: 0, duration: 0.3, ease: 'pop' }, 0.1 + i * 0.05)); tl.fromTo($('#ui-done'), { opacity: 0, scale: 3.4 }, { opacity: 1, scale: 5, duration: 0.3, ease: 'pop' }, F(45)); },
  cues: [[0.06, 'count', { len: 0.62 }], [F(44), 'ding', { gain: 1 }], [F(48), 'pop']],
});
const wall = [['usage', -1, -1], ['clip', 0, -1], ['tools', 1, -1], ['agents', -1, 0], ['phone', 1, 0], ['home-frost', -1, 1], ['music', 0, 1], ['timer', 1, 1]];
scene('wall', {
  from: 10, to: 11, bg: C.cream, ink: C.ink, enter: 'zoom',
  hero: [{ at: 10, x: 960, y: 540, w: 460 * 1.95, h: 244 * 1.95, r: 70, dur: 30, ease: 'settle' }],
  cam: [{ at: 10, zoom: 1.12, rot: -5, dur: 0 }, { at: [10, 1], zoom: 0.86, rot: -8, dur: 88, ease: 'power2.inOut' }, { at: 11, zoom: 1, rot: 0, dur: 26, ease: 'settle' }],
  css: `.card{position:absolute;background:#050506;overflow:hidden}`,
  html: wall.map(([n, i, j]) => { const z = H.size(n, 1.95); return `<div class="card" style="left:${960 + i * 1010 - z.w / 2}px;top:${540 + j * 530 - z.h / 2}px;width:${z.w}px;height:${z.h}px;border-radius:70px"><div class="a" style="left:50%;top:50%">${H.ui(n, 1.95, { id: 'wall-' + n })}</div></div>`; }).join(''),
  inside: H.ui('home', 1.95),
  build(tl, $, $$) { tl.from($('#ui-home'), { opacity: 0, scale: 1.4, duration: 0.3, ease: 'pop' }, 0.03); $$('.card').forEach((e, i) => tl.from(e, { scale: 0.5, opacity: 0, duration: 0.42, ease: 'pop' }, 0.12 + [0, 1, 2, 3, 4, 5, 6, 7][i] * F(5))); },
  cues: wall.map(([, i], n) => [0.16 + n * F(5), n % 2 ? 'tick' : 'pop', { pan: i * 0.6, gain: -2 }]),
});
const line = ['duckling', 'octo', 'puff', 'dot', 'acorn', 'pip', 'sprout', 'bitbit', 'disk'];
scene('friends', {
  from: 11, to: 12, bg: C.amber, ink: C.ink, enter: 'push-up',
  hero: [{ at: 11, x: 960, y: 590, w: 1720, h: 150, r: 75, dur: 30, ease: 'pop' }],
  html: `<div class="a" style="left:0;top:0;width:1920px;height:590px;overflow:hidden">${line.map((b, i) => buddy(b, 240, `left:${960 + (i - 4) * 182 - 120}px;top:295px`)).join('')}</div>` + H.type('with', 'With company.', { y: 860, size: 270, color: C.ink, wdth: 100, wght: 900, fit: 1640, fitWdth: 118 }),
  build(tl, $, $$) { $$('.buddy').forEach((e, i) => tl.from(e, { y: 300, duration: 0.5, ease: 'jelly' }, 0.16 + i * F(3))); H.rise(tl, $('#with'), 0.5, { dur: 24, stagger: 1 }); H.stretch(tl, $('#with'), 0.5, { from: [45, 900], to: [116, 900], dur: 44 }); },
  draw(t, $, $$) { $$('.buddy').forEach((e, i) => { const s = t - 1.02 - i * 0.03, j = s > 0 && s < 0.36 ? Math.sin((s / 0.36) * Math.PI) : 0; e.style.translate = `0 ${-64 * j}px`; e.style.scale = `${1 - 0.06 * j} ${1 + 0.08 * j}` ; }); },
  cues: [...line.map((_, i) => [0.2 + i * F(3), 'pop', { pan: -0.8 + i * 0.2, gain: -4 }]), [1.04, 'whoosh', { len: 0.4, gain: -4 }], [1.4, 'thud', { gain: -5 }]],
});
scene('line', {
  from: 12, to: 13, bg: C.night, ink: C.cream, enter: 'open',
  hero: [{ at: 12, x: 960, y: 94, w: 363, h: 80, r: 40, dur: 26, ease: 'snap' }, { at: [12, 66], w: 520, h: 96, r: 48, dur: 14, ease: 'power2.out' }, { at: [12, 80], w: 363, h: 80, r: 40, dur: 26, ease: 'jelly' }],
  html: H.type('p1', 'One pill.', { y: 440, size: 330, color: C.cream, wdth: 100, wght: 900, fit: 1560, fitWdth: 128 }) + H.type('p2', 'Not nine windows.', { y: 730, size: 230, color: C.lav, wdth: 90, wght: 900, fit: 1600, fitWdth: 104 }),
  build(tl, $) { H.rise(tl, $('#p1'), 0.05, { dur: 26, stagger: 1.4 }); H.stretch(tl, $('#p1'), 0.05, { from: [40, 900], to: [126, 900], dur: 56 }); H.rise(tl, $('#p2'), 0.64, { dur: 24, stagger: 0.9 }); H.stretch(tl, $('#p2'), 0.64, { from: [40, 900], to: [102, 900], dur: 44 }); },
  cues: [[0.64, 'whoosh', { len: 0.4, gain: -5 }], [F(80), 'gulp']],
});
scene('name', {
  from: 13, to: 14, bg: C.peach, ink: C.ink, enter: 'open',
  hero: [{ at: 13, x: 960, y: 420, w: 760, h: 150, r: 75, dur: 34, ease: 'jelly' }],
  html: `<div class="a" style="left:0;top:0;width:1920px;height:420px;overflow:hidden">${buddy('pip', 300, 'left:810px;top:76px')}</div>` + H.type('name', 'Pipnotch', { y: 680, size: 330, color: C.ink, wdth: 105, wght: 900, fit: 1560, fitWdth: 122 }) + H.text('tag', 'A free notch for Windows.', { y: 915, size: 56, color: C.ink, wght: 600 }),
  build(tl, $) { tl.from($('.buddy'), { y: 330, duration: 0.6, ease: 'jelly' }, 0.22); H.rise(tl, $('#name'), 0.06, { dur: 28, stagger: 2 }); H.stretch(tl, $('#name'), 0.06, { from: [40, 900], to: [118, 900], dur: 54 }); tl.from($('#tag'), { y: 40, opacity: 0, duration: 0.5, ease: 'snap' }, 0.62); },
  draw(t, $) { const e = $('.buddy .c-eyes'); e.style.transformBox = 'fill-box'; e.style.transformOrigin = '50% 50%'; const b = (a) => (t > a && t < a + 0.14 ? 1 - Math.sin(((t - a) / 0.14) * Math.PI) : 1); e.style.scale = `1 ${Math.max(0.08, Math.min(b(1.05), b(1.62)))}`; },
  cues: [[0.3, 'pop'], [0.64, 'shimmer', { gain: -3 }]],
});
