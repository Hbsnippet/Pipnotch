// Pipnotch commercial: every time in the film lives here (seconds). 120 BPM, so one beat = 0.5 s.
// Used by three things: the page that draws (stage.js), the renderer (render.js) and the sound (sound.py, through `node render.js --cues`).
(function (root) {
  const DUR = 35;
  const cl = (x) => Math.max(0, Math.min(1, x));
  const E = {
    out: (x) => 1 - (1 - cl(x)) ** 4,                                                // arrives fast, settles long
    in: (x) => cl(x) ** 3,                                                           // leaves faster and faster
    io: (x) => { x = cl(x); return x < .5 ? 8 * x ** 4 : 1 - (-2 * x + 2) ** 4 / 2; }, // travels inside the shot
    soft: (x) => { x = cl(x); return x * x * (3 - 2 * x); },
    lin: cl,
    spring: (x) => x <= 0 ? 0 : 1 - Math.exp(-6.2 * x) * Math.cos(9.5 * x),            // small overshoot
  };
  // Keyframes: [start value, [time, seconds, value, ease], ...]
  const kf = (l, t) => { let v = l[0]; for (const [k, d, to, e] of l.slice(1)) { if (t < k) break; v += (to - v) * E[e || 'out']((t - k) / d); } return v; };

  // The one line of text. A new line selects the old one and types over it, like a real text field.
  const LINES = [
    { t: -.35, text: 'Great ideas need r', cps: 12, size: 150, squash: true },
    { t: 4.12, text: 'Where was I?', cps: 24, size: 150 },
    { t: 10.05, text: 'The small stuff lives up here.', cps: 42, size: 112 },
    { t: 12.05, text: 'Skip a song.', cps: 32, size: 118 },
    { t: 14.1, text: 'Find what you copied.', cps: 36, size: 118 },
    { t: 15.5, text: 'Gate B14, boards 6:40 pm', paste: true, size: 118 },
    { t: 17.1, text: 'Catch photos from your phone.', cps: 44, size: 92 },
    { t: 20.1, text: 'Make them one PDF.', cps: 36, size: 118 },
    { t: 23.15, text: 'Your AI agent needs a yes.', cps: 40, size: 118 },
    { t: 24.6, text: 'Yes.', cps: 20, size: 170 },
    { t: 26, text: 'Make it yours.', cps: 40, size: 130 },
    { t: 28.35, text: 'Great ideas need room.', cps: 22, size: 150, room: 29.5, end: 31.6 },
  ];
  const typeAt = (l, i) => l.paste ? l.t : l.room && i >= 17 ? l.room + (i - 17) / 11 : l.t + i / l.cps;
  // Centre of the line: it moves down when the notch opens above it.
  const lineX = (t) => kf([960, [17, .7, 735, 'io'], [19.32, .5, 960, 'io']], t);
  const lineY = (t) => kf([540, [10.95, .55, 868, 'spring'], [23.13, .5, 620, 'out'], [24.95, .5, 560, 'out'], [26, .01, 870], [28, .6, 560, 'out']], t);

  // Paper colours. `flood` pages open as a circle from the thing that was clicked; `cut` pages just switch.
  const PASTEL = ['#ffc48c', '#a8d9c1', '#f8aeb8', '#b4d2f9', '#f3da86', '#cbbdf6', '#9edcd5', '#ffb8a2'];
  const PAGES = [
    { t: -1, bg: '#f8f2e9', ink: '#231d2e', hot: '#e0607c' },
    { t: 12.5, bg: '#ffb27a', ink: '#2b1626', hot: '#c23350' },
    { t: 14, bg: '#f3d76c', ink: '#2a2110', hot: '#c2571a' },
    { t: 17, bg: '#a6cef9', ink: '#13233f', hot: '#2f5fe0' },
    { t: 20, bg: '#f99fac', ink: '#33101f', hot: '#a5163f' },
    { t: 23, bg: '#3b2e66', ink: '#fbf4ea', hot: '#ffb27a' },
    { t: 24.5, bg: '#c8baf5', ink: '#1f1838', hot: '#5b3fc4' },
    ...PASTEL.map((bg, i) => ({ t: 26 + i * .25, bg, ink: '#241c30', hot: '#241c30', cut: true })),
    { t: 28, bg: '#f8f2e9', ink: '#231d2e', hot: '#e0607c' },
  ];
  const BUDDIES = ['duckling', 'octo', 'sprout', 'acorn', 'puff', 'stack', 'moo', 'pip'];

  // The windows that interrupt. Each one lands on a beat and takes room away from the sentence.
  // side: which edge of the gap it pushes. dx/dy: shift along that edge. out: when the notch swallows it.
  const WINS = [
    { id: 'w01', t: 1.5, side: 'l', d: -10, s: 1.12, r: -1.5, out: 6.75 },
    { id: 'w06', t: 2, side: 'r', d: 20, s: 1.12, r: 1.2, out: 6.875 },
    { id: 'w04', t: 2.5, side: 't', d: 30, s: 1.1, r: .8, out: 6.125 },
    { id: 'w02', t: 2.75, side: 'b', d: -40, s: 1.1, r: -.8, out: 6.25 },
    { id: 'w05', t: 3, side: 'bl', d: 0, s: 1.05, r: 2, out: 6.5 },
    { id: 'w09', t: 3.25, side: 'tr', d: 0, s: 1.05, r: -2, out: 6.375 },
    { id: 'w10', t: 3.5, side: 'br', d: 0, s: 1.05, r: 1.6, out: 6.625 },
    { id: 'w03', t: 3.75, side: 'tl', d: 0, s: 1.05, r: -1.8, out: 7 },
  ];
  const GAP = {
    l: [-40, [1.5, .5, 440, 'spring'], [3, .4, 560, 'spring'], [3.75, .4, 685, 'spring'], [7.05, .5, -40, 'io']],
    r: [1960, [2, .5, 1480, 'spring'], [3.25, .4, 1350, 'spring'], [3.5, .4, 1235, 'spring'], [7.05, .5, 1960, 'io']],
    t: [-40, [2.5, .5, 420, 'spring'], [3.25, .4, 450, 'spring'], [3.75, .4, 476, 'spring'], [6.3, .4, -40, 'io']],
    b: [1120, [2.75, .5, 650, 'spring'], [3, .4, 625, 'spring'], [3.5, .4, 604, 'spring'], [6.4, .4, 1120, 'io']],
  };
  const gap = (t) => ({ l: kf(GAP.l, t), r: kf(GAP.r, t), t: kf(GAP.t, t), b: kf(GAP.b, t) });

  // The real app: how big it is drawn, where its centre is and how far its top edge is from the top.
  const PILL_IN = 6;
  const uiAt = (t) => ({
    k: kf([2.42, [7.15, .7, 2.9, 'io'], [9.6, .01, 2.42], [10.95, 1.05, 2.5, 'soft'], [12.0, .5, 2.86, 'io'], [13.45, .55, 2.5, 'io'], [16.4, .6, 2.3, 'io'], [19.32, .5, 2.45, 'io'], [23, .4, 2.75, 'io'], [24.7, .5, 3.3, 'io'], [26, .01, 7.4], [26.02, 2, 8, 'lin'], [28, .6, 2.42, 'io']], t),
    x: lineX(t),
    y: kf([-120, [PILL_IN - .16, .16, 19, 'in'], [24.7, .5, 90, 'io'], [26, .01, 330], [28, .6, 19, 'io']], t),
  });
  // Notch blown up until it fills the screen, 0..1
  const black = (t) => t < 20 ? kf([0, [7.63, .36, 1, 'io'], [9.68, .4, 0, 'io']], t) : kf([0, [31, .42, 1, 'io']], t);

  // Mouse: [start, seconds, target] (a selector inside the app, or [x, y])
  const CUR = { from: [1500, 1160], moves: [
    [10.3, .62, '#notch'], [11.55, .62, '[data-hm-media="next"]'], [13.4, .52, '[data-tab="clip"]'], [14.6, .55, '.view.clip .shelf .copy-card'],
    [16.35, .55, '[data-tab="phone"]'], [17.35, .6, [1220, 700]], [19.35, .58, '[data-tab="tools"]'], [20.06, .36, [236, 812]], [20.46, .44, '.view.tools'], [21.12, .54, '[data-tool="images"]'],
    [22.2, .6, [1330, 740]], [23.65, .7, '.ask .allow'], [25.1, .6, [1560, 1200]]] };
  const CLICKS = [12.5, 14, 15.25, 17, 20, 21.75, 24.5];
  const DRAG = { show: 19.7, grab: 20.45, drop: 20.9 };
  const FLY = [[18, 'rose'], [18.5, 'mint'], [18.75, 'lavender']];   // photo leaves the phone; lands .45 s later
  const FLYDUR = .45, PDF = 22.25, GULP = .34;

  // Rings that run through the dots of the paper: [time, x, y, strength]
  const RIPPLES = [...WINS.map((w) => [w.t + .05, { l: 440, r: 1480 }[w.side] || (/l/.test(w.side) ? 500 : /r/.test(w.side) ? 1420 : 960), /t/.test(w.side) ? 400 : /b/.test(w.side) ? 680 : 540, 26]),
    [PILL_IN, 960, 40, 46], [7.6, 960, 40, 30], [10.95, 960, 60, 34], [15.5, 960, 868, 30], [18.45, 735, 300, 22], [18.95, 735, 300, 22], [19.2, 735, 300, 22], [20.92, 960, 300, 28], [22.25, 960, 500, 28], [25, 960, 90, 26], [28.02, 960, 60, 40], [29.5, 1330, 560, 26], [29.95, 1500, 560, 60]];

  // Seconds where things move fast: these frames are drawn several times and averaged = real motion blur.
  // A third number = more drawings per frame, for the very fastest moves.
  const BLUR = [[1.42, 1.6, 12], [1.6, 1.75], [1.9, 2.1, 12], [2.1, 2.2], [2.4, 2.6, 12], [2.6, 4.02, 9], [4, 4.3], [5.68, 6.05], [6.1, 7.6], [7.63, 8, 14], [8, 8.4, 9], [8.4, 8.7], [9.65, 10.1, 14], [10.4, 10.9], [10.98, 11.4], [11.65, 12.1], [12.5, 12.95], [13.45, 13.85], [14, 14.45], [14.7, 15.1], [15.27, 15.55], [16.4, 17.7], [18, 19.2], [19.35, 21.0], [21.2, 21.6], [22.25, 23.8], [23.8, 24.3], [24.5, 25.6], [27.98, 28.6], [29.95, 30.4], [31, 31.45, 14], [31.45, 31.9, 9]];
  const drawings = (t) => { const b = BLUR.find(([a, z]) => t >= a && t <= z); return b ? b[2] || 5 : 1; };

  const T = { DUR, E, cl, kf, LINES, typeAt, lineX, lineY, PAGES, BUDDIES, WINS, gap, uiAt, black, CUR, CLICKS, DRAG, FLY, FLYDUR, PDF, GULP, PILL_IN, RIPPLES, drawings };
  if (typeof module !== 'undefined') module.exports = T; else root.T = T;
})(this);
