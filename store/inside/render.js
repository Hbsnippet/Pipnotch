// node render.js OUT [--at 1,2.5 | --from 4 --to 7]   Frames as JPEG (quality 1). FORMAT=tall for 9:16, BLUR=drawings per frame, WORKERS=4.
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const out = process.argv[2], arg = (k) => { const i = process.argv.indexOf(k); return i < 0 ? null : process.argv[i + 1]; }, n = +(process.env.BLUR || 8), WK = +(process.env.WORKERS || 4); fs.mkdirSync(out, { recursive: true });
const DUR = +/DUR = ([\d.]+)/.exec(fs.readFileSync(__dirname + '/film.js', 'utf8'))[1], at = arg('--at');
const list = at ? at.split(',').map((s) => Math.round(s * 60)) : [...Array(DUR * 60).keys()].filter((i) => i >= (arg('--from') || 0) * 60 && i < (arg('--to') || DUR) * 60);
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.woff2': 'font/woff2', '.png': 'image/png', '.svg': 'image/svg+xml', '.json': 'application/json' };
const srv = http.createServer((q, r) => { const f = path.join(__dirname, path.normalize(q.url.split('?')[0])); fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[path.extname(f)] || 'text/plain' }); r.end(e ? '' : b); }); }).listen(0, '127.0.0.1', async () => {
  const t0 = Date.now(); let next = 0, bad = 0;
  await Promise.all([...Array(Math.min(WK, list.length))].map(async () => { const b = await chromium.launch(), p = await b.newPage(); p.on('pageerror', (e) => { bad = 1; console.log('ERR', e.message); }); await p.goto(`http://127.0.0.1:${srv.address().port}/index.html?f=${process.env.FORMAT || 'wide'}`); await p.evaluate(() => ready);
    while (next < list.length) { const i = list[next++]; const s = await p.evaluate(({ i, n }) => { frame(i, n); return document.querySelector('canvas').toDataURL('image/jpeg', 1); }, { i, n }); fs.writeFileSync(`${out}/${String(i).padStart(4, '0')}.jpg`, Buffer.from(s.split(',')[1], 'base64')); } await b.close(); }));
  console.log(list.length + ' frames, ' + (Date.now() - t0) / 1000 + ' s'); srv.close(); process.exitCode = bad; });
