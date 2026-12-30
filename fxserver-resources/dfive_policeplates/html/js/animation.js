const slots=document.getElementById('slots'),state=document.getElementById('state'),owner=document.getElementById('owner');
let frame=0,lastSession='',finishedSession='',audioCtx=null;
function tone(freq,seconds=.04){try{if(!audioCtx)audioCtx=new(window.AudioContext||window.webkitAudioContext)();if(audioCtx.state!=='running')return;const o=audioCtx.createOscillator(),g=audioCtx.createGain();o.connect(g);g.connect(audioCtx.destination);o.frequency.value=freq;g.gain.setValueAtTime(.025,audioCtx.currentTime);g.gain.exponentialRampToValueAtTime(.001,audioCtx.currentTime+seconds);o.start();o.stop(audioCtx.currentTime+seconds);}catch{}}
function renderPlate(p,locked=false){slots.replaceChildren();[...p].forEach(ch=>{const c=document.createElement('div');c.className='slot'+(locked?' locked':'');const span=document.createElement('span');span.textContent=ch;c.append(span);slots.append(c);});}
function rollingChar(i,t){return i<2?String.fromCharCode(65+((Math.floor(t/65)+i*11)%26)):String((Math.floor(t/65)+i*7)%10);}
function roll(d){
 if(!/^[A-Z]{2}-[0-9]{5}$/.test(d.plate||''))return;
 const id=d.sessionId||d.plate,elapsed=Math.max(0,Number(d.elapsed)||0),duration=DFPSequence.duration(d);
 if(id===finishedSession)return;cancelAnimationFrame(frame);lastSession=id;
 owner.textContent=d.owner||'';document.getElementById('terminal').textContent=d.screenId||'TRẠM ĐĂNG KÝ PHƯƠNG TIỆN';document.getElementById('session').textContent='PHIÊN ĐĂNG KÝ ĐANG XỬ LÝ';document.getElementById('result').textContent='';document.body.classList.remove('complete');renderPlate('··-·····');
 const base=performance.now()-elapsed;let lastTick=-1;const locked=new Set();
 function draw(now){
  const t=now-base,timeline=DFPSequence.frame(d,t);
  state.textContent=timeline.done?'ĐĂNG KÝ THÀNH CÔNG':`ĐANG MỞ KÝ TỰ ${timeline.count+1}/7 · MỖI ${timeline.interval/1000} GIÂY`;
  [...slots.children].forEach((cell,i)=>{
   const fixed=i===2||timeline.chars[i]!=='·',span=cell.firstChild;
   cell.classList.toggle('locked',fixed);cell.classList.toggle('rolling',i===timeline.active);
   if(fixed){span.textContent=timeline.chars[i];span.style.transform='';if(!locked.has(i)){locked.add(i);cell.classList.add('snap');if(i!==2&&elapsed<duration)tone(1400,.05);}}
   else if(i===timeline.active){span.textContent=rollingChar(i,t);span.style.transform=`translateY(${((t%65)/65-.5)*30}%)`;}
   else{span.textContent='·';span.style.transform='';}
  });
  if(timeline.done){renderPlate(d.plate,true);document.getElementById('result').textContent=d.plate;document.getElementById('session').textContent='HOÀN TẤT ĐĂNG KÝ';document.body.classList.add('complete');finishedSession=id;if(elapsed<duration)tone(1100,.15);return;}
  if(Math.floor(t/180)!==lastTick){lastTick=Math.floor(t/180);tone(1800,.02);}
  frame=requestAnimationFrame(draw);
 }
 draw(performance.now());
}
renderPlate('··-·····');
