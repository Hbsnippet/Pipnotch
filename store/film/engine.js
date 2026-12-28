// The film's engine (runs in the page). The whole picture is a pure function of time: __seek(seconds) draws any moment,
// in any order. That is what lets the renderer take many samples inside one frame (= real motion blur).
gsap.registerPlugin(CustomEase, MorphSVGPlugin, DrawSVGPlugin, MotionPathPlugin); gsap.ticker.sleep && gsap.ticker.lagSmoothing(0);
const FPS = 60, FPB = 28, BEAT = FPB / FPS, B = (n) => n * BEAT, F = (n) => n / FPS; // 128.57 BPM: one beat = exactly 28 frames
const C = { plum: '#2b2540', night: '#191527', indigo: '#5a4590', violet: '#8b6fd0', rose: '#e0708a', coral: '#fba98f', peach: '#ffd2a0', sun: '#ffe3b5', amber: '#ffc94a', cream: '#fcf5ea', ink: '#2b2540', black: '#050506',
  lav: '#b9addf', sage: '#9fb79a', blue: '#a6b8cf', olive: '#b4ad6c', taupe: '#b3a295', mint: '#8fd6bd' };
// Eases. "pop" = one small overshoot, "snap" = very fast start and a long soft landing, "whipIn"/"whipOut" = the two halves of one move (cut between them).
const spring = (z, w) => (p) => p >= 1 ? 1 : 1 - Math.exp(-z * w * p) * (Math.cos(w * Math.sqrt(1 - z * z) * p) + (z / Math.sqrt(1 - z * z)) * Math.sin(w * Math.sqrt(1 - z * z) * p));
gsap.registerEase('pop', spring(.62, 11)); gsap.registerEase('jelly', spring(.42, 13)); gsap.registerEase('settle', spring(.82, 9));
gsap.registerEase('snap', (p) => p >= 1 ? 1 : 1 - Math.pow(2, -11 * p)); gsap.registerEase('whipIn', (p) => p ** 4); gsap.registerEase('whipOut', (p) => 1 - (1 - p) ** 4);
let uid = 0;
const H = {
  clamp: (x, a = 0, b = 1) => Math.max(a, Math.min(b, x)), lerp: (a, b, k) => a + (b - a) * k,
  at: (t, a, b, ease = 'none') => gsap.parseEase(ease)(H.clamp((t - a) / (b - a))), // progress 0..1 between two times
  rand: (seed) => { let s = seed * 48271 % 2147483647 || 1; return () => (s = (s * 48271) % 2147483647) / 2147483647; },
  // A box given by its CENTRE x and TOP y (how a notch hangs): use in gsap tweens or as css.
  rect: (x, y, w, h, r = Math.min(h / 2, w / 2)) => ({ left: x - w / 2, top: y, width: w, height: h, borderRadius: r }),
  css: (o) => Object.entries(o).map(([k, v]) => `${k.replace(/[A-Z]/g, (m) => '-' + m.toLowerCase())}:${typeof v === 'number' && !/opacity|z-?index|scale|weight/i.test(k) ? v + 'px' : v}`).join(';'),
  // The black pill. rect = H.rect(...). Put H.ui(...) or anything else inside.
  pill: (id, rect, inner = '', cls = '') => `<div class="pill ${cls}" id="${id}" style="${H.css(rect)}">${inner}</div>`,
  // A REAL app screen (frozen by freeze.js), 600 px wide box, content centred, hanging from the pill's top centre. s = scale. App size -> film size: w*s.
  ui: (name, s = 1, id = 'ui-' + name) => { const k = name + '_' + ++uid; return `<div class="ui" id="${id}" data-s="${s}" style="transform:translateX(-50%) scale(${s})">${UI[name].split(name + '-').join(k + '-')}</div>`; },
  size: (name, s = 1) => ({ w: SIZES[name].w * s, h: SIZES[name].h * s, r: SIZES[name].r * s }),
  // A companion (real app art). Parts to move: .c-body, .c-eyes
  buddy: (id, size, style = '', dom = '') => { const k = 'g' + ++uid; return `<i class="buddy" ${dom ? `id="${dom}"` : ''} data-c="${id}" style="width:${size}px;height:${size}px;${style}">${COMPANIONS.find((c) => c.id === id).svg.replace(/g-([a-z]+)/g, k + '-$1')}</i>`; },
  BUDDIES: ['pip', 'duckling', 'puff', 'octo', 'bitbit', 'acorn', 'dot', 'sprout', 'disk', 'moo', 'shelly', 'stack', 'fuzz'],
  // Headline, one line. Every letter is a span .c inside a word span .w. wdth 25..151, wght 100..1000.
  type: (id, text, o = {}) => `<div class="type" id="${id}" style="left:${o.x ?? 960}px;top:${o.y ?? 540}px;font-size:${o.size ?? 150}px;color:${o.color ?? C.cream};--wdth:${o.wdth ?? 130};--wght:${o.wght ?? 820};${o.css || ''}">${text.split(' ').map((w) => `<span class="w">${[...w].map((c) => `<span class="c">${c}</span>`).join('')}</span>`).join(' ')}</div>`,
  cursor: (id = 'cur', size = 74) => `<svg class="cursor" id="${id}" style="width:${size}px;height:${size}px" viewBox="0 0 24 24"><path d="M4 2v17l4.6-4.3 2.9 6.6 3-1.3-2.9-6.5H18z" fill="#111" stroke="#fff" stroke-width="1.5" stroke-linejoin="round"/></svg>`,
  // Centre of an element on the stage (1920x1080), read while everything is laid out.
  mid: (el) => { const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width, h: r.height }; },
};
const SCENES = [], cues = [];
// scene(id, { at, to, css, html, build(tl, $, $$), draw(t, $, $$), cues }) : times are film seconds; inside build/draw, 0 = the scene's own start.
const scene = (id, def) => SCENES.push({ id, ...def });
window.__boot = async () => {
  await Promise.all([['Flex', 800], ['Inter', 500], ['Inter', 700], ['Doto', 800]].map(([f, w]) => document.fonts.load(`${w} 40px ${f}`))); await document.fonts.ready; SCENES.sort((a, b) => a.at - b.at);
  const stage = document.querySelector('#stage');
  for (const s of SCENES) { const st = document.createElement('style'); st.textContent = `#s-${s.id}{${''}}\n` + (s.css || '').replace(/(^|})\s*([^@}{][^{}]*)\{/g, (m, a, sel) => a + '\n' + sel.split(',').map((x) => `#s-${s.id} ${x.trim()}`).join(',') + '{'); document.head.append(st);
    const el = s.el = document.createElement('section'); el.className = 'scene'; el.id = 's-' + s.id; el.innerHTML = s.html; stage.append(el); }
  await Promise.all([...document.images].map((i) => i.decode().catch(() => {}))); await new Promise((r) => setTimeout(r, 50));
  for (const s of SCENES) { const $ = (q) => s.el.querySelector(q), $$ = (q) => [...s.el.querySelectorAll(q)]; s.$ = $; s.$$ = $$; s.tl = gsap.timeline({ paused: true }); s.build && s.build(s.tl, $, $$); s.tl.set({}, {}, s.to - s.at); s.tl.progress(1, true).progress(0, true); s.el.style.display = 'none'; for (const c of s.cues || []) cues.push({ scene: s.id, t: +(s.at + c[0]).toFixed(4), name: c[1], ...(c[2] || {}) }); }
  window.CUES = cues.sort((a, b) => a.t - b.t); window.DURATION = Math.max(...SCENES.map((s) => s.to)); __seek(0); return { duration: DURATION, scenes: SCENES.map((s) => [s.id, s.at, s.to]) };
};
window.__seek = (t) => { for (const s of SCENES) { const on = t >= s.at - 1e-6 && t < s.to - 1e-6; if (on !== s.on) { s.el.style.display = on ? '' : 'none'; s.on = on; } if (on) { const k = Math.max(0, t - s.at); s.tl.totalTime(k, true); s.draw && s.draw(k, s.$, s.$$); } } };
// Biggest movement (px) of anything on screen between two moments: tells the renderer how many blur samples a frame needs.
const boxes = () => { const o = []; for (const s of SCENES) if (s.on) for (const e of s.el.querySelectorAll('*')) { if (e.closest('.ui') && !e.classList.contains('ui') && !e.dataset.mb) continue; if (e.closest('svg') && e.localName !== 'svg' && !e.dataset.mb) continue; const r = e.getBoundingClientRect(); if (r.width && r.height && r.right > -200 && r.left < 2120 && r.bottom > -200 && r.top < 1280) o.push([e, r.left, r.top, r.right, r.bottom]); } return o; };
window.__speed = (a, b) => { __seek(a); const m = new Map(boxes().map((x) => [x[0], x])); __seek(b); let d = 0; for (const [e, l, t, r, bt] of boxes()) { const p = m.get(e); if (!p) continue; if (parseFloat(getComputedStyle(e).opacity) < .03) continue; d = Math.max(d, Math.hypot(l - p[1], t - p[2]), Math.hypot(r - p[3], bt - p[4])); } return d; };
