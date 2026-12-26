// PHONE: a phone swings in, one tap, and the photos fly out of it into the pill. Then "No cable.": the phone spins past and wipes the words on.
// All times here are frames (T) so every catch can sit exactly on the beat grid: scene start = beat 44.5, so beats are at 14, 42, 70, 98, 126, 154, 182.
const T = (n) => n / 60, S = 2.6, PIN = 5; // S = size of the real Phone page on screen, PIN = photos in the first batch
const CATCH = [70, 84, 98, 105, 112], LAST = 182, FLY = 13;
const PH = [['rose', 'IMG_2041.jpg', '3.2 MB'], ['mint', 'IMG_2042.jpg', '2.8 MB'], ['lavender', 'IMG_2043.jpg', '3.6 MB'], ['rose', 'IMG_2044.jpg', '2.1 MB'], ['mint', 'IMG_2045.jpg', '3.0 MB']];
const PW = 440, PHH = 920, TH = 46; // the phone: width, height, thickness
const P0 = H.rect(960, 70, 504, 110), OPEN = H.rect(960, 70, 460 * S, 196 * S, 36 * S);
const side = Array.from({ length: 24 }, (_, i) => `<i class="lay" style="transform:translateZ(${(-TH / 2 + i * TH / 23).toFixed(2)}px)${i === 0 || i === 23 ? ';background:#fba98f' : ''}"></i>`).join('');
// The screen copies the real page people see on their phone (src-tauri/src/phone.html).
const screen = `<div class="scr"><h1>Send to PC</h1><p>Files go to Downloads › Pipnotch. Text is copied to the PC clipboard.</p>
 <div class="card"><div class="pick"><svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor"><path d="M11 16V7.8l-3.6 3.6L6 10l6-6 6 6-1.4 1.4L13 7.8V16zM5 20v-2h14v2z"/></svg>Choose photos or files</div></div>
 <div class="card list">${PH.slice().reverse().map(([, n], i) => `<div class="it" data-k="${PIN - 1 - i}"><div class="rw"><span>${n}</span><b>waiting</b></div><div class="bar"><i></i></div></div>`).join('')}</div>
 <div class="card"><div class="lb">Or send text / a link</div><div class="ta">Type or paste here</div></div></div>`;
const hill = (id, c, d) => `<svg class="a" id="${id}" style="left:-1300px;top:0;width:4600px;height:1300px" viewBox="-1300 0 4600 1300"><path fill="${c}" d="${d}"/></svg>`;
const photo = (id, n) => `<div class="a print" id="${id}"><i style="background-image:url(assets/${n}.${n === 'cover' ? 'png' : 'jpg'})"></i></div>`;
// Where the phone is at any moment: centre x/y, turn (degrees) and size.
const lerp = H.lerp, at = (t, a, b, e) => H.at(t, T(a), T(b), e);
const kick = (t, f, len = 26) => { const k = (t - T(f)) / T(len); return k <= 0 || k >= 1 ? 0 : Math.sin(k * Math.PI * 2.5) * (1 - k) ** 2.2; }; // a hit that rings out and is exactly 0 again at the end
const phone = (t) => { const e = at(t, -2, 58, 'pop'), k = at(t, 127, 154, 'power2.inOut'), crouch = at(t, 118, 126, 'power2.out') * (1 - at(t, 126, 130, 'power2.in'));
  let shake = 0; for (const c of CATCH.concat(LAST)) shake += kick(t, c - FLY); const tap = kick(t, 35, 16), land = kick(t, 154, 34);
  return { x: lerp(lerp(1960, 1558, e), 785, k), y: lerp(lerp(1440, 872, e), 648, k) - Math.sin(k * Math.PI) * 120 + shake * 20 + crouch * 34 + tap * 8 + land * 26, rx: lerp(lerp(34, 9, e), 3, k) + shake * 5 - tap * 4, ry: lerp(lerp(-118, -27, e), -342, k), rz: lerp(lerp(38, 8, e), -3, k) - shake * 1.5, s: lerp(1, .8, k), sx: 1 + crouch * .04 - land * .035, sy: 1 - crouch * .07 + land * .06 }; };
