# Original soundtrack + sound design for the 18.1667 s launch film. Pure maths (numpy only, no samples).
# Feel: 104 BPM glitch / breakbeat (one 16th = S), E minor that opens into G major at the logo.
# The hook is five notes, G D B E + F#. The F# always hangs; only the logo answers it with a high G.
#   python3 store/launch/sound.py   ->  store/launch/assets/sound.wav
import numpy as np, wave, os
SR=48000; T=18+1/6; N=round(T*SR); S=.14444; PAD=SR*3
rng=np.random.default_rng(104)
HERE=os.path.dirname(os.path.abspath(__file__))

# ---------- small tools ----------
tt=lambda d:np.arange(int(d*SR))/SR
hz=lambda m:440*2**((np.asarray(m,float)-69)/12)
sat=lambda x,d:np.tanh(x*d)/np.tanh(d)
def edge(x,a=.002,r=.006):                      # click-free start and end
    n=len(x); t=np.arange(n)/SR; e=np.minimum(1,t/a)*np.minimum(1,(n/SR-t)/r)
    return x*(e if x.ndim==1 else e[:,None])
def filt(x,lo=0,hi=1e9,o=2):                    # gentle zero-phase band filter
    n=len(x)+2048; f=np.maximum(np.fft.rfftfreq(n,1/SR),1e-3); g=1/np.sqrt((1+(lo/f)**(2*o))*(1+(f/hi)**(2*o)))
    return np.fft.irfft(np.fft.rfft(x,n,axis=0)*(g if x.ndim==1 else g[:,None]),n,axis=0)[:len(x)]
def noise(d,lo,hi,o=2):
    x=filt(rng.standard_normal(int(d*SR)),lo,hi,o); return x/(np.abs(x).max()+1e-9)
def sweep(x,fc,res=.0,o=3):                     # moving low-pass with a little resonance (fc = Hz per sample)
    H=256; W=1024; w=np.hanning(W+1)[:W]; n=len(x); y=np.zeros(n+2*W); xp=np.r_[np.zeros(W),x,np.zeros(W)]
    idx=np.arange(0,n+W,H); fr=xp[idx[:,None]+np.arange(W)]*w; c=fc[np.clip(idx-W//2,0,n-1)][:,None]
    f=np.fft.rfftfreq(W,1/SR)[None]; g=1/np.sqrt(1+(f/c)**(2*o))+res*np.exp(-((f-c)/(c*.18+30))**2)
    fr=np.fft.irfft(np.fft.rfft(fr,axis=1)*g,W,axis=1)*w
    for i,a in enumerate(idx): y[a:a+W]+=fr[i]
    return y[W:W+n]/1.5
def saw(f,ph=0.):                               # band-limited (polyBLEP) saw, f = Hz per sample
    dt=f/SR; p=(ph+np.cumsum(dt))%1; y=2*p-1; a=p<dt; b=p>1-dt
    y[a]-=(lambda q:2*q-q*q-1)(p[a]/dt[a]); y[b]-=(lambda q:q*q+2*q+1)((p[b]-1)/dt[b]); return y

# ---------- buses ----------
BUS={k:np.zeros((N+PAD,2)) for k in('drum','bass','music','sfx','hit')}    # hit = the big scene accents, never ducked
CUTS=[0,3.133,5.467,7.10,7.733,9.667,10.533,11.667,12.95,13.467,15.167,T+3]   # picture scenes: nothing rings across a hard cut
SEND={k:np.zeros((N+PAD,2)) for k in('room','hall')}
def put(bus,x,t,g=1,pan=0.,room=0.,hall=0.,ring=False):
    i=round(t*SR)
    if x.ndim==1: x=np.stack([x*np.cos((pan+1)*np.pi/4),x*np.sin((pan+1)*np.pi/4)],1)*2**.5
    end=(T+2) if ring else next(c for c in CUTS if c>t+.004)
    m=min(len(x),round(end*SR)-i,N+PAD-i); y=x[:m]*g
    if m<len(x): k=min(m,int(.008*SR)); y[-k:]*=np.linspace(1,0,k)[:,None]
    BUS[bus][i:i+m]+=y
    if room: SEND['room'][i:i+m]+=y*room
    if hall: SEND['hall'][i:i+m]+=y*hall

# ---------- drums ----------
def kick(d=.34,f1=48,p=1.):
    t=tt(d); f=f1+(150*np.exp(-t*42)+260*np.exp(-t*240))*p
    x=np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-t*8.5)*np.minimum(1,(d-t)/.05)
    return edge(sat(x,2.2)+.30*noise(d,1800,7000)*np.exp(-t*330),.0004)
def snare(d=.26,tone=188):
    t=tt(d); b=np.sin(2*np.pi*np.cumsum(tone*(1+.5*np.exp(-t*90)))/SR)*np.exp(-t*26)
    n=noise(d,900,8200)*(np.exp(-t*21)*.8+np.exp(-t*120)*.6); c=noise(d,1200,3600)*sum(np.exp(-np.maximum(t-q,0)*180)*(t>=q) for q in(0,.009,.019))*.4
    return edge(sat(b*.75+n*.75+c,1.5),.0004)
def ghost(): t=tt(.09); return edge(noise(.09,700,5200)*np.exp(-t*60)+.4*np.sin(2*np.pi*210*t)*np.exp(-t*70),.001)
def hat(d=.05,dec=95,lo=6800):
    t=tt(d+.02); m=sum(np.sign(np.sin(2*np.pi*f*t+f)) for f in(3170,4230,5410,6130,7390))/5
    return edge(filt(m*.35+rng.standard_normal(len(t))*.35,lo,12500,3)*np.exp(-t*dec),.0008)
def thud(p):                                    # an app window landing on the pile
    t=tt(.2); f=p*(1+1.3*np.exp(-t*75)); return edge(sat(np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-t*19),1.8)+.42*noise(.2,500,3800)*np.exp(-t*80)+.2*noise(.2,2600,7000)*np.exp(-t*260),.0005)
