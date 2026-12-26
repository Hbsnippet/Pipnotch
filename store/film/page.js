// Puts the film's page together (engine + scenes + frozen app screens) and serves it from memory, so several people can work at once.
const fs = require('fs'), path = require('path'), http = require('http'); const O = path.resolve(__dirname, '../out/film'), SRC = path.resolve(__dirname, '../../src');
const read = (f) => fs.readFileSync(f, 'utf8'), type = { '.woff2': 'font/woff2', '.png': 'image/png', '.jpg': 'image/jpeg', '.js': 'text/javascript', '.svg': 'image/svg+xml' };
const html = (only) => { const ui = {}; for (const f of fs.readdirSync(O + '/ui')) if (/\.html$/.test(f) && f !== 'check.html') ui[f.slice(0, -5)] = read(O + '/ui/' + f); const esc = (s) => s.replace(/<\/script/g, '<\\/script');
  const scenes = fs.readdirSync(__dirname + '/scenes').filter((f) => /\.js$/.test(f)).sort().filter((f) => !only || only.some((o) => f.includes(o)));
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Pipnotch film</title><style>
@font-face{font-family:Flex;src:url(assets/flex.woff2);font-weight:100 1000;font-stretch:25% 151%}
${read(O + '/ui/fonts.css').replace(/"Inter"/, 'Inter').replace(/"Doto"/, 'Doto')}
*{box-sizing:border-box}html,body{margin:0;background:#191527}#stage{position:relative;width:1920px;height:1080px;overflow:hidden;font-family:Inter,sans-serif;background:#191527}
.scene{position:absolute;inset:0;overflow:hidden}.a{position:absolute;display:block}
.pill{position:absolute;background:#050506;overflow:hidden}.ui{position:absolute;left:50%;top:0;width:600px;transform-origin:50% 0}.ui>[data-ui]{top:0!important;background:transparent!important;clip-path:none!important}
.type{position:absolute;white-space:pre;line-height:1;font-family:Flex;font-variation-settings:'opsz' 144,'wdth' var(--wdth),'wght' var(--wght);letter-spacing:calc(.024em - var(--wdth) * .00036em);transform:translate(-50%,-50%)}.type .w,.type .c{display:inline-block}.type .w{white-space:pre}
.buddy{position:absolute;display:block}.buddy svg{width:100%;height:100%;display:block;overflow:visible}.cursor{position:absolute;left:0;top:0;filter:drop-shadow(0 6px 8px rgba(0,0,0,.35))}
</style></head><body><div id="stage" data-composition-id="main" data-start="0" data-duration="32.2" data-width="1920" data-height="1080" data-fps="60"></div>
${['gsap', 'CustomEase', 'MorphSVGPlugin', 'DrawSVGPlugin', 'MotionPathPlugin'].map((f) => `<script src="assets/${f}.min.js"></script>`).join('')}
<script>${esc(read(SRC + '/companions.js').split('\n];')[0] + '\n];')}</script><script>const UI=${esc(JSON.stringify(ui))};const SIZES=${read(O + '/ui/sizes.json')};</script><script>${esc(read(__dirname + '/engine.js'))}</script>
${scenes.map((f) => `<script>/* ${f} */{${esc(read(__dirname + '/scenes/' + f))}}</script>`).join('\n')}
</body></html>`; };
const asset = (n) => [O + '/fonts/' + n, O + '/ui/assets/' + n, O + '/gsap/' + n, path.resolve(__dirname, '../media/assets') + '/' + n].find((f) => fs.existsSync(f));
const serve = (only) => new Promise((ok) => { const page = html(only), s = http.createServer((q, r) => { const u = q.url.split('?')[0]; if (u === '/') { r.writeHead(200, { 'content-type': 'text/html' }); return r.end(page); } const f = asset(path.basename(u)); r.writeHead(f ? 200 : 404, { 'content-type': type[path.extname(u)] || 'text/plain', 'cache-control': 'max-age=999' }); r.end(f ? fs.readFileSync(f) : ''); }).listen(0, '127.0.0.1', () => ok({ url: `http://127.0.0.1:${s.address().port}/`, close: () => s.close() })); });
const open = async (browser, url, scale = 1) => { const p = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: scale }), errs = []; p.on('pageerror', (e) => errs.push(e.message)); p.on('console', (m) => m.type() === 'error' && errs.push(m.text())); await p.goto(url); const info = await p.evaluate(() => __boot()).catch((e) => { throw Error(errs.concat(e.message).join('\n')); }); if (errs.length) console.error('PAGE ERRORS:\n' + errs.join('\n')); return { p, info, errs }; };
module.exports = { html, serve, open, O, asset };
