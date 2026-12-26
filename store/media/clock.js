// Virtual clock: the page only moves when __tick(ms) is called, so every video frame is exactly 1/60 s.
(() => {
  let now = 0, id = 1; const T0 = new Date(2026, 11, 24, 10, 42, 0).getTime(), D = Date, timers = new Map(); let rafs = new Map();
  window.Date = class extends D { constructor(...a) { if (a.length) super(...a); else super(T0 + now); } static now() { return T0 + now; } };
  performance.now = () => now;
  window.setTimeout = (f, ms = 0, ...a) => { timers.set(id, { f, a, at: now + Math.max(0, +ms || 0) }); return id++; };
  window.setInterval = (f, ms = 0, ...a) => { const e = Math.max(4, +ms || 0); timers.set(id, { f, a, at: now + e, every: e }); return id++; };
  window.clearTimeout = window.clearInterval = (i) => { timers.delete(i); };
  window.requestAnimationFrame = (f) => { rafs.set(id, f); return id++; };
  window.cancelAnimationFrame = (i) => { rafs.delete(i); };
  const born = new WeakMap(); let seed = 7; Math.random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const anims = () => { for (const a of document.getAnimations()) {
    if (!born.has(a)) { if (a.playState === 'paused') continue; a.pause(); a.currentTime = 0; born.set(a, now); continue; }
    if (a.playState === 'finished') continue;
    const t = now - born.get(a), end = a.effect.getComputedTiming().endTime;
    if (t >= end && isFinite(end)) a.finish(); else a.currentTime = t; } };
  window.__tick = (dt) => { const to = now + dt;
    for (;;) { let n = null; for (const [k, t] of timers) if (t.at <= to && (!n || t.at < n[1].at)) n = [k, t]; if (!n) break;
      now = Math.max(now, n[1].at); if (n[1].every) n[1].at = now + n[1].every; else timers.delete(n[0]); if (typeof n[1].f === 'function') n[1].f(...n[1].a); }
    now = to; const r = rafs; rafs = new Map(); for (const f of r.values()) f(now); anims(); };
  window.calls = []; window.events = {}; window.answers = {};
  window.__TAURI__ = { event: { listen(n, cb) { (events[n] ||= []).push((p) => cb({ payload: p })); return Promise.resolve(() => {}); } },
    core: { invoke(c, a) { calls.push(c); const h = answers[c]; return Promise.resolve(h ? h(a) : null); } }, app: { getVersion: async () => '0.1.13' } };
  window.fire = (n, p) => (events[n] || []).forEach((f) => f(p));
})();