scene('phone', { at: B(44.5), to: B(52),
  css: `#base{inset:0;background:${C.lav}}
   #say{transform:translate(0,-50%)}.w{font-variation-settings:'opsz' 144,'wdth' var(--wdth),'wght' var(--wght)}#say .w{transform-origin:0 80%}
   #persp{inset:0;perspective:1900px;perspective-origin:50% 45%}#ph{left:0;top:0;width:${PW}px;height:${PHH}px;transform-style:preserve-3d}
   .lay{position:absolute;inset:0;border-radius:66px;background:#dd8a75}#front{inset:0;border-radius:66px;background:#fba98f;transform:translateZ(${TH / 2 + .6}px);backface-visibility:hidden}
   #glass{left:11px;top:11px;right:11px;bottom:11px;border-radius:56px;background:#0b0b0d;overflow:hidden}#dot{left:50%;top:26px;width:18px;height:18px;margin-left:-9px;border-radius:50%;background:#26262b}
   #back{inset:0;border-radius:66px;background:#fba98f;transform:rotateY(180deg) translateZ(${TH / 2 + .6}px);backface-visibility:hidden}#cam{left:44px;top:44px;width:128px;height:236px;border-radius:64px;background:#f08d78}#cam i{position:absolute;left:19px;width:90px;height:90px;border-radius:50%;background:#2b2540;border:12px solid #fcd9cb}
   .scr{position:absolute;left:0;top:44px;width:390px;padding:22px 18px;transform:scale(1.0718);transform-origin:0 0;color:#fff;font:16px/1.4 Inter}.scr h1{font-size:24px;margin:0 0 4px;font-weight:700;letter-spacing:-.01em}.scr p{color:#9a9aa0;font-size:14px;margin:0 0 18px}
   .card{background:#17171a;border-radius:18px;padding:16px;margin-bottom:14px;position:relative}.pick{display:flex;align-items:center;justify-content:center;gap:10px;height:64px;border-radius:14px;background:#30d158;color:#000;font-weight:700;font-size:17px}
   .list{padding:6px 16px;overflow:hidden}.it{padding:11px 0;border-top:1px solid #242428;font-size:14.5px}.it:first-child{border-top:0}.rw{display:flex;justify-content:space-between}.rw b{font-weight:500;color:#9a9aa0}.bar{height:4px;background:#2c2c30;border-radius:2px;margin-top:6px;overflow:hidden}.bar i{display:block;height:100%;width:0;background:#30d158}
   .lb{color:#9a9aa0;font-size:13px;margin-bottom:8px}.ta{height:90px;border-radius:12px;background:#0b0b0d;color:#6d6d74;padding:12px}
   #tap{left:0;top:0;width:86px;height:86px;border-radius:50%;background:#fff;opacity:0}
   .print{left:0;top:0;width:330px;height:236px;background:#fff;border-radius:20px;padding:13px;box-shadow:0 26px 34px rgba(43,37,64,.28);opacity:0}.print i{display:block;width:100%;height:100%;border-radius:10px;background-size:cover;background-position:60% 50%}`,
  html: `<div class="a" id="base"></div><div class="a" id="w1" style="inset:0">
    <i class="a" id="sun" style="left:120px;top:210px;width:860px;height:860px;border-radius:50%;background:#c9c0e8"></i>
    ${hill('h1', '#a594d6', 'M-1300 930C-700 820 -300 960 200 930S1000 800 1500 860S2500 1000 3300 860V1300H-1300Z')}${hill('h2', '#8b78c4', 'M-1300 1010C-800 1060 -200 950 400 1010S1300 1080 1800 990S2700 960 3300 1040V1300H-1300Z')}</div>
   <div class="pill" id="p" style="${H.css(P0)}">${H.ui('phone-empty', S, 'u1')}${H.ui('phone', S, 'u2')}</div>
   <div class="a" id="w2" style="inset:0">${H.type('say', 'Phone to PC.', { x: 100, y: 470, size: 162, color: C.ink, wdth: 25 })}${H.type('no', 'No', { x: 572, y: 648, size: 214, color: C.ink, wdth: 125, css: 'transform:translate(-100%,-50%);' })}${H.type('cable', 'cable.', { x: 1000, y: 648, size: 214, color: C.ink, wdth: 118, css: 'transform:translate(0,-50%);' })}
    <div class="a" id="persp"><div class="a" id="ph">${side}<div class="a" id="back"><div class="a" id="cam"><i style="top:20px"></i><i style="top:126px"></i></div></div><div class="a" id="front"><div class="a" id="glass">${screen}<i class="a" id="dot"></i></div></div></div></div>
    <i class="a" id="tap"></i></div>
   <div class="a" id="fly" style="inset:0">${PH.map(([n], i) => photo('f' + i, n)).join('')}${photo('f5', 'cover')}</div>`,
  build(tl, $, $$) {
    // The real Phone page with our own rows: newest on top, exactly like the app does it.
    const list = $('#u2 .ph-list'), first = list.querySelector('.ph-item'), pitch = first.offsetHeight + 4; this.pitch = pitch; const mk = first.cloneNode(true); list.style.overflow = 'visible'; $('#u2 .ph-tray').style.overflow = 'hidden'; list.innerHTML = '';
    PH.forEach(([, n, mb]) => { const r = mk.cloneNode(true); r.querySelector('.pi-name').textContent = n; r.querySelector('.pi-sub').textContent = mb + ' · Downloads › Pipnotch'; r.style.cssText += ';position:absolute;left:8px;top:8px'; r.dataset.mb = 1; list.append(r); });
    const ic = H.mid(list.querySelector('.pi-ic')), pr = H.mid($('#p')); this.slot = { x: ic.x, y: ic.y }; // where the top row's icon sits when the page is open (the page always hangs from the same point)
    const p = $('#p');
    // The pill opens on beat 46 and pushes the words down; the last catch shuts it and it swallows the words again.
    tl.fromTo(p, { ...P0 }, { ...OPEN, duration: T(44), ease: 'pop', immediateRender: false }, T(42)).fromTo(p, { ...OPEN }, { ...P0, duration: T(40), ease: 'settle', immediateRender: false }, T(124));
    tl.fromTo('#s-phone #sun', { y: 872 }, { y: 0, duration: T(44), ease: 'settle' }, 0).fromTo($('#h1'), { y: 262 }, { y: 0, duration: T(42), ease: 'settle' }, 0).fromTo($('#h2'), { y: 300 }, { y: 0, duration: T(44), ease: 'settle' }, T(2)); // all start just under the edge, so frame 1 already moves
    // Words: each one stretches out like rubber on a 16th.
    const w = $$('#say .w'); [14, 21, 28].forEach((f, i) => tl.fromTo(w[i], { '--wdth': 25, scaleY: .4, y: 90, opacity: 0 }, { '--wdth': 118, scaleY: 1, y: 0, duration: T(18), ease: 'snap' }, T(f - 3)).fromTo(w[i], { opacity: 0 }, { opacity: 1, duration: T(2), ease: 'none' }, T(f - 3)));
    tl.fromTo($('#say'), { y: 0 }, { y: 352, duration: T(30), ease: 'settle', immediateRender: false }, T(43));
    tl.fromTo($('#say'), { y: 352, x: 0, scale: 1 }, { y: -345, x: 800, scale: .08, duration: T(11), ease: 'power2.in', immediateRender: false }, T(119)).set($('#say'), { opacity: 0 }, T(130));
    tl.fromTo([$('#w1'), $('#w2')], { x: 0 }, { x: -700, duration: T(12), ease: 'whipIn' }, T(198));
    gsap.set($('#say'), { transformOrigin: '0% 50%' });
  },
  draw(t, $, $$) {
    const p = phone(t), el = $('#ph'); el.style.transform = `translate3d(${p.x - PW / 2}px,${p.y - PHH / 2}px,0) rotateZ(${p.rz}deg) rotateX(${p.rx}deg) rotateY(${p.ry}deg) scale3d(${p.s * p.sx},${p.s * p.sy},${p.s})`;
    // Every catch: the pill gulps (squash up, stretch wide, ring out).
    let g = 0; CATCH.concat(LAST).forEach((c, i) => g += kick(t, c, i === 5 ? 21 : 24) * (i === 5 ? 2.6 : 1)); const pl = $('#p'); pl.style.transformOrigin = '50% 0'; pl.style.transform = `translateY(${-g * 10}px) scale(${1 + g * .03},${1 - g * .05})`;
    const n = CATCH.filter((c) => t >= T(c)).length; $('#u1').style.display = n || t < T(43) ? 'none' : ''; $('#u2').style.display = n && t < T(131) ? '' : 'none';
    // The page's content leaves before the pill is small again, so P0 is empty at the cut.
    const inn = at(t, 43, 50), outn = at(t, 125, 131); $('#u1').style.opacity = inn; $('#u2').style.opacity = 1 - outn;
    $$('#u2 .ph-item').forEach((r, j) => { const on = t >= T(CATCH[j]); let y = 0; for (let k = j + 1; k < PIN; k++) y += at(t, CATCH[k] - 1, CATCH[k] + 9, 'snap'); const inx = at(t, CATCH[j], CATCH[j] + 9, 'snap'); r.style.visibility = on ? 'inherit' : 'hidden'; r.style.transform = `translateY(${y * this.pitch}px)`; r.style.clipPath = `inset(0 ${(1 - inx) * 86}% 0 0 round 11px)`; r.querySelector('.pi-ic').style.transform = `scale(${1 + (1 - at(t, CATCH[j], CATCH[j] + 16, 'pop')) * .45})`; });
    // The phone's own list: waiting -> % -> Sent, in step with the photos leaving.
    const lh = at(t, 41, 50, 'snap'); const li = $('.list'); li.style.maxHeight = lh * 300 + 'px'; li.style.opacity = lh ? 1 : 0; li.style.marginBottom = lh * 14 + 'px'; li.style.paddingTop = li.style.paddingBottom = lh * 6 + 'px';
    $$('.it').forEach((r) => { const k = +r.dataset.k, go = CATCH[k] - FLY, from = k ? CATCH[k - 1] - FLY : 44, q = at(t, from, go), b = r.querySelector('b'); b.textContent = q >= 1 ? '✓ Sent' : q > 0 ? Math.round(q * 100) + '%' : 'waiting'; b.style.color = q >= 1 ? '#30d158' : ''; r.querySelector('.bar i').style.width = q * 100 + '%'; r.querySelector('.bar').style.opacity = q >= 1 ? 0 : 1; });
    const pk = $('.pick'); pk.style.transform = `scale(${1 - .06 * Math.max(0, Math.sin(H.clamp((t - T(33)) / T(9)) * Math.PI))})`;
    // One tap on the green button (a round finger mark), right before the beat.
    const tp = $('#tap'), pr = pk.getBoundingClientRect(), st = this.el.getBoundingClientRect(), tk = at(t, 29, 35, 'power2.in'), to = at(t, 37, 44, 'power2.out'); tp.style.opacity = t < T(29) || t > T(44) ? 0 : .85 * (1 - to); tp.style.transform = `translate(${(pr.left + pr.width * .5) / (st.width / 1920) - 43}px,${(pr.top + pr.height * .5) / (st.height / 1080) - 43}px) scale(${1.9 - .9 * tk + .7 * to})`;
    // Photos: out of the screen, a quick curve, into the row they become.
    CATCH.concat(LAST).forEach((c, i) => { const f = $('#f' + i), k = (t - T(c - FLY)) / T(FLY); if (k < 0 || k >= 1) { f.style.opacity = 0; return; } const q = phone(T(c - FLY)), a = { x: q.x - 20, y: q.y - 90 * q.s }, z = i < 5 ? this.slot : { x: 960, y: 128 }, m = i < 5 ? { x: 1330, y: [60, 40, 70, 30, 60][i] } : { x: 690, y: 250 }, e = k ** 1.15, u = 1 - e;
      const x = u * u * a.x + 2 * u * e * m.x + e * e * z.x, y = u * u * a.y + 2 * u * e * m.y + e * e * z.y, s = i < 5 ? (.34 + 1.05 * Math.sin(Math.min(1, e * 1.18) * Math.PI * .86) ** .8) * (1 - .42 * e ** 6) : .34 + .95 * Math.sin(e * Math.PI) ** .7; f.style.opacity = 1; f.style.transform = `translate(${x - 165}px,${y - 118}px) rotate(${[26, -30, 22, -24, 28, -20][i] * (1 - e * 1.25) + p.rz * u}deg) scale(${Math.max(.18, s)})`; });
    // "No cable.": the phone sweeps left and every letter it has passed is there.
    const wipe = (els, dir) => els.forEach((c) => { c._x ??= (() => { const r = c.getBoundingClientRect(); return (r.left + r.width / 2 - st.left) / (st.width / 1920) - (gsap.getProperty('#s-phone #w2', 'x') || 0); })(); });
    const cs = $$('#cable .c'), ns = $$('#no .c'); wipe(cs); wipe(ns);
    const show = (c, f) => { const k = at(t, f, f + 12, 'pop'); c.style.opacity = t >= T(f) ? 1 : 0; c.style.transform = `translateX(${(1 - k) * -70}px) scale(${.55 + .45 * k},${1.25 - .25 * k})`; };
    if (!this.when) { this.when = cs.map((c) => { for (let f = 126; f < 160; f += .5) if (phone(T(f)).x + 120 < c._x) return f; return 156; }); }
    cs.forEach((c, i) => show(c, this.when[i])); ns.forEach((c, i) => { const f = 152 + (1 - i) * 3, k = at(t, f, f + 14, 'pop'); c.style.opacity = t >= T(f) ? 1 : 0; c.style.transform = `translateX(${(1 - k) * 150}px) scale(${.5 + .5 * k},${1.2 - .2 * k})`; });
  },
  cues: [[T(1), 'whoosh', { pan: .5 }], [T(14), 'thud', { pan: .4 }], [T(35), 'click', { pan: .5 }], [T(42), 'pop'], ...CATCH.flatMap((c, i) => [[T(c - FLY), 'flick', { pan: .5 }], [T(c), 'gulp', { pan: 0, gain: i > 2 ? .8 : 1 }]]), [T(126), 'whoosh', { pan: .2 }], [T(154), 'thud', { pan: -.2 }], [T(LAST - FLY), 'flick', { pan: -.2 }], [T(LAST), 'gulp', { gain: 1.2 }], [T(205), 'whip']],
});
