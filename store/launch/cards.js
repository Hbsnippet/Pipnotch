// Cutouts of the REAL app (src/index.html + sample data) for the launch film, transparent, 4x.  node cards.js
const { chromium } = require('playwright'), fs = require('fs'), path = require('path');
const A = path.resolve(__dirname, '../media/assets'), O = __dirname + '/assets/ui', SRC = path.resolve(__dirname, '../../src');
const cover = 'data:image/png;base64,' + fs.readFileSync(A + '/cover.png').toString('base64');
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
const L = [['idle', 'idle'], ['pill-claude', 'agents-pill-claude'], ['pill-codex', 'agents-pill-codex'], ['approval', 'approval'], ['agents', 'agents'], ['needs', 'agents-needs'], ['done', 'agents-done'],
  ['question', 'agents-question'], ['reply', 'agents-reply'], ['edits', 'approval-edits'], ['usage', 'usage'], ['counting', 'counting'], ['music', 'lyrics'], ['pill-lyric', 'pill-lyrics'], ['timer', 'timer'], ['clip', 'clip'], ['phone', 'phone'],
  ['tools', 'tools'], ['tools-done', 'tools-done'], ['home', 'home']];
(async () => { const b = await chromium.launch({ args: ['--allow-file-access-from-files'] }); const want = process.argv.slice(2);
  await Promise.all(L.filter((l) => !want.length || want.includes(l[0])).map(async ([name, demo]) => {
    const p = await b.newPage({ viewport: { width: 560, height: 420 }, deviceScaleFactor: 4, locale: 'en-US' });
    await p.clock.setFixedTime(new Date('2026-12-24T10:42:00'));
    await p.goto(`file://${SRC}/index.html?demo=${demo}&theme=sorbet&snow=0&companion=pip`); await p.waitForTimeout(500);
    await p.addStyleTag({ content: 'html,body{background:transparent!important}#notch{box-shadow:none!important;filter:none!important}body{filter:none!important}' });
    await p.evaluate(({ name, cover, qr }) => { document.body.style.background = 'transparent';
      const m = state.media; if (m) { m.art = cover; m.track_id = 'z'; setMedia({ ...m }); }
      if (name === 'home') state.settings.home_widgets = ['music', 'battery'];
      if (name === 'phone') { state.phone.qr = qr; state.phone.url += 'x'; document.querySelector('.qr').innerHTML = qr; }
      if (name === 'approval') { state.approvals = [{ id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true }]; state.media = null; }
      if (window.agents || typeof agents !== 'undefined') agents.list.forEach((a) => { if (/notchy/i.test(a.folder || '')) a.folder = 'my-website'; });
      if (name === 'clip') { state.shot = null; state.clips = [{ id: 4, text: 'Flight lands at 18:45, terminal 3' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'npm install && npm run dev' }, { id: 1, text: 'Meeting moved to 3:30 tomorrow, same room' }]; }
      if (name === 'timer') { tasks = [{ id: 3, text: 'Send the invoice', done: false }, { id: 2, text: 'Book the train', done: false }, { id: 1, text: 'Water the plants', done: true }]; renderTasks(); const t = clocks.timer; t.setMs = 1500000; t.leftMs = 1500000; t.running = true; t.endAt = Date.now() + 1112000; }
      if (name === 'tools-done') { state.result = { ok: true, message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' }; }
      if (name === 'pill-lyric' || name === 'music') { lyr.lines = parseLrc((name === 'music' ? '[00:01.00] La\n' : '') + '[00:58.00] Under city lights\n[01:12.00] We ride until the morning'); }
      render(); }, { name, cover, qr });
    await p.waitForTimeout(1500);
    await p.evaluate(() => { const w = document.createTreeWalker(document.body, 4); while (w.nextNode()) { const n = w.currentNode; if (n.data.trim() === 'Sp') n.data = 'Mu'; else if (/notchy/i.test(n.data)) n.data = n.data.replace(/notchy/gi, 'my-website'); } });
    const bb = await p.locator('#notch').boundingBox();
    await p.screenshot({ path: `${O}/${name}.png`, omitBackground: true, clip: { x: Math.floor(bb.x), y: Math.floor(bb.y), width: Math.ceil(bb.width), height: Math.ceil(bb.height) } });
    await p.close(); })); await b.close(); })();
