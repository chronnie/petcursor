import {CatBrain} from '../ubuntu/meo-tam-the@local/catBrain.js'; import {TamTheBrain} from '../ubuntu/meo-tam-the@local/tamTheBrain.js';
let seed=7; const rnd=()=>(seed=(seed*16807)%2147483647)/2147483647;
const S=96,B={left:48,top:80,right:1872,bottom:1032},boundsAt=()=>B;
const mk=()=>[new CatBrain({size:S,stopDistance:150,x:960,y:540,boundsAt,random:rnd}),new TamTheBrain({size:S,ring:150,x:1872,y:1032,boundsAt,random:rnd})];
let runT=0,longRun=0,big=0;let n=0,close=0,over=0,min=1e9,rest=0,restBad=0,laps=0,states={},jump=0,nan=0; const worst=[];
for(let run=0;run<60;run++){ const [o,c]=mk(); let cur={x:960,y:540},goal=cur,wait=0,inLap=false;
 for(let t=0;t<60*60;t++){ if(wait--<=0){goal={x:rnd()*1920,y:rnd()*1080}; if(rnd()<.25)goal={x:rnd()<.5?2:1918,y:rnd()<.5?2:1078}; wait=60*(1+rnd()*14);}
  const d=Math.hypot(goal.x-cur.x,goal.y-cur.y),v=Math.min(d,22); if(d>0)cur={x:cur.x+(goal.x-cur.x)/d*v,y:cur.y+(goal.y-cur.y)/d*v};
  const px=c.x,py=c.y; o.tick(1/60,cur); c.step(1/60,cur,false,o); {const jj=Math.hypot(c.x-px,c.y-py);jump=Math.max(jump,jj);if(jj>16)big++;}
  if(!Number.isFinite(c.x+c.y))nan++;
  if(c._lap&&!inLap)laps++; inLap=!!c._lap; states[c.state]=(states[c.state]??0)+1;
  if(t>120){const g=Math.hypot(o.x-c.x,o.y-c.y); n++; min=Math.min(min,g); if(g<96)close++; if(g<80)over++; runT=c.state==='run'?runT+1:0; longRun=Math.max(longRun,runT);
   if((c.state==='groom'||c.state==='sleep')&&(o.state==='groom'||o.state==='sleep')){rest++; if(g<105)restBad++;}}}}
console.log({gio:n/216000,min:+min.toFixed(1),chayLauNhat_s:+(longRun/60).toFixed(1),gan96:(100*close/n).toFixed(2)+'%',de80:(100*over/n).toFixed(3)+'%',cungNghi:(100*rest/n).toFixed(0)+'%',nghiMaSat:restBad,laps,maxJump:+jump.toFixed(1),nhay16:big,nan,states});
