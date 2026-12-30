function demoUUID(){return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g,c=>{const n=crypto.getRandomValues(new Uint8Array(1))[0]&15;return (c==='x'?n:(n&3)|8).toString(16);});}
const live=typeof GetParentResourceName==='function';
const preview=!live&&new URLSearchParams(location.search).get('preview')==='1';
let currentRequest=null,currentTab='home',page=1,historyPage=1,toastTimer,roles={senior:false,admin:false};
function notify(text){$('toast').textContent=text;$('toast').classList.remove('hidden');clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').classList.add('hidden'),6000);}
async function send(action,data={}){
 if(preview)return previewCall(action,data);
 if(!live)throw Error('Mở browser-preview/dashboard.html để xem bản minh họa.');
 const r=await fetch(`https://${GetParentResourceName()}/${action}`,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)});const v=await r.json();if(!v.ok)throw Error(v.error||'Thao tác thất bại');return v.data||{};
}
async function task(button,fn){if(button?.disabled)return;if(button)button.disabled=true;try{await fn();}catch(e){notify(e.message);}finally{if(button)button.disabled=false;}}
const tabs={home:'Trang chủ',register:'Đăng ký biển số',roll:'Quay biển số',list:'Danh sách biển số',history:'Lịch sử đăng ký',manage:'Quản lý biển số',config:'Cấu hình'};
function navigation(){
 $('nav').innerHTML=Object.entries(tabs).filter(([k])=>!(k==='history'||k==='manage')||roles.senior).filter(([k])=>k!=='config'||roles.admin).map(([k,t],i)=>`<button data-tab="${k}"><span class="navnum">0${i+1}</span>${t}</button>`).join('');
 $('nav').querySelectorAll('button').forEach(b=>b.onclick=()=>show(b.dataset.tab));
}
async function loadList(){renderDashboard(await send('dashboard',{page,term:$('filter').value,status:$('statusFilter').value,from:$('dateFrom').value,to:$('dateTo').value,sort:$('sort').value,dir:$('dir').value}));}
async function loadHistory(){renderHistory(await send('history',{page:historyPage,term:$('historyFilter').value,from:$('historyFrom').value,to:$('historyTo').value,sort:$('historySort').value}));}
async function show(tab){
 currentTab=tab;document.querySelectorAll('.page').forEach(e=>e.classList.toggle('hidden',e.id!==tab));document.querySelectorAll('nav button').forEach(e=>e.classList.toggle('selected',e.dataset.tab===tab));$('heading').textContent=tab==='home'?'Tổng quan đăng ký biển số':tabs[tab];$('crumb').textContent=tabs[tab]?.toUpperCase();
 try{if(tab==='home'||tab==='list')await loadList();if(tab==='history')await loadHistory();if(tab==='config'){const c=await send('config');$('duration').value=c.duration;$('timeout').value=c.requestTimeout;$('configInfo').textContent=`${c.framework} · Inventory ${c.inventory} · Schema xe ${c.vehicleReady?'sẵn sàng':'chưa xác minh'} · Tích hợp ${c.integrationVerified?'đã xác minh':'cần kiểm thử'}`;}}catch(e){notify(e.message);}
}
function open(d){roles=d.roles;navigation();$('officer').textContent=d.officer.name+' · '+d.officer.identifier;$('version').textContent='DF POLICE PLATES · '+d.version;document.body.classList.add('visible');show('home');}
$('close').onclick=()=>{if(preview){show('home');notify('Đã trở về trang chủ demo');return;}document.body.classList.remove('visible');send('close').catch(()=>{});};
$('goRegister').onclick=()=>show('register');$('goRoll').onclick=()=>show('roll');$('refresh').onclick=()=>task($('refresh'),loadList);
$('searchForm').onsubmit=e=>{e.preventDefault();task(e.submitter,async()=>renderCitizens(await send('search',{term:$('citizenSearch').value.trim()})));};
$('filterForm').onsubmit=e=>{e.preventDefault();page=1;task(e.submitter,loadList);};$('prev').onclick=()=>{page=Math.max(1,page-1);loadList().catch(e=>notify(e.message));};$('next').onclick=()=>{page++;loadList().catch(e=>notify(e.message));};
$('historyForm').onsubmit=e=>{e.preventDefault();historyPage=1;task(e.submitter,loadHistory);};$('historyPrev').onclick=()=>{historyPage=Math.max(1,historyPage-1);loadHistory().catch(e=>notify(e.message));};$('historyNext').onclick=()=>{historyPage++;loadHistory().catch(e=>notify(e.message));};
$('revokeForm').onsubmit=e=>{e.preventDefault();task(e.submitter,async()=>{const r=await send('revoke',{id:$('revokeId').value,reason:$('revokeReason').value});notify(r.message);});};
$('claim').onclick=()=>task($('claim'),async()=>notify((await send('claim')).message));
$('configForm').onsubmit=e=>{e.preventDefault();task(e.submitter,async()=>notify((await send('configSave',{duration:Number($('duration').value),requestTimeout:Number($('timeout').value)})).message));};
$('loadDeliveries').onclick=()=>task($('loadDeliveries'),async()=>{$('deliveryRows').innerHTML=table(await send('deliveries'),[['BIỂN SỐ','plate_number'],['HỒ SƠ','registration_id'],['CHỦ SỞ HỮU','owner_name_snapshot'],['TRẠNG THÁI','status'],['SỐ LẦN','attempts']]);});
$('reconcileForm').onsubmit=e=>{e.preventDefault();task(e.submitter,async()=>notify((await send('reconcile',{id:$('deliveryId').value,action:$('deliveryAction').value,reason:$('deliveryReason').value})).message));};
$('hookForm').onsubmit=e=>{e.preventDefault();task(e.submitter,async()=>notify((await send('integrationRetry',{id:$('hookId').value})).message));};
$('accept').onclick=()=>respond(true);$('decline').onclick=()=>respond(false);
$('itemClose').onclick=()=>{$('itemPicker').classList.add('hidden');send('close').catch(()=>{});};

