// Every "painting" (and the marble Pip, and the room) is a small 3D scene made of simple shapes, drawn by this shader.
// SCENE is set by paint.js. paint.py then turns the picture into oil paint.
precision highp float;
uniform vec2 R, J; uniform float K; out vec4 O;
#define F(i,n) for(int i=0;i<n;i++)
float h1(float n){return fract(sin(n)*43758.5453);} float h3(vec3 p){return fract(sin(dot(p,vec3(127.1,311.7,74.7)))*43758.5453);}
float ns(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm(vec3 p){float a=.5,s=0.;F(i,5){s+=a*ns(p);p=p*2.03+1.7;a*=.5;}return s;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float el(vec3 p,vec3 r){float a=length(p/r),b=length(p/(r*r));return a*(a-1.)/b;}
float cap(vec3 p,vec3 a,vec3 b,float r){p-=a;b-=a;return length(p-b*clamp(dot(p,b)/dot(b,b),0.,1.))-r;}
float cap2(vec3 p,vec3 a,vec3 b,float r,float q){p-=a;b-=a;float h=clamp(dot(p,b)/dot(b,b),0.,1.);return length(p-b*h)-mix(r,q,h);}
float box(vec3 p,vec3 b,float r){p=abs(p)-b+r;return length(max(p,0.))+min(max(p.x,max(p.y,p.z)),0.)-r;}
float cyl(vec3 p,float r,float h){vec2 d=abs(vec2(length(p.xz),p.y))-vec2(r,h);return min(max(d.x,d.y),0.)+length(max(d,0.));}
float smin(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float smax(float a,float b,float k){return -smin(-a,-b,k);}
vec4 M; // nearest: distance, material, and two free numbers (local x,y) for patterns
void add(float d,float m,vec2 u){if(d<M.x)M=vec4(d,m,u);}
// materials
#define PIP 1.
#define EYE 2.
#define GLINT 3.
#define ROD 4.
#define GOLD 5.
#define CLOUD 6.
#define WING 7.
#define RED 8.
#define GLOVE 9.
#define DARK 10.
#define PILL 11.
#define BROW 12.
#define LEAF 13.
#define TEAR 14.

void pip(vec3 p,float s,float brow){ p/=s; float bd=length(p-vec3(0,.2,0))-1.75; if(bd>.4){add(bd*s,PIP,p.xy+9.);return;}
  float b=el(p,vec3(1.,.95,.92)); b=smax(b,-(p.y+.72),.35); add(b*s,PIP,p.xy+(p.z<0.?9.:0.));
  add(cap(p,vec3(0,.85,0),vec3(0,1.35,0),.045)*s,ROD,p.xy); add((length(p-vec3(0,1.42,0))-.15)*s,GOLD,p.xy);
  vec3 q=p;q.x=abs(q.x); float ez=.835; add(el(q-vec3(.35,-.02,ez),vec3(.15,.2,.07))*s,EYE,p.xy);
  add((length(p-vec3(-.31,.055,ez+.06))-.045)*s,GLINT,p.xy);add((length(p-vec3(.39,.055,ez+.06))-.045)*s,GLINT,p.xy);
  if(brow>0.) add(cap(q,vec3(.2,.2,ez+.02),vec3(.52,.2+brow,ez-.1),.032)*s,BROW,p.xy); }
// one wing: three fans of long feathers. p is at the shoulder, x points outwards
void wing(vec3 p,float s,float open){ p/=s; if(length(p-vec3(1.,.4,0))>2.6){add((length(p-vec3(1.,.4,0))-2.3)*s,WING,p.xy);return;}
  float d=9.,w=0.; F(r,3){float fr=float(r); F(i,9){float fi=float(i)/8.; float a=mix(1.25,-.55,fi)*open+fr*.05; float L=mix(1.75,.9,fi)*(1.-fr*.27); vec3 q=p-vec3(.12+fi*.12,.0-fi*.18,.1*fr); q.xy=rot(-a)*q.xy; q.z-=.03*float(i%2)+.12*q.x*q.x*.3;
    float e=el(q-vec3(L*.55,0,0),vec3(L*.56,.17-.02*fr,.035)); if(e<d){d=e;w=q.y+fr*3.+q.x*.1;} } } add(d*s*.8,WING,vec2(w,0)); }
// a white glove: palm, four fingers, thumb, cuff. point=1: only the first finger is out. Fingers go along +x
void hand(vec3 p,float s,float point){ p/=s; if(length(p-vec3(.4,0,0))>2.4){add((length(p-vec3(.4,0,0))-2.1)*s,GLOVE,p.xy);return;}
  float d=box(p-vec3(-.1,0,0),vec3(.5,.42,.2),.19); F(i,4){float y=.33-.22*float(i); float c=i==0?0.:point; float l=i==0?1.:mix(.92-.1*abs(float(i)-1.),.35,c);
    vec3 a=vec3(.3,y,0),k=a+vec3(.42*mix(1.,.8,c),y*.12,-.05+.12*c),t=k+vec3(l*.55*(1.-1.1*c),-.1*float(i==0?0:1),-.12-.35*c); d=smin(d,cap2(p,a,k,.14,.125),.1); d=smin(d,cap2(p,k,t,.125,.1),.06);}
  d=smin(d,cap2(p,vec3(-.3,.3,.08),vec3(.1,.62,.2),.16,.13),.14); d=smin(d,cap2(p,vec3(.1,.62,.2),vec3(.42,.66,.16),.13,.1),.05);
  d=smin(d,cap(p,vec3(-.62,-.3,0),vec3(-.62,.3,0),.24),.05); add(d*s,GLOVE,p.xy); add(cap2(p,vec3(-.7,0,0),vec3(-3.,-.2,-.2),.34,.6)*s*.9,RED,p.xy); }
void puff(vec3 p,float seed,vec3 c,vec3 sz,int n){ vec3 q=p-c; float bd=el(q,sz*1.5); if(bd>.6){add(bd*.7,CLOUD,q.xy);return;} float d=9.; F(i,14){if(i>=n)break; float f=float(i)+seed; vec3 o=(vec3(h1(f*1.3),h1(f*2.7),h1(f*4.1))*2.-1.)*sz*vec3(.95,.6,.8); d=smin(d,length(q-o)-(.28+.35*h1(f*5.3))*min(sz.y*1.3,1.2),.25);} d-=.22*(fbm(p*2.2)-.45)+.05*ns(p*7.); add(d*.7,CLOUD,q.xy); }
float cloth(vec3 p,vec3 a,vec3 b,float r,float fold){ vec3 q=p; q.y+=.22*sin(q.x*1.3+1.)+.08*sin(q.x*3.1); float d=cap(q,a,b,r); float an=atan(q.y-a.y,q.z-a.z); return (d-.07*sin(an*7.+q.x*fold+2.*ns(p*1.2))-.05*ns(p*3.))*.6; }

float map(vec3 p){ M=vec4(99.,0.,0.,0.);
#if SCENE==1 // peeking over an arm of cloth, brows down, one tear
  vec3 q=p-vec3(.1,.55,0); q.xz=rot(-.22)*q.xz; q.xy=rot(.1)*q.xy; pip(q,1.7,.17);
  F(i,16){float f=float(i);vec3 a=q-vec3(-1.3+f*.17,1.25+.35*sin(f*.42),.35*sin(f*1.7));a.xy=rot(.55+.5*sin(f*2.1))*a.xy; add(el(a,vec3(.85,.26,.4))*.7,LEAF,vec2(0.,f));}
  add(el(q-vec3(.72,-.42,1.42),vec3(.05,.09,.05)),TEAR,q.xy);
  add(cloth(p,vec3(-6,-1.5,1.6),vec3(6,-1.05,1.5),.95,2.2),GLOVE,vec2(9.)); 
#elif SCENE==3 // the famous almost-touch: a glove cursor hand and Pip's antenna
  vec3 q=p-vec3(-2.9,1.75,0); q.xy=rot(-.5)*q.xy; hand(q,1.35,.6);
  q=p-vec3(2.75,-1.45,0); q.xy=rot(.78)*q.xy; q.xz=rot(.3)*q.xz; pip(q,1.55,0.);
  puff(p,3.,vec3(3.6,-3.4,-.4),vec3(3.2,1.1,1.2),12);
#elif SCENE==4 // the angel
  vec3 q=p-vec3(-.1,-.45,0); q.xz=rot(.3)*q.xz; pip(q,1.75,.13);
  q=p-vec3(1.0,.1,-.9); wing(q,1.9,1.); q=p-vec3(-1.1,.1,-.9); q.x=-q.x; wing(q,1.9,1.);
  q=p-vec3(1.75,-.9,1.5); q.xy=rot(1.2)*q.xy; add(cap(q,vec3(-3,0,0),vec3(3,0,0),.09),ROD,q.xy);
  q=p-vec3(1.45,-1.,1.55); q.xy=rot(-1.9)*q.xy; hand(q,.62,.85); add(cloth(p,vec3(-3.,-2.9,.7),vec3(3,-2.6,.6),.85,3.),RED,p.xy);
#elif SCENE==5 // two cherubs on clouds
  vec3 q=p-vec3(-1.9,.15,0); q.xy=rot(.16)*q.xy; q.xz=rot(-.55)*q.xz; pip(q,.95,0.); vec3 w=q-vec3(-.6,.2,-.8); w.x=-w.x; wing(w,.75,1.);
  q=p-vec3(1.9,-.05,.2); q.xy=rot(-.2)*q.xy; q.xz=rot(.6)*q.xz; pip(q,.9,0.); w=q-vec3(.6,.2,-.7); wing(w,.75,1.);
  puff(p,1.,vec3(-2.4,-1.6,.1),vec3(2.,.9,1.),13); puff(p,31.,vec3(2.3,-1.8,.3),vec3(2.2,.95,1.),13); puff(p,57.,vec3(0,-2.9,.9),vec3(4.,.9,1.),14);
#elif SCENE==6 // in profile, blowing a horn
  vec3 q=p-vec3(-.5,-.35,0); q.xz=rot(-1.0)*q.xz; pip(q,1.75,0.); vec3 w=q-vec3(-.75,.25,-1.1); w.x=-w.x; w.xz=rot(.5)*w.xz; wing(w,1.15,1.);
  add(min(cap(p,vec3(1.,-.72,.9),vec3(3.,-.95,1.),.075),cap2(p,vec3(2.7,-.92,1.),vec3(3.5,-1.02,1.),.08,.38)),GOLD,p.xy);
  q=p-vec3(1.75,-1.35,1.2); q.xy=rot(-1.25)*q.xy; hand(q,.5,.6); puff(p,7.,vec3(-1,-3.,0),vec3(4.,.9,1.2),13);
#elif SCENE==7 // flying with a cape
  vec3 q=p-vec3(.2,.1,.2); q.xy=rot(.42)*q.xy; q.xz=rot(-.35)*q.xz; pip(q,1.25,.05); vec3 w=q-vec3(.7,.3,-.8); wing(w,1.35,1.1); w=q-vec3(-.7,.3,-.8); w.x=-w.x; wing(w,1.35,1.);
  vec3 c=p-vec3(1.9,-.5,-.6); c.xy=rot(.35)*c.xy; float t=clamp(c.x/3.2,0.,1.); float d=box(c-vec3(1.2,.25*sin(c.x*2.4),.35*sin(c.x*1.8+c.y*2.)),vec3(1.9,.65+.35*t,.06),.05); add(d*.45,RED,vec2(c.x,c.y*3.));
  q=p-vec3(-3.6,.2,.2); q.xy=rot(-.1)*q.xy; hand(q,.75,.5); puff(p,11.,vec3(-2.,-2.7,-1.),vec3(3.,1.,1.),13); puff(p,41.,vec3(3.,-2.6,-1.4),vec3(2.6,.9,1.),12);
#elif SCENE==8 // two hands and a notch
  vec3 q=p-vec3(-2.7,-1.5,0); q.xy=rot(-.7)*q.xy; q.y=-q.y; q.yz=rot(.3)*q.yz; hand(q,1.15,0.); q=p-vec3(2.2,.5,0); q.xy=rot(3.4)*q.xy; q.yz=rot(-.4)*q.yz; hand(q,1.5,.12);
  q=p-vec3(-.55,.0,.4); q.xy=rot(.25)*q.xy; add(box(q,vec3(.62,.2,.16),.16),PILL,q.xy);
#elif SCENE==9 // the marble bust with a laurel wreath
  vec3 q=p-vec3(0,.15,0); q.xz=rot(-.2)*q.xz; pip(q,1.42,.0);
  F(i,22){float a=float(i)/22.*6.2832; vec3 l=q-vec3(cos(a)*1.36,.6+.1*cos(a*2.),sin(a)*1.27); l.xz=rot(a+1.2)*l.xz; l.xy=rot(.55*(i%2==0?1.:-1.)+.2)*l.xy; add(el(l,vec3(.34,.15,.07))*.7,LEAF,vec2(0.,float(i)));}
  float n=smin(cyl(p-vec3(0,-1.25,0),.62,.35)-.05,cyl(p-vec3(0,-1.72,0),1.05,.12)-.05,.35); add(n,PIP,vec2(9.)); add(box(p-vec3(0,-2.35,0),vec3(1.3,.5,1.3),.06),PIP,vec2(9.));
#elif SCENE==10 // the room
  vec3 q; add(box(p-vec3(0,1.5,-4.2),vec3(9,5,.1),.02),20.,p.xy); add(box(p-vec3(0,-1.35,0),vec3(5.2,.09,2.6),.04),21.,p.xz);
  add(box(p-vec3(-.1,-1.25,.75),vec3(1.7,.02,1.),.02),22.,p.xz);
  q=p-vec3(.25,1.35,-4.05); float fr=box(q,vec3(1.75,1.95,.12),.03); fr=max(fr,-box(vec3(abs(q.x)-.82,abs(q.y)-.92,q.z),vec3(.72,.82,.4),.02)); add(fr,23.,q.xy); add(box(q-vec3(0,0,-.02),vec3(1.7,1.9,.02),0.),24.,q.xy);
  F(s,2){float x=s==0?-3.7:3.9; F(j,2){float y=.55+1.25*float(j); add(box(p-vec3(x,y,-3.8),vec3(1.25,.05,.35),.02),25.,p.xy); F(i,8){float f=float(i)+8.*float(j)+30.*float(s); if(h1(f*3.1)<.22)continue; float H=.3+.2*h1(f); vec3 b=p-vec3(x-1.05+float(i)*.27,y+.05+H,-3.75); add(box(b,vec3(.1+.02*h1(f*7.),H,.24),.02),30.+f,b.xy);} } }
  q=p-vec3(3.05,2.55,-3.95); q.yz=q.zy; add(cyl(q,.62,.09)-.03,26.,q.xz);
  q=p-vec3(-2.1,-.55,-.9); q.xz=rot(.32)*q.xz; q.yz=rot(-.16)*q.yz; add(box(q,vec3(.98,.64,.04),.04),27.,q.xy); add(box(q-vec3(0,0,.03),vec3(.92,.58,.025),.02),28.,q.xy); q=p-vec3(-1.95,-1.22,-.1); q.xz=rot(.32)*q.xz; add(box(q,vec3(1.,.04,.6),.03),27.,q.xy);
  q=p-vec3(-3.4,-.98,.95); float mg=max(cyl(q,.26,.27)-.03,-cyl(q-vec3(0,.1,0),.21,.3)); vec2 to=vec2(length((q-vec3(-.3,0,0)).xy)-.17,q.z); mg=min(mg,length(to)-.045); add(mg,29.,q.xy);
  q=p-vec3(2.35,-.95,-.5); add(max(cyl(q,.2,.3)-.02,-cyl(q-vec3(0,.2,0),.16,.35)),29.,q.xy); F(i,6){float f=float(i); vec3 b=q-vec3(.09*sin(f*2.),.35,.09*cos(f*2.)); b.xy=rot(.12*sin(f*1.7))*b.xy; add(cyl(b,.028,.5),30.+f*3.,b.xy);}
  F(i,7){float f=float(i); q=p-vec3(-4.+f*1.25,-1.24,1.35+.55*sin(f*2.3)); if(abs(q.x+p.x*0.)<9.){q.xz=rot(.7*sin(f*4.7))*q.xz; add(box(q-vec3(0,.012*float(i%3),0),vec3(.5,.006,.36),0.),19.,q.xz);}}
  q=p-vec3(3.7,-.35,-.9); q.xz=rot(-.5)*q.xz; vec2 tr=vec2(length(vec2(q.x,max(q.y,-.0)-.0))-.52,q.z); add(max(length(tr)-.06,-(q.y+.1)),33.,q.xy); q.x=abs(q.x); add(el(q-vec3(.52,-.25,0),vec3(.13,.3,.3)),33.,q.xy);
  F(i,9){float f=float(i),a=-.9+f*.24; q=p-vec3(-4.3,-.9,-1.2); q.xz=rot(f*1.9)*q.xz; float t=clamp(q.x/1.3,0.,1.); q.y-=1.5*t-.9*t*t; add(el(q-vec3(.65,.1,0),vec3(.75,.06,.16))*.6,34.,vec2(q.z,t));}
#elif SCENE==11 // the plant: Pip is the flower
  vec3 q=p-vec3(0,-2.15,0); add(max(cap2(q,vec3(0,-.75,0),vec3(0,.6,0),.62,.92),max(q.y-.62,-q.y-.85))*.8,40.,vec2(atan(q.x,q.z),q.y)); add(cyl(q-vec3(0,.6,0),.8,.05),41.,q.xz); add(cyl(q-vec3(0,-.9,0),1.15,.05)-.05,29.,q.xz);
  add(cap(p,vec3(0,-1.5,0),vec3(.05,.3,-.2),.075),34.,vec2(0,.4)); add(cap(p,vec3(.1,-1.4,0),vec3(1.55,1.15,-.3),.055),34.,vec2(0,.4)); add(el(p-vec3(1.68,1.5,-.3),vec3(.2,.5,.2)),42.,p.xy);
  F(i,9){float f=float(i),a=f*2.4; vec3 l=p-vec3(0,-1.3+.1*f,0); l.xz=rot(a)*l.xz; l.xy=rot(-.75+.05*f)*l.xy; l.y+=.28*l.x*l.x*.5; add(el(l-vec3(.8,0,0),vec3(.85,.05,.2))*.6,34.,vec2(l.z,l.x*.55));}
  q=p-vec3(.05,.95,.1); q.yz=rot(.12)*q.yz; pip(q,.82,0.); F(i,7){float a=float(i)*.8976+.3; vec3 l=q-vec3(0,.05,-.45); l.xy=rot(a)*l.xy; l.z-=.32*l.x*l.x*.5; add(el(l-vec3(1.15,0,0),vec3(1.,.36,.07))*.6,42.,vec2(l.y,l.x));}
#elif SCENE==13 // the eye, very close
  vec3 q=p; pip(q,1.55,0.); 
#elif SCENE==14 // from behind the wing
  vec3 q=p-vec3(-1.2,-.5,0); q.xz=rot(1.1)*q.xz; pip(q,2.,0.); q=p-vec3(.6,-.9,.7); wing(q,2.6,1.15); q=p-vec3(1.2,-.4,.3); wing(q,2.7,1.);
#endif
  return M.x; }
vec3 nor(vec3 p,float t){vec2 e=vec2(.0012*max(1.,t*.25),0);return normalize(vec3(map(p+e.xyy)-map(p-e.xyy),map(p+e.yxy)-map(p-e.yxy),map(p+e.yyx)-map(p-e.yyx)));}
float shd(vec3 p,vec3 l){float r=1.,t=.05;F(i,34){float d=map(p+l*t);r=min(r,7.*d/t);t+=clamp(d,.04,.4);if(r<.02||t>9.)break;}return clamp(r,0.,1.);}
float ao(vec3 p,vec3 n){float s=0.,w=1.;F(i,4){float h=.04+.16*float(i);s+=(h-map(p+n*h))*w;w*=.7;}return clamp(1.-1.1*s,0.,1.);}

vec3 sky(vec2 u){ float a=fbm(vec3(u*1.3+3.,1.)),b=fbm(vec3(u*2.6+a*2.,4.)); float c=smoothstep(.38,.68,a*.6+b*.45);
#if SCENE==1
  return mix(vec3(.62,.58,.47),vec3(.9,.83,.66),c)*(.75+.25*u.y);
#elif SCENE==3
  float d=smoothstep(.35,.75,u.x*.42+.12*sin(u.y*2.+u.x)); vec3 g=mix(vec3(.36,.31,.26),vec3(.6,.55,.47),c*.9+.25*(1.-u.y)); float f=.5+.5*sin((u.x*1.6-u.y*.55)*9.+2.*b); return mix(g,vec3(.045,.035,.035)+vec3(.13,.1,.1)*f*f*f,d*smoothstep(-.35,.25,u.y+u.x*.2));
#elif SCENE==5
  return mix(vec3(.23,.4,.43),vec3(.86,.74,.55),c)*(.8+.2*u.y);
#elif SCENE==6
  return mix(vec3(.83,.79,.68),vec3(.95,.91,.82),c);
#elif SCENE==7
  return mix(vec3(.2,.2,.22),vec3(.66,.58,.47),c)*(1.05+.2*u.y);
#elif SCENE==4
  return mix(vec3(.05,.045,.04),vec3(.2,.17,.14),c)*(1.1-.4*length(u-.2));
#elif SCENE==14
  return mix(vec3(.2,.21,.18),vec3(.42,.4,.33),c);
#else
  return mix(vec3(.05,.035,.028),vec3(.13,.085,.06),c);
#endif
}
vec3 pal(float i){float k=mod(i,7.);return k<1.?vec3(.86,.27,.18):k<2.?vec3(.95,.72,.28):k<3.?vec3(.25,.27,.85):k<4.?vec3(.93,.9,.84):k<5.?vec3(.2,.55,.4):k<6.?vec3(.93,.45,.55):vec3(.3,.22,.3);}
void main(){ vec2 u=(gl_FragCoord.xy+J-.5*R)/R.y*2.; vec3 ro=vec3(0,0,9),ta=vec3(0); float z=3.; vec3 L=normalize(vec3(-.55,.75,.75)); vec3 key=vec3(1.5,1.28,.98),amb=vec3(.2,.2,.23);
#if SCENE==9
  z=3.35; ro=vec3(0,.1,9); ta=vec3(0,-.02,0); L=normalize(vec3(-.8,.55,.45)); key=vec3(1.45); amb=vec3(.07);
#elif SCENE==10
  ro=vec3(.25,.75,8.2); ta=vec3(.1,.42,0); z=3.35; L=normalize(vec3(.12,.85,-.6)); key=vec3(1.5,1.3,1.); amb=vec3(.62,.58,.6);
#elif SCENE==11
  z=2.45; ro=vec3(0,.2,9); ta=vec3(0,-.12,0); L=normalize(vec3(.35,.8,.45)); amb=vec3(.78,.74,.76); key=vec3(1.6,1.48,1.25);
#elif SCENE==13
  ro=vec3(-.55,-.02,6.); ta=vec3(-.5,-.02,1.); z=11.; L=normalize(vec3(-.6,.7,.8));
#elif SCENE==14
  z=3.6;
#elif SCENE==4
  L=normalize(vec3(-.75,.7,.55));
#elif SCENE==8
  amb=vec3(.09,.07,.07);
#elif SCENE==1
  L=normalize(vec3(-.7,.8,.45)); z=3.4;
#endif
  vec3 f=normalize(ta-ro),r=normalize(cross(f,vec3(0,1,0))),v=cross(r,f),rd=normalize(u.x*r+u.y*v+z*f); float t=2.; vec4 m; F(i,150){float d=map(ro+rd*t);m=M;if(d<.0012*t*.4||t>22.)break;t+=d*.85;}
  vec3 c; float al=1.;
  if(t>21.){ c=sky(u); al=0.; } else { vec3 p=ro+rd*t,n=nor(p,t); m.y=m.y; float id=m.y; vec2 w=m.zw; vec3 b=vec3(.8); float sp=.12,g=12.,sss=.25;
    if(id==PIP){ b=mix(vec3(.93,.86,.76),vec3(.8,.69,.57),smoothstep(.2,-.9,w.y)); if(w.x<5.){ vec2 q=vec2(abs(w.x),w.y); b=mix(b,vec3(.93,.45,.4),.55*exp(-dot((q-vec2(.52,-.24))*vec2(6.,9.),(q-vec2(.52,-.24))*vec2(6.,9.)))); float sm=abs(length((w-vec2(0,-.17))*vec2(1.,1.))-.13); if(w.y<-.2) b=mix(vec3(.12,.07,.09),b,smoothstep(.018,.034,sm)); } sss=.35; }
    else if(id==EYE){b=vec3(.05,.035,.05);sp=1.2;g=70.;} else if(id==GLINT){b=vec3(1.6);} else if(id==ROD){b=vec3(.55,.42,.3);sp=.4;} else if(id==GOLD){b=vec3(.95,.66,.22);sp=.9;g=40.;}
    else if(id==CLOUD){b=vec3(.92,.86,.76);sss=.55;sp=0.;} else if(id==WING){float e=fract(w.x*.333)*3.; b=mix(vec3(.93,.89,.8),vec3(.62,.56,.47),.6*smoothstep(.0,.012,abs(fract(w.x*40.)-.5)*.02)); b*=.82+.18*sin(w.x*220.);sp=.05;}
    else if(id==RED){b=vec3(.72,.2,.1)*(.8+.4*fbm(p*2.));sp=.15;} else if(id==GLOVE){b=mix(vec3(.93,.8,.67),vec3(.85,.62,.48),ns(p*1.3)*.6);sp=.12;sss=.4;} else if(id==PILL){b=vec3(.02);sp=1.6;g=60.;} else if(id==BROW){b=vec3(.2,.1,.08);} else if(id==LEAF){b=vec3(.42,.16,.09)*(.7+.6*h1(w.y));sp=.25;} else if(id==TEAR){b=vec3(.8);sp=2.;g=90.;}
#if SCENE==11
    sss=.3; if(id==40.){b=vec3(.96); vec2 g2=vec2(w.x*9.,w.y*11.); g2.x+=.5*mod(floor(g2.y),2.); float rr=.62*smoothstep(.35,-.75,w.y); if(length(fract(g2)-.5)<rr)b=vec3(.13,.18,.85);} else if(id==41.)b=vec3(.2,.12,.08); else if(id==29.)b=vec3(.95); else if(id==34.)b=mix(vec3(.12,.42,.16),vec3(.42,.75,.28),w.y)*(abs(w.x)<.02?1.25:1.); else if(id==42.){b=mix(vec3(.99,.97,.92),vec3(.75,.86,.6),smoothstep(.75,.2,w.y))*(1.-.1*smoothstep(.03,.0,abs(w.x)));sss=.6;}
#endif
#if SCENE==9
    float vn=fbm(p*1.6+2.*fbm(p*2.3)); if(id!=EYE&&id!=GLINT){b=vec3(.84)-.35*smoothstep(.035,.0,abs(vn-.5));} else b=id==EYE?vec3(.1):vec3(.8); sp=.35; g=26.; sss=.12;
#elif SCENE==10
    sss=.3; if(id==20.){b=mix(vec3(.86,.38,.2),vec3(.95,.52,.3),smoothstep(-1.,4.,w.y));} else if(id==21.)b=vec3(.93,.91,.9); else if(id==22.){vec2 gr=abs(fract(w*4.)-.5);b=mix(vec3(.1,.55,.38),vec3(.5,.85,.68),smoothstep(.46,.49,max(gr.x,gr.y)));} else if(id==23.)b=vec3(.97,.95,.92); else if(id==24.){float a=fbm(vec3(w*1.5,2.)),k=fbm(vec3(w*4.,7.)); b=mix(mix(vec3(.45,.75,1.3),vec3(1.7),smoothstep(.45,.6,a)),mix(vec3(.35,.8,.2),vec3(.8,1.15,.4),k),smoothstep(.1,-.5,w.y+.6*k-.2))*1.25; c=b; O=vec4(pow(c/(1.+c*.35),vec3(.4545)),1.); return;}
    else if(id==25.)b=vec3(.62,.3,.16); else if(id==26.){float a=length(w);b=a>.56?vec3(.95):vec3(.98,.97,.94); if(abs(w.x)<.02&&w.y<.0&&w.y>-.42||abs(w.y*.8+w.x*.6)<.025&&w.x>0.&&a<.32)b=vec3(.15);} else if(id==27.)b=vec3(.75,.75,.8); else if(id==28.){b=mix(vec3(.22,.2,.85),vec3(.5,.42,1.),w.y+.5)*1.2; float nb=length(max(abs(w-vec2(0,.52))-vec2(.17,.02),0.))-.04; if(nb<0.)b=vec3(.01); vec2 q=(w-vec2(0,-.12))/.27; float pd=max(length(q*vec2(1.,1.06))-1.,-(q.y+.72)); if(pd<0.)b=vec3(.97,.92,.85); if(length((vec2(abs(q.x),q.y)-vec2(.35,0.))*vec2(1.35,1.))<.2)b=vec3(.1,.08,.12); if(length(q-vec2(0,1.42))<.15)b=vec3(1.,.8,.4); if(abs(q.x)<.04&&q.y>.95&&q.y<1.35)b=vec3(.8,.72,.65); sss=.9;} else if(id==29.)b=vec3(.95); else if(id==19.){b=vec3(.97,.96,.94);if(fract(w.y*14.)<.22&&abs(w.x)<.38&&abs(w.y)<.28)b=vec3(.7,.7,.75);} else if(id==33.)b=vec3(.95,.4,.28); else if(id==34.)b=mix(vec3(.1,.38,.16),vec3(.35,.68,.25),w.y); else if(id>=30.)b=pal(id*1.7);
#endif
    float sh=shd(p+n*.01,L),df=max(dot(n,L),0.),wr=max(dot(n,L)*.6+.4,0.); vec3 h=normalize(L-rd); float o=ao(p,n);
    c=b*(key*df*mix(sh,1.,sss*.25)+amb*o*(1.+.5*n.y)+key*vec3(.5,.3,.2)*wr*sss*.35*o)+sp*pow(max(dot(n,h),0.),g)*sh*key; float rim=pow(1.-max(dot(n,-rd),0.),3.);
    c+=rim*b*(id==CLOUD?.1:.22)*vec3(.7,.75,.9)*o;
#if SCENE!=9&&SCENE!=10&&SCENE!=11
    c=mix(c,sky(u),smoothstep(12.,18.,t)*.6);
#endif
  }
  c=c/(1.+c*.32); c=pow(max(c,0.),vec3(.4545));
#if SCENE!=9&&SCENE!=10&&SCENE!=11
  c=mix(c,c*vec3(1.06,.98,.82),.8); c*=1.-.16*dot(u*vec2(.6,1.),u*vec2(.6,1.));
#endif
  O=vec4(c,al); }
