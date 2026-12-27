// The film. This is a small working example: replace the scenes, words, colours and pictures with the product's own.
// Every scene: [song beat it starts on, name, draw(S, O, n, t, fr)].  n = beats since it began, t = seconds since it began.
//   S goes through the glyph shader, O is clean type on top. Return { glyph, lens, crt, eye, top } (see references/effects.md).
const IMAGES = {};                       // name: 'assets/shot.png'  ->  img(S, 'name', x, y, width)
const BIG = [0, 8];                      // beats where the colours tear apart: the drop and new phrases
const NEGATIVE = [];                     // beats shown as a negative for 3 frames. Use two or three at most
const QUIET = [];                        // [from, to] beats where the song stops: the picture stands still too
const LAST_KICK = 99;                    // no jump after this beat, so the last frames stay calm
const INK = '#141416', PAPER = '#ececed', HOT = '#f0420f';
const SCENES = [
  [-4, 'type', (S, O, n, t) => { fill(S, PAPER); centre(S, typed('One more thing', n, 0, 2.2), H * .54, 190, INK, 520, W * .74, 'One more thing'); return { lens: { k: .09, zoom: 1 + t * .04 }, crt: { lines: .036, vig: .5, dirt: 3 } }; }],
  [-1, 'word', (S, O, n, t, fr) => { fill(S, '#000'); const p = out(cl(n)), clean = n >= 1; centre(S, 'BUT', H / 2 + Math.min(700, W * .42) * .36, Math.min(700, W * .42), '#fff', 640);
    // Blobs that become the word exactly on the next kick.
    if (!clean) return { glyph: { cell: [mix(64, 24, p), mix(64, 24, p)], gain: mix(.42, 1.05, cl(n * 2)), cut: mix(.12, .04, p), seed: fr >> 2, white: 1 }, lens: { zoom: mix(2.7, 1, io(cl(n))), rot: mix(.55, 0, io(cl(n))), k: mix(.5, 0, p), th: mix(9, 6, p) }, crt: { lines: 0 } };
    return { glyph: { cell: [22.5, 22.5], cut: .06, white: 1 }, crt: { bloom: .16, lines: .02 } }; }],
  [2, 'bars', (S, O, n, t, fr) => { fill(S, PAPER); centre(S, 'cut to your song', H * .46, 120, INK, 560); bars(S, fr, W * .08, H, W * .84, H * .32 * out(cl(n * 2)), INK); return { crt: { lines: .036, dirt: 1 } }; }],
  [4, 'glow', (S, O, n, t, fr) => { fill(S, '#050202'); lamp(S, W / 2, H * .24, mix(200, 620, expo(cl(n))), 190, HOT, H * .5, Math.max(0, 1 - Math.abs(n - 2) / .16)); if (n < .42) wipe(O, n / .42, HOT);
    return { glyph: { cell: [21, 21], gain: 1.05, cut: .10, seed: Math.floor(fr / 7), keep: .5 }, crt: { bloom: .45, lines: .03 } }; }],
  [8, 'end', (S, O, n) => { fill(S, '#fff'); centre(S, 'Your product', H * .52, 170, INK, 640); if (n > 1) { S.globalAlpha = out(cl(n - 1)); centre(S, 'and where to get it', H * .63, 58, '#55525c', 500); S.globalAlpha = 1; } return { crt: { lines: .006, grain: .01 } }; }],
];
