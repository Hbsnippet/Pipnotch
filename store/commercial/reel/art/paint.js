// Draws the 3D scenes of scene.glsl to PNG:  node paint.js OUT_DIR SCENE[,SCENE...] [scale]
const { chromium } = require('playwright'), fs = require('fs');
(async () => {
  const [out, list, sc] = process.argv.slice(2), k = +(sc || 1), W = Math.round(1920 * k), H = Math.round(1080 * k), src = fs.readFileSync(__dirname + '/scene.glsl', 'utf8'); fs.mkdirSync(out, { recursive: true });
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  for (const s of list.split(',')) {
    const p = await b.newPage(); p.on('console', (m) => /GPU stall/.test(m.text()) || console.log(m.text())); const t0 = Date.now();
    const url = await p.evaluate(async ({ src, s, W, H }) => {
      const c = document.createElement('canvas'); c.width = W; c.height = H; const g = c.getContext('webgl2', { preserveDrawingBuffer: true, premultipliedAlpha: false });
      const mk = (t, x) => { const q = g.createShader(t); g.shaderSource(q, x); g.compileShader(q); if (!g.getShaderParameter(q, g.COMPILE_STATUS)) console.log(g.getShaderInfoLog(q)); return q; }, pr = g.createProgram();
      g.attachShader(pr, mk(g.VERTEX_SHADER, '#version 300 es\nin vec2 a;void main(){gl_Position=vec4(a,0,1);}')); g.attachShader(pr, mk(g.FRAGMENT_SHADER, '#version 300 es\n#define SCENE ' + s + '\n' + src)); g.linkProgram(pr); g.useProgram(pr);
      g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
      g.viewport(0, 0, W, H); g.uniform2f(g.getUniformLocation(pr, 'R'), W, H); g.uniform2f(g.getUniformLocation(pr, 'J'), 0, 0); g.enable(g.SCISSOR_TEST); const px = new Uint8Array(4), S = 128;
      for (let y = 0; y < H; y += S) for (let x = 0; x < W; x += S) { g.scissor(x, y, S, S); g.drawArrays(g.TRIANGLES, 0, 3); g.readPixels(x, y, 1, 1, g.RGBA, g.UNSIGNED_BYTE, px); }
      return c.toDataURL('image/png');
    }, { src, s, W, H });
    fs.writeFileSync(`${out}/s${s}.png`, Buffer.from(url.split(',')[1], 'base64')); console.log(s, Math.round((Date.now() - t0) / 1000) + ' s'); await p.close();
  }
  await b.close();
})();
