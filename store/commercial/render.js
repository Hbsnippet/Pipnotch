// Films stage.html: 1920x1080, 60 fps, with real motion blur (fast frames are drawn several times and averaged).
//   node render.js OUT_DIR              every frame as JPEG(s) (then ./render.sh puts them together)
//   node render.js --at 1.5,12.7-13 OUT_DIR  only these seconds: a quick look (NOBLUR=1), or to redo a part
//   node render.js --cues               the times of all sounds, as JSON (for sound.py)
// FILM=calm films the second version (folder calm/); without it, the first one.
const FILM = process.env.FILM ? __dirname + '/' + process.env.FILM : __dirname, T = require(FILM + '/timeline.js'), fs = require('fs'), path = require('path'), http = require('http');
const FPS = 60, WORKERS = +(process.env.WORKERS || 4), N = T.DUR * FPS;
if (process.argv[2] === '--cues') { if (T.cues) { console.log(JSON.stringify(T.cues())); process.exit(); } console.log(JSON.stringify({ dur: T.DUR, keys: T.LINES.flatMap((l) => l.paste ? [] : [...l.text].map((_, i) => T.typeAt(l, i))).filter((t) => t >= 0), paste: 15.5, wins: T.WINS.map((w) => ({ t: w.t, side: w.side, out: w.out + T.GULP })), pill: T.PILL_IN, clicks: T.CLICKS, floods: T.PAGES.filter((p) => p.t > 0 && !p.cut).map((p) => p.t), buddies: T.BUDDIES.map((_, i) => 26 + i * .25), photos: T.FLY.map((f) => f[0] + T.FLYDUR), drop: T.DRAG.drop, pdf: T.PDF, moves: T.CUR.moves.map((m) => m[0]) })); process.exit(); }
const { chromium } = require('playwright'), ROOT = path.resolve(__dirname, '../..'), SRC = ROOT + '/src', A = ROOT + '/store/media/assets';
const b64 = (f, m) => `data:${m};base64,` + fs.readFileSync(f).toString('base64'), cover = b64(A + '/cover.png', 'image/png');
const cover2 = 'data:image/svg+xml;base64,' + Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320"><rect width="320" height="320" fill="#c23350"/><circle cx="160" cy="150" r="96" fill="#ffb27a"/><g fill="#7c1c46"><rect y="150" width="320" height="16"/><rect y="180" width="320" height="22"/><rect y="214" width="320" height="30"/><rect y="254" width="320" height="66"/></g></svg>').toString('base64');
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.woff2': 'font/woff2' };
const srv = http.createServer((q, r) => { const u = path.normalize(decodeURIComponent(q.url.split('?')[0])); const f = u.startsWith('/c/') ? FILM + u.slice(2) : u.startsWith('/a/') ? __dirname + '/assets' + u.slice(2) : u.startsWith('/w/') ? A + u.slice(2) : u === '/logo.svg' ? ROOT + '/design/logo/logo.svg' : u === '/phone.html' ? ROOT + '/src-tauri/src/phone.html' : SRC + u;
  fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[path.extname(f)] || 'text/plain' }); r.end(e ? '' : b); }); });

// What happens inside the app, and when: [second, code run in the app's page]
const ACT = [
  [10, () => { window.song = { ...window.song, playing: true, updated_at_ms: Date.now() }; }],
  [10.95, () => { fire('media', window.song); fire('hover', true); }],
  [20.5, () => fire('tauri://drag-enter')],
  [T.DRAG.drop, () => fire('tauri://drag-drop', { paths: ['C:\\p\\IMG_2041.jpg', 'C:\\p\\IMG_2042.jpg', 'C:\\p\\IMG_2043.jpg'] })],
  [22.98, () => { window.song = { ...window.song, playing: false }; fire('media', window.song); state.doneUntil = 0; state.result = null; state.staged = []; state.tab = 'home'; state.hovering = false; fire('hover', false); }],
  [23.12, () => fire('approval', { id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true })],
  [24.56, () => { fire('approval-closed', 1); state.tab = 'home'; fire('hover', false); }], [24.7, () => fire('hover', false)],   // answered: the notch closes by itself (mouse leaves)
  [24.98, () => fire('claude-alert', { kind: 'done', agent: 'Claude', key: 'Claude:1', project: 'my-website', message: '', detail: 'Fix the login bug' })],
  [25.98, () => { state.alert = null; fire('media', null); state.media = null; render(); }],
  ...T.FLY.map(([t], i) => [t + T.FLYDUR, new Function(`fire('phone-received', { kind: 'file', name: 'IMG_204${i + 1}.jpg', detail: '${['3.2', '2.8', '3.0'][i]} MB · Downloads › Pipnotch', output: 'x' })`)]),
  ...T.BUDDIES.map((c, i) => [26 + i * (T.BUDDY_STEP || .25) - .02, new Function(`fire('settings', { ...state.settings, companion: '${c}' })`)]),
].sort((a, b) => a[0] - b[0]);

