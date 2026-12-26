# Original soundtrack for the trailer, made from plain maths (no samples): 120 BPM, one beat = 0.5 s.
import numpy as np, json, subprocess, wave, os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
SR=48000; sc=json.loads(subprocess.check_output(['node','trailer.js','--json'])); T=sum(s['dur'] for s in sc); N=int(T*SR); rng=np.random.default_rng(5)
dry=np.zeros((N+SR*3,2)); wet=np.zeros((N+SR*3,2)); hz=lambda m:440*2**((m-69)/12)
def put(x,t,g=1,pan=0,send=0.2):
    i=int(t*SR); x=x[:len(dry)-i]
    if i<0 or not len(x): return
    st=np.stack([x*np.cos((pan+1)*np.pi/4),x*np.sin((pan+1)*np.pi/4)],1)*g*1.3; dry[i:i+len(x)]+=st; wet[i:i+len(x)]+=st*send
tt=lambda d:np.arange(int(d*SR))/SR
def mallet(m,d=.9,b=1): t=tt(d); f=hz(m); a=np.minimum(1,t/.003); return a*(np.sin(2*np.pi*f*t)*np.exp(-5.5*t)+.32*b*np.sin(2*np.pi*2*f*t)*np.exp(-11*t)+.16*b*np.sin(2*np.pi*4.02*f*t)*np.exp(-26*t))
def bell(m,d=1.6): t=tt(d); f=hz(m); return np.minimum(1,t/.002)*(np.sin(2*np.pi*f*t)*np.exp(-3.2*t)+.4*np.sin(2*np.pi*2.76*f*t)*np.exp(-7*t)+.2*np.sin(2*np.pi*5.4*f*t)*np.exp(-14*t))
def bass(m,d): t=tt(d); f=hz(m); e=np.minimum(1,t/.008)*np.exp(-2.2*t)*np.minimum(1,(d-t)/.03); return np.tanh(1.5*(np.sin(2*np.pi*f*t)+.28*np.sin(4*np.pi*f*t)))*e
def pad(ms,d): t=tt(d); e=np.minimum(1,t/.35)*np.minimum(1,(d-t)/.35); return sum(np.sin(2*np.pi*hz(m)*k*t+m)/(k**1.7) for m in ms for k in(1,1.004,2,3))*e/len(ms)/2
def noise(d,lo,hi): n=int(d*SR); F=np.fft.rfft(rng.standard_normal(n)); f=np.fft.rfftfreq(n,1/SR); F*=1/(1+(lo/np.maximum(f,1))**4)/(1+(f/hi)**4); x=np.fft.irfft(F,n); return x/np.abs(x).max()
def kick(): t=tt(.3); f=46+95*np.exp(-t*38); return np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-13*t)+.12*noise(.3,1500,6000)*np.exp(-t*220)
def snap(): t=tt(.2); return noise(.2,1100,5200)*(np.exp(-t*34)+.55*np.exp(-np.abs(t-.012)*320))
def shaker(): t=tt(.08); return noise(.08,6500,14000)*np.minimum(1,t/.012)*np.exp(-t*48)
def pop(f0=330,f1=900,d=.11): t=tt(d); f=f0+(f1-f0)*(t/d)**.6; return np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-22*t)*np.minimum(1,t/.002)
def click(): t=tt(.05); return .7*np.sin(2*np.pi*1900*t)*np.exp(-150*t)+.5*noise(.05,2500,9000)*np.exp(-t*260)
def whoosh(d=.75): t=tt(d); k=t/d; a=noise(d,350,2200)*np.sin(np.pi*k)**2; b=noise(d,2000,7500)*np.sin(np.pi*k)**4; return a*.8+b*.35
CH=[[53,57,60,64],[55,59,62,67],[52,55,59,62],[57,60,64,67]]; ROOT=[41,43,40,45]; K,SN,SH=kick(),snap(),shaker(); END=T-4
PAT=[0,2,1,3,2,3,1,2]; HOOK=[[(0,76),(1,79),(1.5,81),(3,79)],[(0,74),(1,79),(2,78 if 0 else 79),(3,83)],[(0,79),(.5,76),(1.5,74),(3,71)],[(0,72),(1,76),(2,79),(3,76)]]
duck=np.ones(N+SR*3)
for bar in range(int(T/2)):
    t0=bar*2; c=CH[bar%4]; last=t0>=END
    if last: break
    put(pad([x+12 for x in c],2.15),t0,.10,0,.5)
    for i,q in enumerate(PAT): put(mallet(c[q]+12+(12 if i==7 else 0)),t0+i*.25,.17 if i%2 else .22,-.45 if i%2 else .45,.35)
    if t0>=1:
        for b,d in((0,.42),(.75,.2),(1,.42),(1.75,.2)): put(bass(ROOT[bar%4]+(12 if b==.75 else 0),d),t0+b,.33,0,0)
        for b in range(4):
            put(K,t0+b*.5,.62,0,0); i=int((t0+b*.5)*SR); m=int(.22*SR); duck[i:i+m]=np.minimum(duck[i:i+m],.55+.45*np.linspace(0,1,m))
    if t0>=6:
        for b in(.5,1.5): put(SN,t0+b,.2,.08,.35)
        for i in range(8): put(SH,t0+i*.25+(.014 if i%2 else 0),.075 if i%2 else .045,.3,.1)
    if t0>=6 and bar%8>=3 or t0>=30:
        for b,m in HOOK[bar%4]: put(bell(m),t0+b*.5,.085,-.15,.55)