K,K2=kick(),kick(.22,55,.8); SN,SN2=snare(),snare(.18,224); HH=[hat(.05,d) for d in(80,105,130,150)]; OH=hat(.2,17,6200)
duck=np.ones(N+PAD)
def D(kind,t,g=1.,dk=.85):
    if kind=='K':
        put('drum',K,t,.95*g,0,.05); i=round(t*SR); m=int(.24*SR); duck[i:i+m]=np.minimum(duck[i:i+m],1-dk*(1-np.linspace(0,1,m)**1.6))
    elif kind=='k': put('drum',K2,t,.7*g,0,.04); i=round(t*SR); m=int(.13*SR); duck[i:i+m]=np.minimum(duck[i:i+m],1-.6*(1-np.linspace(0,1,m)))
    elif kind=='S': put('drum',SN,t,.95*g,.03,.30,.05)
    elif kind=='s': put('drum',SN2,t,.72*g,-.12,.25)
    elif kind=='g': put('drum',ghost(),t,.60*g,rng.uniform(-.3,.3),.25)
    elif kind=='h': put('drum',HH[rng.integers(4)],t,.85*g*rng.uniform(.8,1.1),rng.uniform(.1,.42),.05)
    elif kind=='o': put('drum',OH,t,.62*g,-.3,.08)

# ---------- tonal voices ----------
def pip(m,d=.42,br=1.,duty=.31,scoop=.10):      # THE HOOK VOICE: a warm little pulse that chirps into its note
    out=[]; t=tt(d)
    for c in(-5,5):
        f=hz(m+c/100)*(1-scoop*np.exp(-t/.007)); ph=2*np.pi*np.cumsum(f)/SR; x=0; f0=float(hz(m))
        for k in range(1,int(min(26,9500/f0))+1): x=x+np.sin(np.pi*k*duty)/k*np.sin(k*ph)*np.exp(-t*(3.6+(1.5/br)*k**1.25*(f0/500)**.6))
        out.append(x+.32*np.sin(ph/2)*np.exp(-t*8))
    return edge(sat(np.stack(out,1)*.75,1.5),.0015,.03)
VOW={'o':((420,1.,150),(820,.7,170),(2500,.10,350)),'a':((760,1.,190),(1240,.75,220),(2650,.25,400)),'i':((310,1.,130),(2150,.5,320),(2950,.35,400)),'e':((520,1.,160),(1800,.6,280),(2600,.3,400))}
def vox(m0,m1,d,v0='o',v1='a',gl=.05,dec=0.):   # a tiny sung chop (formant synthesis), the companion's voice
    t=tt(d); u=np.clip(t/d*1.6,0,1); m=m1+(m0-m1)*np.exp(-t/gl)+.14*np.sin(2*np.pi*6*t)*np.clip(t*5-.5,0,1); o=[]
    for c in(-7,7):
        f=hz(m+c/100); ph=2*np.pi*np.cumsum(f)/SR; x=0
        for k in range(1,int(5200/f.max())+1):
            A=lambda v:sum(g*np.exp(-((k*f-fc)/bw)**2) for fc,g,bw in VOW[v]); x=x+(A(v0)*(1-u)+A(v1)*u+.05/k)*np.sin(k*ph+k*k*.4)
        o.append(x)
    return edge(sat(np.stack(o,1)*.55,1.4)*np.exp(-t*dec)[:,None],.006,.03)
def pad(ms,d,c0,c1,a=.05,r=.2,curve=1.,det=9):  # wide warm chord; brightness moves c0 -> c1 Hz
    t=tt(d); fc=c0*(c1/c0)**((t/d)**curve); o=[]
    for s in(0,1):
        x=0
        for j,m in enumerate(ms):
            for q in(-1,.15,1): x=x+saw(np.full(len(t),float(hz(m+(q*det+(s*2-1)*3)/100))),rng.random())
        o.append(sweep(x/len(ms)/1.8,fc,.1))
    return edge(np.stack(o,1),a,r)
