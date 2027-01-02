// Photographs the REAL app (src/index.html) in every state the film needs: node shots.js -> assets/*.png + assets/shots.json
// Sample data only. The app runs on a virtual clock (store/media/clock.js), so the pictures are the same every time.
const { chromium } = require('playwright'), fs = require('fs'), path = require('path'), http = require('http');
const ROOT = path.resolve(__dirname, '../..'), A = ROOT + '/store/media/assets', OUT = __dirname + '/assets', DPR = 6;
fs.mkdirSync(OUT, { recursive: true });
const b64 = (f, m) => `data:${m};base64,` + fs.readFileSync(f).toString('base64');
const svg = (s) => 'data:image/svg+xml;base64,' + Buffer.from(s).toString('base64');
// Two record sleeves in the colours of the app icon. film.js draws the same two on the big record.
const ART = [['#4a3a78', '#ffb27a', '#e0708a'], ['#e0708a', '#ffc94d', '#2a2440']].map(([bg, sun, sea]) => svg(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320"><rect width="320" height="320" fill="${bg}"/><circle cx="160" cy="150" r="88" fill="${sun}"/><path d="M0 200C70 170 120 230 190 200S280 180 320 190V320H0Z" fill="${sea}"/></svg>`));
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2' };
const srv = http.createServer((q, r) => { const f = ROOT + '/src' + path.normalize(decodeURIComponent(q.url.split('?')[0])); fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[path.extname(f)] || 'text/plain' }); r.end(e ? '' : b); }); }).listen(0, '127.0.0.1', async () => {
  const b = await chromium.launch(), ctx = await b.newContext({ viewport: { width: 560, height: 300 }, deviceScaleFactor: DPR }); await ctx.addInitScript({ path: ROOT + '/store/media/clock.js' });
  const p = await ctx.newPage(); p.on('pageerror', (e) => console.log('ERR', e.message)); await p.goto(`http://127.0.0.1:${srv.address().port}/index.html`);
  await p.addStyleTag({ content: 'html,body{background:transparent!important}.tabs button::after{display:none!important}#notch{box-shadow:none!important}' });
  await p.evaluate(({ ART, qr }) => { window.ART = ART;
    window.song = { track_id: 'a', title: 'Midnight Drive', artist: 'Neon Harbour', app: 'Music', art: ART[0], playing: true, can_seek: true, position_ms: 57000, duration_ms: 214000, updated_at_ms: Date.now() };
    Object.assign(answers, { get_media: () => null, lyrics_get: () => null, recent_apps: () => ['Code', 'Music', 'Mail', 'Explorer'].map((name, pid) => ({ name, pid })), sys_stats: () => ({ cpu: 12, ram: 41, battery: { percent: 82, plugged: true, charging: true } }),
      connection: (a) => ({ enabled: true, label: a.kind === 'wifi' ? 'Studio 5G' : 'Headphones' }), phone_start: () => ({ url: 'http://192.168.1.23:47822/x', qr }) });
    fire('settings', { ...state.settings, agents_asked: true, hidden_tabs: ['capture'], home_widgets: ['music', 'battery'] }); state.tab = 'home'; fire('power', { percent: 82, plugged: true, charging: true }); state.charge = null;
    fire('clipboard', [{ id: 4, text: 'Gate B14, boards 6:40 pm' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'Meeting moved to 3:30 tomorrow, same room' }]);
    document.documentElement.classList.remove('intro'); render(); }, { ART, qr });
  const J = {}, run = async (ms) => { for (let i = 0; i < ms / 50; i++) await p.evaluate(() => __tick(50)); };
  const rect = (q) => p.evaluate((q) => { const n = document.querySelector('#notch').getBoundingClientRect(), e = [...document.querySelectorAll(q)].find((e) => e.getBoundingClientRect().width); if (!e) return null; const r = e.getBoundingClientRect(); return [r.x - n.x, r.y - n.y, r.width, r.height].map((v) => Math.round(v * 10) / 10); }, q);
  // name, code to run in the app, things whose place the film needs to know
  const snap = async (name, f, spots = {}, arg, ms = 900) => { if (f) await p.evaluate(f, arg); await run(ms); const r = await p.evaluate(() => { const n = document.querySelector('#notch').getBoundingClientRect(); return { x: n.x, y: n.y, w: n.width, h: n.height, s: document.querySelector('#notch').className }; }); const W = await p.evaluate((c) => SIZES[c][0], r.s.split(' ')[0]), dx = (r.w - W) / 2; r.x += dx; r.w = W;
    await p.screenshot({ path: `${OUT}/${name}.png`, clip: { x: r.x, y: r.y, width: r.w, height: r.h }, omitBackground: true, animations: 'allow' }); J[name] = { w: r.w, h: r.h }; for (const [k, q] of Object.entries(spots)) { const v = await rect(q); v[0] -= dx; J[name][k] = v; } console.log(name, JSON.stringify(J[name]), r.s); };
  await snap('pill'); for (const c of await p.evaluate(() => COMPANIONS.map((c) => c.id))) { await snap('pill-' + c, (c) => fire('settings', { ...state.settings, companion: c }), {}, c, 300); fs.writeFileSync(`${OUT}/c-${c}.svg`, await p.evaluate((c) => { const d = document.createElement('div'); d.innerHTML = companionSvg(c); const s = d.firstElementChild; const v = s.getAttribute('viewBox').split(' '); s.setAttribute('xmlns', 'http://www.w3.org/2000/svg'); s.setAttribute('width', v[2] * 5); s.setAttribute('height', v[3] * 5); return s.outerHTML; }, c)); }
  await p.evaluate(() => fire('settings', { ...state.settings, companion: 'pip' }));
  await snap('home', () => { fire('media', window.song); fire('hover', true); }, { media: '[data-tab="media"]' });
  await snap('media1', () => { state.tab = 'media'; render(); }, { next: '[data-media="next"]', timer: '[data-tab="timer"]' });
  await snap('media2', () => { window.song = { ...window.song, track_id: 'b', title: 'After Hours', artist: 'Paper Lanterns', art: ART[1], position_ms: 4000, updated_at_ms: Date.now() }; fire('media', window.song); });
  await snap('timer0', () => { state.tab = 'timer'; render(); document.querySelectorAll('.view.timer button').forEach((b) => { if (b.textContent.trim() === '25m') b.click(); }); }, { clip: '[data-tab="clip"]' });
  await p.evaluate(() => document.querySelector('.view.timer .tm-go').click());   // 24 pictures of a running 25 minute timer, for a time lapse
  for (let i = 1; i <= 24; i++) { await p.evaluate(() => { clocks.timer.endAt -= 25 * 60000 / 24 - 100; }); await snap('timer' + i, null, {}, null, i === 24 ? 50 : 100); }
  await snap('clip', () => { state.tab = 'clip'; render(); }, { c1: '.view.clip .shelf .copy-card', phone: '[data-tab="phone"]' });
  await snap('phone0', () => { state.tab = 'phone'; startPhone(); render(); }, { tools: '[data-tab="tools"]' });
  for (let i = 1; i < 4; i++) await snap('phone' + i, (i) => fire('phone-received', { kind: 'file', name: `IMG_204${i}.jpg`, detail: `${[0, '3.2', '2.8', '3.0'][i]} MB · Downloads › Pipnotch`, output: 'x' }), {}, i);
  await snap('tools1', () => { state.tab = 'tools'; render(); fire('tauri://drag-drop', { paths: ['C:\\p\\IMG_2041.jpg', 'C:\\p\\IMG_2042.jpg', 'C:\\p\\IMG_2043.jpg'] }); }, { pdf: '[data-tool="images"]' });
  await snap('tools2', () => { answers.pdf_run = async () => ({ message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' }); document.querySelector('.view.tools [data-tool="images"]').click(); });
  await snap('ask', () => { window.song.playing = false; fire('media', null); state.media = null; state.doneUntil = 0; state.result = null; state.staged = []; state.tab = 'home'; state.hovering = false; fire('hover', false); fire('approval', { id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true }); }, { allow: '.ask .allow' });
  await snap('done', () => { fire('approval-closed', 1); fire('hover', false); fire('claude-alert', { kind: 'done', agent: 'Claude', key: 'Claude:1', project: 'my-website', message: '', detail: 'Fix the login bug' }); });
  fs.writeFileSync(OUT + '/shots.json', JSON.stringify(J)); await b.close(); srv.close(); });
