// Version 2 of the commercial, "calm": same story and same clicks as ../timeline.js, but ONE pale colour world, soft words,
// split screens and a camera that glides instead of colour floods. 120 BPM (a beat = 0.5 s). Read by calm/stage.js, ../render.js and calm/sound.py.
(function (root) {
  const DUR = 35, cl = (x) => Math.max(0, Math.min(1, x));
  const E = {
    out: (x) => 1 - (1 - cl(x)) ** 4, in: (x) => cl(x) ** 3, lin: cl, soft: (x) => { x = cl(x); return x * x * (3 - 2 * x); },
    io: (x) => { x = cl(x); return x < .5 ? 4 * x ** 3 : 1 - (-2 * x + 2) ** 3 / 2; },
    glide: (x) => { x = cl(x); return 1 - (1 - x) ** 3.2 * (1 + 2.2 * x); },                 // soft start, very long settle
    spring: (x) => x <= 0 ? 0 : 1 - Math.exp(-6.5 * x) * Math.cos(7 * x),                     // hardly any overshoot
  };
  const kf = (l, t) => { let v = l[0]; for (const [k, d, to, e] of l.slice(1)) { if (t < k) break; v += (to - v) * E[e || 'glide']((t - k) / d); } return v; };

  // Text. Words come in one after the other (violet and soft, then dark and sharp) and leave together.
  const TEXTS = [
    { t: -.34, out: 3.98, lines: ['Great ideas need'], x: 960, y: 540, size: 118, gap: true, step: .3 },
    { t: 4.3, out: 7.45, lines: ['Where was I?'], x: 960, y: 540, size: 118, gap: true, step: .13 },
    { t: 8.05, out: 9.3, lines: ['Meet Pipnotch'], x: 960, y: 300, size: 138, step: .16 },
    { t: 8.5, out: 9.3, lines: ['A little notch for your Windows PC'], x: 960, y: 800, size: 48, step: .05, dim: true },
    { t: 10.1, out: 11.55, lines: ['The small stuff lives up here.'], x: 960, y: 820, size: 96, step: .09 },
    { t: 11.95, out: 13.85, lines: ['Skip', 'a song.'], x: 112, y: 540, size: 118, left: true, step: .1 },
    { t: 14.4, out: 15.42, lines: ['Find what', 'you copied.'], x: 1372, y: 540, size: 86, left: true, step: .08 },
    { t: 17.35, out: 19.65, lines: ['Catch photos from your phone.'], x: 735, y: 850, size: 80, step: .09 },
    { t: 20.35, out: 22.75, lines: ['Make them', 'one PDF.'], x: 104, y: 470, size: 92, left: true, step: .1 },
    { t: 23.3, out: 24.5, lines: ['Your AI agent needs a yes.'], x: 960, y: 800, size: 96, step: .07 },
    { t: 24.66, out: 25.85, lines: ['Yes.'], x: 960, y: 640, size: 170, step: .1 },
    { t: 26.25, out: 27.9, lines: ['Make it yours.'], x: 960, y: 800, size: 118, step: .11 },
    { t: 28.5, out: 31, lines: ['Great ideas need room.'], x: 960, y: 540, size: 128, step: .2, room: 29.5 },
  ];
  const wordAt = (l, i) => l.room && i === 3 ? l.room : l.t + i * l.step;

  // The paper: top and bottom colour. It drifts between close neighbours, so slowly that you feel it more than see it.
  const LOOK = [[-1, '#f5f2fa', '#d8d2ee'], [9, '#f4f1fa', '#d5d3f0'], [14, '#f7f2f8', '#dfd3ea'], [18, '#f2f3fb', '#cfd6f0'], [22, '#f7f1f7', '#e2d3e8'], [26, '#f4f1fb', '#d6cff0'], [30, '#f7f4fb', '#dcd5ef']];
  const INK = '#17131f', HOT = '#6a4be0';
  // The lighter half of a split screen: left edge, right edge, how visible
  const panel = (t) => ({ l: kf([1920, [11.6, .85, 640], [14.05, .9, 0], [20.02, .01, 1920], [20.03, .85, 640], [23, .7, 1920]], t), r: kf([1920, [14.05, .9, 1280], [17.05, .8, 0], [20.02, .01, 1920]], t) });

  const BUDDIES = ['duckling', 'octo', 'sprout', 'pip'], BUDDY_STEP = .5;
  // Windows that crowd the sentence. d = shift along the edge, z = depth (bigger = nearer), out = when it goes into the notch.
  const WINS = [
    { id: 'w01', t: 1.35, side: 'l', d: -30, s: 1.02, out: 6.5 }, { id: 'w06', t: 1.75, side: 'r', d: 40, s: 1.02, out: 6.62 },
    { id: 'w04', t: 2.15, side: 't', d: 40, s: .98, out: 6.05 }, { id: 'w02', t: 2.45, side: 'b', d: -50, s: .98, out: 6.15 },
    { id: 'w05', t: 2.7, side: 'bl', d: 0, s: 1.1, out: 6.38 }, { id: 'w09', t: 2.95, side: 'tr', d: 0, s: 1.1, out: 6.26 },
    { id: 'w10', t: 3.15, side: 'br', d: 0, s: 1.14, out: 6.74 }, { id: 'w03', t: 3.35, side: 'tl', d: 0, s: 1.14, out: 6.86 },
  ];
  const gap = (t) => ({
    l: kf([-60, [1.35, 1, 380], [2.7, .9, 520], [3.35, 1, 610], [4, 2, 590, 'soft'], [6.85, .7, -60]], t), r: kf([1980, [1.75, 1, 1540], [2.95, .9, 1390], [3.15, 1, 1310], [4, 2, 1330, 'soft'], [6.85, .7, 1980]], t),
    t: kf([-60, [2.15, 1, 390], [2.95, .9, 430], [3.35, 1, 452], [4, 2, 440, 'soft'], [6.2, .8, -60]], t), b: kf([1140, [2.45, 1, 690], [2.7, .9, 648], [3.15, 1, 628], [4, 2, 640, 'soft'], [6.3, .8, 1140]], t) });

  // The real app: size, centre, top edge. One long gliding camera, never a cut.
  const PILL_IN = 5.95;
  const uiAt = (t) => ({
    k: kf([2.3, [7.5, .85, 6.6], [9.45, .85, 2.4], [10.95, .7, 2.5, 'soft'], [11.6, .85, 2.32], [12.5, 1.5, 2.4, 'soft'], [14.05, .85, 2.1], [15, 2, 2.15, 'soft'], [17.05, .85, 2.16], [20.02, .8, 2.3], [21, 2, 2.36, 'soft'], [23, .7, 2.9], [24.7, .8, 3.4], [25.85, .9, 6.7], [26.8, 1.1, 6.95, 'soft'], [27.9, .95, 2.3], [31, .95, 1.36]], t),
    x: kf([960, [11.6, .85, 1280], [14.05, .85, 640], [17.05, .85, 735], [20.02, .8, 1280], [23, .7, 960]], t),
    y: kf([-120, [PILL_IN - .5, .75, 24, 'spring'], [7.5, .85, 460], [9.45, .85, 24], [11.6, .85, 256], [17.05, .85, 200], [20.02, .8, 256], [23, .7, 250], [24.7, .8, 330], [25.85, .9, 400], [27.9, .95, 24], [31, .95, 244]], t),
  });
  // Round chips that come out of the notch and go back in: what it does, at a glance
  const CHIPS = [['media', 250, 640], ['clip', 420, 480], ['phone', 340, 830], ['tools', 1670, 640], ['agents', 1500, 480], ['timer', 1580, 830]];

  const CUR = { from: [1500, 1160], moves: [
    [10.25, .68, '#notch'], [11.72, .72, '[data-hm-media="next"]'], [13.35, .6, '[data-tab="clip"]'], [14.55, .66, '.view.clip .shelf .copy-card'],
    [16.3, .64, '[data-tab="phone"]'], [17.35, .7, [1290, 760]], [19.3, .64, '[data-tab="tools"]'], [20.06, .36, [236, 850]], [20.46, .44, '.view.tools'], [21.1, .58, '[data-tool="images"]'],
    [22.2, .7, [1180, 900]], [23.6, .8, '.ask .allow'], [25.1, .7, [1560, 1200]]] };
  const CLICKS = [12.5, 14, 15.25, 17, 20, 21.75, 24.5], DRAG = { show: 19.75, grab: 20.45, drop: 20.9 };
  const FLY = [[18, 'rose'], [18.5, 'mint'], [18.8, 'lavender']], FLYDUR = .6, PDF = 22.25, GULP = .55, PASTE = 15.55;

  // Seconds that are drawn several times per frame (motion blur). Third number = how many times.
  const BLUR = [[9.45, 9.9, 10], [15.27, 15.55, 14], [20.06, 20.45, 12], [1.35, 1.6], [1.75, 2.0], [2.15, 2.4], [2.45, 3.6], [6.05, 7.4], [7.5, 8.1], [9.45, 10.05], [10.35, 10.85], [10.95, 11.35], [11.6, 12.3], [13.5, 13.85], [14.05, 14.6], [14.7, 15.1], [15.27, 15.6], [16.45, 16.85], [17.05, 17.75], [18, 19.4], [19.4, 21], [21.2, 21.6], [22.25, 22.8], [23, 23.6], [23.75, 24.3], [24.5, 25.1], [25.85, 26.4], [27.9, 28.5], [31, 31.8]];
  const drawings = (t) => { const b = BLUR.find(([a, z]) => t >= a && t <= z); return b ? b[2] || 4 : 1; };
  const cues = () => ({ dur: DUR, words: TEXTS.flatMap((l) => l.dim ? [] : l.lines.join(' ').split(' ').map((_, i) => wordAt(l, i))).filter((t) => t >= 0), wins: WINS.map((w) => ({ t: w.t, side: w.side, out: w.out + GULP })), pill: PILL_IN, clicks: CLICKS, glides: [7.5, 9.45, 11.6, 14.05, 17.05, 20.02, 23, 25.85, 27.9, 31], buddies: BUDDIES.map((_, i) => 26 + i * BUDDY_STEP), photos: FLY.map((f) => f[0] + FLYDUR), drop: DRAG.drop, pdf: PDF, paste: PASTE, chips: CHIPS.map((_, i) => 8.1 + i * .06) });

  const T = { DUR, E, cl, kf, TEXTS, wordAt, LOOK, INK, HOT, panel, BUDDIES, BUDDY_STEP, WINS, gap, uiAt, PILL_IN, CHIPS, CUR, CLICKS, DRAG, FLY, FLYDUR, PDF, GULP, PASTE, drawings, cues };
  if (typeof module !== 'undefined') module.exports = T; else root.T = T;
})(this);