def stab(ms,d=.5,top=5200,dec=7.): t=tt(d); x=pad(ms,d,top,260,.002,.05,.42,13); return x*np.exp(-t*dec)[:,None]
def sub(m,d,m0=None,dec=1.2,gl=.03,dr=1.5):
    t=tt(d); f=hz(m+((m0 or m)-m)*np.exp(-t/gl)); ph=2*np.pi*np.cumsum(f)/SR
    return edge(sat(np.sin(ph)+.22*np.sin(2*ph)+.07*np.sin(3*ph),dr)*np.exp(-t*dec),.004,.025)
def growl(m,d,lo=180,hi=1500,wob=1.,dec=2.):    # mid bass with a moving mouth
    t=tt(d); f=np.full(len(t),float(hz(m))); x=saw(f*1.006)+saw(f*.994,.4)+.7*saw(f*2.003,.2)
    fc=lo+(hi-lo)*np.abs(np.sin(np.pi*wob*t/d+.35))**1.5*np.exp(-t*dec); return edge(filt(sat(sweep(x/2.4,fc,.9),2.4),95,1e9),.003,.02)
def riser(d,f0,f1,lo=400,p=2.5): t=tt(d); u=t/d; x=sweep(rng.standard_normal(len(t))*.5,f0*(f1/f0)**u,.8); return edge(filt(x,lo)*u**p,.01,.004)
def tone_rise(d,m0,m1,p=2.): t=tt(d); u=t/d; f=hz(m0+(m1-m0)*u**1.5); return edge((saw(f)+saw(f*1.008,.3))*.25*u**p,.01,.004)
def impact(d=1.4,m=28,top=9000,air=.35):        # sub boom + body + dust
    t=tt(d); f=hz(m)+120*np.exp(-t*24); b=sat(np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-t*4.6),1.7); n=noise(d,300,top)*(np.exp(-t*30)*.8+np.exp(-t*6)*.22)
    return edge(b+n*air,.0004,.1)

# ---------- small dry interface sounds ----------
def key(t,g=1.):                                # one keyboard key: tick + tiny plastic body
    e=tt(.045); p=rng.uniform(.8,1.3); x=noise(.045,1500*p,5200*p)*np.exp(-e*rng.uniform(170,300))+.55*np.sin(2*np.pi*310*p*e)*np.exp(-e*130)
    put('sfx',edge(x,.0004),t,.17*g*rng.uniform(.6,1.1),rng.uniform(-.35,.35),.12)
def typing(a,b,n,g=1.):
    for q in np.linspace(a,b,n): key(q+rng.uniform(-.008,.008)*(q>a),g)
def tick(t,g=1.,p=None):                        # app cut: a short pitched snap, never twice the same
    p=p or rng.choice([330,415,520,660,790,930]); e=tt(.05); x=np.sin(2*np.pi*np.cumsum(p*(1+1.6*np.exp(-e*400)))/SR)*np.exp(-e*110)*.6+noise(.05,1100,rng.uniform(4500,9000))*np.exp(-e*190)
    put('sfx',edge(x,.0003),t,.36*g*rng.uniform(.8,1.1),rng.uniform(-.5,.5),.15)
def crumble(a,b,n,g=1.,down=True):              # an image falling apart into characters
    for u in np.sort(rng.random(n))**(.8):
        d=rng.uniform(.006,.022); e=tt(d); p=(3600 if down else 900)*2**(-(2.6 if down else -1.6)*u+rng.uniform(-.6,.6))
        x=(np.sign(np.sin(2*np.pi*p*e))*.4+noise(d,p*.7,p*2)*.6)*(1-e/d)**1.5; put('sfx',edge(filt(x,200,7000),.0004,.002),a+(b-a)*u,.17*g*(1-.6*u)*rng.uniform(.4,1.),rng.uniform(-.8,.8),.2)

# ---------- the hook ----------
HOOK=[67,74,71,76,78]; HOME=79; RHY=[0,3,4,6,8]     # G D B E F#, home = G ; rhythm in 16ths
def note(m,t,g=1.,d=.42,br=1.,oc=0,room=.12,hall=.12):
    put('music',pip(m+oc,d,br),t,.42*g,0,room,hall)

def dots(t0,step,n,ms,g=.2,start=0):             # quiet dot-matrix sparkle in 16ths: keeps everything moving
    for i in range(n):
        if (i*5+start)%8 in(0,3): continue
        put('music',pip(ms[(i*3+start)%len(ms)],.085,1.5,.22,.04),step(i) if callable(step) else t0+i*step,g*(1. if i%2 else .7),.62*(-1)**i,.1,.12)

