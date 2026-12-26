// Cutouts of the REAL app screens (src/index.html + sample data), transparent, 6x.
const { chromium } = require('playwright'), fs = require('fs');
const A = __dirname + '/assets', O = require('path').resolve(__dirname, '../out/media'), SRC = require('path').resolve(__dirname, '../../src');
const cover = 'data:image/png;base64,' + fs.readFileSync(A + '/cover.png').toString('base64');
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
const L = [['home', 'home', 'sorbet'], ['home-frost', 'home', 'frost'], ['home-champagne', 'home', 'champagne'], ['pill-lyric', 'pill-lyrics', 'sorbet'], ['music', 'lyrics', 'sorbet'],
  ['pill-claude', 'agents-pill-claude', 'sorbet'], ['pill-codex', 'agents-pill-codex', 'sorbet'], ['approval', 'approval', 'sorbet'], ['agents', 'agents', 'sorbet'], ['phone', 'phone', 'sorbet'],
  ['clip', 'clip', 'sorbet'], ['tools', 'tools', 'sorbet'], ['tools-done', 'tools-done', 'sorbet'], ['tools-staged', 'tools-staged-images', 'sorbet'], ['timer', 'timer', 'sorbet'], ['counting', 'counting', 'sorbet'],
  ['usage', 'usage', 'sorbet'], ['quick', 'quick', 'sorbet'], ['charge', 'charge', 'sorbet'], ['pill-hero', 'idle', 'sorbet'],
  ...['pip', 'duckling', 'octo', 'sprout', 'puff', 'stack', 'acorn'].map((c) => ['pill-' + c, 'idle', 'sorbet', c])];
(async () => {
  const b = await chromium.launch({ args: ['--allow-file-access-from-files'] }); const want = process.argv.slice(2);
  { const p = await b.newPage({ viewport: { width: 390, height: 780 }, deviceScaleFactor: 4 }); await p.goto('file://' + SRC + '/../src-tauri/src/phone.html');
    await p.addStyleTag({ content: 'body{padding-top:64px!important;font-family:Inter,system-ui}@font-face{font-family:Inter;src:url(file://' + SRC + '/fonts/inter.woff2);font-weight:100 900}' });
    await p.evaluate(() => { for (const n of ['Lecture notes week 4.pdf', 'IMG_2041.jpg']) done(addRow(n, ''), true, ''); const r = addRow('IMG_2042.jpg', '64%'); r.querySelector('.bar i').style.width = '64%'; });
    await p.waitForTimeout(200); await p.screenshot({ path: O + '/phone-page.png' }); await p.close(); }
  await Promise.all(L.filter((l) => !want.length || want.includes(l[0])).map(async ([name, demo, theme, comp]) => {
    const p = await b.newPage({ viewport: { width: 560, height: 420 }, deviceScaleFactor: name === 'pill-hero' ? 12 : 6, locale: 'en-US' });
    await p.clock.setFixedTime(new Date('2026-12-24T10:42:00'));
    await p.goto(`file://${SRC}/index.html?demo=${demo}&theme=${theme}&snow=0&companion=${comp || 'pip'}`); await p.waitForTimeout(500);
    await p.addStyleTag({ content: 'html,body{background:transparent!important}#notch{box-shadow:none!important;filter:none!important}body{filter:none!important}' });
    await p.evaluate(({ name, cover, qr }) => { document.body.style.background = 'transparent';
      const m = state.media; if (m) { m.art = cover; m.track_id = 'z'; setMedia({ ...m }); }
      if (name.startsWith('home')) state.settings.home_widgets = ['music', 'battery'];
      if (name === 'phone') { state.phone.qr = qr; state.phone.url += 'x'; document.querySelector('.qr').innerHTML = qr; }
      if (name === 'approval') { state.approvals = [{ id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true }]; state.media = null; }
      if (name === 'agents') { agents.list.forEach((a) => { if (a.folder === 'notchy') a.folder = 'my-website'; }); }
      if (name === 'clip') { state.shot = null; state.clips = [{ id: 4, text: 'Flight lands at 18:45, terminal 3' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'npm install && npm run dev' }, { id: 1, text: 'Meeting moved to 3:30 tomorrow, same room' }]; }
      if (name === 'timer') { tasks = [{ id: 3, text: 'Send the invoice', done: false }, { id: 2, text: 'Book the train', done: false }, { id: 1, text: 'Water the plants', done: true }]; renderTasks(); const t = clocks.timer; t.setMs = 1500000; t.leftMs = 1500000; t.running = true; t.endAt = Date.now() + 1112000; }
      if (name === 'tools-done') { state.result = { ok: true, message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' }; }
      if (name === 'quick') { state.hovering = true; state.tab = 'quick'; }
      if (name === 'pill-lyric' || name === 'music') { lyr.lines = parseLrc((name === 'music' ? '[00:01.00] La\n' : '') + '[00:58.00] Under city lights\n[01:12.00] We ride until the morning'); }
      render(); }, { name, cover, qr });
    await p.waitForTimeout(1500); await p.evaluate(() => { const w = document.createTreeWalker(document.body, 4); while (w.nextNode()) if (w.currentNode.data.trim() === 'Sp') w.currentNode.data = 'Mu'; }); const n = p.locator('#notch'); const bb = await n.boundingBox();
    await p.screenshot({ path: `${O}/cut/${name}.png`, omitBackground: true, clip: { x: Math.floor(bb.x), y: Math.floor(bb.y), width: Math.ceil(bb.width), height: Math.ceil(bb.height) } });
    console.log(name, Math.round(bb.width) + 'x' + Math.round(bb.height)); await p.close();
  })); await b.close();
})();
