let currentInvite=null,inviteTimer;
function closeInvite(id){if(id&&currentInvite?.id!==id)return;currentInvite=null;clearInterval(inviteTimer);$('invite').classList.add('hidden');}
function showInvite(d){
 closeInvite();currentInvite=d;$('invite').classList.remove('hidden');$('accept').disabled=false;$('decline').disabled=false;
 $('inviteText').textContent=`Cảnh sát: ${d.officer} (${d.officerId}). Công dân: ${d.target} (${d.targetId}). Xác nhận sẽ tự động quay biển số, từng chữ/số hiện cách nhau 2 giây.`;
 const end=Date.now()+d.timeout*1000;const tick=()=>{const n=Math.max(0,Math.ceil((end-Date.now())/1000));$('countdown').textContent='Yêu cầu hết hạn sau '+n+' giây';if(!n){closeInvite(d.id);send('respond',{id:d.id,accept:false}).catch(()=>{});}};tick();inviteTimer=setInterval(tick,250);
}

async function respond(accept){
 if(!currentInvite)return;
 const id=currentInvite.id;$('accept').disabled=true;$('decline').disabled=true;
 try{const r=await send('respond',{id,accept});closeInvite(id);if(r.status==='rolling')requestState({id,status:'rolling',session:r.session});}
 catch(e){notify(e.message);if(currentInvite?.id===id){$('accept').disabled=false;$('decline').disabled=false;}}
}
