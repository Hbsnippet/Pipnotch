// Freezes REAL app screens (src/index.html + sample data) into plain HTML pieces with every style written inline.
// The film can then zoom into them (always sharp) and move single parts (album art, one button, one row).
// Usage: node freeze.js [name...]  ->  ../out/film/ui/<name>.html + sizes.json
const { chromium } = require('playwright'), fs = require('fs'), path = require('path');
const A = path.resolve(__dirname, '../media/assets'), O = path.resolve(__dirname, '../out/film/ui'), SRC = path.resolve(__dirname, '../../src');
const cover = 'data:image/png;base64,' + fs.readFileSync(A + '/cover.png').toString('base64');
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
// name, demo state, theme
const L = [['home', 'home'], ['home-frost', 'home', 'frost'], ['home-champagne', 'home', 'champagne'], ['music', 'lyrics'], ['pill-lyric', 'pill-lyrics'], ['pill', 'idle'],
  ['pill-needs', 'agents-pill'], ['pill-claude', 'agents-pill-claude'], ['pill-codex', 'agents-pill-codex'], ['approval', 'approval'], ['agents', 'agents'], ['phone', 'phone'], ['phone-empty', 'phone-empty'], ['clip', 'clip'],
  ['tools', 'tools'], ['tools-staged', 'tools-staged-images'], ['tools-working', 'tools-working'], ['tools-done', 'tools-done'], ['timer', 'timer'], ['counting', 'counting'], ['usage', 'usage'], ['quick', 'quick']];

