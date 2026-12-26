// MONTAGE: one idea per beat, no breathing room. Timer races down, cards are dealt, three looks slam in, then a close-up of the companions and the whole gang on the pill.
// Frames inside the scene (beat 52 = 0): beats are 0 28 56 84 112 140 168 196 224.
const T = (n) => n / 60, at = (t, a, b, e) => H.at(t, T(a), T(b), e), lerp = H.lerp;
const FLIP = [C.amber, C.coral, C.blue, C.mint, C.rose, C.lav, C.amber, C.peach]; // a hard colour change on every beat
const P0 = H.rect(960, 70, 504, 110), COUNT = H.rect(960, 70, 779, 110), K = 3, CLIP = H.rect(960, 70, 530 * K, 244 * K, 36 * K), HOME = H.rect(960, 70, 460 * K, 244 * K, 36 * K), MACRO = (k) => H.rect(960, 539.5 - 128.5 * k, 1180 * k, 257 * k);
const LOOKS = ['home', 'home-frost', 'home-champagne'], SLAM = [112, 126, 140], STEP = [1790, 1700, 1700];
const DEAL = [49, 56, 63], CLICK = 84, LINE = 44; // cards on 16ths, the click on beat 55, the words with the panel
const GANG = ['duckling', 'puff', 'octo', 'bitbit', 'acorn', 'dot', 'sprout', 'disk', 'moo', 'shelly', 'stack', 'fuzz'];
// The close-up: six companions, one per 16th, Pip last. WIDE = pill size for the line-up, NEAR = pill size in the close-up,
// OFF = how far the companion sits left of the pill's middle (at size 1), UP = when the others start to jump up.
const REEL = ['duckling', 'octo', 'dot', 'disk', 'stack', 'pip'], ROLL = [150, 161, 168, 175, 182, 189], WIDE = 1.5, NEAR = 2.05, OFF = 343, UP = 190;
const mix = (a, b, k) => ({ left: lerp(a.left, b.left, k), top: lerp(a.top, b.top, k), width: lerp(a.width, b.width, k), height: lerp(a.height, b.height, k), borderRadius: lerp(a.borderRadius, b.borderRadius, k) });
const put = (e, r) => { for (const k in r) e.style[k] = r[k] + 'px'; };
scene('montage', { at: B(52), to: B(60),
  css: `#base{inset:0}#num{left:27.4px;top:215px;width:1920px;text-align:center;font:800 548px/600px Doto;color:${C.ink};font-variant-numeric:tabular-nums;white-space:pre}#num i{display:inline-block;font-style:normal;transform:translateY(-54.8px)}
   .card3{transform-origin:0 0}.card3>*{position:absolute!important;transform-origin:0 0}
   .strip{position:absolute;left:0;top:0;width:34px}.strip svg{position:absolute;left:4.4px;width:22px;height:22px;overflow:visible}.pad{position:absolute;inset:0}`,
  // The timer: one dot of this font is 54.8 px here. The colon is lifted one dot (it hangs low in the font) and the line moves half a dot right (each digit has an empty column after it).
  html: `<div class="a" id="base"></div><div class="a" id="w" style="inset:0"><div class="a" id="num"><span>25</span><i>:</i><span>00</span></div>${H.type('focus', 'Focus.', { y: 912, size: 210, color: C.ink, wdth: 151 })}</div>
   ${H.type('hist', 'Clipboard history.', { y: 938, size: 164, color: C.ink, wdth: 116 })}${H.type('make', 'Make it yours.', { y: 938, size: 170, color: C.ink, wdth: 125 })}
   <div class="a" id="gang" style="inset:0">${GANG.map((b) => H.buddy(b, 200, 'left:0px;top:180px')).join('')}</div>
   <div class="a" id="row" style="inset:0">${H.pill('p', P0, H.ui('counting', 4.583, 'u-count') + H.ui('clip', K, 'u-clip'))}<div class="a pad" id="cards"></div>${LOOKS.map((l, i) => H.pill('look' + i, HOME, H.ui(l, K, 'u-' + l))).join('')}</div>
   ${H.pill('m', MACRO(WIDE), H.ui('pill', 10.73 * WIDE, 'u-pill'))}${H.cursor('cur', 92)}`,
  build(tl, $, $$) {
    // The three real clipboard cards, lifted out of the panel so they can fly in from outside it.
    this.cards = $$('#u-clip article').slice(0, 3).map((a) => { const r = H.mid(a), c = document.createElement('div'); c.className = 'a card3'; c.style.cssText = `left:${r.x - r.w / 2}px;top:${r.y - r.h / 2}px;width:${r.w}px;height:${r.h}px`; const n = a.cloneNode(true); n.style.transform = `scale(${K})`; const cs = getComputedStyle(a); for (const q of ['fontFamily', 'fontSize', 'fontWeight', 'letterSpacing', 'lineHeight', 'color']) c.style[q] = cs[q]; c.append(n); $('#cards').append(c); return { c, x: r.x, y: r.y, w: r.w, h: r.h }; }); $('#u-clip .shelf').style.visibility = 'hidden'; $$('#u-clip article').forEach((a) => a.style.display = 'none');
    // The companion slot in the real pill becomes a reel.
    const wrap = $('#u-pill .companion-wrap'); wrap.innerHTML = ''; wrap.style.cssText += ';position:relative;overflow:hidden;display:block'; const st = document.createElement('div'); st.className = 'strip'; st.dataset.mb = 1; st.innerHTML = REEL.map((b, i) => H.buddy(b, 22).replace(/^<i[^>]*>|<\/i>$/g, '').replace('<svg', `<svg style="top:${i * 24 + 1}px"`)).join(''); wrap.append(st); this.strip = st;
    this.ct = $('#u-count .count-time'); this.nd = $$('#num span');
    this.gang = $$('#gang .buddy'); this.body = this.gang.map((b) => b.querySelector('.c-body'));
    // The line-up: the same air between all of them, whatever their width.
    const bw = this.body.map((b) => H.mid(b)), gap = (1660 - bw.reduce((a, b) => a + b.w, 0)) / 11; let bx = 130; this.gang.forEach((g, i) => { g.style.left = bx + bw[i].w / 2 - bw[i].x + 'px'; bx += bw[i].w + gap; });
    this.pip = st.lastChild.querySelector('.c-body'); for (const b of [...this.body, this.pip]) b.style.cssText += ';transform-box:fill-box;transform-origin:50% 100%';
    this.eyes = st.lastChild.querySelector('.c-eyes'); this.eyes.style.cssText += ';transform-box:fill-box;transform-origin:50% 50%';
  },
  draw(t, $, $$) {
    const f = t * 60; $('#base').style.background = FLIP[Math.min(7, Math.floor(f / 28 + 1e-4))];
    // 52-53.5: the timer. It whips in with the world, then runs out in under half a second.
    const sec = Math.round(1500 * (1 - at(t, 13, 36, 'power2.inOut'))), mm = String(Math.floor(sec / 60)).padStart(2, '0'), ss = String(sec % 60).padStart(2, '0'); this.nd[0].textContent = mm; this.nd[1].textContent = ss; this.ct.textContent = mm + ':' + ss;
    const open = at(t, 38, 70, 'pop'); $('#w').style.display = f < 58 ? '' : 'none'; $('#w').style.transform = `translateX(${1167 * (1 - at(t, 0, 20, 'whipOut'))}px)`;
    // The pill: empty for the seam, then the real countdown pill, then it bursts into the clipboard page and shoves the digits off the screen.
    const p = $('#p'), r = mix(mix(P0, COUNT, at(t, 7, 41, 'pop')), CLIP, open); put(p, r); const bottom = r.top + r.height, push = Math.max(0, bottom - 300) * 1.9; $('#num').style.transform = `translateY(${push}px)`; const fc = $('#focus'), fk = at(t, 8, 26, 'snap');
    fc.style.setProperty('--wdth', lerp(25, 151, fk)); fc.style.opacity = f < 8 ? 0 : 1; fc.style.transform = `translate(-50%,-50%) translateY(${push * .9 + (1 - fk) * 60}px) scaleY(${lerp(1.7, 1, fk)})`;
    $('#u-count').style.display = f < 8 || f > 40 ? 'none' : ''; $('#u-count').style.opacity = at(t, 8, 12) * (1 - at(t, 37, 39)); $('#u-clip').style.display = f < 39 ? 'none' : ''; $('#u-clip').style.opacity = at(t, 39, 44);
    // 53.75, 54, 54.25: three cards dealt from the right. 55: one click. "Clipboard history." comes in with the panel and leaves with it.
    const press = f < CLICK ? at(t, CLICK - 3, CLICK, 'power2.in') : 1 - at(t, CLICK, CLICK + 24, 'jelly');
    this.cards.forEach(({ c, x, y }, i) => { const hit = DEAL[i], k = at(t, hit - 9, hit, 'power1.in'), s = at(t, hit, hit + 22, 'jelly'); c.style.display = f < hit - 9 ? 'none' : ''; const fx = 2320 - x, fy = [820, 700, 800][i] - y, land = f < hit ? 1.32 - .32 * k : 1 + (1 - s) * -.07; c.style.transformOrigin = '50% 50%';
      c.style.transform = `translate(${fx * (1 - k)}px,${fy * (1 - k) - Math.sin(k * Math.PI) * 170}px) rotate(${(1 - k) * [250, -230, 210][i] + (f < hit ? 0 : (1 - s) * [-5, 4, -4][i])}deg) scale(${land * (i ? 1 : 1 - .07 * press)})`; });
    const cur = $('#cur'), ck = at(t, 66, 80, 'power3.out'), gone = at(t, 97, 106, 'power2.in'), tx = this.cards[0].x + 60, ty = this.cards[0].y + 40; cur.style.display = f < 66 || f > 106 ? 'none' : ''; cur.style.transform = `translate(${lerp(1500, tx, ck) - gone * 300}px,${lerp(1200, ty, ck) + gone * 1000}px) scale(${1 - .16 * press})`;
    const cp = $('#hist'), cpk = at(t, LINE, LINE + 14, 'snap'), cpo = at(t, SLAM[0] - 7, SLAM[0], 'power2.in'); cp.style.display = f < LINE || f >= SLAM[0] ? 'none' : ''; cp.style.setProperty('--wdth', lerp(25, 116, cpk)); cp.style.transform = `translate(-50%,-50%) translateX(${-1950 * cpo}px) scaleY(${lerp(1.8, 1, cpk)})`;
    // The camera for the last part: close on the companion, back to the line-up, then the pull into the end scene.
    const mac = at(t, 147, 165, 'settle'), pull = at(t, 189, 201, 'power3.inOut'), k = lerp(NEAR, WIDE, pull) - (WIDE - 1) * at(t, 214, 224, 'whipIn'), side = OFF * NEAR * (1 - pull), shot = MACRO(k); shot.left += side; const now = f < 165 ? mix(HOME, shot, mac) : shot;
    // 56, 56.5, 57: the three looks knock each other out to the left.
    let x = 0; SLAM.forEach((s, i) => x += STEP[i] * at(t, s - 6, s + 4, 'power4.out')); $('#cards').style.display = p.style.display = f > SLAM[0] + 6 ? 'none' : ''; $('#cards').style.transform = p.style.transform = `translateX(${-x}px)`;
    LOOKS.forEach((l, i) => { const e = $('#look' + i), px = STEP.slice(0, i + 1).reduce((a, b) => a + b, 0) - x; e.style.display = f < SLAM[i] - 6 || Math.abs(px) > 1705 || (i === 2 && f >= 151) ? 'none' : ''; e.style.transform = `translateX(${px}px)`; if (i === 2) { put(e, now); $('#u-' + l).style.opacity = 1 - at(t, 147, 150); } });
    const mk = $('#make'); mk.style.display = f < 112 || f > 219 ? 'none' : ''; $$('#make .w').forEach((w, i) => { const q = at(t, 112 + i * 3.5, 130 + i * 3.5, 'pop'); w.style.transform = `translate(${(1 - q) * 260}px,${at(t, 208 + i * 1.5, 216 + i, 'power2.in') * 330}px) scaleX(${.55 + .45 * q})`; w.style.opacity = f < 112 + i * 3.5 ? 0 : 1; });
    // 57.4-58.75: the companion slot fills the frame and swaps on every 16th; Pip is the last. Then the camera pulls back and all the others jump up behind the pill.
    let roll = 0; ROLL.forEach((s, i) => { if (i) roll += i === 5 ? at(t, s - 2, s + 14, 'pop') : at(t, s - 2, s + 4, 'snap'); }); this.strip.style.transform = `translateY(${-roll * 24}px)`;
    const m = $('#m'), bq = H.clamp((f - 189) / 20), bump = f < 189 ? 0 : Math.sin(bq * Math.PI * 3) * (1 - bq) ** 2 * 14; m.style.display = f < 148 ? 'none' : ''; put(m, { ...now, top: now.top + bump }); $('#u-pill').style.transform = `translateX(-50%) scale(${10.73 * k})`; $('#u-pill').style.opacity = at(t, 148, 151);
    const gg = $('#gang'); gg.style.display = f < UP || f > 222 ? 'none' : ''; gg.style.transformOrigin = '960px 539.5px'; gg.style.transform = `translateX(${side}px) scale(${k / WIDE})`;
    this.gang.forEach((g, i) => { const s = UP + i * .5, u = at(t, s, s + 24, 'pop'), d = at(t, 212 + (i % 4) * .7, 219 + (i % 4) * .7, 'power2.in'), h = Math.sin(H.clamp((f - 202 - (i % 3)) / 11) * Math.PI) * [40, 62, 50][i % 3]; g.style.transform = `translateY(${(1 - u) * 230 + d * 250 - h}px)`; g.style.visibility = f < s ? 'hidden' : 'visible'; const q = h / 62; this.body[i].style.transform = `scale(${1 - .05 * q},${1 + .08 * q})`; });
    const land = 1 - at(t, 189, 209, 'jelly'); this.pip.style.transform = f >= 189 ? `scale(${1 + .16 * land},${1 - .2 * land})` : ''; this.eyes.style.transform = `scaleY(${1 - .88 * Math.sin(H.clamp((f - 204) / 7) * Math.PI)})`;
  },
  cues: [[T(8), 'stretch'], [T(14), 'clock'], [T(38), 'pop'], ...DEAL.map((f, i) => [T(f), 'paper', { pan: -.4 + i * .4 }]), [T(CLICK), 'click', { pan: -.3 }], ...SLAM.map((f) => [T(f), 'thud']), ...ROLL.slice(1, 5).map((f, i) => [T(f), 'tick', { gain: .85 + i * .05 }]), [T(189), 'pop', { gain: 1.2 }], [T(196), 'boom', { gain: .6 }], [T(204), 'blink'], [T(219), 'whoosh']],
});