let dashboardFrame=0,dashboardSession='';
function revealDashboard(session){
 if(!session||!/^[A-Z]{2}-[0-9]{5}$/.test(session.plate||''))return;
 const id=session.sessionId||session.plate;
 if(id===dashboardSession&&$('rollState').textContent==='HOÀN TẤT')return;
 cancelAnimationFrame(dashboardFrame);dashboardSession=id;
 const base=performance.now()-Math.max(0,Number(session.elapsed)||0);
 function draw(now){
  const timeline=DFPSequence.frame(session,now-base);
  $('rollPlate').textContent=timeline.chars.join('');
  $('rollState').textContent=timeline.done?'HOÀN TẤT':`ĐANG MỞ ${timeline.count}/7`;
  $('rollResult').textContent=timeline.done?'Đã hoàn tất biển số '+session.plate+' · Item được giao hoặc lưu chờ nhận.':'Đang mở từng ký tự, cách nhau '+timeline.interval/1000+' giây. Police không cần thao tác thêm.';
  if(!timeline.done)dashboardFrame=requestAnimationFrame(draw);
  else if(currentTab==='list'||currentTab==='home')loadList().catch(e=>notify(e.message));
 }
 draw(performance.now());
}
function requestState(d){
 if(d.id!==currentRequest&&currentRequest)return;
 $('requestState').textContent=d.status==='rolling'?'Công dân đã xác nhận · Đang tự quay biển số':(labels[d.status]||d.status);
 if(d.status==='rolling'){
  currentRequest=null;
  show('roll');revealDashboard(d.session);
 }else if(d.status!=='pending'){
  currentRequest=null;$('rollState').textContent=(labels[d.status]||d.status).toUpperCase();
 }
}
window.addEventListener('message',({data:d})=>{
 if(d.type==='open')open(d.data);if(d.type==='close')document.body.classList.remove('visible');if(d.type==='notice')notify(d.message);if(d.type==='invite')showInvite(d.data);if(d.type==='inviteClosed')closeInvite(d.id);if(d.type==='requestState')requestState(d.data);
 if(d.type==='invalidate'&&document.body.classList.contains('visible'))loadList().catch(e=>notify(e.message));
 if(d.type==='progress'){$('progress').classList.remove('hidden');const bar=$('progress').querySelector('i');bar.style.animation='none';void bar.offsetWidth;bar.style.animation=`progress ${d.duration}ms linear forwards`;}
 if(d.type==='progressEnd')$('progress').classList.add('hidden');
 if(d.type==='itemSelect'){$('itemPicker').classList.remove('hidden');$('itemOptions').innerHTML=d.data.map(x=>`<button data-id="${esc(x.id)}">${esc(x.plate)}</button>`).join('');$('itemOptions').querySelectorAll('button').forEach(b=>b.onclick=()=>{send('selectItem',{id:b.dataset.id}).catch(e=>notify(e.message));$('itemPicker').classList.add('hidden');});}
});
document.addEventListener('keydown',e=>{if(e.key==='Escape'){if(currentInvite)respond(false);else $('close').click();}});
// Explicit preview switch only. FiveM HTTPS pages NEVER enter the demo path.
let demoPending=null,demoActiveUntil=0;
const demoRows=[{id:'65dc39ee-6ab1-11f1-a123-00155d03b705',plate_number:'AZ-08675',owner_name_snapshot:'Nguyễn Hoàng Nam',owner_identifier:'DF00186',issued_by_name_snapshot:'Lê Minh Quân',issued_by_identifier:'PD001',status:'installed',vehicle_id:'1586',old_plate:'82DFP018',issued_at:'2026-11-03T03:00:00Z',installed_at:'2026-11-03T03:10:00Z'},{id:'65dc39ee-6ab1-11f1-a123-00155d03b706',plate_number:'DF-92841',owner_name_snapshot:'Trần Ngọc Anh',owner_identifier:'DF00274',issued_by_name_snapshot:'Lê Minh Quân',status:'unassigned',issued_at:'2026-11-03T02:51:00Z'},{id:'65dc39ee-6ab1-11f1-a123-00155d03b707',plate_number:'XY-00429',owner_name_snapshot:'Phạm Tuấn Kiệt',owner_identifier:'DF00129',issued_by_name_snapshot:'Đỗ Gia Huy',status:'installed',vehicle_id:'1920',issued_at:'2026-11-03T02:42:00Z'}];
async function previewCall(a,d){
 if(a==='dashboard'){let rows=demoRows.filter(r=>(!d.status||r.status===d.status)&&(!d.term||JSON.stringify(r).toLowerCase().includes(d.term.toLowerCase())));rows=rows.filter(r=>(!d.from||r.issued_at.slice(0,10)>=d.from)&&(!d.to||r.issued_at.slice(0,10)<=d.to));rows.sort((a,b)=>String(a[d.sort]||a.issued_at).localeCompare(String(b[d.sort]||b.issued_at))*(d.dir==='asc'?1:-1));return {rows:rows.slice(((d.page||1)-1)*20,(d.page||1)*20),total:rows.length,page:d.page||1,pageSize:20,stats:{total:1284,active:1250,installed:978,unassigned:272,today:24,pending:3}};}
 if(a==='search')return [{identifier:'DF00186',name:'Nguyễn Hoàng Nam',source:24,online:true,distance:1.8,registrations:1},{identifier:'DF00981',name:'Nguyễn Hoàng Nam',online:false,registrations:0}];

 if(a==='request'){
  if(Date.now()<demoActiveUntil)throw Error('TV đang mở biển số. Hãy chờ phiên hiện tại hoàn tất.');
  const id=demoUUID();demoPending={id,target:'Nguyễn Hoàng Nam',expires:Date.now()+30000};
  setTimeout(()=>showInvite({id,officer:'Lê Minh Quân',officerId:'PD001',target:demoPending.target,targetId:'DF00186',timeout:30}),250);
  return {id,target:demoPending.target};
 }
 if(a==='respond'){
  if(!demoPending||demoPending.id!==d.id||Date.now()>demoPending.expires)throw Error('Lời mời đã hết hạn hoặc đã xử lý.');
  if(!d.accept){demoPending=null;requestState({id:d.id,status:'declined'});return {status:'declined'};}
  if(Date.now()<demoActiveUntil)throw Error('TV đang bận. Hãy thử xác nhận lại khi phiên hiện tại hoàn tất.');
  demoPending=null;const chars='ABCDEFGHIJKLMNOPQRSTUVWXYZ',random=new Uint32Array(3);crypto.getRandomValues(random);
  const plate=chars[random[0]%26]+chars[random[1]%26]+'-'+String(random[2]%100000).padStart(5,'0');
  const session={sessionId:demoUUID(),screenId:'MRPD · DEMO',plate,owner:'NGUYỄN HOÀNG NAM',duration:14000,elapsed:0};
  demoActiveUntil=Date.now()+session.duration;
  setTimeout(()=>{demoRows.unshift({id:session.sessionId,plate_number:plate,owner_name_snapshot:'Nguyễn Hoàng Nam',owner_identifier:'DF00186',issued_by_name_snapshot:'Lê Minh Quân',status:'unassigned',delivery_status:'delivered',issued_at:new Date().toISOString()});loadList().catch(()=>{});},session.duration);
  requestState({id:d.id,status:'rolling',session});
  window.parent.postMessage({type:'demo:roll',data:session},location.origin);
  return {status:'rolling',session,message:'Đã xác nhận. Hệ thống tự quay biển.'};
 }
 if(a==='revoke'){const row=demoRows.find(r=>r.id===d.id);if(!row)throw Error('Không tìm thấy UUID hồ sơ trong demo');row.status='revoked';return {message:'Đã thu hồi hồ sơ minh họa'};}
 if(a==='history')return {rows:[{created_at:'2026-11-03T03:00:00Z',actor_identifier:'PD001',target_identifier:'DF00186',action:'issued',new_value:'AZ-08675',registration_id:demoRows[0].id}],total:1,page:1,pageSize:20};
 if(a==='config')return {duration:14000,revealInterval:2000,requestTimeout:30,framework:'qbx (minh họa)',inventory:'ox',vehicleReady:true,integrationVerified:false};
 if(a==='deliveries')return [{plate_number:'DF-92841',registration_id:demoRows[1].id,owner_name_snapshot:'Trần Ngọc Anh',status:'reconcile',attempts:1}];
 return {message:'Thao tác xem trước · không ghi dữ liệu'};
}
if(preview){document.body.classList.add('preview');$('demoBanner').classList.remove('hidden');$('connection').textContent='● BẢN MINH HỌA';open({roles:{senior:true,admin:true},officer:{name:'Lê Minh Quân',identifier:'PD001'},screens:[{id:'mrpd_registration'}],version:'1.2.0 RC3'});}
