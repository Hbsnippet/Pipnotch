// The picture engine. Every frame is a pure function of the time, so any frame can be drawn alone.
// A scene draws on two flat canvases: S (goes through the glyph shader) and O (clean type and boxes on top of it).
// Then: glyphs -> lens (bend, barrel, zoom, tilt-shift blur, blobs) -> screen (bloom, colour split, scan lines, vignette).
const [W, H] = window.SIZE; // set in index.html by song.py
const VS = `#version 300 es
in vec2 a; out vec2 uv; void main(){ uv = a*.5+.5; gl_Position = vec4(a,0.,1.); }`;
const HEAD = `#version 300 es
precision highp float; in vec2 uv; out vec4 o; const vec2 R = vec2(${W}.,${H}.);
float h1(vec2 p){ p = fract(p*vec2(123.34,456.21)); p += dot(p,p+45.32); return fract(p.x*p.y); }
float ns(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y); }
float fbm(vec2 p){ float a=.5,s=0.; for(int i=0;i<5;i++){ s+=a*ns(p); p=mat2(1.6,1.2,-1.2,1.6)*p; a*=.5; } return s; }
float lum(vec3 c){ return dot(c,vec3(.299,.587,.114)); }
`;
// 1. Glyphs. set 0 = symbols by brightness ( / x o box ), 1 = letters, 2 = upright light bars, 3 = wire mesh with dots.
const F_GLYPH = HEAD + `
uniform sampler2D tS, tO, tA; uniform vec2 cell; uniform float set, mixG, gain, cut, seed, white, keep;
float sdBox(vec2 p, float b){ vec2 d=abs(p)-b; return max(d.x,d.y); }
void main(){
  vec4 s = texture(tS,uv); vec3 c = s.rgb;
  if(mixG>0.){
    vec2 px = uv*R, id = floor(px/cell), q = fract(px/cell)-.5; vec2 cu = (id+.5)*cell/R; float aa = 1.1/min(cell.x,cell.y);
    vec3 m = textureLod(tS, cu, log2(min(cell.x,cell.y))-.6).rgb*gain; float l = clamp(lum(m),0.,1.); vec3 g = vec3(0.); float r = h1(id+seed);
    float ln = .045, a = 0.;
    float sl = smoothstep(ln+aa,ln,abs(q.x-q.y)*.7071), bs = smoothstep(ln+aa,ln,abs(q.x+q.y)*.7071);
    float box = smoothstep(.47+aa,.47,max(abs(q.x),abs(q.y))), rim = box*smoothstep(.40-aa,.40,max(abs(q.x),abs(q.y)));
    if(set<.5){ float v = l + (r-.5)*.05;
      if(v<cut) a=0.; else if(v<cut+.07) a=sl*.55; else if(v<cut+.16) a=max(sl,bs)*.8; else if(v<cut+.28) a=smoothstep(ln+aa,ln,abs(length(q)-.36));
      else if(v<cut+.40) a=max(rim,sl*box); else if(v<cut+.52) a=max(rim,max(sl,bs)*box); else if(v<.72) a=box*(1.-max(sl,bs)); else if(v<.86) a=box*(1.-sl); else a=box*(1.-smoothstep(.10+aa,.10,length(q)));
      vec3 cc = mix(m/max(l,.001)*pow(l,.45), vec3(1.), white); g = min(cc,1.)*a;
    } else if(set<1.5){ float n = floor(r*15.99); vec2 t = vec2((n+q.x+.5)/16., q.y+.5); float ch = texture(tA,t).r;
      g = mix(m/max(l,.001)*pow(l,.6), vec3(1.), white*smoothstep(.55,1.,l)) * ch * smoothstep(cut,cut+.05,l+(r-.5)*.12);
    } else if(set<2.5){ float k = step(r*.55+cut, l*1.25); float b = smoothstep(.17+aa,.17,abs(q.x))*smoothstep(.5,.46,abs(q.y));
      float ch = texture(tA, vec2((floor(r*15.99)+q.x*1.1+.5)/16., q.y+.5)).r; b = mix(b, max(ch,b*.35), white); g = m/max(l,.001)*pow(l,.55)*k*b*1.25;
    } else { float in1 = step(.35,l); float wire = smoothstep(.47,.5,max(abs(q.x),abs(q.y))); float dot = smoothstep(.09+aa,.09,length(q-(vec2(r,h1(id.yx))-.5)*.35*(1.-in1)));
      float keepd = in1 + (1.-in1)*step(.62,h1(id*1.7+3.)); a = max(dot*keepd, in1*wire); if(in1>.5 && r>.93) a = max(a, max(sl,bs)); else if(r>.985) a = max(a, sl); g = vec3(a); }
    c = mix(c, g + c*keep*(1.-smoothstep(.35,.8,l)), mixG);
  }
  vec4 ov = texture(tO,uv); o = vec4(c*(1.-ov.a)+ov.rgb,1.);
}`;
// 2. Lens.
const F_LENS = HEAD + `
uniform sampler2D tG; uniform float k, bend, fan, zoom, rot, swirl, th, blur, tR; uniform vec2 c, off, tx, ty, band; uniform vec3 edge; uniform float fit;
void main(){
  vec2 as = vec2(R.x/R.y,1.), p = (uv-.5)*as - c; float cs=cos(rot), sn=sin(rot); p = mat2(cs,-sn,sn,cs)*p/zoom; float r2 = dot(p,p);
  float sw = swirl*exp(-r2*1.6); p = mat2(cos(sw),-sin(sw),sin(sw),cos(sw))*p; p *= (1.+k*r2)*fit;
  if(abs(bend)>.001){ float Rr = 1./bend; vec2 d = p-vec2(0.,Rr); float rad = length(d)*sign(Rr), an = atan(d.x,-d.y*sign(Rr))*1.; if(Rr<0.) an = atan(d.x,d.y); p = vec2(an*Rr*sign(Rr), Rr-rad); }
  p.x *= 1.+fan*p.y; p += c + off; vec2 u = p/as+.5; vec2 in2 = step(vec2(0.),u)*step(u,vec2(1.)); float inside = in2.x*in2.y;
  float br = blur + tR*max(smoothstep(tx.x,tx.y,uv.x), smoothstep(ty.x,ty.y,abs(uv.y-.5))*step(tx.x*.6,uv.x))*smoothstep(band.y,band.y*1.7,abs(uv.y-band.x));
  vec3 s; 
  if(br>.6){ s=vec3(0.); float w=0., lod=max(0.,log2(br/2.4)); for(int i=0;i<18;i++){ float f=float(i), rr=sqrt((f+.5)/18.), an=f*2.39996; vec2 d=vec2(cos(an),sin(an)*.55)*rr*br/R; s+=textureLod(tG,u+d,lod).rgb; w+=1.; } s/=w; }
  else s = texture(tG,u).rgb;
  if(th>0.){ vec3 b=vec3(0.); for(int i=0;i<12;i++){ float f=float(i),an=f*2.39996,rr=sqrt((f+.5)/12.); b+=textureLod(tG,u+vec2(cos(an),sin(an))*rr*th/R,1.5).rgb; } float v=lum(b/12.); s = vec3(smoothstep(.40,.47,v)); }
  o = vec4(mix(edge,s,inside),1.);
}`;
// 3. Screen.
// The glow is worked out once at a quarter of the size: same look, three times faster without a graphics card.
const F_GLOW = HEAD + `
uniform sampler2D tL; vec3 up(float lod){ vec2 e = exp2(lod)/R; vec3 s=vec3(0.); for(int x=-1;x<=1;x++) for(int y=-1;y<=1;y++) s+=textureLod(tL,uv+vec2(x,y)*e*.75,lod).rgb*(2.-abs(float(x)))*(2.-abs(float(y))); return s/16.; }
void main(){ o=vec4((up(2.5)*.35+up(4.)*.4+up(5.5)*.45)/1.2,1.); }`;
const F_CRT = HEAD + `
uniform sampler2D tL, tO, tB; uniform float top, bloom, rgb, lines, vig, inv, grain, fr, tone, dirt; uniform vec3 tint;
void main(){
  vec2 q=uv-.5; vec3 c; if(rgb>0.){ vec2 d=vec2(rgb/R.x,0.); c=vec3(texture(tL,uv+d).r,texture(tL,uv).g,texture(tL,uv-d).b); } else c=texture(tL,uv).rgb;
  if(bloom>0.) c += bloom*1.2*texture(tB,uv).rgb;
  c = mix(c, vec3(lum(c)), tone); c = mix(c, 1.-c, inv); c *= tint; if(top>0.){ vec4 ov=texture(tO,uv); c=c*(1.-ov.a)+ov.rgb; }
  float y = gl_FragCoord.y + dirt*8.*(uv.x-.5)*(uv.y-.5)*4.; float sc = sin(y*2.0944)*.5 + (ns(vec2(uv.x*3.,floor(y/2.)*.71+fr*.37))-.5)*1.1;
  c *= 1.+lines*sc; c *= 1.-vig*smoothstep(.28,.95,length(q*vec2(1.25,1.15))); c += (h1(gl_FragCoord.xy+fr*7.)-.5)*grain; o = vec4(clamp(c,0.,1.),1.);
}`;
// The eye: a painted macro eye with the window pile mirrored in it. Goes in the place of S.
const F_EYE = HEAD + `
uniform sampler2D tS; uniform float zoom, open, refl, dark, cool, fr; uniform vec2 look, pos;
void main(){
  vec2 p=((uv-.5)*vec2(R.x/R.y,1.)-pos)/zoom; float x=p.x*.92; 
  float up = .43*open*(1.-pow(abs(x*1.02+.08),2.2)) + .02, lo = -.40*(.55+.45*open)*(1.-pow(abs(x*1.0-.06),2.4)); float ins = smoothstep(-.008,.012,up-p.y)*smoothstep(-.008,.014,p.y-lo);
  // skin: warm on the right, screen light (cool) from the left
  float d = max(p.y-up, lo-p.y); float tex = fbm(p*vec2(9.,14.)+3.)*.5+fbm(p*42.)*.35+fbm(p*vec2(120.,90.))*.25;
  vec3 warm=vec3(1.0,.52,.30), cold=mix(vec3(.10,.55,.95),vec3(.42,.95,.95),smoothstep(.2,-.5,p.y)); float side = smoothstep(.55,-.75,p.x+.25*p.y);
  vec3 skin = mix(warm*(.30+.75*smoothstep(-.6,.9,p.x)), cold*1.05, side)*(.10+1.35*tex*tex*1.5); skin*= .38+.62*smoothstep(0.,.30,d); skin += vec3(1.,.85,.75)*.5*smoothstep(.62,.72,fbm(p*vec2(18.,24.)+9.))*smoothstep(0.,-.15,p.y-lo)*smoothstep(-.6,.2,p.x);
  float crease = smoothstep(.022,.0,abs(p.y-up-.15-.04*sin(p.x*3.))); skin*=1.-.6*crease;
  // ball
  vec2 e=p-look; float r=length(e), an=atan(e.y,e.x); float Ri=.40; vec3 ball=mix(vec3(.80,.66,.62),vec3(.42,.62,.78),side)*(1.-.75*smoothstep(.40,.95,length(p*vec2(.85,1.6))))*(.82+.3*fbm(p*7.)); ball-=vec3(.04,.20,.18)*pow(1.-abs(2.*fbm(p*vec2(5.,11.)+1.+.3*fbm(p*20.))-1.),9.)*.55*smoothstep(.3,.8,length(p));
  float fib=fbm(vec2(an*9.,r*7.))*.6+fbm(vec2(an*32.,r*4.+5.))*.6; vec3 iris=mix(vec3(.18,.17,.07),vec3(.72,.60,.30),pow(fib,1.6)*1.5); iris=mix(iris,vec3(.55,.30,.10)*(.6+fib),smoothstep(.27,.15,r)); iris=mix(iris,vec3(.12,.30,.33)*(.7+fib),smoothstep(.27,.38,r)*.8); iris*=1.-.92*smoothstep(Ri*.82,Ri,r); 
  float pup=smoothstep(.150,.135,r+.004*sin(an*9.)); iris*=1.-pup*.97; ball=mix(ball,iris,smoothstep(Ri+.012,Ri-.012,r));
  vec2 ru=e*(1.+.9*r*r)*vec2(.95,1.45)+.5+vec2(.02,-.04); vec3 rf=textureLod(tS,vec2(ru.x,ru.y),4.0).rgb; float rm=smoothstep(.0,.05,ru.x)*smoothstep(1.,.95,ru.x)*smoothstep(0.,.06,ru.y)*smoothstep(1.,.94,ru.y)*smoothstep(Ri+.03,Ri-.06,r);
  ball = mix(ball, ball*.35+rf*.95, refl*rm); float gl=smoothstep(.055,.02,length((e-vec2(.17,.17))*vec2(1.,.62)*mat2(.8,.6,-.6,.8))); ball+=vec3(.85,1.,1.)*gl;
  ball*= .25+.75*smoothstep(0.,.20,up-p.y); vec3 c=mix(skin,ball,ins);
  // lashes
  float la=0.; for(int j=0;j<2;j++){ float fj=float(j); float gx=x*(34.+9.*fj)+p.y*-14.*sign(x)*(x*x+.1); float id=floor(gx); float q=abs(fract(gx)-.5); float len=.10+.10*h1(vec2(id,fj)); float t=(p.y-up+.01)/len; la=max(la,smoothstep(.22*(1.-t),.0,q)*step(0.,t)*step(t,1.)); } c*=1.-.9*la; 
  c=mix(c, c*vec3(.45,.75,1.1), cool); o=vec4(c*(1.-dark),1.);
}`;
class FX {
  constructor(canvas) {
    const gl = this.gl = canvas.getContext('webgl2', { preserveDrawingBuffer: true, antialias: false, alpha: false }); canvas.width = W; canvas.height = H;
    this.sc = new OffscreenCanvas(W, H); this.oc = new OffscreenCanvas(W, H); this.S = this.sc.getContext('2d', { willReadFrequently: true }); this.O = this.oc.getContext('2d', { willReadFrequently: true });
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const prog = (fs) => { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, fs]]) { const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h); if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(h)); gl.attachShader(p, h); }
      gl.bindAttribLocation(p, 0, 'a'); gl.linkProgram(p); const u = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(p, i); u[n.name] = [gl.getUniformLocation(p, n.name), n.type]; } return { p, u }; };
    this.P = { glyph: prog(F_GLYPH), lens: prog(F_LENS), crt: prog(F_CRT), glow: prog(F_GLOW), eye: prog(F_EYE) }; gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const tex = (src, w = W, h = H) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (!src) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null); return t; };
    const fbo = (w = W, h = H) => { const t = tex(null, w, h), f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); return { t, f, w, h }; };
    this.tS = tex(); this.tO = tex(); this.none = tex(true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4)); gl.generateMipmap(gl.TEXTURE_2D); this.E = fbo(); this.G = fbo(); this.L = fbo(); this.B = fbo(W >> 2, H >> 2);
    const a = new OffscreenCanvas(16 * 40, 56), x = a.getContext('2d'); x.fillStyle = '#000'; x.fillRect(0, 0, 640, 56); x.fillStyle = '#fff'; x.font = '500 46px GeistMono'; x.textAlign = 'center'; x.textBaseline = 'middle'; [...(window.GLYPH_LETTERS || 'MAKEITLOUDERX025').slice(0, 16)].forEach((c, i) => x.fillText(c, i * 40 + 20, 30));
    this.tA = tex(true); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true); gl.bindTexture(gl.TEXTURE_2D, this.tA); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, a); gl.generateMipmap(gl.TEXTURE_2D);
  }
  up(t, c) { const gl = this.gl; gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c); gl.generateMipmap(gl.TEXTURE_2D); }
  run(P, to, tx, v) { const gl = this.gl; gl.useProgram(P.p); gl.bindFramebuffer(gl.FRAMEBUFFER, to ? to.f : null); gl.viewport(0, 0, to ? to.w : W, to ? to.h : H); let n = 0;
    for (const [k, t] of Object.entries(tx)) if (P.u[k]) { gl.activeTexture(gl.TEXTURE0 + n); gl.bindTexture(gl.TEXTURE_2D, t); gl.uniform1i(P.u[k][0], n++); }
    for (const [k, [loc, type]] of Object.entries(P.u)) { if (type === gl.SAMPLER_2D) continue; const x = v[k]; if (x === undefined) throw Error('missing uniform ' + k); if (type === gl.FLOAT) gl.uniform1f(loc, x); else if (type === gl.FLOAT_VEC2) gl.uniform2f(loc, ...x); else gl.uniform3f(loc, ...x); }
    gl.drawArrays(gl.TRIANGLES, 0, 3); gl.activeTexture(gl.TEXTURE0); if (to) { gl.bindTexture(gl.TEXTURE_2D, to.t); gl.generateMipmap(gl.TEXTURE_2D); } }
  draw(fr, fx) {
    const g = fx.glyph || {}, l = fx.lens || {}, c = fx.crt || {}; this.up(this.tS, this.sc); this.up(this.tO, this.oc); let src = this.tS;
    if (fx.eye) { this.run(this.P.eye, this.E, { tS: this.tS }, { zoom: 1, open: 1, refl: .8, dark: 0, cool: 0, fr, look: [0, 0], pos: [0, 0], ...fx.eye }); src = this.E.t; }
    const zf = l.zoom ?? 1, fit = l.fit ?? ((l.k || 0) > 0 ? 1 / (1 + l.k * 1.05 / (zf * zf)) : 1); this.run(this.P.glyph, this.G, { tS: src, tO: fx.top ? this.none : this.tO, tA: this.tA }, { cell: [18, 18], set: 0, mixG: fx.glyph ? 1 : 0, gain: 1, cut: .04, seed: 0, white: 0, keep: 0, ...g });
    this.run(this.P.lens, this.L, { tG: this.G.t }, { k: 0, bend: 0, fan: 0, zoom: 1, rot: 0, swirl: 0, th: 0, blur: 0, tR: 0, c: [0, 0], off: [0, 0], tx: [2, 3], ty: [2, 3], band: [-9, .01], edge: [0, 0, 0], ...l, fit });
    if (c.bloom) this.run(this.P.glow, this.B, { tL: this.L.t }, {}); this.run(this.P.crt, null, { tL: this.L.t, tO: this.tO, tB: this.B.t }, { top: fx.top ? 1 : 0, bloom: 0, rgb: 0, lines: .04, vig: 0, inv: 0, grain: .02, fr, tone: 0, dirt: 1, tint: [1, 1, 1], ...c });
  }
}
