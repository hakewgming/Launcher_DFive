Requests={}
function Requests.isNearest(officer,target)
 if not Config.RequireNearestCitizen then return true end
 if not Security.distance(officer,target,Config.RequestDistance) then return false end
 local distance=#(GetEntityCoords(GetPlayerPed(officer))-GetEntityCoords(GetPlayerPed(target)))
 for _,id in ipairs(GetPlayers()) do
  local other=tonumber(id)
  if other~=officer and other~=target and Security.distance(officer,other,Config.RequestDistance) then
   local d=#(GetEntityCoords(GetPlayerPed(officer))-GetEntityCoords(GetPlayerPed(other)))
   if d+0.01<distance then return false end
  end
 end
 return true
end
function Requests.create(src,cid)
 Permissions.require(src);assert(Security.text(cid,100),'Citizen ID không hợp lệ')
 local officer,name=Bridge.identity(src);assert(officer,'Chưa tải nhân vật')
 return Security.with({'citizen:'..cid,'officer:'..officer},function()
  local target=Bridge.findOnline(cid)
  assert(target and target~=src and Security.distance(src,target,Config.RequestDistance),T('distance'))
  assert(Requests.isNearest(src,target),'Công dân được chọn không phải người gần nhất. Hãy đứng gần đúng người và gửi lại.')
  Registration.nearestScreen(src)
  assert(not DB.single("SELECT session_id FROM df_plate_sessions WHERE status='rolling' AND completed_at>NOW(3) LIMIT 1"),'TV đang mở biển số. Hãy chờ phiên hiện tại hoàn tất.')
  local _,targetName=Bridge.identity(target)
  local existing=DB.single("SELECT request_id FROM df_plate_requests WHERE (target_identifier=? OR officer_identifier=?) AND status IN ('pending','accepted','issuing') AND expires_at>NOW() LIMIT 1",{cid,officer})
  assert(not existing,'Công dân hoặc cảnh sát đang có yêu cầu hiệu lực')
  local id=DB.uuid();local q={}
  DB.step(q,"INSERT INTO df_plate_requests(request_id,officer_identifier,target_identifier,status,expires_at) VALUES (?,?,?,'pending',DATE_ADD(NOW(),INTERVAL ? SECOND))",{id,officer,cid,Config.RequestTimeout})
  History.step(q,nil,officer,cid,'requested',nil,id)
  assert(DB.transaction(q),'Không lưu được yêu cầu')
  TriggerClientEvent('dfp:invite',target,{id=id,officer=name,officerId=officer,target=targetName,targetId=cid,timeout=Config.RequestTimeout})
  return {id=id,status='pending',target=targetName}
 end)
end
function Requests.respond(src,id,accept)
 assert(DFP.validId(id) and type(accept)=='boolean','Invalid request')
 local cid=Bridge.identity(src);assert(cid,'Chưa tải nhân vật')
 return Security.with({'request:'..id},function()
  local req=DB.single("SELECT * FROM df_plate_requests WHERE request_id=? AND target_identifier=? AND status='pending' AND expires_at>NOW()",{id,cid});assert(req,T('expired'))
  local officer=Bridge.findOnline(req.officer_identifier)
  assert(officer and Permissions.check(officer) and Security.distance(src,officer,Config.RequestDistance),T('distance'))
  if accept then
   assert(Requests.isNearest(officer,src),'Khoảng cách tới người gần nhất đã thay đổi; hãy gửi lại yêu cầu')
   -- The citizen reply is the ONLY issuance trigger. Caller already holds request lock.
   -- Accept + issue + session + audit commit together; a busy TV keeps the invite pending.
   return Registration.issue(officer,id,cid)
  end
  local q={}
  DB.step(q,"UPDATE df_plate_requests SET status='declined' WHERE request_id=? AND target_identifier=? AND status='pending' AND expires_at>NOW()",{id,cid})
  DB.guard(q,"SELECT COUNT(*)=1 FROM df_plate_requests WHERE request_id=? AND status='declined'",{id})
  History.step(q,nil,cid,req.officer_identifier,'declined',nil,id)
  assert(DB.transaction(q),T('expired'))
  TriggerClientEvent('dfp:requestState',officer,{id=id,status='declined'})
  return {status='declined'}
 end)
end
function Requests.sweep()
 local rows=DB.query("SELECT * FROM df_plate_requests WHERE status IN ('pending','accepted') LIMIT 500")
 for _,r in ipairs(rows) do
  if not Security.locks['request:'..r.request_id] then
   Security.with({'request:'..r.request_id},function()
    local a,b=Bridge.findOnline(r.officer_identifier),Bridge.findOnline(r.target_identifier)
    local valid=a and b and Permissions.check(a) and Security.distance(a,b,Config.RequestDistance)
    local expiry=DB.single('SELECT expires_at<=NOW() expired FROM df_plate_requests WHERE request_id=?',{r.request_id})
    if not valid or tonumber(expiry.expired)==1 then
     local state=valid and 'expired' or 'cancelled';local q={}
     DB.step(q,"UPDATE df_plate_requests SET status=? WHERE request_id=? AND status IN ('pending','accepted')",{state,r.request_id})
     History.step(q,nil,r.officer_identifier,r.target_identifier,state,nil,r.request_id)
     assert(DB.transaction(q),'Cancel failed')
     if a then TriggerClientEvent('dfp:requestState',a,{id=r.request_id,status=state}) end
     if b then TriggerClientEvent('dfp:inviteClosed',b,r.request_id) end
    end
   end)
  end
 end
end
