// Tiny helpers for the art pages: stroke icons, window title bars, generated little pictures, a QR-like pattern.
const I={
play:'<path d="M7 4.5v15l12-7.5z" fill="currentColor" stroke-linejoin="round"/>',pause:'<path d="M8 5v14M16 5v14" stroke-width="4"/>',
next:'<path d="M5 5v14l10-7zM19 5v14" fill="currentColor" stroke-linejoin="round"/>',prev:'<path d="M19 5v14L9 12zM5 5v14" fill="currentColor" stroke-linejoin="round"/>',
shuffle:'<path d="M3 7h3.5c5 0 6 10 11 10H21M3 17h3.5c2 0 3.300-1.500 4.400-3.300M13.600 9.500C14.600 8 15.700 7 17.500 7H21M18.500 4.500 21 7l-2.500 2.500M18.500 14.500 21 17l-2.500 2.500"/>',
heart:'<path d="M12 20S4 15.200 4 9.500A4.300 4.300 0 0 1 12 7.300 4.300 4.300 0 0 1 20 9.500C20 15.200 12 20 12 20z"/>',
search:'<circle cx="11" cy="11" r="6.500"/><path d="m16 16 4.500 4.500"/>',plus:'<path d="M12 5v14M5 12h14"/>',check:'<path d="m5 12.500 4.500 4.500L19 7.500"/>',
folder:'<path d="M3.500 6.500a1.500 1.500 0 0 1 1.500-1.500h4l2 2.500h8a1.500 1.500 0 0 1 1.500 1.500v8.500a1.500 1.500 0 0 1-1.500 1.500H5a1.500 1.500 0 0 1-1.500-1.500z"/>',
file:'<path d="M6 3.500h8l4.500 4.500v12.500H6zM14 3.500V8h4.500"/>',image:'<rect x="3.500" y="4.500" width="17" height="15" rx="2"/><circle cx="8.500" cy="9.500" r="1.500"/><path d="m4 17.500 5-5 3.500 3.500 3-3 5 4.500"/>',
video:'<rect x="3.500" y="6" width="12" height="12" rx="2"/><path d="m15.500 11 5-3v8l-5-3"/>',zip:'<path d="M6 3.500h12v17H6zM12 3.500v2M12 7.500v2M12 11.500v2"/><rect x="10.500" y="14.500" width="3" height="3"/>',
clock:'<circle cx="12" cy="12" r="8.500"/><path d="M12 7v5l3.500 2"/>',mic:'<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3"/>',
home:'<path d="m4 11 8-7 8 7v9h-5.500v-6h-5v6H4z"/>',star:'<path d="m12 4 2.500 5.200 5.700.800-4.100 4 1 5.700-5.100-2.700-5.100 2.700 1-5.700-4.100-4 5.700-.800z"/>',
bell:'<path d="M6 16.500V11a6 6 0 0 1 12 0v5.500l1.500 1.500h-15zM10 20.500h4"/>',cal:'<rect x="4" y="5.500" width="16" height="14.500" rx="2"/><path d="M4 10h16M8.500 3v4M15.500 3v4"/>',
pin:'<path d="M12 21s-6.500-6-6.500-11a6.500 6.500 0 0 1 13 0c0 5-6.500 11-6.500 11z"/><circle cx="12" cy="10" r="2.300"/>',repeat:'<path d="M4 11V9.500A2.500 2.500 0 0 1 6.500 7H19M16.500 4.500 19 7l-2.500 2.500M20 13v1.500a2.500 2.500 0 0 1-2.500 2.500H5M7.500 14.500 5 17l2.500 2.500"/>',
hash:'<path d="M9 4 7 20M17 4l-2 16M4.500 9h16M3.500 15h16"/>',at:'<circle cx="12" cy="12" r="3.500"/><path d="M15.500 8.500V13a2.500 2.500 0 0 0 5 0v-1a8.500 8.500 0 1 0-3.500 6.900"/>',
back:'<path d="m14.500 5-7 7 7 7"/>',fwd:'<path d="m9.500 5 7 7-7 7"/>',down:'<path d="m5 9.500 7 7 7-7"/>',up:'<path d="M12 19V5M6 11l6-6 6 6"/>',dl:'<path d="M12 4v11M7 10.500l5 5 5-5M4.500 20h15"/>',reload:'<path d="M19.500 12a7.500 7.500 0 1 1-2.300-5.400M19.500 4v4h-4"/>',
branch:'<circle cx="7" cy="5.500" r="2"/><circle cx="7" cy="18.500" r="2"/><circle cx="17" cy="8" r="2"/><path d="M7 7.500v9M17 10c0 4-10 2.500-10 6"/>',
grid:'<rect x="4" y="4" width="6.500" height="6.500" rx="1"/><rect x="13.500" y="4" width="6.500" height="6.500" rx="1"/><rect x="4" y="13.500" width="6.500" height="6.500" rx="1"/><rect x="13.500" y="13.500" width="6.500" height="6.500" rx="1"/>',
list:'<path d="M4 6.500h16M4 12h16M4 17.500h16"/>',lock:'<rect x="5.500" y="10.500" width="13" height="9.500" rx="2"/><path d="M8.500 10.500V8a3.500 3.500 0 0 1 7 0v2.500"/>',link:'<path d="M10 14a4 4 0 0 0 6 .400l3-3a4 4 0 0 0-5.700-5.700l-1.300 1.300M14 10a4 4 0 0 0-6-.400l-3 3a4 4 0 0 0 5.700 5.700l1.300-1.300"/>',
sliders:'<path d="M4 7.500h9M19 7.500h1M4 16.500h1M11 16.500h9"/><circle cx="16" cy="7.500" r="2.500"/><circle cx="8" cy="16.500" r="2.500"/>',copy:'<rect x="8.500" y="8.500" width="11.500" height="11.500" rx="2"/><path d="M15.500 8.500V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v7.500a2 2 0 0 0 2 2h2.500"/>',
wave:'<path d="M4 10v4M8 6.500v11M12 9v6M16 4v16M20 10v4"/>',tag:'<path d="M4 4h8l8.500 8.500-8 8L4 12z"/><circle cx="8.500" cy="8.500" r="1.300"/>',pen:'<path d="m5 19 1-4.500L16.500 4 20 7.500 9.500 18z"/>',sun:'<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600 7 7M17 17l1.400 1.400M5.600 18.400 7 17M17 7l1.400-1.400"/>',moon:'<path d="M19.500 14.500A8 8 0 0 1 9.500 4.500a8 8 0 1 0 10 10z"/>',
monitor:'<rect x="3.500" y="4.500" width="17" height="11.500" rx="1.500"/><path d="M12 16v4M8 20h8"/>',bug:'<rect x="8" y="8" width="8" height="11" rx="4"/><path d="M9 5.500 10.500 8M15 5.500 13.500 8M4 13.500h4M16 13.500h4M5 8.500l3 2M19 8.500l-3 2M5 19l3-2M19 19l-3-2"/>',term:'<path d="m5 7 5 5-5 5M12.500 17.500H19"/>',phone:'<rect x="7" y="3" width="10" height="18" rx="2"/><path d="M11 18h2"/>',bag:'<path d="M5 8h14l-1 12H6zM9 8V7a3 3 0 0 1 6 0v1"/>'};
const rnd=s=>()=>((s=Math.imul(s^s>>>15,2246822519)+0x9e3779b9|0),((s^s>>>13)>>>0)/4294967296);
// A smooth ridge line: sum of a few sines. y0 = height, a = roughness.
const ridge=(r,w,h,y0,a)=>{const p=[...Array(4)].map((_,k)=>[r()*6.300,(k+1)*(1.600+r()*1.400),a/(k*1.100+1)]);let d=`M0 ${h}`;for(let x=0;x<=w;x+=w/90)d+=`L${x.toFixed(1)} ${(y0+p.reduce((t,[o,f,m])=>t+Math.sin(o+f*x/w*3)*m,0)).toFixed(1)}`;return d+`L${w} ${h}Z`};
const PAL=[['#2b1055','#f04e98','#ffb36b','#ffe3a8'],['#0b3954','#0e7c86','#7fd1ae','#f7f3d7'],['#7a1e3a','#e4572e','#ffb20f','#fff1c9'],['#1c2b6b','#4967e8','#a5c8ff','#f3f7ff'],['#26351f','#5b8c3e','#c4d96f','#fbf6cf'],['#3a1a5e','#8d56d8','#f4a7d3','#ffe9f2'],['#3b2618','#a4673f','#e9b77e','#fbead0'],['#101418','#46525e','#a9b8c4','#eef2f5']];
let uid=0;
function scene(code){ // "h3" = hills in palette 3; h hills, o orbs, b bands, f flower, s sea
  const k=code[0],n=+code.slice(1),c=PAL[n%8],r=rnd(n*977+k.charCodeAt(0)*31+7),g='g'+uid++;
  let s=`<defs><linearGradient id="${g}" x2="0" y2="1"><stop stop-color="${c[k=='o'?0:2]}"/><stop offset="1" stop-color="${c[k=='o'?1:3]}"/></linearGradient><radialGradient id="${g}r" cx=".35" cy=".3"><stop stop-color="${c[3]}"/><stop offset=".55" stop-color="${c[2]}"/><stop offset="1" stop-color="${c[1]}"/></radialGradient></defs><rect width="200" height="200" fill="url(#${g})"/>`;
  if(k=='h')s+=`<circle cx="${60+r()*80}" cy="78" r="26" fill="${c[3]}"/><path d="${ridge(r,200,200,105,16)}" fill="${c[1]}" opacity=".75"/><path d="${ridge(r,200,200,140,15)}" fill="${c[1]}"/><path d="${ridge(r,200,200,168,12)}" fill="${c[0]}"/>`;
  if(k=='s')s+=`<circle cx="100" cy="92" r="46" fill="${c[1]}"/><rect y="104" width="200" height="96" fill="${c[0]}"/>`+[...Array(8)].map((_,j)=>`<rect x="${100-46+j*5+r()*8}" y="${110+j*10}" width="${86-j*9}" height="4" rx="2" fill="${c[2]}"/>`).join('');
  if(k=='o')s+=`<circle cx="128" cy="86" r="62" fill="url(#${g}r)"/><circle cx="58" cy="142" r="30" fill="${c[2]}"/><circle cx="58" cy="142" r="30" fill="${c[0]}" opacity=".25"/>`;
  if(k=='b')s+=[0,1,2,3,4].map(j=>`<circle cx="0" cy="200" r="${200-j*38}" fill="${[c[1],c[2],c[0],c[3],c[1]][j]}"/>`).join('');
  if(k=='f')s+=`<rect width="200" height="200" fill="${c[0]}"/>`+[...Array(8)].map((_,j)=>`<ellipse cx="100" cy="58" rx="19" ry="42" fill="${j%2?c[1]:c[2]}" transform="rotate(${j*45} 100 100)"/>`).join('')+`<circle cx="100" cy="100" r="17" fill="${c[3]}"/>`;
  return `<svg viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice">${s}</svg>`}