// Runs in the page: turns #notch into self-contained markup.
const freeze = (name) => {
  const ref = document.createElement('iframe'); ref.style.cssText = 'position:fixed;left:-9999px;width:600px;height:400px'; document.documentElement.append(ref); const RD = ref.contentDocument, cache = {};
  const def = (el) => { const ln = /^(button|input|textarea)$/.test(el.localName) ? 'div' : el.localName, k = el.namespaceURI + ln; if (!cache[k]) { const e = RD.createElementNS(el.namespaceURI, ln); let host = RD.body; if (el.namespaceURI.includes('svg') && el.localName !== 'svg') { host = RD.createElementNS(el.namespaceURI, 'svg'); RD.body.append(host); } host.append(e); const c = ref.contentWindow.getComputedStyle(e), o = {}; for (const p of c) o[p] = c.getPropertyValue(p); cache[k] = o; } return cache[k]; };
  const INH = new Set('color font-family font-size font-weight font-style font-variant-numeric font-feature-settings font-variation-settings letter-spacing line-height text-align text-transform white-space-collapse text-wrap-mode text-wrap-style word-break overflow-wrap visibility fill stroke stroke-width stroke-linecap stroke-linejoin stroke-dasharray stroke-dashoffset fill-opacity stroke-opacity fill-rule text-indent word-spacing text-shadow -webkit-font-smoothing direction list-style-type'.split(' '));
  const SKIP = /^(animation|transition|will-change|cursor|pointer-events|user-select|-webkit-user|-webkit-locale|-webkit-tap|perspective-origin|inline-size|block-size|min-inline|min-block|max-inline|max-block|margin-(inline|block)|padding-(inline|block)|border-(inline|block|start|end)|inset-(inline|block)|overscroll|scroll|touch|caret|outline|view-transition|contain|container|interactivity|app-region|-webkit-app|resize|tab-size|orphans|widows|text-size|quotes|appearance|zoom|unicode-bidi|hyphens|corner-|math-|speak|image-rendering|text-rendering|color-interpolation|shape-rendering|buffered)/;
  const css = (cs, el, parent, pseudo) => { const d = pseudo ? def(document.createElement('span')) : def(el), pc = parent && getComputedStyle(parent), out = []; const inline = cs.display === 'inline';
    for (const p of cs) { if (SKIP.test(p) || p.startsWith('--')) continue; const v = cs.getPropertyValue(p); if (inline && (p === 'width' || p === 'height')) continue;
      if (p === 'transform-origin' && cs.transform === 'none' && cs.scale === 'none') continue;
      if (INH.has(p)) { if (!pc || v !== pc.getPropertyValue(p) || (!pseudo && d[p] !== RD.defaultView.getComputedStyle(RD.body).getPropertyValue(p))) out.push(p + ':' + v); } else if (v !== d[p]) out.push(p + ':' + v); }
    return out.join(';').replace(/"/g, "'"); };
  const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;');
  const img = (s) => s.replace(/url\('?data:image\/png[^)]*\)/g, 'url(assets/cover.png)').replace(/url\('?[^)]*\/([\w-]+\.png)'?\)/g, 'url(assets/$1)');
  const pseudo = (el, w) => { const c = getComputedStyle(el, w); if (c.content === 'none' || c.content === 'normal' || c.display === 'none') return ''; const m = c.content.match(/^"(.*)"$/); return `<span data-p="${w.slice(2)}" style="${img(css(c, el, el, true))}">${m ? esc(m[1]) : ''}</span>`; };
  const n = document.querySelector('#notch');
  const walk = (el, parent) => { if (el.nodeType === 3) return esc(el.data); if (el.nodeType !== 1 || /^(script|style)$/.test(el.localName)) return ''; const cs = getComputedStyle(el); if (cs.display === 'none' || (el !== n && (cs.visibility === 'hidden' || (cs.opacity === '0' && el.children.length)))) return '';
    if (el.localName === 'br') return '<br>'; let tag = el.localName, st = img(css(cs, el, parent)) + (cs.textOverflow === 'ellipsis' && el.scrollWidth <= el.clientWidth ? ';text-overflow:clip;overflow:visible;white-space:nowrap' : ''), svg = el.namespaceURI.includes('svg'), at = '', body = '';
    for (const a of el.attributes) { if (/^(style|on|href|tabindex|aria|title|type|draggable|spellcheck|placeholder|value|maxlength|autocomplete|contenteditable|min|max|step|role)/.test(a.name) && !(svg && a.name === 'href')) continue; let v = a.value; if (a.name === 'id') v = name + '-' + v; if (svg) v = v.replace(/url\(#/g, `url(#${name}-`); at += ` ${a.name}="${v.replace(/"/g, '&quot;')}"`; }
    st = st.replace(/url\('?[^')]*#([\w-]+)'?\)/g, `url(#${name}-$1)`);
    if (tag === 'canvas') return `<img${at} src="${el.toDataURL()}" style="${st}">`;
    if (tag === 'img') { const s = el.src.startsWith('data:image/png') ? 'assets/cover.png' : 'assets/' + el.src.split('/').pop(); return `<img${at.replace(/ src="[^"]*"/, '')} src="${s}" style="${st}">`; }
    if (tag === 'input' || tag === 'textarea') { const t = el.value || el.placeholder || ''; return `<div${at} style="${st};display:flex;align-items:center;${el.value ? '' : 'color:' + getComputedStyle(el, '::placeholder').color};opacity:.55">${el.type === 'range' || el.type === 'checkbox' ? '' : esc(t)}</div>`; }
    if (tag === 'button') { tag = 'div'; if (!/flex|grid/.test(cs.display)) st += ';white-space:pre' + `;display:${cs.display.startsWith('inline') ? 'inline-flex' : 'flex'};align-items:center;justify-content:${cs.textAlign === 'center' ? 'center' : 'flex-start'}`; }
    if (!svg) body += pseudo(el, '::before'); for (const c of el.childNodes) body += walk(c, el); if (!svg) body += pseudo(el, '::after');
    return `<${tag}${at} style="${st}">${body}</${tag}>`; };
  const r = n.getBoundingClientRect(); let h = walk(n, null); ref.remove();
  return { h: h.replace(/^<(\w+)([^>]*?) style="/, `<$1$2 data-ui="${name}" style="position:relative;left:0;top:0;margin:0;`).replace(/position:(absolute|fixed);/, ''), w: parseFloat(getComputedStyle(n).getPropertyValue('--w')), hgt: r.height, r: parseFloat(getComputedStyle(n).getPropertyValue('--r')) };
};
(async () => {
  fs.mkdirSync(O, { recursive: true }); const b = await chromium.launch({ args: ['--allow-file-access-from-files'] }), want = process.argv.slice(2), sf = O + '/sizes.json', sizes = fs.existsSync(sf) ? JSON.parse(fs.readFileSync(sf)) : {};
  await Promise.all(L.filter((l) => !want.length || want.includes(l[0])).map(async ([name, demo, theme]) => {
    const p = await b.newPage({ viewport: { width: 600, height: 420 }, deviceScaleFactor: 2, locale: 'en-US' }); await p.clock.setFixedTime(new Date('2026-12-24T10:42:00'));
    await p.goto(`file://${SRC}/index.html?demo=${demo}&theme=${theme || 'sorbet'}&snow=0&companion=pip`); await p.waitForTimeout(500);
    await p.addStyleTag({ content: 'html,body{background:transparent!important}#notch{box-shadow:none!important;filter:none!important}body{filter:none!important}.tabs button::after{display:none!important}' });
    await p.evaluate(({ name, cover, qr }) => { const m = state.media; if (m) { m.art = cover; m.track_id = 'z'; setMedia({ ...m }); }
      if (name.startsWith('home')) state.settings.home_widgets = ['music', 'battery'];
      if (name === 'phone' || name === 'phone-empty') { state.phone.qr = qr; state.phone.url += 'x'; document.querySelector('.qr').innerHTML = qr; }
      if (name === 'approval') { state.approvals = [{ id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true }]; state.media = null; }
      if (name === 'agents') agents.list.forEach((a) => { if (a.folder === 'notchy') a.folder = 'my-website'; });
      if (name === 'clip') { state.shot = null; state.clips = [{ id: 4, text: 'Flight lands at 18:45, terminal 3' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'npm install && npm run dev' }, { id: 1, text: 'Meeting moved to 3:30 tomorrow, same room' }]; }
      if (name === 'timer') { tasks = [{ id: 3, text: 'Send the invoice', done: false }, { id: 2, text: 'Book the train', done: false }, { id: 1, text: 'Water the plants', done: true }]; renderTasks(); const t = clocks.timer; t.setMs = 1500000; t.leftMs = 1500000; t.running = false; }
      if (name === 'tools-done') state.result = { ok: true, message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' };
      if (name === 'quick') { state.hovering = true; state.tab = 'quick'; }
      if (name === 'pill-lyric' || name === 'music') lyr.lines = parseLrc((name === 'music' ? '[00:01.00] La\n' : '') + '[00:58.00] Under city lights\n[01:12.00] We ride until the morning');
      render(); }, { name, cover, qr });
    await p.waitForTimeout(1400); await p.evaluate(() => { const w = document.createTreeWalker(document.body, 4); while (w.nextNode()) if (w.currentNode.data.trim() === 'Sp') w.currentNode.data = 'Mu'; });
    const bb = await p.locator('#notch').boundingBox(); await p.screenshot({ path: `${O}/${name}.real.png`, omitBackground: true, clip: { x: Math.floor(bb.x), y: Math.floor(bb.y), width: Math.ceil(bb.width), height: Math.ceil(bb.height) } });
    const f = await p.evaluate(freeze, name); fs.writeFileSync(`${O}/${name}.html`, f.h); sizes[name] = { w: Math.round(f.w), h: Math.round(f.hgt), r: Math.round(f.r) }; await p.close(); }));
  fs.writeFileSync(sf, JSON.stringify(sizes, null, 1)); console.log(sizes);
  // Check sheet: left = the real app, right = the frozen piece.
  const names = Object.keys(sizes).filter((n) => !want.length || want.includes(n)), p = await b.newPage({ viewport: { width: 1120, height: 800 } }); fs.mkdirSync(O + '/assets', { recursive: true }); for (const f of ['cover.png']) fs.copyFileSync(A + '/' + f, O + '/assets/' + f);
  for (const f of fs.readdirSync(SRC, { recursive: true })) if (/\.png$/.test(f)) fs.copyFileSync(SRC + '/' + f, O + '/assets/' + path.basename(f)); for (const f of fs.readdirSync(SRC + '/fonts')) if (/woff2$/.test(f)) fs.copyFileSync(SRC + '/fonts/' + f, O + '/assets/' + f);
  const theme = fs.readFileSync(SRC + '/theme.css', 'utf8'), faces = (theme.match(/@font-face\s*{[^}]*}/g) || []).join('\n').replace(/url\("?[^)]*?([\w.-]+\.woff2)"?\)/g, 'url(assets/$1)'); fs.writeFileSync(O + '/fonts.css', faces);
  fs.writeFileSync(O + '/check.html', `<!doctype html><meta charset=utf8><style>${faces}body{margin:0;background:#c98;font-family:Inter}div.r{display:flex;gap:20px;margin:6px}div.r>*{flex:none}</style>` + names.map((n) => `<div class=r><img src="${n}.real.png" style="width:600px">${fs.readFileSync(`${O}/${n}.html`, 'utf8')}</div>`).join(''));
  await p.goto('file://' + O + '/check.html'); await p.waitForTimeout(400); await p.screenshot({ path: O + '/check.png', fullPage: true }); await b.close();
})();
