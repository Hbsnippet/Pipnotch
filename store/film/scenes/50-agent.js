// AGENT: the quiet scene. An AI is typing code at full speed; it stops dead in the middle of a line. The notch wakes up and asks.
// The click on Allow (frame 196) sends the button's colour down to the code: it becomes the tick of "42 passed". One beat of quiet, then (beat 44 = frame 224) that tick floods the world.
const P0 = H.rect(960, 70, 504, 110), S = 2.9, CARD = H.rect(960, 70, 480 * S, 128 * S, 36 * S);
const STOP = 56, OPEN = 84, CLICK = 196, LAND = 203, FLOOD = 224, BTN = { x: 960 + (474 - 300) * S, y: 70 + 95 * S, w: 96 * S, h: 34 * S };
const ROW = 76, INK = ['#b9addf', '#e0708a', '#fba98f', '#8fd6bd', '#ffc94a', '#6d5f97'], LIT = 40; // LIT = the line it stops in
const BIG = 96, CH = BIG * .602, L = { x: 660, y1: 520, y2: 664, tx: BIG * .966 }, DOT = { x: L.x + CH / 2, y: L.y2, d: 88 }; // the big result: where its two lines stand
const SAY = { 23: ['›', 'Reading login.js'], 26: ['›', 'Found the bug'], 30: ['›', 'Editing login.js'], 34: ['✓', 'Login fixed'], 37: ['›', 'Checking the tests'], 40: ['$', 'npm test'], 41: ['✓', '42 passed'], 44: ['›', 'Editing cart.js'], 48: ['✓', 'Done'] };
// One line of made-up code: small pills in the film's colours, some of them real words.
const line = (r, col) => { const q = H.rand(r * 31 + col * 977 + 5); for (let i = 0; i < 4; i++) q(); const s = !col && SAY[r]; if (s) return `<b class="say" style="color:${s[0] === '✓' ? C.mint : s[0] === '$' ? C.amber : C.coral}">${s[0]}</b><span class="say">${s[1]}</span>`;
  if (!s && q() < .1) return ''; const n = 1 + Math.floor(q() * (col ? 3.4 : 4)), pad = Math.floor(q() * 3.4) * 58; return `<i style="width:${pad}px;opacity:0"></i>` + Array.from({ length: n }, () => `<i style="width:${Math.round(54 + q() * q() * 350)}px;background:${INK[Math.floor(q() * INK.length)]}"></i>`).join(''); };
