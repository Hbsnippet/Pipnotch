// THE END: pull back from the macro pill to a calm morning. The two o's of "look" are eyes, and they look up at the pill.
// Beat 64: the pill drops, presses the sentence away and becomes the name. The last 1.5 s are completely still.
const hill = (id, c, d) => `<svg class="a hill" id="${id}" style="left:-400px;top:0;width:2720px;height:1500px" viewBox="-400 0 2720 1500"><path fill="${c}" d="${d}V1500H-400Z"/></svg>`;
const eye = (n) => `<span class="c eye" id="eye${n}"><svg viewBox="0 0 74 60"><ellipse cx="37" cy="30" rx="37" ry="30" fill="${C.ink}"/><g class="lid"><ellipse cx="37" cy="30" rx="26" ry="19.5" fill="${C.cream}"/><g class="iris"><ellipse cx="37" cy="30" rx="11" ry="12.5" fill="${C.ink}"/><circle cx="41" cy="25.5" r="3.6" fill="${C.cream}"/></g></g></svg></span>`;
// who stands where on the front hill: [name, x of the feet, y of the feet, size]
const CREW = [['stack', 122, 984, 178], ['shelly', 286, 1012, 152], ['bitbit', 440, 1022, 160], ['octo', 594, 1030, 164], ['duckling', 742, 1036, 156], ['fuzz', 888, 1040, 140], ['dot', 1034, 1040, 142], ['puff', 1182, 1036, 164], ['acorn', 1338, 1028, 164], ['moo', 1494, 1018, 166], ['sprout', 1652, 1006, 168], ['disk', 1806, 988, 172]];
scene('end', { at: B(60), to: B(69),
  css: `#base{inset:0;background:${C.peach}}.sun{border-radius:50%;background:${C.sun}}.eye{width:.74em;height:.6em;margin:0 .012em;vertical-align:baseline;position:relative;top:.035em}.eye svg{display:block;width:100%;height:100%;overflow:visible}#say .c{will-change:auto}#free{letter-spacing:-.02em}`,
  html: `<div class="a" id="base"></div><div class="a" id="world" style="inset:0;transform-origin:960px 540px">
    ${[1.75, 1.36, 1].map((k, i) => `<i class="a sun" style="left:${960 - 380 * k}px;top:${470 - 380 * k}px;width:${760 * k}px;height:${760 * k}px;opacity:${[.35, .55, 1][i]}"></i>`).join('')}
    <div class="type" id="say" style="left:960px;top:480px;font-size:232px;color:${C.ink};--wdth:132;--wght:860"><span class="w w1">${[...'Just'].map((c) => `<span class="c">${c}</span>`).join('')}</span> <span class="w w2"><span class="c">l</span>${eye(1)}${eye(2)}<span class="c">k</span></span> <span class="w w3">${[...'up.'].map((c) => `<span class="c">${c}</span>`).join('')}</span></div>
    ${hill('h1', C.coral, 'M-400 700C-100 590 250 560 620 650S1300 800 1700 690S2200 610 2320 640')}${hill('h2', C.rose, 'M-400 800C0 720 300 700 700 780S1400 880 1800 790S2200 740 2320 760')}${hill('h3', C.indigo, 'M-400 880C0 840 420 850 800 900S1500 930 1900 870S2200 850 2320 850')}${hill('h4', C.plum, 'M-400 935C0 945 400 985 960 990S1900 945 2320 925')}
    ${CREW.map(([n, x, y, z]) => H.buddy(n, z, `left:${x - z / 2}px;top:${y - z * .92}px`, 'c-' + n)).join('')}</div>
   ${H.type('free', 'A free notch for Windows.', { y: 686, size: 98, color: C.ink, wdth: 112, wght: 680 })}
   ${H.pill('p', H.rect(960, 411, 1180, 257), H.ui('pill', 10.73, 'mini') + H.buddy('pip', 236, 'left:54px;top:12px', 'big') + H.type('name', 'Pipnotch', { x: 778, y: 143, size: 196, wdth: 132, wght: 840 }))}`,
  build(tl, $, $$) {
    const p = $('#p'), ui = $('#mini'), lids = $$('.lid'), iris = $$('.iris'), sayC = $$('#say .c');
    // 60: pull back. Everything shrinks the way the last scene was already shrinking.
    tl.fromTo(p, H.rect(960, 411, 1180, 257), { ...H.rect(960, 44, 385, 84), duration: F(28), ease: 'whipOut' }, 0).fromTo(ui, { xPercent: -50, x: 0, scale: 10.73 }, { xPercent: -50, x: 0, scale: 3.5, duration: F(28), ease: 'whipOut' }, 0);
    tl.fromTo('#s-end #world', { scale: 1.7 }, { scale: 1, duration: F(40), ease: 'whipOut' }, 0);
    ['#h1', '#h2', '#h3', '#h4'].forEach((h, i) => tl.fromTo($(h), { y: 620 - i * 40 }, { y: 0, duration: F(34 + i * 5), ease: 'settle' }, F(i * 2)));
    tl.fromTo($$('.sun'), { y: 1250 }, { y: 0, duration: F(56), ease: 'snap', stagger: F(2) }, F(4));
    // 60.5: "Just look up." comes in word by word, stretching open. The eyes open last, look around, then up at the pill on 62.
    tl.fromTo($$('.w1 .c'), { yPercent: 160, opacity: 0 }, { yPercent: 0, opacity: 1, duration: F(18), ease: 'pop', stagger: F(1.5) }, B(.5));
    tl.fromTo($$('.w2 .c'), { scale: 0, opacity: 0 }, { scale: 1, opacity: 1, duration: F(20), ease: 'pop', stagger: F(2) }, B(1));
    tl.fromTo($$('.w3 .c'), { yPercent: 420, opacity: 0 }, { yPercent: 0, opacity: 1, duration: F(20), ease: 'pop', stagger: F(2) }, B(1.5));
    gsap.set(lids, { transformOrigin: '50% 50%' }); tl.fromTo(lids, { scaleY: .04 }, { scaleY: 1, duration: F(8), ease: 'pop' }, B(1.25)).to(iris, { x: 9, duration: F(6), ease: 'snap' }, B(1.75)).to(lids, { scaleY: .06, duration: F(4), ease: 'power2.in' }, B(2) - F(4)).to(iris, { x: 0, y: -8.5, duration: F(2) }, B(2) - F(1)).to(lids, { scaleY: 1, duration: F(7), ease: 'pop' }, B(2));
    // the word "up" jumps on the look, and the pill answers with a small hop and Pip's blink
    tl.to($$('.w3 .c'), { y: -46, duration: F(7), ease: 'power2.out', stagger: F(1) }, B(2)).to($$('.w3 .c'), { y: 0, duration: F(12), ease: 'jelly', stagger: F(1) }, B(2) + F(8));
    tl.to(p, { ...H.rect(960, 40, 440, 96), duration: F(16), ease: 'jelly' }, B(2.5)); tl.to(ui, { scale: 4, duration: F(16), ease: 'jelly' }, B(2.5));
    const me = $('#mini .c-eyes'); me.removeAttribute('style'); // the frozen app styles would win over gsap
    gsap.set(me, { transformOrigin: '50% 50%' }); tl.to(me, { scaleY: .1, duration: F(4) }, B(3)).to(me, { scaleY: 1, duration: F(6) }, B(3) + F(5));
    // 64: breath in (goes up a little), then the pill falls through the sentence and opens into the name
    tl.to(p, { ...H.rect(960, 14, 400, 78), duration: F(12), ease: 'power2.inOut' }, B(4) - F(22)); tl.to(iris, { y: -11, duration: F(10), ease: 'power2.out' }, B(4) - F(20));
    tl.to(p, { ...H.rect(960, 372, 1010, 250, 125), duration: F(10), ease: 'power3.in' }, B(4) - F(10)); tl.to(ui, { opacity: 0, duration: F(3) }, B(4) - F(10));
    tl.to(p, { ...H.rect(960, 330, 1330, 268, 134), duration: F(26), ease: 'pop' }, B(4));
    sayC.forEach((c, i) => { const k = (i - 5) / 5; tl.to(c, { y: 900, x: k * 420, scaleY: 1.5, duration: F(17), ease: 'power2.in' }, B(4) - F(4) + Math.abs(k) * F(3)); }); // pressed away, straight down behind the hills
    tl.fromTo($('#big'), { y: 260 }, { y: 0, duration: F(22), ease: 'pop' }, B(4) + F(1)); const be = $('#big .c-eyes'); gsap.set(be, { transformOrigin: '50% 50%' }); tl.to(be, { scaleY: .1, duration: F(4) }, B(5)).to(be, { scaleY: 1, duration: F(6) }, B(5) + F(5));
    tl.fromTo($('#name'), { '--wdth': 25, opacity: 0 }, { '--wdth': 132, opacity: 1, duration: F(22), ease: 'pop' }, B(4)); tl.set($('#name'), { opacity: 0 }, 0);
    tl.fromTo($('#free'), { '--wdth': 60, y: -140, opacity: 0 }, { '--wdth': 112, y: 0, opacity: 1, duration: F(20), ease: 'pop' }, B(4) + F(8)); // one piece, straight out from under the pill
    // the landing pushes the hills down: room for the last line
    [150, 120, 70, 24].forEach((d, i) => tl.to($('#h' + (i + 1)), { y: d, duration: F(30 + i * 4), ease: 'pop' }, B(4) + F(i)));
    // the whole crew jumps out from behind the hill, from the middle outwards
    CREW.forEach(([n, x], i) => { const d = B(4) + F(3) + Math.abs(x - 960) / 960 * F(18), e = $('#c-' + n); tl.fromTo(e, { y: 330 }, { y: -70, duration: F(11), ease: 'power2.out' }, d).to(e, { y: 0, duration: F(9), ease: 'power2.in' }, d + F(11)); const b = e.querySelector('.c-body'); gsap.set(b, { transformOrigin: '50% 100%' }); tl.to(b, { scaleY: .86, scaleX: 1.1, duration: F(4), ease: 'power2.out' }, d + F(20)).to(b, { scaleY: 1, scaleX: 1, duration: F(12), ease: 'jelly' }, d + F(24)); });
  },
  cues: [[0, 'whoosh', { gain: .8 }], [B(1), 'pop'], [B(1.5), 'flick'], [B(2), 'blink'], [B(4), 'boom'], [B(4) + F(4), 'stretch'], [B(4) + F(14), 'pop', { pan: -.4 }], [B(4) + F(20), 'pop', { pan: .4 }], [B(5), 'blink', { gain: .6 }], [B(5) + F(6), 'shimmer', { gain: .7 }]],
});