# ================= 1. OPENING  0.00 - 3.13 =================
put('music',pad([52,59,64,66],.62,220,900,.12,.01),0,.13,0,0,.2); typing(.02,.56,10,.8)
for i,q in enumerate((.33,.41,.49,.57)): tick(q,.75+.1*i,[392,440,494,587][i])
put('sfx',riser(.30,500,6000),.325,.20)
EM=[52,59,62,66,71]
put('hit',impact(1.0,28),.633,.80,0,.2,.12); D('K',.633,.8); put('hit',stab(EM+[78],.5),.633,.75,0,.15,.3); put('bass',sub(28,.42,40),.633,.5)
for q,m in zip((.70,.77,.85,.94),HOOK): note(m,q,.95,.16,1.1,0,.2,.2); tick(q,.5)
note(78,1.10,.9,.3,1.2); crumble(1.10,1.45,46); put('bass',growl(40,.22,150,900),1.10,.20); D('s',1.10,.8)
CUT1=[1.45,1.57,1.67,1.77,1.90,2.00,2.10,2.20,2.30,2.43,2.63,2.73,2.83,2.93,3.03]
for i,q in enumerate(CUT1): tick(q,.75+.03*i)
for k,q,g in(('K',1.45,.9),('h',1.57,1),('g',1.67,1),('h',1.77,.8),('K',1.90,1),('h',2.0,.8),('g',2.10,1.),('o',2.10,.8),('h',2.20,1),('k',2.30,1),('S',2.433,1),('h',2.53,.8),('k',2.633,.9),('K',2.733,.9),('s',2.833,.6),('s',2.933,.8),('s',2.983,.6),('S',3.033,.9)): D(k,q,g)
typing(1.51,2.98,15,.8)
for q,m,d in((1.45,40,.3),(1.90,40,.34),(2.30,38,.12),(2.433,36,.28),(2.733,36,.14),(2.90,38,.2)): put('bass',sub(m-12 if m>38 else m,d,m-5),q,.5); put('bass',growl(m,d,170,1300,1.4),q,.25)
for m,q in((67,1.45),(74,1.57),(74,1.61),(71,1.67),(67,1.77),(67,1.82)): note(m,q,.75,.10,1.2)
put('bass',growl(38,.11,250,1500),1.67,.25); put('bass',growl(38,.11,250,1900),1.77,.25); dots(1.90,.1,11,[83,86,88,91,95],.15)
for m,q in zip(HOOK,(1.90,2.30,2.433,2.733,3.033)): note(m,q,1.05,.40,.8+.25*(q-1.4))
put('music',pad([64,66,71,74],1.2,400,3800,.3,.01,1.4),1.93,.20,0,0,.15); put('sfx',riser(.7,700,7500),2.42,.15); put('sfx',tone_rise(.6,52,64),2.52,.13)

# ================= 2. WHITE, AIR, THEN THE PILE  3.13 - 5.47 =================
put('hit',impact(.30,31,11000,.6),3.133,1.0,0,.3,.3); put('hit',stab([55,62,66,71,74],.55,6500,8),3.133,.62,0,.2,.45)
typing(3.40,3.95,9,1.05); note(67,3.42,.22,.3,.6); note(74,3.87,.22,.3,.6)
put('sfx',riser(.115,500,5000,300,1.5),4.113,.34); put('sfx',tone_rise(.115,45,64,1.),4.113,.18)
PILE=[4.23,4.30,4.40,4.47,4.53,4.60,4.80,5.00,5.10,5.20,5.30]
for i,q in enumerate(PILE):
    u=i/10; put('drum',thud(72*2**(u*.85+rng.uniform(-.1,.1))),q,.50+.32*u,rng.uniform(-.35,.35)*(1-u*.5),.22); tick(q,.35+.3*u)
    put('bass',growl(28+[0,0,3,0,5,3,7,10,12,14,15][i]+12,.12,220,700+1500*u),q,.13+.16*u)
for q,g in((4.23,.8),(4.60,.7),(4.80,.7),(5.00,.8)): D('k',q,g)
for i,q in enumerate((4.70,4.90,5.05,5.10,5.15,5.20,5.25,5.30,5.35,5.40)): D('s' if i>2 else 'g',q,.35+.055*i)
for q in np.arange(4.65,5.36,.1): D('h',q,.8)
for i,(m,q) in enumerate(zip([67,74,71,76,71,76,78],(4.60,4.80,4.90,5.00,5.10,5.20,5.30))): note(m,q,.5+.07*i,.16,.8+.1*i)
put('sfx',riser(1.0,350,8000),4.43,.26); put('sfx',tone_rise(1.0,40,64),4.43,.20)

# ================= 3. "BUT", BLOBS, THE EYE  5.47 - 7.10 =================
put('hit',impact(1.55,28,9000,.8),5.467,1.75,0,.35,.45); D('K',5.467,1); put('hit',stab([40,47,52,55,59,66],.55,8000,7),5.467,1.5,0,.2,.35)
t=tt(1.55); put('bass',edge(filt(rng.standard_normal(len(t)),34,95,2)*np.minimum(1,t/.4)*np.exp(-np.maximum(t-.6,0)*1.2)*(1+.4*np.sin(2*np.pi*3.4*t)),.02,.08),5.54,.17)
for q in(5.55,5.62,5.69,5.745,5.80,5.85):       # blobs: wet low glides, closer and closer together
    d=.085; e=tt(d); a=rng.uniform(110,190); x=np.sin(2*np.pi*np.cumsum(a*(1+1.5*(e/d)**2))/SR)*np.sin(np.pi*e/d)**1.3; put('sfx',sat(x,1.8),q,.24,rng.uniform(-.4,.4),.2)
