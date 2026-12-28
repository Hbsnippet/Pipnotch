// Renders every art page to ../assets/win/. Usage: node render-art.js [w01 s03 ...]
const {chromium}=require('playwright'),fs=require('fs'),path=require('path');
const out=path.join(__dirname,'../assets/win');
// Colour of the film's typed sentence on each surface.
const ink={s01:'#2b2413',s02:'#f3efe6',s03:'#ffffff',s04:'#f4f6f8',s05:'#16181d',s06:'#eaf2ff',s07:'#4a0f1c',s08:'#ffffff'};
(async()=>{
  fs.mkdirSync(out,{recursive:true});
  const only=process.argv.slice(2);
  const ids=fs.readdirSync(__dirname).filter(f=>/^[ws]\d\d\.html$/.test(f)).map(f=>f.slice(0,3)).filter(i=>!only.length||only.includes(i));
  const b=await chromium.launch(); let bad=0;
  const one=async id=>{
    const win=id[0]==='w'&&id!=='w11';
    const p=await b.newPage(win?{viewport:{width:720,height:450},deviceScaleFactor:2}:{viewport:{width:1920,height:1080}});
    p.on('pageerror',e=>{bad++;console.error(id,e.message)});
    await p.goto('file://'+path.join(__dirname,id+'.html'));
    await p.evaluate(()=>document.fonts.ready);
    await p.screenshot({path:path.join(out,id+'.png'),omitBackground:win});
    await p.close();
  };
  const q=[...ids]; await Promise.all([1,2,3,4].map(async()=>{while(q.length)await one(q.shift())}));
  await b.close();
  fs.writeFileSync(path.join(out,'surfaces.json'),JSON.stringify(Object.fromEntries(Object.entries(ink).map(([k,v])=>[k,{ink:v}])),null,2)+'\n');
  console.log(ids.length+' rendered'); process.exit(bad?1:0);
})();