function qr(n=25,seed=5){ // looks like a QR code, encodes nothing
  const r=rnd(seed);let s='';const f=(x,y)=>(x<8&&y<8)||(x>n-9&&y<8)||(x<8&&y>n-9);
  for(let y=0;y<n;y++)for(let x=0;x<n;x++)if(!f(x,y)&&r()>.52)s+=`<rect x="${x}" y="${y}" width="1.03" height="1.03"/>`;
  for(const[x,y]of[[0,0],[n-7,0],[0,n-7]])s+=`<path fill-rule="evenodd" d="M${x} ${y}h7v7h-7zM${x+1} ${y+1}v5h5v-5z"/><rect x="${x+2}" y="${y+2}" width="3" height="3"/>`;
  return `<svg viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges" fill="currentColor">${s}</svg>`}
document.querySelectorAll('.win[data-app]').forEach(w=>w.insertAdjacentHTML('afterbegin',`<div class="bar"><span class="mk"></span>${w.dataset.app}<div class="sys"><span><svg viewBox="0 0 10 10"><path d="M0 5.500h10"/></svg></span><span><svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9" rx="1"/></svg></span><span><svg viewBox="0 0 10 10"><path d="m0 0 10 10M10 0 0 10"/></svg></span></div></div>`));
document.querySelectorAll('[data-qr]').forEach(e=>e.innerHTML=qr());
document.querySelectorAll('b[data-scene]').forEach(e=>e.innerHTML=scene(e.dataset.scene));
document.querySelectorAll('i[data-i]').forEach(e=>{if(!I[e.dataset.i])throw Error('no icon '+e.dataset.i);e.innerHTML=`<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${e.dataset.w||1.8}" stroke-linecap="round" stroke-linejoin="round">${I[e.dataset.i]}</svg>`});
