// Store art in the world of the app icon: a sunset with wavy hills, the black notch, Pip and friends.
// Makes: trailer thumbnail, 16:9 banner (no words on it), 9:16 poster, 1:1 box art. Usage: node art.js [name]
const { chromium } = require('playwright'), fs = require('fs'); const D = require('path').resolve(__dirname, '../out/media'), SRC = require('path').resolve(__dirname, '../../src');
const C = { sky: '#ffd2a0', sun: '#ffe3b5', far: '#fba98f', rose: '#e0708a', indigo: '#5a4590', plum: '#2b2540', ink: '#2b2540', cream: '#fcf5ea', amber: '#ffc94a' };
const sizes = JSON.parse(fs.readFileSync(D + '/sizes.json'));
const ui = (n, s, cx, y) => { const [w, h] = sizes[n]; return `<img class="a ui" src="cut/t_${n}.png" style="left:${cx - w * s / 2}px;top:${y}px;width:${w * s}px;height:${h * s}px">`; };
// A companion standing with its feet at (x, y). z puts it behind (0) or in front of (3) the notch.
const co = (id, size, x, y, o = {}) => `<i class="a co" data-c="${id}" style="left:${x - size / 2}px;top:${y - size * .93}px;width:${size}px;height:${size}px;z-index:${o.z ?? 3};transform:rotate(${o.r || 0}deg) scaleX(${o.flip ? -1 : 1})"></i>`;
const sun = (x, y, r) => [1.75, 1.36, 1].map((k, i) => `<i class="a" style="left:${x - r * k}px;top:${y - r * k}px;width:${2 * r * k}px;height:${2 * r * k}px;border-radius:50%;background:${C.sun};opacity:${[.28, .45, 1][i]}"></i>`).join('');
// Hills: [colour, height at the left edge, then a curve]. All in the picture's own pixels.
const hills = (W, H, list) => `<svg class="a" style="left:0;top:0;width:${W}px;height:${H}px" viewBox="0 0 ${W} ${H}">${list.map(([c, a, b, d, e]) => `<path fill="${c}" d="M0 ${a}C${W * .18} ${b} ${W * .34} ${b} ${W * .5} ${d}S${W * .84} ${e} ${W} ${e - (d - b) * .5}V${H}H0Z"/>`).join('')}</svg>`;
// The little notch from the app icon, hanging from the top edge.
const topNotch = (cx, w) => { const h = w * .315; return `<svg class="a" style="left:${cx - w / 2}px;top:-3px;width:${w}px;height:${h}px" viewBox="0 0 250 78"><path d="M0 0H250V40Q250 78 212 78H38Q0 78 0 40Z" fill="#050505"/><g fill="${C.amber}"><rect x="81" y="14" width="9" height="20" rx="4.5"/><rect x="97" y="8" width="9" height="32" rx="4.5"/><rect x="113" y="16" width="9" height="16" rx="4.5"/></g><circle cx="169" cy="24" r="11" fill="${C.cream}"/><circle cx="165" cy="23" r="2" fill="${C.ink}"/><circle cx="173" cy="23" r="2" fill="${C.ink}"/></svg>`; };
const title = (t, y, size, W) => `<h1 class="a" style="left:0;width:${W}px;top:${y}px;font-size:${size}px">${t}</h1>`;
const arts = {
  'trailer-thumbnail': [1920, 1080, 1, sun(960, 600, 330) + hills(1920, 1080, [[C.far, 640, 560, 640, 700], [C.rose, 760, 690, 770, 820], [C.indigo, 900, 850, 900, 940], [C.plum, 990, 950, 985, 1010]])
    + title('Meet Pipnotch', 70, 208, 1920) + ui('pill-hero', 11.4, 960, 560)
    + co('duckling', 200, 470, 578) + co('octo', 205, 700, 578) + co('acorn', 205, 1190, 578, { flip: 1 }) + co('sprout', 205, 1420, 578)
    + co('stack', 230, 190, 1020) + co('shelly', 200, 440, 1036) + co('moo', 215, 1480, 1040) + co('disk', 220, 1740, 1026)],
  'banner-16x9': [1920, 1080, 2, sun(960, 470, 400) + hills(1920, 1080, [[C.far, 560, 470, 560, 640], [C.rose, 690, 610, 700, 760], [C.indigo, 850, 790, 850, 890], [C.plum, 960, 915, 955, 985]])
    + ui('home', 2.62, 960, 250) + co('pip', 250, 960, 270) + co('duckling', 150, 560, 267) + co('puff', 160, 735, 267, { flip: 1 }) + co('dot', 140, 1185, 267) + co('octo', 165, 1365, 267)
    + co('stack', 215, 140, 960) + co('shelly', 185, 318, 1012, { flip: 1 }) + co('bitbit', 190, 520, 1030) + co('fuzz', 165, 730, 1040) + co('acorn', 190, 1190, 1044) + co('moo', 190, 1400, 1044) + co('sprout', 200, 1606, 1024) + co('disk', 205, 1800, 985)],
  'poster-9x16': [720, 1080, 2, sun(360, 540, 215) + hills(720, 1080, [[C.far, 560, 500, 560, 610], [C.rose, 660, 610, 670, 715], [C.indigo, 790, 750, 795, 830], [C.plum, 900, 865, 900, 930]])
    + topNotch(360, 330) + title('Pipnotch', 148, 146, 720) + co('pip', 440, 360, 776) + co('duckling', 158, 112, 812) + co('octo', 164, 606, 822) + co('sprout', 140, 236, 900) + co('acorn', 146, 480, 910)],
  'box-1x1': [1080, 1080, 2, sun(540, 610, 290) + hills(1080, 1080, [[C.far, 600, 530, 600, 660], [C.rose, 720, 660, 730, 780], [C.indigo, 860, 810, 860, 900], [C.plum, 965, 930, 965, 990]])
    + topNotch(540, 440) + title('Pipnotch', 172, 196, 1080) + co('pip', 560, 540, 960) + co('duckling', 215, 170, 965) + co('octo', 225, 905, 975)],
};
const page = ([W, H, , body]) => `<!doctype html><meta charset=utf8><base href="file://${D}/"><script src="file://${SRC}/companions.js"></script><style>
 @font-face{font-family:Inter;src:url(file://${SRC}/fonts/inter.woff2);font-weight:100 900}*{box-sizing:border-box}body{margin:0;width:${W}px;height:${H}px;overflow:hidden;position:relative;background:${C.sky};font-family:Inter}
 .a{position:absolute;display:block}h1{margin:0;text-align:center;line-height:1;font-weight:850;letter-spacing:-.055em;color:${C.ink}}.co svg{width:100%;height:100%;display:block}
 .ui{z-index:2;filter:drop-shadow(0 26px 30px rgba(43,37,64,.42)) drop-shadow(0 3px 6px rgba(43,37,64,.3))}</style>${body}<script>document.querySelectorAll('.co').forEach(e=>{e.innerHTML=COMPANIONS.find(x=>x.id===e.dataset.c).svg})</script>`;
(async () => { const b = await chromium.launch({ args: ['--allow-file-access-from-files'] }), want = process.argv[2]; fs.mkdirSync(D + '/out', { recursive: true });
  await Promise.all(Object.entries(arts).filter(([n]) => !want || n.includes(want)).map(async ([n, a]) => { const f = `${D}/_${n}.html`; fs.writeFileSync(f, page(a)); const p = await b.newPage({ viewport: { width: a[0], height: a[1] }, deviceScaleFactor: a[2] });
    await p.goto('file://' + f); await p.evaluate(() => document.fonts.ready); await p.waitForTimeout(400); await p.screenshot({ path: `${D}/out/pipnotch-${n}.png` }); fs.unlinkSync(f); console.log(n, a[0] * a[2] + 'x' + a[1] * a[2]); })); await b.close(); })();
