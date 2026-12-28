const fs=require('fs'); let s1=41; const seeds=[]; // cùng hạt với Nha::new(41)
const base=41%2147483646+1, mk=i=>{let s=(base+i*7919)%2147483646+1; return()=>(s=s*16807%2147483647)/2147483647};
let src=fs.readFileSync(__dirname+'/../core/meo.js','utf8').replace("ring, x: b.right, y: b.bottom, boundsAt}","ring, x: b.right, y: b.bottom, boundsAt, random: __r1}").replace("y: (b.top + b.bottom) / 2, boundsAt}","y: (b.top + b.bottom) / 2, boundsAt, random: __r0}");
globalThis.__r0=mk(0); globalThis.__r1=mk(1); (0,eval)(src); const M=globalThis.MEO;
M.setMonitors(JSON.stringify([[0,0,1920,1080,0,30,1920,1010],[1920,0,1280,1024,1920,0,1280,984]])); M.setup(97,150,true,true);
let r=5; const R=()=>(r=r*48271%2147483647)/2147483647; let x=900,y=500,gx=x,gy=y,w=0,down=0,hold=0,shake=0,last=null; const out=[]; const used=new Set();
for(let k=0;k<400000;k++){ const dt=R()<.02?.03+R()*.1:1/64;
 if(shake>0){shake--; x+=(k%8<4?1:-1)*14;} else { if(w--<=0){ const q=R(); w=40+R()*900;
   if(q<.35&&last){const c=last[R()<.5?0:1];gx=c[0];gy=c[1]-(R()<.4?8:0);w=60;} else if(q<.4)shake=40; else if(q<.5){gx=x+(R()-.5)*60;gy=y+(R()-.5)*60;} else {gx=R()*3200;gy=R()*1020;} }
  const v=.05+.15*(k%1000)/1000; x+=(gx-x)*v; y+=(gy-y)*v; }
 let p=-1; if(down){ if(--hold<=0)down=0; else if(hold<20&&R()<.3){gx=x+(R()-.5)*600;gy=y-R()*200;} }
 else if(last&&R()<.05) for(const i of [0,1]) if(Math.hypot(last[i][0]-x,last[i][1]-y)<18){p=i;down=1;hold=R()<.5?4:30+R()*60;break;}
 if(p>=0)M.press(p,x,y); const s=M.step(dt,x,y,!!down); const a=s.split(';'); last=[0,1].map(i=>a[i].split(',').slice(2,4).map(Number)); a.slice(0,2).forEach(t=>used.add(+t.split(',')[0]));
 out.push([dt,x,y,down?1:0,p].join(',')+'|'+s); }
fs.writeFileSync(__dirname+'/../nao/tests/vet.txt',out.join('\n')); console.log('vet',out.length,'buoc; hinh da dung',used.size,'/ 149');