put('drum',thud(62),5.92,.62,0,.3,.1); tick(5.92,.6,415)
put('hit',impact(.5,31,7000,.45),6.31,.42,0,.3,.3); put('music',vox(59,71,.42,'o','a',.045,3.),6.31,.40,0,.2,.45); put('music',stab([52,59,66],.35,3500,10),6.31,.35,0,.1,.3)
typing(6.40,6.85,9,.9); x=riser(.17,400,5200,250,1.4); put('sfx',np.r_[x,x[::-1][:int(.11*SR)]*np.linspace(1,0,int(.11*SR))],6.70,.26,-.2,.15)
put('sfx',riser(.16,600,7000,300,1.8),6.94,.16)

# ================= 4. FOUR DOT LETTERS -> DROP  7.20 - 9.67 =================
for i,q in enumerate((7.20,7.30,7.42,7.56)):
    note(HOOK[i],q,.95,.13,1.3,0,.25,.0); note(HOOK[i],q,.45,.1,1.3,12); put('drum',thud([98,147,123,165][i]),q,.42,0,.12); tick(q,.5)
put('sfx',edge(noise(.09,2500,9500)*np.linspace(.35,1,int(.09*SR))**2,.0006,.003),7.63,.17); D('s',7.63,.7)
G=7.733; g=lambda s:float(np.interp(s,[0,1,2,3,4,5,6,12],[7.733,7.90,8.05,8.17,8.32,8.47,8.60,9.467]))     # the groove leans on the picture cuts: that is its swing
put('hit',impact(1.,28,10000,.5),G,.75,0,.2,.2)
for k,s,v in(('K',0,1.1),('h',0,.8),('h',1,.7),('k',1.5,.55),('o',2,1),('K',3,.75),('g',3.5,.9),('S',4,1.1),('h',5,.9),('g',5.5,.8),('K',6,1),('h',6.5,.6),('h',7,.9),('g',7.5,1),('K',8,.95),('S',8,.35),('o',8,.8),('h',8.5,.7),('s',9,.75)): D(k,g(s),v)
for q in(7.733,7.90,8.05,8.17,8.32,8.47,8.60): tick(q,.9)
for m,s,d in((28,0,.30),(28,2,.12),(40,3,.12),(31,4,.26),(31,6,.2),(33,7,.12),(36,8,.34)): put('bass',sub(m,d,m+7,.8),g(s),.60)
for m,s,d,w in((40,0,.26,1),(40,2,.13,1),(52,3,.10,1),(43,4,.13,1),(43,5,.13,2),(43,6,.22,2),(45,7,.13,1),(48,8,.32,3)): put('bass',growl(m,d,190,1900,w),g(s),.34)
for m,s in zip(HOOK,RHY): note(m,g(s),1.35,.42,1.35); note(m,g(s),.35,.3,1.2,12)
for a,b,s,d,v in((64,71,1,.17,'oa'),(71,67,2,.15,'ae'),(71,74,5,.17,'oi'),(74,71,7,.14,'ea')): put('music',vox(a,b,d,*v,.03),g(s),.27,.0,.15,.25)
put('hit',stab([52,59,62,67],.4,4500,8),G,.7,0,.1,.2); put('music',stab([55,59,62,69],.3,3800,10),g(4),.40,0,.1,.2); put('music',stab([48,59,64,66],.35,4200,8),g(8),.5,0,.1,.2)
crumble(8.66,9.12,30,.9,False)                  # letters raining
dots(0,g,9,[83,86,88,91,95],.20); put('music',pad([52,59,62,67,74],8*S-.01,1300,3200,.01,.02),G,.42,0,0,.1); put('music',pad([48,59,64,66,72],.23,3000,4200,.01,.01),g(8),.42,0,0,.1)
for i,q in enumerate((9.133,9.233,9.333)): note(78,q,.8+.28*i,.10+.03*i,1.+.3*i); put('drum',thud(82+14*i),q,.42+.2*i,0,.1); put('bass',growl(38,.08,300,900+500*i),q,.2+.05*i)
put('sfx',riser(.165,500,9000,250,1.3),9.467,.42,0,.1); put('sfx',tone_rise(.165,50,78,1.2),9.467,.28); put('sfx',edge(noise(.022,2500,9000),.0005,.004),9.633,.10)

