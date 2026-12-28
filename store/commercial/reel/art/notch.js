// Photographs the REAL app (src/index.html in its demo states) with a see-through background:  node notch.js OUT_DIR
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path'), SRC = path.resolve(__dirname, '../../../../src'), out = process.argv[2];
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2' };
const srv = http.createServer((q, r) => { const f = path.join(SRC, path.normalize(decodeURIComponent(q.url.split('?')[0]))); fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[path.extname(f)] || 'text/plain' }); r.end(e ? '' : b); }); });
srv.listen(0, async () => {
  fs.mkdirSync(out, { recursive: true }); const b = await chromium.launch(), c = await b.newContext({ viewport: { width: 900, height: 420 }, deviceScaleFactor: 3 });
  await Promise.all(['idle', 'expanded', 'clip-full', 'timer', 'tools', 'phone', 'usage', 'agents', 'approval', 'home'].map(async (d) => {
    const p = await c.newPage(); await p.goto(`http://127.0.0.1:${srv.address().port}/index.html?demo=${d}`); await p.addStyleTag({ content: 'html,body{background:transparent!important}#notch{box-shadow:none!important}' }); await p.waitForTimeout(1500);
    const r = await p.evaluate(() => { const q = document.querySelector('#notch').getBoundingClientRect(); return { x: q.x, y: q.y, width: q.width, height: q.height }; }); await p.screenshot({ path: `${out}/n-${d}.png`, omitBackground: true, clip: r }); console.log(d, Math.round(r.width), Math.round(r.height)); }));
  await b.close(); srv.close();
});
