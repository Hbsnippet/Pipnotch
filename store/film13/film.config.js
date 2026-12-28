// Pipnotch in thirteen clicks, made from the app's real screens (screens.js).
module.exports = {
  name: 'Pipnotch',
  colors: { plum: '#3a2c5c', rose: '#e0708a', lav: '#b9addf', peach: '#ffd2a0', cream: '#fcf5ea', night: '#5a4590', mint: '#8fd6bd', amber: '#ffc94a', coral: '#fba98f', ink: '#1c1830', hero: '#050506' },
  background: 'plum',
  hero: { x: 960, y: 540, w: 820, h: 326, r: 163, color: '#050506' }, // the notch itself, first seen as the Alt-Tab key
  pointer: 'cursor', press: 0.04, mark: 'ring', corner: { at: 'br' },
  ui: { radius: 34, panel: '#ffffff', ink: '#1c1830', soft: '#8a84a0', accent: '#8b6fd0', onAccent: '#ffffff', shadow: '0 40px 90px rgba(20,10,50,.25)' },
  sound: { mood: 'wired', key: 'Ab', seed: 13 },
};