# ================= 5. "TINY" (warm) AND "NOTCH" (heavy)  9.67 - 11.67 =================
W=9.667; put('hit',impact(.86,36,6000,.28),W,.62,0,.2,.4); D('K',W,.8,.45); put('hit',stab([48,55,59,64,67,74],.6,3000,4.5),W,.95,0,.1,.4); put('music',pad([48,55,59,64,67,74],.866,1100,2600,.004,.06,1.),W,.80,0,0,.4); put('bass',sub(36,.72,43,.5),W,.55)
put('music',vox(67,74,.60,'i','e',.05,1.2),W+.0,.26,0,.1,.5)
for m,s in zip(HOOK[1:],(1,2,3.5,5)): note(m,W+s*S,.62,.4,.7,0,.1,.4)
for k,s,v in(('h',2,.6),('S',4,.75),('h',5,.7),('k',5,.6),('g',5.5,.8)): D(k,W+s*S,v)
W=10.533; H=.1417; put('hit',impact(1.1,28,9000,.5),W,.85,0,.2,.35); D('K',W,1.1); put('hit',stab([40,52,59,62,66,71],.5,5200,6),W,.85,0,.1,.3); put('music',pad([52,59,62,66,71,74],1.13,3600,1000,.003,.02,.8),W,.74,0,0,.35); put('bass',sub(28,.50,40,.4),W,.62); put('bass',growl(40,.50,200,1700,3,.6),W,.36)
for k,s,v in(('h',1,.7),('g',1.5,.8),('h',2,.8),('K',3,.9),('S',4,1.1),('h',5,.8),('g',5.5,.9),('k',6,.9),('s',6.5,.6),('s',7,.8),('s',7.33,.6),('s',7.66,.8)): D(k,W+s*H,v)
put('bass',sub(31,.20,38),W+4*H,.55); put('bass',growl(43,.2,200,1900,2),W+4*H,.34); put('bass',sub(38,.22,33),W+6*H,.5); put('bass',growl(38,.26,200,2400,4),W+6*H,.34)
for m,s in zip((79,76,71,74,76,78),(0,2,3,4,6,7)): note(m,W+s*H,1.,.34,1.2)
dots(W,H,8,[83,86,88,90,95],.18,2); put('music',vox(71,66,.32,'a','o',.06),W+4*H,.26,0,.1,.3)

# ================= 6. DARK: BARS, FLASH, THE GLINT  11.67 - 13.47 =================
put('drum',thud(55),11.667,.45,0,.2,.2); put('bass',sub(26,.62,None,0),11.70,.17)
for i in range(9):                              # bars climbing: soft steps up the scale, brighter each time
    m=[50,54,57,62,64,66,69,74,78][i]; put('music',pad([m],.62-.065*i,500+240*i,900+500*i,.01,.01),11.70+.065*i,.085+.012*i,0,.0,.35); put('drum',HH[i%4],11.70+.065*i,.06+.02*i,(-.6+.15*i))
put('sfx',riser(.62,500,7000),11.70,.20)
put('hit',stab([50,57,62,64,69,76],.45,8000,9),12.333,.72,0,.2,.5); put('hit',impact(.5,38,11000,.6),12.333,1.0,0,.25,.35)
for q,m in((12.47,74),(12.63,69)): tick(q,1.2); D('s',q,.75); note(m,q,.55,.2,.9,0,.2,.4); put('drum',thud(110),q,.4,0,.2)
t=tt(.48); put('sfx',edge(noise(.48,3000,9000)*(.5+.5*(t/.48)),.1,.04),12.95,.012); put('bass',sub(28,.46,None,0),12.97,.045)
put('music',pip(90,.22,.6),13.20,.055,.25,.1,.9); put('sfx',riser(.10,800,6000,400,1.6),13.33,.07)

