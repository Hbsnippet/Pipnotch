// One finished frame. Fast movement is sampled many times while the "shutter" is open and averaged in linear light, like a real camera.
const sharp = require('../out/film/node_modules/sharp'); const SHUTTER = .5 / 60; // 180 degrees
const LIN = new Float32Array(256).map((_, i) => ((i / 255) <= .04045 ? i / 255 / 12.92 : ((i / 255 + .055) / 1.055) ** 2.4)), OUT = new Uint8Array(4097).map((_, i) => { const x = i / 4096; return Math.round(255 * (x <= .0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - .055)); });
const cdp = new WeakMap(); const snap = async (p) => { let c = cdp.get(p); if (!c) cdp.set(p, c = await p.context().newCDPSession(p)); return Buffer.from((await c.send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true })).data, 'base64'); };
const frame = async (p, t, { blur = true, max = 36, step = 6 } = {}) => {
  let n = 1; if (blur) { const d = await p.evaluate(([a, b]) => __speed(a, b), [t, t + SHUTTER]); n = d < 1.5 ? 1 : Math.min(max, Math.max(4, Math.ceil(d / step))); }
  if (n === 1) { await p.evaluate((x) => __seek(x), t); return { data: await snap(p), n }; }
  let acc, info; const cut = await p.evaluate(([a, b]) => { for (const s of SCENES) if (s.to > a + 1e-6 && s.to < b) return s.to - 1e-4; return b; }, [t, t + SHUTTER]); // never blur across a cut
  for (let i = 0; i < n; i++) { await p.evaluate((x) => __seek(x), t + (cut - t) * (i + .5) / n); const r = await sharp(await snap(p)).removeAlpha().raw().toBuffer({ resolveWithObject: true }); info = r.info; const d = r.data; acc ||= new Float32Array(d.length); for (let k = 0; k < d.length; k++) acc[k] += LIN[d[k]]; }
  const out = Buffer.allocUnsafe(acc.length), m = 4096 / n; for (let k = 0; k < out.length; k++) out[k] = OUT[(acc[k] * m + .5) | 0]; return { data: out, raw: { width: info.width, height: info.height, channels: 3 }, n };
};
module.exports = { frame };