async function film(browser, from, to, want, out) {
  const ctx = await browser.newContext({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 }); await ctx.addInitScript({ path: ROOT + '/store/media/clock.js' });
  const p = await ctx.newPage(), cdp = await ctx.newCDPSession(p), errs = new Set(); p.on('pageerror', (e) => errs.add(e.message));
  await p.goto(`http://127.0.0.1:${srv.address().port}/c/stage.html`); await p.evaluate(async () => { await document.fonts.load('560 100px Inter'); await document.fonts.ready; await Promise.all([...document.images].map((i) => i.decode().catch(() => 0))); measure(); });
  const fr = p.frame({ name: 'n' }), ph = p.frame({ name: 'ph' });
  await fr.addStyleTag({ content: 'html,body{background:transparent!important}.tabs button::after{display:none!important}#notch{box-shadow:none!important}.ph-item:not(:first-child){animation:none!important}' });
  await ph.addStyleTag({ content: 'body{padding-top:64px!important;font-family:Inter!important}@font-face{font-family:Inter;src:url(/fonts/inter.woff2);font-weight:100 900}' });
  await fr.evaluate(({ cover, cover2, qr }) => { document.fonts.load('600 12px Inter');
    window.song = { track_id: 'z', title: 'Midnight Drive', artist: 'Neon Harbour', app: 'Music', art: cover, playing: false, can_seek: true, position_ms: 57000, duration_ms: 214000, updated_at_ms: Date.now() };
    Object.assign(answers, { get_media: () => null, lyrics_get: () => null, recent_apps: () => ['Code', 'Music', 'Mail', 'Explorer'].map((name, pid) => ({ name, pid })), sys_stats: () => ({ cpu: 12, ram: 41, battery: { percent: 82, plugged: true, charging: true } }),
      connection: (a) => ({ enabled: true, label: a.kind === 'wifi' ? 'Studio 5G' : 'Headphones' }), phone_start: () => ({ url: 'http://192.168.1.23:47822/x', qr }),
      media_control: () => { window.song = { ...window.song, track_id: 'y', title: 'After Hours', artist: 'Paper Lanterns', art: cover2, position_ms: 0, playing: true, updated_at_ms: Date.now() }; fire('media', window.song); },
      pdf_run: () => new Promise((ok) => setTimeout(() => ok({ message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' }), 420)) });
    fire('settings', { ...state.settings, agents_asked: true, hidden_tabs: ['capture'], home_widgets: ['music', 'battery'] }); state.tab = 'home'; fire('power', { percent: 82, plugged: true, charging: true }); state.charge = null;
    fire('clipboard', [{ id: 4, text: 'Gate B14, boards 6:40 pm' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'Meeting moved to 3:30 tomorrow, same room' }]);
    document.documentElement.classList.remove('intro'); render(); }, { cover, cover2, qr });
  for (let i = 0; i < 60; i++) await fr.evaluate(() => __tick(16.6667));

  const pos = { x: T.CUR.from[0], y: T.CUR.from[1] }, hits = [], missing = new Set(); let act = 0, mv = -1, start = { ...pos }, click = 0, card = null; const rows = new Set();
  const find = (q) => fr.evaluate((q) => { const e = [...document.querySelectorAll(q)].find((e) => e.getBoundingClientRect().width); if (!e) return null; const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, q);
  const toStage = (r, t) => { const u = T.uiAt(t); return [u.x - 280 * u.k + r[0] * u.k, u.y - 8 * u.k + r[1] * u.k]; };
  // One small step of time: app events, mouse, clicks, clocks.
  const step = async (t, dt) => {
    while (act < ACT.length && t >= ACT[act][0] - 1e-6) await fr.evaluate(ACT[act++][1]);
    const M = T.CUR.moves; if (mv + 1 < M.length && t >= M[mv + 1][0]) { mv++; start = { ...pos }; }
    if (mv >= 0 && t <= M[mv][0] + M[mv][1] + .02) { const [T0, d, q] = M[mv]; let to = q; if (typeof q === 'string') { const r = await find(q); if (r) { to = toStage(r, t); if (q === '#notch') to[1] = Math.min(to[1], 60); } else { missing.add(q); to = [pos.x, pos.y]; } }
      const k = T.E.io((t - T0) / d) * .6 + T.E.soft((t - T0) / d) * .4; pos.x = start.x + (to[0] - start.x) * k; pos.y = start.y + (to[1] - start.y) * k - Math.sin(k * Math.PI) * 26; }
    // The app frame must stand where it will be drawn, or clicks miss the button.
    if (t > 10.9 && t < 24.53) { await p.evaluate((t) => place(t), t); await p.mouse.move(pos.x, pos.y); }
    if (click < T.CLICKS.length && t >= T.CLICKS[click] - 1e-6) { hits.push([T.CLICKS[click], pos.x, pos.y]); if (click === 2) { const r = await find('.view.clip .shelf .copy-card'); card = r && toStage(r, t); } await p.mouse.click(pos.x, pos.y); click++; if (click === T.CLICKS.length) await p.mouse.move(5, 1075); }
    for (const [i, [k]] of T.FLY.entries()) { if (t >= k - .55 && !rows.has(i)) { rows.add(i); await ph.evaluate((i) => { (window.rows ||= [])[i] = addRow('IMG_204' + (i + 1) + '.jpg', '0%'); }, i); }
      if (t >= k - .5 && t < k + .42) await ph.evaluate(({ i, v }) => { const b = rows[i].querySelector('.bar i'); if (b) { b.style.width = v + '%'; rows[i].querySelector('.state').textContent = v + '%'; } }, { i, v: Math.round(100 * T.cl((t - k + .5) / .92)) });
      if (t >= k + T.FLYDUR && !rows.has('d' + i)) { rows.add('d' + i); await ph.evaluate((i) => { const r = rows[i]; r.classList.add('ok'); r.querySelector('.state').textContent = '✓ Sent'; r.querySelector('.bar').remove(); }, i); } }
    await fr.evaluate(({ t, dt }) => { if (state.media?.playing) { const b = (t * 2) % 1; fire('level', .28 + .55 * Math.exp(-b * 4) + .16 * Math.sin(t * 9.1) * Math.sin(t * 3.3)); } __tick(dt * 1000); }, { t, dt });
    await ph.evaluate((ms) => __tick(ms), dt * 1000);
  };
  for (let i = 0; i < to; i++) { const t = i / FPS, take = i >= from && (!want || want.has(i)), n = process.env.NOBLUR ? 1 : T.drawings(t);
    // Shutter open for half of the frame (180 degrees): n pictures in the first half, then jump to the next frame.
    let at = 0; for (let j = 0; j < n; j++) { const next = j * .5 / n / FPS; await step(t + next, next - at || (j ? 0 : 0)); at = next;
      if (take) { await p.evaluate(({ t, o }) => draw(t, o), { t: t + next, o: { pos, hits, card } }); fs.writeFileSync(`${out}/f${String(i).padStart(5, '0')}_${j}.jpg`, Buffer.from((await cdp.send('Page.captureScreenshot', { format: 'jpeg', quality: 95, optimizeForSpeed: true })).data, 'base64')); } }
    for (const f of [fr, ph]) await f.evaluate((ms) => __tick(ms), (1 / FPS - at) * 1000); }
  await ctx.close(); if (errs.size) console.log('PAGE ERRORS', [...errs].slice(0, 4)); if (missing.size) console.log('NOT FOUND', [...missing]);
}
srv.listen(0, '127.0.0.1', async () => { const b = await chromium.launch(), t0 = Date.now(), look = process.argv[2] === '--at', out = process.argv[look ? 4 : 2]; fs.mkdirSync(out, { recursive: true });
  const cost = (i) => T.drawings(i / FPS);
  if (look) { const L = process.argv[3].split(',').flatMap((s) => { const [a, z = a] = s.split('-').map((x) => Math.round(+x * FPS)); return Array.from({ length: z - a + 1 }, (_, i) => a + i); }); await film(b, 0, Math.max(...L) + 1, new Set(L), out); }
  else { const all = [...Array(N).keys()], total = all.reduce((s, i) => s + cost(i), 0), cut = [0]; let s = 0; for (const i of all) { s += cost(i); if (s >= total * cut.length / WORKERS && cut.length < WORKERS) cut.push(i + 1); } cut.push(N);
    // Each part gets its own browser: one browser draws everything in a single process, so sharing it leaves the other cores idle.
    await Promise.all(cut.slice(0, -1).map(async (c, i) => { const own = await chromium.launch(); await film(own, c, cut[i + 1], null, out); await own.close(); })); }
  console.log(((Date.now() - t0) / 1000).toFixed(0) + ' s'); await b.close(); srv.close(); });