# ================= 7. CARD RUN  13.47 - 15.17  (cards every 4 frames) =================
C=13.467; q4=4/30; c=lambda s:C+s*q4
put('hit',impact(.8,28,10000,.5),C,.75,0,.2,.2)
for i in range(13): tick(c(i),.85+.02*i,[392,494,440,587][i%4]*(1+(i//4)*.12))
for k,s,v in(('K',0,1.1),('h',.5,.6),('g',1,1),('o',2,.8),('h',2.5,.6),('K',3,.9),('S',4,1.1),('h',4.5,.6),('g',5,.9),('h',5.5,.7),('K',6,1),('g',6.5,.8),('h',7,1),('K',8,1),('S',8,.6),('h',8.5,.8),('k',9,.9),('g',9.5,1),('S',10,.9),('s',10.5,.5),('k',11,.9),('s',11,.7),('s',11.33,.6),('s',11.66,.75),('S',12,1.1),('K',12,.8)): D(k,c(s),v)
for i,(m,s,d) in enumerate(((28,0,.34),(28,3,.12),(31,4,.24),(31,6,.12),(33,7,.12),(36,8,.24),(36,10,.12),(38,11,.12),(38,12,.09))): put('bass',sub(m,d,m+5,.6),c(s),.58); put('bass',growl(m+12,min(d,.24),200,1500+140*i,1+i%3),c(s),.35)
for m,s in zip(HOOK,RHY): note(m,c(s),1.3,.34,1.35)
for m,s in((67,.5),(74,3.5),(71,4.5),(76,6.5),(76,7),(78,8.5),(78,9),(76,10),(78,10.5),(78,11),(78,11.33),(78,11.66),(78,12)): note(m,c(s),.72,.12,1.5,12 if s>10 else 0)
for ms,s in(([52,59,62,67],0),([55,59,62,69],4),([48,59,64,66],8),([50,57,62,66],11)): put('music',stab(ms,.36,4800,8),c(s),.52,0,.1,.2)
for a,b,s,v in((71,74,1,'oa'),(74,71,2,'ai'),(71,76,5,'oe'),(76,74,7,'ia'),(74,78,9,'oa')): put('music',vox(a,b,.14,*v,.025),c(s),.27,0,.12,.2)
dots(C,q4,12,[83,86,88,91,95],.20,1); put('music',pad([52,59,62,67,74],8*q4-.01,1300,3600,.01,.01),C,.40,0,0,.1); put('music',pad([48,59,64,66,72],5*q4,2600,5200,.01,.01),c(8),.40,0,0,.1)
put('sfx',riser(.8,500,8000),14.33,.18); put('sfx',tone_rise(.8,52,66),14.33,.15)

# ================= 8. "MEET PIPNOTCH" -> HOME  15.17 - 18.17 =================
typing(15.20,15.55,8,1.)
M=16.467; L=M-8*S                               # the hook, alone, timed so its last note IS the logo
for m,s,v in zip(HOOK[:4],RHY,(.62,.72,.80,.95)): note(m,L+s*S,v,.42,.75+.1*s/2,0,.15,.4)
tick(15.60,1.15,440); put('drum',thud(120),15.60,.55,0,.25); D('g',15.62,.6)
put('music',pad([50,57,62,64,69],.80,300,3400,.35,.004,1.6),15.64,.30,0,0,.25); put('bass',sub(38,.60,None,0),15.744,.24)
for s,k,v in((4,'k',.45),(5,'h',.6),(6,'k',.6),(6.5,'h',.6),(7,'s',.55),(7.33,'s',.4),(7.66,'s',.55)): D(k,L+s*S,v)
put('sfx',riser(.5,500,8000),15.945,.17)
put('hit',impact(1.5,31,9000,.5),M,1.15,0,.2,.4); D('K',M,1); put('bass',sub(31,1.25,43,1.6),M,.60)
put('hit',stab([43,55,62,67,71,74,79],.9,7000,3.2),M,1.15,0,.1,.4); put('music',pad([55,62,67,69,71,74],1.55,3200,600,.01,.9),M,.42,0,0,.5)
note(HOME,M,1.5,.8,1.2,0,.15,.45); note(HOME-12,M,.6,.6,1.); put('music',vox(74,79,.5,'o','a',.04,3.),M,.24,0,.1,.4)
for m,s,v in((74,2,.55),(76,3,.6),(79,5,.62)): note(m,M+s*S,v,.4,.9,0,.12,.45)       # a small happy tag as the companion pops up
for q,s in((M+S*2,.7),(M+S*4,.6)): D('h',q,s)
D('s',M+4*S,.35)
for q,p in((17.0,620),(17.35,700)):             # two soft blinks
    e=tt(.05); put('sfx',edge(np.sin(2*np.pi*np.cumsum(p*(1-.35*e/.05))/SR)*np.exp(-e*70)+.25*noise(.05,900,3000)*np.exp(-e*220),.001),q,.17,.1,.15)

# ---------- glitch: re-trigger slices of the finished music, like a stuck sampler ----------
def stutter(t,sl,n,buses=('music','bass'),fade=.0):
    a=round(t*SR); m=round(sl*SR)
    for b in buses:
        x=BUS[b][a:a+m].copy(); k=96; x[:k]*=np.linspace(0,1,k)[:,None]; x[-k:]*=np.linspace(1,0,k)[:,None]
        for j in range(n): BUS[b][a+j*m:a+(j+1)*m]=x*(1-fade*j)
def crush(t,d,hold,mix=.6,b='music'):           # lo-fi moment: sample-and-hold
    a=round(t*SR); m=round(d*SR); x=BUS[b][a:a+m]; y=x[(np.arange(m)//hold)*hold]; BUS[b][a:a+m]=x*(1-mix)+filt(y,0,7000)*mix
stutter(2.10,.05,4); stutter(2.633,.0333,3); crush(1.10,.33,9); stutter(g(5),S/4,4); stutter(g(7),S/3,3); crush(9.133,.33,8,.5)
stutter(W+5*H,H/2,2); stutter(c(5),q4/2,2); stutter(c(9),q4/4,4); crush(c(10),q4*2.75,7,.5); stutter(5.10,.05,2); crush(4.6,.8,6,.35)

# ---------- mix ----------
def reverb(x,d,dec,lo,hi,pre):                  # own reverb: decaying noise, tails are cut at every scene change
    t=tt(d); ir=np.stack([filt(rng.standard_normal(len(t)),lo,hi)*np.exp(-t*dec)*np.minimum(1,t/.004) for _ in(0,1)],1); ir/=np.sqrt((ir**2).sum(0)); ir=np.r_[np.zeros((int(pre*SR),2)),ir]
    out=np.zeros((N+PAD,2)); ed=[round(q*SR) for q in CUTS]
    for a,b in zip(ed[:-1],ed[1:]):
        b=min(b,N+PAD); s=x[a:b]
        if not np.any(s) or b<=a: continue
        n=1<<int(np.ceil(np.log2(len(s)+len(ir)))); y=np.fft.irfft(np.fft.rfft(s,n,axis=0)*np.fft.rfft(ir,n,axis=0),n,axis=0)[:min(n,N+PAD-a)]
        k=b-a
        if k<len(y): u=np.arange(len(y)-k)/SR; y[k:]*=(np.exp(-u*45))[:,None]
        out[a:a+len(y)]+=y
    return out
room=reverb(SEND['room'],.45,13,250,7500,.004); hall=reverb(SEND['hall'],1.8,3.6,280,6000,.018)
dk=duck[:,None]
music=filt(BUS['music'],110,13000)*(.25+.75*dk); music=music+1.4*filt(music,1700,12000,1); bass=(BUS['bass']+1.6*filt(BUS['bass'],650,6000,1))*(.10+.90*dk)
drum=sat(BUS['drum']*.9,1.25); drum=drum+1.5*filt(drum,3200,14000,1); mix=drum*.50+bass*.62+music*1.12+BUS['sfx']*1.6+filt(BUS['hit'],0,12500)*.62+room*.50+hall*.60*(.45+.55*dk)
mix=mix[:N]
mid=mix.mean(1); side=filt((mix[:,0]-mix[:,1])/2,170,1e9,2)*.85; mid=filt(mid,27,1e9,2); mix=np.stack([mid+side,mid-side],1)     # lows in mono, no DC
env=np.ones(N); ts=np.arange(N)/SR
def dip(a,b,lv,f=.004): global env; env=np.minimum(env,np.where((ts>=a)&(ts<=b),lv,np.where(ts<a,np.clip((a-ts)/f,0,1)*(1-lv)+lv,np.clip((ts-b)/.0008,0,1)*(1-lv)+lv)))
for a,b,l in((.615,.6322,.05),(3.105,3.1322,.03),(4.222,4.2292,.2),(5.435,5.4662,.0),(7.10,7.1985,.0),(7.712,7.7322,.0),(9.652,9.6662,.03),(10.515,10.5322,.15),(11.64,11.6662,.05),(13.435,13.4662,.0),(15.167,15.198,.0),(16.45,16.4662,.05)): dip(a,b,l)
RIDE=[(0,1),(.63,1),(.634,.9),(3.12,.95),(3.13,1),(4.2,.85),(5.0,.80),(5.42,.72),(5.46,1),(5.58,1),(5.74,.42),(5.88,.5),(5.918,1),(7.72,1),(7.73,1.12),(9.6,1.12),(9.67,1),(10.5,1),(10.53,1.06),(18.2,1.06)]
env*=np.interp(ts,*zip(*RIDE)); fade=np.clip((18.10-ts)/.75,0,1)**1.6; mix*=(env*fade)[:,None]
def limit(x,gain,ceil=.84):                     # soft-clip the tips, then a look-ahead limiter on 4x oversampled peaks
    x=x*gain; x=np.where(np.abs(x)>.7,np.sign(x)*(.7+.6*np.tanh((np.abs(x)-.7)/.6)),x)
    n=len(x); up=np.abs(np.fft.irfft(np.r_[np.fft.rfft(x,axis=0),np.zeros((4*n//2+1-(n//2+1),2))],4*n,axis=0)*4).max(1)
    B=48; m=n//B+1; pk=np.r_[up,np.zeros(m*B*4-4*n)].reshape(m,-1).max(1); need=np.minimum(1,ceil/np.maximum(pk,1e-9)); L=np.array([need[max(0,i-1):i+4].min() for i in range(m)]); gr=1.; o=np.empty(m)
    for i in range(m): gr=min(L[i],gr+(1-gr)*.018); o[i]=gr
    o=np.minimum(o,np.r_[o[1:],o[-1]]); print('limiter: max %.1f dB, mean %.2f dB'%(20*np.log10(o.min()),20*np.log10(o).mean()))
    return x*np.interp(np.arange(n),np.arange(m)*B+B/2,o)[:,None]
if os.environ.get('STEMS'): np.savez(os.environ['STEMS'],**{k:v[:N].astype('f4') for k,v in dict(drum=drum*.5,bass=bass*.62,music=music*1.12,sfx=BUS['sfx']*1.6,hit=BUS['hit']*.62,rev=room*.5+hall*.6).items()})
out=limit(mix,.40)
w=wave.open(os.path.join(HERE,'assets','sound.wav'),'wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR)
w.writeframes(np.round((out+(rng.random(out.shape)-.5)/32768)*32767).astype('<i2').tobytes()); w.close(); print('ok %.4f s, peak %.3f'%(N/SR,np.abs(out).max()))