music=dry.copy(); dry[:]=0; mw=wet.copy(); wet[:]=0; music*=duck[:,None]
t=0
for s in sc:
    put(pop(),t+.98,.32,0,.3)
    for i in range(s['words']): put(mallet(84+[0,4,7,11,12,14,16][i%7],.4),t+(.35 if s.get('end') else .1)+i*.1,.05,0,.4)
    for c in s['click']: put(click(),t+c,.42,.1,.1)
    for a in s['fly']: put(pop(260,1100,.3)*1,t+a,.12,.4,.4); put(pop(420,760),t+a+.5,.3,-.3,.3)
    if s['n']=='agents':
        for a in(1.05,5.55): put(bell(88,1.2),t+a,.13,.1,.6); put(bell(93,1.4),t+a+.11,.13,.1,.6)
        put(bell(83,1),t+3.02,.12,0,.6)
    if s['n']=='convert': put(pop(700,300,.16),t+2,.3,0,.3); put(bell(91,1.4),t+4.55,.12,.3,.6)
    if s['n']=='looks':
        for a,m in((2,84),(3,88)): put(bell(m,1.2),t+a,.12,0,.5)
    for i,a in enumerate(s['swap']): put(pop(330+i*45,820+i*90),t+a,.22,0,.3)
    if s.get('row'):
        for i in range(13): put(mallet([72,74,76,79,81,84,86,88,91,93,96,98,100][i],.4),t+.6+i*.075,.07,-.7+i*.115,.4)
    for h in s['hover']: put(pop(300,620,.14),t+h,.2,0,.3)
    if not s.get('end'): put(whoosh(),t+s['dur']-.52,.2,0,.3)
    else:
        put(pad([60,64,67,71,74],4.2),t,.16,0,.6); put(bass(36,1.6),t,.27,0,0); put(K,t,.36,0,.1)
        for i,m in enumerate([72,76,79,83,84,88,91]): put(bell(m,2.4),t+i*.125,.11,-.5+i*.16,.7)
    t+=s['dur']
mix=music+dry; send=mw+wet; ir=np.stack([noise(1.3,250,7000)*np.exp(-tt(1.3)*4.6) for _ in(0,1)],1); L=len(mix)+len(ir); L=1<<int(np.ceil(np.log2(L)))
rev=np.fft.irfft(np.fft.rfft(send,L,axis=0)*np.fft.rfft(ir,L,axis=0),L,axis=0)[:len(mix)]; mix=mix+rev*(.045)
mix=mix[:N]; f=int(1.1*SR); mix[-f:]*=np.linspace(1,0,f)[:,None]**1.5; mix=np.tanh(mix*1.15); mix/=np.abs(mix).max()/.89
w=wave.open('../out/media/music.wav','wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((mix*32767).astype('<i2').tobytes()); w.close(); print('ok',T,'s')