scene('agent', { at: B(36), to: B(44.5),
  css: `#bg{inset:0;background:${C.night}}#code{inset:0;transform-origin:50% 50%}.row{position:absolute;height:${ROW}px;display:flex;align-items:center;gap:16px;white-space:pre}.row i{display:block;height:30px;border-radius:15px;flex:none}
    .say{font:700 44px/1 monospace;color:${C.cream}}#caret{width:26px;height:50px;background:${C.amber};left:0;top:0;border-radius:4px}
    #head .w{letter-spacing:calc(.02em - var(--wdth) * .00036em);font-variation-settings:'opsz' 144,'wdth' var(--wdth),'wght' var(--wght)}.flood{position:absolute;background:${C.lav}}#p{z-index:4}#cur{z-index:5}#fl svg{position:absolute;left:50%;top:50%;width:56px;height:56px;margin:-28px}
    .big{position:absolute;left:0;top:-${BIG / 2}px;height:${BIG}px;font:700 ${BIG}px/${BIG}px monospace;color:${C.cream};white-space:pre;transform-origin:0 50%;z-index:1}.big b{color:${C.amber}}.big span{position:absolute;left:${L.tx}px;top:0}`,
  html: `<div class="a" id="bg"></div><div class="a" id="code">${[0, 1].map((c) => Array.from({ length: 74 }, (_, r) => `<div class="row" data-c="${c}" data-r="${r}" style="left:${c ? 1130 : 110}px;top:0">${line(r, c)}</div>`).join('')).join('')}<i class="a" id="caret"></i></div>
    ${H.type('head', 'Your AI is waiting.', { y: 680, size: 168, wdth: 90, wght: 880 })}
    <div class="big" id="l1"><b>$</b><span></span></div><div class="big" id="l2" style="transform:translate(${L.x}px,${L.y2}px)"><span></span></div>${H.pill('p', P0, H.ui('pill', 504 / 110, 'idle') + H.ui('approval', S, 'card'))}${H.cursor()}<div class="flood" id="fl"><svg viewBox="0 0 56 56"><path d="M10 30L23 43L47 15" fill="none" stroke="${C.ink}" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/></svg></div>`,
  build(tl, $, $$) {
    const p = $('#p'), eyes = $('#idle .c-eyes'), body = $('#idle .c-body'), words = $$('#head .w'), last = words[3];
    for (const e of [eyes, body]) for (const k of ['transform', 'translate', 'scale', 'transform-box', 'transform-origin']) e.style.removeProperty(k); // the frozen screen's own CSS transform would hide gsap's
    gsap.set(['#idle', '#card'].map($), { xPercent: -50, x: 0, scale: (i) => [504 / 110, S][i] }); gsap.set($('#head'), { xPercent: -50, yPercent: -50, x: 0, y: 0 });
    // We are inside the dark: the code rushes towards us, the notch drops in, Pip asleep.
    tl.fromTo($('#code'), { scale: .66 }, { scale: 1, duration: F(22), ease: 'whipOut' }, 0).fromTo($('#bg'), { backgroundColor: C.night }, { backgroundColor: C.plum, duration: F(18) }, 0)
      .fromTo(p, { ...P0, top: -150 }, { ...P0, duration: F(20), ease: 'settle' }, F(6)).set(eyes, { scaleY: .1, transformOrigin: '50% 50%' }, 0).set(body, { transformOrigin: '50% 100%' }, 0);
    // Dead stop. Pip's eyes open, one look down at the code, one blink.
    tl.to(eyes, { scaleY: 1, duration: F(3), ease: 'power2.out' }, F(STOP + 5)).to(p, { ...H.rect(960, 73, 520, 104), duration: F(3) }, F(STOP + 4)).to(p, { ...P0, duration: F(12), ease: 'pop' }, F(STOP + 7))
      .to(eyes, { y: 2.6, x: -1, duration: F(4), ease: 'power2.inOut' }, F(STOP + 11)).to(eyes, { scaleY: .1, duration: F(2) }, F(STOP + 20)).to(eyes, { scaleY: 1, x: 0, y: 0, duration: F(3) }, F(STOP + 22));
    // It opens the real question.
    tl.to(p, { ...H.rect(960, 64, 460, 124), duration: F(5), ease: 'power2.inOut' }, F(OPEN - 5)).to($('#idle'), { opacity: 0, duration: F(3) }, F(OPEN - 1)).fromTo($('#card'), { opacity: 0 }, { opacity: 1, duration: F(3) }, F(OPEN + 6)).to(p, { ...CARD, duration: F(26), ease: 'settle' }, F(OPEN));
    tl.fromTo(['.ask-head', '.ask-line', '.ask-buttons'].map($), { y: -34 }, { y: 0, duration: F(20), ease: 'snap', stagger: F(3) }, F(OPEN + 2)).fromTo([$('.deny'), $('.ask-link'), $('.always'), $('.allow')], { scale: 0 }, { scale: 1, duration: F(16), ease: 'pop', stagger: F(2) }, F(OPEN + 8));
    // The words. "waiting" is stretched long, and then nothing moves but the caret.
    words.slice(0, 3).forEach((w, i) => tl.fromTo(w, { opacity: 0, filter: 'blur(14px)' }, { opacity: 1, filter: 'blur(0px)', duration: F(7), ease: 'power2.out' }, F(86 + i * 3)));
    tl.fromTo(last, { opacity: 0 }, { opacity: 1, duration: F(4) }, F(94)).fromTo(last, { '--wdth': 25 }, { '--wdth': 151, duration: F(16), ease: 'snap' }, F(94));
    tl.to($('#bg'), { backgroundColor: C.night, duration: F(60), ease: 'sine.inOut' }, F(104));
    // The walk to Allow, a breath, the click.
    const cur = $('#cur'), al = $('.allow'); tl.fromTo(cur, { x: 1990, y: 860 }, { x: BTN.x + 6, y: BTN.y - 2, duration: F(52), ease: 'power2.inOut' }, F(116)).to(al, { scale: 1.05, duration: F(8), ease: 'power2.out' }, F(162)).to(cur, { scale: .82, transformOrigin: '15% 10%', duration: F(3) }, F(CLICK - 3)).to(al, { scale: .92, duration: F(3) }, F(CLICK - 3));
    // Answered: the question goes back into the notch, card and words together, in five frames.
    tl.set(al, { opacity: 0 }, F(CLICK)).to($('#card'), { opacity: 0, duration: F(2) }, F(CLICK)).to(p, { ...P0, duration: F(9), ease: 'power3.out' }, F(CLICK)).to($('#head'), { y: -550, scale: .08, duration: F(5), ease: 'power2.in' }, F(CLICK)).set($('#head'), { opacity: 0 }, F(CLICK + 5))
      .to(cur, { scale: 1, duration: F(1) }, F(CLICK)).to(cur, { x: 2010, y: 560, duration: F(6), ease: 'power2.in' }, F(CLICK + 1));
  },
  draw(t, $, $$) { const f = t * 60, go = Math.max(0, f - FLOOD), N = LIT + .82 - 17.2 * (1 - H.clamp(f / STOP)) + (go ? 1 + .16 * go ** 1.9 : 0), hush = 1 - H.at(f, CLICK, CLICK + 4);
    // Code: every line types itself while it slides up. After the stop only the unfinished line stays lit; after the click even the dim rest is gone; with the flood it all races on.
    for (const e of $$('.row')) { const r = +e.dataset.r, c = +e.dataset.c, n = c ? N * 1.12 - 2 : N, k = H.clamp(n - r), y = 972 - ROW * (n - r); if (k <= 0 || y < -520) { e.style.display = 'none'; continue; } e.style.display = 'flex'; e.style.transform = `translateY(${y - ROW / 2}px)`;
      const say = e.querySelector('span.say'); if (say) { const full = say.dataset.t ||= say.textContent, m = Math.floor((full.length + 2) * k) - 2; say.textContent = full.slice(0, Math.max(0, m)); } else e.style.clipPath = `inset(0 ${(1 - k) * 100}% 0 0)`;
      const lit = !c && r === LIT, off = H.at(f, STOP + 12 + y / 90, STOP + 17 + y / 90), band = y > 540 && y < 800 ? 0 : .13; e.style.opacity = go ? (!c && (r === LIT || r === LIT + 1) || y > 430 && y < 750 ? 0 : 1) : lit ? +(f < CLICK) : H.lerp(1, band, off) * hush; }
    const cy = 972 - ROW * (N - LIT), typed = $(`.row[data-c="0"][data-r="${LIT}"] span.say`).textContent.length, blink = f < STOP || Math.floor((f - STOP) / 14) % 2 === 0; const ca = $('#caret'); ca.style.opacity = f > STOP - 4 && blink && f < CLICK ? 1 : 0; ca.style.transform = `translate(${110 + 26.5 + 16 + typed * 26.49 + 6}px,${cy - 25}px)`;
    // The answer reaches the code: the waiting line comes to the middle, twice as big, and finishes its word. Then the second line.
    const m = H.at(f, CLICK + 1, LAND + 1, 'power2.inOut'), l1 = $('#l1'), l2 = $('#l2'); l1.style.opacity = f >= CLICK ? 1 : 0; l1.style.transform = `translate(${H.lerp(110, L.x, m)}px,${H.lerp(972 - ROW * .82, L.y1, m)}px) scale(${H.lerp(44 / BIG, 1, m)})`;
    $('#l1 span').textContent = 'npm test'.slice(0, 6 + Math.floor(H.clamp(f - CLICK - 2, 0, 4) / 2)); l2.style.opacity = f >= LAND ? 1 : 0; $('#l2 span').textContent = '42 passed'.slice(0, Math.floor(H.clamp((f - LAND + 1) * 5, 0, 9)));
    // The button's colour: shrinks to a drop, drops onto the second line as its tick, waits, and on the beat fills the frame (now behind the notch).
    const e = $('#fl'), c = H.at(f, CLICK, CLICK + 4, 'power2.out'), q = H.at(f, CLICK, LAND, 'power2.inOut'), hit = f >= LAND ? 1 + .22 * (1 - H.at(f, LAND, LAND + 8, 'power2.out')) : 1, g = H.at(f, FLOOD, FLOOD + 12) ** 1.45;
    const w = H.lerp(H.lerp(BTN.w * .92, DOT.d, c) * hit, 3300, g), h = H.lerp(H.lerp(BTN.h * .92, DOT.d, c) * hit, 3300, g), x = H.lerp(BTN.x, DOT.x, q), y = H.lerp(BTN.y, DOT.y, q) + 60 * Math.sin(Math.PI * q);
    Object.assign(e.style, { display: f >= CLICK ? 'block' : 'none', zIndex: go ? 3 : 6, left: x - w / 2 + 'px', top: y - h / 2 + 'px', width: w + 'px', height: h + 'px', borderRadius: h / 2 + 'px' }); $('#fl svg').style.opacity = f >= LAND ? 1 - H.at(f, FLOOD, FLOOD + 2) : 0;
  },
  cues: [[0, 'whoosh', { gain: .6 }], [F(4), 'type', { dur: F(52) }], [F(STOP), 'stop'], [F(STOP + 5), 'blink'], [F(STOP + 20), 'blink', { gain: .5 }], [F(OPEN), 'stretch', { gain: .6 }], [F(112), 'tick'], [F(140), 'tick'], [F(168), 'tick'], [F(CLICK), 'click', { pan: .3 }], [F(LAND), 'tick', { gain: .7 }], [F(FLOOD), 'whoosh']],
});
