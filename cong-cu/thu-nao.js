require('../core/meo.js'); const M=globalThis.MEO;
M.setMonitors(JSON.stringify([[0,0,1920,1080,0,30,1920,1010],[1920,0,1280,1024,1920,0,1280,984]])); M.setup(96,150,true,true);
let x=900,y=500,gx=x,gy=y,w=0,min=1e9; const t=process.hrtime.bigint(); const N=60*1800;
for(let k=0;k<N;k++){ if(w--<=0){gx=Math.random()*3200;gy=Math.random()*1020;w=60+Math.random()*600;} x+=(gx-x)*.1;y+=(gy-y)*.1; const s=M.step(1/60,x,y,false); if(k>120)min=Math.min(min,M.gap()); if(/NaN|undefined/.test(s))throw s; }
console.log('30 phut mo phong 2 man hinh: gan nhat',min.toFixed(0),'px;',(Number(process.hrtime.bigint()-t)/N/1000).toFixed(1),'us/buoc');
M.setup(96,150,false,true); console.log(M.step(.016,5,5,false)); M.setup(64,100,true,true); console.log(M.step(.016,5,5,false),M.frames().split(',').length);
