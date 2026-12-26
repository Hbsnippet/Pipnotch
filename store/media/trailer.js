// Pipnotch trailer: 1920x1080, 60 fps, 120 BPM (one beat = 0.5 s). The notch is the REAL src/index.html in an iframe, on a virtual clock.
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path'), { spawn } = require('child_process');
const A = __dirname + '/assets', D = require('path').resolve(__dirname, '../out/media'), SRC = path.resolve(__dirname, '../../src'), FPS = 60, STEP = +(process.env.STEP || 1), SCALE = +(process.env.SCALE || 1);
const cover = 'data:image/png;base64,' + fs.readFileSync(A + '/cover.png').toString('base64');
const qr = fs.readFileSync(A + '/qr.svg', 'utf8').replace(/<\?xml.*?\?>/, '').replace(/width="(\d+)" height="(\d+)"/, 'viewBox="0 0 $1 $2"');
const LRC = '[00:56.00] City lights are falling slow\n[00:59.20] Streetlights painting the road in gold\n[01:02.40] Engine humming the songs we know\n[01:05.60] Midnight drive, never letting go\n[01:08.80] Hold on to the morning glow';
const PAL = { lav: ['#ece6fb', '#d9cdf6', '#c3b2ee', '#221845'], blush: ['#fdeaea', '#fbd3cf', '#f6b8b2', '#47182f'], peach: ['#ffeedd', '#ffdcbb', '#ffc597', '#4a240d'], sky: ['#e4effb', '#c9e0f7', '#a9cdef', '#12304f'], butter: ['#faf2d2', '#f3e3a3', '#ead27a', '#3b2f0c'], mint: ['#e2f4ec', '#c3e7d7', '#9fd6bf', '#0f3a31'] };
const J = (f) => f.toString(), W2 = { home_widgets: ['music', 'battery'] }, PLAY = '.wm-play, .view.home [data-act="toggle"], .hm-row .toggle', MPLAY = '.controls [data-action=toggle], .controls .toggle, .controls button:nth-child(2)';
// cur: [time, seconds, target (selector in the notch, or x), y] · cam: [time, zoom] · at: [time, code in the notch] · co: [companion, size, x, bottom]
const scenes = {
  home: { pal: 'lav', next: 'peach', dur: 6, h: 'Meet Pipnotch', hs: 158, p: 'A little notch for your Windows PC', tab: 'home', set: W2, playing: false, cam: [[0, 2.3], [2.5, 1]], hover: [[2.5, true]],
    cur: [[0, 0, 1500, 1120], [1.7, .8, 960, 392], [2.9, .55, PLAY], [3.9, .6, '[data-switch=bluetooth]']], click: [3.5, 4.5], co: [['pip', 260, 100, 60], ['duckling', 170, 1625, 74]] },
  music: { pal: 'peach', next: 'sky', dur: 6, h: 'Your music, with live lyrics', p: 'Play, skip and drag the song bar without leaving your work', tab: 'media', playing: true, pos: 57800, cam: [[0, 2.15], [2.5, 1.12]], hover: [[2.5, true]],
    cur: [[0, 0, 1560, 1120], [1.8, .7, 960, 392], [3.1, .6, MPLAY]], click: [4, 4.5], co: [['puff', 190, 120, 66], ['stack', 180, 1620, 70]] },
  agents: { pal: 'sky', next: 'mint', dur: 8, h: 'Know when your AI agents need you', hs: 102, p: 'Allow or deny right from the notch', tab: 'home', playing: false, cam: [[0, 1.55], [2.9, 1.14], [4.75, 1.55]],
    cur: [[0, 0, 1560, 1120], [3.3, .7, '.ask .allow']], click: [4.5], co: [['octo', 185, 92, 70], ['bitbit', 175, 1652, 76]],
    at: [[1, J(() => fire('claude-alert', { kind: 'done', agent: 'Claude', key: 'Claude:1', project: 'my-website', message: '', detail: 'Fix the login bug' }))], [3, J(() => { state.alert = null; fire('approval', { id: 1, agent: 'Claude', project: 'my-website', tool: 'Bash', summary: 'Run: npm test', can_always: true }); })],
      [4.62, J(() => fire('approval-closed', 1))], [5.5, J(() => fire('claude-alert', { kind: 'done', agent: 'Codex', key: 'Codex:2', project: 'api', message: '', detail: 'Update the README' }))]] },
  phone: { pal: 'mint', next: 'butter', dur: 6, h: 'Send files from your phone', p: 'Over your own Wi-Fi. No account and no cloud', tab: 'phone', playing: false, cx: 690, cam: [[0, .98]], hover: [[-.4, true]], cur: [], phone: true, co: [['acorn', 170, 590, 18]],
    fly: [[2, 'rose'], [3, 'mint'], [4, 'pdf']],
    at: [[2.5, J(() => fire('phone-received', { kind: 'file', name: 'IMG_2041.jpg', detail: '3.2 MB · Downloads › Pipnotch', output: 'x' }))], [3.5, J(() => fire('phone-received', { kind: 'file', name: 'IMG_2042.jpg', detail: '2.8 MB · Downloads › Pipnotch', output: 'x' }))], [4.5, J(() => fire('phone-received', { kind: 'file', name: 'Lecture notes week 4.pdf', detail: '880 KB · Downloads › Pipnotch', output: 'y' }))]] },
  clip: { pal: 'butter', next: 'lav', dur: 4, h: 'Everything you copied', p: 'One click to copy it again. Kept in memory only', tab: 'clip', playing: false, clips: true, cam: [[0, 1]], hover: [[-.4, true]], cur: [[0, 0, 1500, 1120], [1.4, .6, '.view.clip [data-id="4"], .view.clip .clip-list > :first-child']], click: [2.25], co: [['disk', 185, 84, 66], ['dot', 165, 1672, 76]] },
  convert: { pal: 'lav', next: 'mint', dur: 6, h: 'PDF and picture tools', p: 'Drop files on the notch. They never leave your PC', tab: 'tools', playing: false, cam: [[0, 1]], hover: [[-.4, true]], cur: [[0, 0, 300, 1120], [2.3, .6, '[data-tool=images]']], click: [3.25], photos: true, pdfAt: 4.6, co: [['shelly', 180, 1650, 50]],
    at: [[1.5, J(() => fire('tauri://drag-enter'))], [2, J(() => fire('tauri://drag-drop', { paths: ['C:\\p\\page-1.jpg', 'C:\\p\\page-2.jpg', 'C:\\p\\page-3.jpg'] }))]] },
  timer: { pal: 'mint', next: 'blush', dur: 4, h: 'Timers that stay in sight', p: 'With your to-do list right next to them', tab: 'timer', playing: false, tasks: true, cam: [[0, 1.1], [3.02, 2.1]], hover: [[-.4, true], [2.85, false]], cur: [[0, 0, 1300, 1120], [1.3, .42, '[data-preset="25"]'], [1.95, .4, '.tm-go'], [2.6, .5, 1500, 860]], click: [1.75, 2.38], co: [['sprout', 185, 96, 66], ['moo', 180, 1640, 70]] },
  looks: { pal: 'blush', next: 'peach', dur: 4, h: 'Three looks to choose from', p: 'Sorbet, Frost and Champagne', tab: 'home', set: W2, playing: true, pos: 57800, cam: [[0, 1]], hover: [[-.4, true]], cur: [], co: [['fuzz', 180, 96, 66], ['puff', 180, 1640, 70]],
    at: [[2, J(() => fire('settings', { ...state.settings, theme: 'frost' }))], [3, J(() => fire('settings', { ...state.settings, theme: 'champagne' }))]] },
  buddies: { pal: 'peach', next: 'lav', dur: 4, h: 'Pick a buddy for your notch', p: 'Thirteen little companions', tab: 'home', playing: false, cam: [[0, 2.9]], cur: [], row: true, co: [], swap: ['pip', 'octo', 'sprout', 'duckling', 'acorn', 'stack'] },
  end: { pal: 'lav', next: null, dur: 4, end: true, h: 'Pipnotch', hs: 210, p: 'Free for Windows 10 and 11', tab: 'home', playing: false, cam: [[0, 1]], cur: [], co: [] },
};
const type = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.woff2': 'font/woff2' };
const srv = http.createServer((q, r) => { const u = decodeURIComponent(q.url.split('?')[0]); const f = u.startsWith('/v/') ? D + '/' + path.basename(u) : u.startsWith('/w/') ? A + '/' + path.basename(u) : u === '/phone.html' ? SRC + '/../src-tauri/src/phone.html' : SRC + path.normalize(u);
  fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': type[path.extname(f)] || 'text/plain' }); r.end(e ? '' : b); }); });
const clamp = (x) => Math.max(0, Math.min(1, x)), ease = (x) => { x = clamp(x); return x < .5 ? 4 * x ** 3 : 1 - (-2 * x + 2) ** 3 / 2; };
const ROW = ['duckling', 'puff', 'octo', 'bitbit', 'acorn', 'dot', 'pip', 'sprout', 'disk', 'moo', 'shelly', 'stack', 'fuzz'];
const K = 2.42, TOP = 366; // notch size on the stage, and where its top edge sits

const html = (s) => { const p = PAL[s.pal], n = s.next && PAL[s.next]; const cos = s.end ? ROW.filter((c) => c !== 'pip').map((c, i) => [c, 120, 84 + i * 148.5, 54 + [0, 16, 26, 30, 28, 14, -2, -6, -2, 8, 18, 24][i]]) : s.row ? ROW.map((c, i) => [c, 128, 60 + i * 138.5, 60 + [0, 16, 26, 30, 28, 20, 8, -2, -6, -2, 8, 18, 24][i]]) : s.co;
  return `<!doctype html><meta charset=utf8><script src="/companions.js"></script><style>
 @font-face{font-family:Inter;src:url(/fonts/inter.woff2);font-weight:100 900}*{box-sizing:border-box}body{margin:0;width:1920px;height:1080px;overflow:hidden;position:relative;background:${p[0]};color:${p[3]};font-family:Inter}
 .a{position:absolute;display:block}#wave{left:0;bottom:0;width:1920px;height:300px}#head{left:0;right:0;top:84px;text-align:center;transform-origin:50% 60px}h1{margin:0;font-size:${s.hs || 116}px;line-height:1.05;font-weight:800;letter-spacing:-.048em}h1 span{display:inline-block;white-space:pre}
 #sub{margin:20px 0 0;font-size:41px;font-weight:500;letter-spacing:-.015em}#ui{left:0;top:0;width:560px;height:420px;transform-origin:0 0;filter:drop-shadow(0 13px 14px color-mix(in srgb,${p[3]} 32%,transparent))}#ui iframe{width:560px;height:420px;border:0;display:block}
 .co{transform-origin:50% 92%}.co svg{width:100%;height:100%;display:block}#cur{left:0;top:0;width:60px;height:60px;filter:drop-shadow(0 4px 6px rgba(0,0,0,.35))}#rip{width:90px;height:90px;margin:-45px;border-radius:50%;border:6px solid #fff;opacity:0}#cur,#rip,.ph,.pdf,#cover{pointer-events:none}
 .ph{border:10px solid #fff;border-radius:22px;background-size:cover;background-position:70% 60%;box-shadow:0 22px 40px color-mix(in srgb,${p[3]} 26%,transparent)}
 .pdf{background:#fff;border-radius:22px;width:230px;height:294px;padding:34px 28px;box-shadow:0 22px 40px color-mix(in srgb,${p[3]} 26%,transparent)}.pdf u{display:block;height:12px;border-radius:6px;background:#e3dcf4;margin-bottom:17px}.pdf u:nth-child(4){width:60%}.pdf em{position:absolute;left:28px;bottom:26px;font:800 46px Inter;letter-spacing:-.03em;color:#8d74e6}
 #phone{left:1370px;top:0;width:392px;height:830px;border-radius:62px;background:#17171a;padding:13px;box-shadow:0 40px 60px color-mix(in srgb,${p[3]} 34%,transparent),inset 0 0 0 3px #3a3a40}#phone div{width:366px;height:804px;border-radius:50px;overflow:hidden}#phone iframe{width:390px;height:858px;border:0;transform:scale(.9385);transform-origin:0 0}
 #phone s{position:absolute;left:50%;top:32px;width:18px;height:18px;margin-left:-9px;border-radius:9px;background:#000;box-shadow:0 0 0 2px #1d1d21}#cover{left:0;top:0;width:1920px;height:1500px}
 ${s.end ? '#head{top:505px}#ui{display:none}#sub{font-size:52px;margin-top:20px}' : ''}
 </style><svg id=wave class=a viewBox="0 0 1920 300" preserveAspectRatio="none"><path id=w1 fill="${p[1]}" d="M-200 120C60 40 520 30 860 90S1500 190 2120 70V400H-200Z"/><path id=w2 fill="${p[2]}" d="M-200 190C200 150 560 140 900 190S1560 240 2120 170V400H-200Z"/></svg>
 ${cos.map(([c, z, x, b]) => `<i class="a co" data-c="${c}" style="left:${x}px;bottom:${b}px;width:${z}px;height:${z}px"></i>`).join('')}${s.end ? '<i class="a co" data-c=pip id=big style="left:790px;bottom:612px;width:330px;height:330px"></i>' : ''}
 <div id=head class=a><h1>${s.h.split(' ').map((w, i, a) => `<span>${w}${i < a.length - 1 ? ' ' : ''}</span>`).join('')}</h1><div id=sub>${s.p}</div></div>
 ${s.photos ? ['rose', 'mint', 'lavender'].map((c, i) => `<div class="a ph" style="left:${[70, 150, 60][i]}px;top:${[392, 560, 724][i]}px;width:250px;height:195px;background-image:url(/w/${c}.jpg)"></div>`).join('') : ''}
 <div id=ui class=a><iframe name=n src="/index.html"></iframe></div>${s.pdfAt ? '<div class="a pdf" id=out style="left:1630px;top:440px"><u></u><u></u><u></u><u></u><em>PDF</em></div>' : ''}
 ${s.phone ? '<div id=phone class=a><s></s><div><iframe name=ph src="/phone.html"></iframe></div></div>' : ''}${(s.fly || []).map(([, c]) => c === 'pdf' ? '<div class="a pdf fl" style="left:0;top:0"><u></u><u></u><u></u><u></u><em>PDF</em></div>' : `<div class="a ph fl" style="left:0;top:0;width:230px;height:180px;background-image:url(/w/${c}.jpg)"></div>`).join('')}
 <i id=rip class=a></i><svg id=cur class=a viewBox="0 0 24 24"><path d="M4 2v17l4.6-4.3 2.9 6.6 3-1.3-2.9-6.5H18z" fill="#111" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>
 ${n ? `<svg id=cover class=a viewBox="0 0 1920 1500"><path id=c1 fill="${n[2]}" d="M-200 90C200 10 600 0 960 70S1640 150 2120 50V1700H-200Z"/><path id=c2 fill="${n[0]}" d="M-200 210C200 150 560 140 900 190S1560 240 2120 170V1900H-200Z"/></svg>` : ''}
 <script>document.querySelectorAll('.co').forEach((e)=>{e.innerHTML=COMPANIONS.find((x)=>x.id===e.dataset.c).svg});
 const $=(q)=>document.querySelector(q),$$=(q)=>[...document.querySelectorAll(q)],cl=(x)=>Math.max(0,Math.min(1,x)),io=(x)=>{x=cl(x);return x<.5?4*x**3:1-(-2*x+2)**3/2},outc=(x)=>1-(1-cl(x))**4,spr=(t)=>t<=0?0:1-Math.exp(-7.5*t)*Math.cos(12*t);
 const s=${JSON.stringify({ end: !!s.end, dur: s.dur, row: !!s.row, fly: s.fly || [], pdfAt: s.pdfAt || 0, next: !!s.next, tx: s.cx || 960 })};
 let hw=0; // headline width, read on the first frame: before that the font isn't loaded and the number is wrong
 function draw(t,o){ // everything on the stage is a plain function of time
  const up=outc(t/.7);$('#wave').style.transform='translateY('+(1-up)*320+'px)';$('#w1').setAttribute('transform','translate('+Math.sin(t*.9)*60+' 0)');$('#w2').setAttribute('transform','translate('+Math.sin(t*.9+2)*-50+' 0)');
  const beat=Math.abs(Math.sin(t*2*Math.PI))**1; $$('.co').forEach((e,i)=>{const d=s.end?(e.id==='big'?.1:.9+i*.06):s.row?.55+i*.075:.7+i*.25,k=spr(t-d),b=e.id==='big'?.55:1,h=(1-Math.min(1,k))*260,sq=.035*beat*b;e.style.transform='translateY('+(k<1?h:-(k-1)*90)+'px) scale('+(1+sq)+','+(1-sq)+')';e.style.opacity=t<d?0:1});
  $$('h1 span').forEach((e,i)=>{const k=spr(t-(s.end?.35:.08)-i*.1);e.style.transform='translateY('+(1-k)*90+'px) scale('+(.7+.3*k)+')';e.style.opacity=cl((t-(s.end?.35:.08)-i*.1)*8)});
  if(!s.end){if(!hw)hw=$$('h1 span').reduce((w,e)=>w+e.offsetWidth,0);const m=io((t-.75)/.45),big=Math.min(1.18,1640/hw);$('#head').style.transform='translateY('+(1-m)*330+'px) scale('+(big+(1-big)*m)+')'}
  const sb=outc((t-(s.end?.8:1.15))/.45);$('#sub').style.opacity=sb*.8;$('#sub').style.transform='translateY('+(1-sb)*18+'px)';
  const u0=spr(t-.95),u=u0>1?1+(u0-1)*.25:u0,k=${K}*o.cam*(.8+.2*u);$('#ui').style.transform='translate('+(s.tx-280*k)+'px,'+(${TOP}-8*k+(1-u)*820)+'px) scale('+k+')';$('#ui').style.opacity=t<.95?0:1;
  $$('.ph:not(.fl)').forEach((e,i)=>{const a=spr(t-.95-i*.12),f=io((t-1.55-i*.07)/.38),x=960-(70+125)-i*20,y=560-(392+100)-i*150;e.style.transform='translate('+(x*f-(1-Math.min(1,a))*420)+'px,'+y*f+'px) rotate('+([-9,6,-4][i]*(1-f))+'deg) scale('+(1-.72*f)+')';e.style.opacity=t<.95?0:1-cl((f-.86)*8)});
  const ou=$('#out');if(ou){const a=spr(t-s.pdfAt);ou.style.transform='translateX('+(1-Math.min(1,a))*-330+'px) rotate('+(7*a)+'deg) scale('+(.35+.65*a)+')';ou.style.opacity=cl((t-s.pdfAt)*10)}
  const ph=$('#phone');if(ph){const a=spr(t-1.15);ph.style.transform='translate('+(1-a)*640+'px,'+(338)+'px) rotate('+(1-a)*8+'deg)';ph.style.opacity=t<1.15?0:1}
  $$('.fl').forEach((e,i)=>{const T=s.fly[i][0],f=io((t-T)/.52),x=1450+(560-1450)*f,y=640-Math.sin(f*Math.PI)*250+(-110)*f;e.style.transform='translate('+x+'px,'+y+'px) rotate('+(-14*f+6)+'deg) scale('+(.55+.5*Math.sin(f*Math.PI)-.25*f)+')';e.style.opacity=t<T?0:cl((t-T)*12)*(1-cl((f-.88)*9))});
  const c=$('#cur');if(o.pos){c.style.transform='translate('+(o.pos.x-9)+'px,'+(o.pos.y-6)+'px) scale('+(o.rk>=0&&o.rk<.35?.86:1)+')'}else c.style.display='none';
  const r=$('#rip');if(o.rk>=0&&o.rk<1){r.style.left=o.rx+'px';r.style.top=o.ry+'px';r.style.opacity=(1-o.rk)*.9;r.style.transform='scale('+(.3+o.rk)+')'}else r.style.opacity=0;
  if(s.next){const a=(t-(s.dur-.5))/.5;$('#c1').setAttribute('transform','translate(0 '+(1120-1500*io((a+.16)/1.0))+')');$('#c2').setAttribute('transform','translate(0 '+(1120-1420*io(a/1.0))+')')}
 }</script>`; };

async function render(browser, name) {
  const s = scenes[name], base = `http://127.0.0.1:${srv.address().port}`, ctx = await browser.newContext({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: SCALE });
  await ctx.addInitScript({ path: __dirname + '/clock.js' }); const p = await ctx.newPage(), errs = []; p.on('pageerror', (e) => errs.push(e.message));
  fs.writeFileSync(`${D}/_t_${name}.html`, html(s)); await p.goto(`${base}/v/_t_${name}.html`); await p.evaluate(() => document.fonts.ready); const fr = p.frame({ name: 'n' }), ph = p.frame({ name: 'ph' });
  await fr.addStyleTag({ content: 'html,body{background:transparent!important}.tabs button::after{display:none!important}#notch{box-shadow:none!important}.ph-item:not(:first-child){animation:none!important}' });
  if (ph) await ph.addStyleTag({ content: `body{padding-top:64px!important;font-family:Inter!important}@font-face{font-family:Inter;src:url(/fonts/inter.woff2);font-weight:100 900}` });
  await fr.evaluate(({ s, cover, qr, LRC }) => {
    document.fonts.load('600 12px Inter');
    window.song = { track_id: 'z', title: 'Midnight Drive', artist: 'Neon Harbour', app: 'Music', art: cover, playing: s.playing, can_seek: true, position_ms: s.pos || 57000, duration_ms: 214000, updated_at_ms: Date.now() };
    Object.assign(answers, { get_media: () => window.song, lyrics_get: () => ({ synced: LRC }), recent_apps: () => ['Code', 'Music', 'Chrome', 'Explorer'].map((name, pid) => ({ name, pid })), sys_stats: () => ({ cpu: 12, ram: 41, battery: { percent: 82, plugged: true, charging: true } }),
      connection: (a) => ({ enabled: a.kind === 'wifi' || !!window.bt, label: a.kind === 'wifi' ? 'Studio 5G' : window.bt ? 'Headphones' : 'Off' }), set_radio: (a) => { window.bt = a.enabled; },
      media_control: () => { const m = window.song; window.song = { ...m, position_ms: livePos(m), playing: !m.playing, updated_at_ms: Date.now() }; setTimeout(() => fire('media', window.song), 60); },
      phone_start: () => ({ url: 'http://192.168.1.23:47822/x', qr }), pdf_run: () => new Promise((ok) => setTimeout(() => ok({ message: 'Saved photos.pdf', detail: '3 pages · 2.1 MB', output: 'x' }), 1250)) });
    fire('settings', { ...state.settings, agents_asked: true, hidden_tabs: ['capture'], ...(s.set || {}) }); state.tab = s.tab; fire('media', window.song); fire('power', { percent: 82, plugged: true, charging: true }); state.charge = null;
    if (s.tab === 'phone') startPhone();
    if (s.clips) fire('clipboard', [{ id: 4, text: 'Flight lands at 18:45, terminal 3' }, { id: 3, text: 'https://example.com/docs/getting-started' }, { id: 2, text: 'npm install && npm run dev' }, { id: 1, text: 'Meeting moved to 3:30 tomorrow, same room' }]);
    if (s.tasks) { tasks = [{ id: 3, text: 'Send the invoice', done: false }, { id: 2, text: 'Book the train', done: false }, { id: 1, text: 'Water the plants', done: true }]; renderTasks(); }
    document.documentElement.classList.remove('intro'); render(); }, { s: { ...s, at: 0 }, cover, qr, LRC });
  const done = new Set(), once = (k) => !done.has(k) && done.add(k);
  for (const [k, on] of s.hover || []) if (k < 0 && once('h' + k)) await fr.evaluate((on) => fire('hover', on), on);
  for (let i = 0; i < 60; i++) await fr.evaluate(() => __tick(16.6667));
  if (process.env.CHECK) { const q = await p.evaluate(() => { let l = 1e9, r = -1e9; for (let i = 0; i < 120; i++) { draw(i / 60, { cam: 1, pos: null, rk: -1 }); for (const e of document.querySelectorAll('h1 span')) { if (+e.style.opacity < .02) continue; const b = e.getBoundingClientRect(); l = Math.min(l, b.left); r = Math.max(r, b.right); } } return [Math.round(l), Math.round(1920 - r)]; }); console.log(name, 'headline gap left/right', q.join(' / '), Math.min(...q) < 60 ? 'TOO CLOSE' : 'ok'); await ctx.close(); fs.unlinkSync(`${D}/_t_${name}.html`); return; }
  const ff = spawn('ffmpeg', ['-v', 'error', '-y', '-f', 'image2pipe', '-framerate', String(FPS / STEP), '-c:v', 'mjpeg', '-i', '-', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '12', '-pix_fmt', 'yuv420p', '-r', '60', `${D}/tr_${name}.mp4`], { stdio: ['pipe', 'inherit', 'inherit'] });
  const camAt = (t) => { let v = s.cam[0][1]; for (const [k, z] of s.cam.slice(1)) v += (z - v) * ease((t - k) / .42); return v; }, tx = s.cx || 960, missing = [];
  let pos = s.cur.length ? { x: s.cur[0][2], y: s.cur[0][3] } : null, seg = null, ci = 1, rip = null; const N = Math.round(s.dur * FPS);
  for (let i = 0; i < N; i++) { const t = i / FPS, cam = camAt(t);
    if (pos && ci < s.cur.length && t >= s.cur[ci][0]) { const [T, d, x, y] = s.cur[ci++]; let to = { x, y };
      if (typeof x === 'string') { const r = await fr.evaluate((q) => { const e = [...document.querySelectorAll(q)].find((e) => e.getBoundingClientRect().width); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; }, x); const k = K * camAt(T + d + .3); if (r) to = { x: tx - 280 * k + r.x * k, y: TOP - 8 * k + r.y * k }; else { missing.push(x); to = pos; } }
      seg = { t: T, d, a: { ...pos }, b: to }; }
    if (seg) { const k = ease((t - seg.t) / seg.d); pos = { x: seg.a.x + (seg.b.x - seg.a.x) * k, y: seg.a.y + (seg.b.y - seg.a.y) * k - Math.sin(k * Math.PI) * 24 }; if (t > seg.t + seg.d) seg = null; }
    if (pos) await p.mouse.move(pos.x, pos.y);
    for (const [k, on] of s.hover || []) if (t >= k && once('h' + k)) await fr.evaluate((on) => fire('hover', on), on);
    for (const [k, j] of s.at || []) if (t >= k && once('a' + k)) await fr.evaluate((f) => { (0, eval)('(' + f + ')')(); }, j);
    if (s.swap) for (let q = 0; q < s.swap.length; q++) if (t >= 1 + q * .5 && once('s' + q)) await fr.evaluate((c) => fire('settings', { ...state.settings, companion: c }), s.swap[q]);
    if (ph) for (const [q, [T, c]] of s.fly.entries()) { if (t >= T - .75 && once('p' + q)) await ph.evaluate(({ q, c }) => { (window.rows ||= [])[q] = addRow(c === 'pdf' ? 'Lecture notes week 4.pdf' : 'IMG_204' + (q + 1) + '.jpg', '0%'); }, { q, c });
        if (t >= T - .7 && t < T + .45) await ph.evaluate(({ q, v }) => { const r = rows[q], b = r.querySelector('.bar i'); if (b) { b.style.width = v + '%'; r.querySelector('.state').textContent = v + '%'; } }, { q, v: Math.round(100 * clamp((t - T + .7) / 1.1)) }); if (t >= T + .48 && once('d' + q)) await ph.evaluate((q) => { const r = rows[q]; r.classList.add('ok'); r.querySelector('.state').textContent = '✓ Sent'; r.querySelector('.bar').remove(); }, q); }
    for (const k of s.click || []) if (t >= k && once('c' + k)) { rip = { t, ...pos }; await p.mouse.click(pos.x, pos.y); }
    await fr.evaluate((t) => { if (state.media?.playing) { const b = (t * 2) % 1; fire('level', .28 + .55 * Math.exp(-b * 4) + .16 * Math.sin(t * 9.1) * Math.sin(t * 3.3)); } }, t);
    for (const f of [fr, ph, p]) if (f) await f.evaluate((ms) => __tick(ms), 1000 / FPS);
    if (i % STEP) continue;
    await p.evaluate(({ t, o }) => draw(t, o), { t, o: { cam, pos, rk: rip ? (t - rip.t) / .4 : -1, rx: rip?.x, ry: rip?.y } });
    const buf = await p.screenshot({ type: 'jpeg', quality: 96 }); if (!ff.stdin.write(buf)) await new Promise((r) => ff.stdin.once('drain', r)); }
  ff.stdin.end(); await new Promise((r) => ff.on('close', r)); await ctx.close(); fs.unlinkSync(`${D}/_t_${name}.html`); console.log(name, N, errs.length ? 'ERRORS ' + [...new Set(errs)].slice(0, 3) : 'ok', missing.length ? 'MISSING ' + missing : '');
}
if (process.argv[2] === '--json') { console.log(JSON.stringify(Object.entries(scenes).map(([n, s]) => ({ n, dur: s.dur, click: s.click || [], at: (s.at || []).map((a) => a[0]), hover: (s.hover || []).filter((h) => h[0] > 0).map((h) => h[0]), fly: (s.fly || []).map((f) => f[0]), pdfAt: s.pdfAt, swap: (s.swap || []).map((_, i) => 1 + i * .5), words: s.h.split(' ').length, end: s.end, row: s.row })))); process.exit(); }
srv.listen(0, '127.0.0.1', async () => { const want = process.argv.slice(2), b = await chromium.launch(), t = Date.now(); await Promise.all((want.length ? want : Object.keys(scenes)).map((n) => render(b, n).catch((e) => console.log(n, 'FAILED', e.message.slice(0, 400))))); console.log(((Date.now() - t) / 1000).toFixed(0) + ' s'); await b.close(); srv.close(); });
