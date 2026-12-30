Registration={}
function Registration.screen(id,src)
 for _,s in ipairs(Config.TV.Screens) do
  if s.id==id then
   local ped=GetPlayerPed(src)
   assert(ped~=0 and GetPlayerRoutingBucket(src)==(s.bucket or 0) and #(GetEntityCoords(ped)-s.coords)<=Config.TV.RenderDistance,'Không ở gần TV đã chọn')
   return s
  end
 end
 error('Screen ID chưa cấu hình')
end
function Registration.nearestScreen(src)
 local ped=GetPlayerPed(src);assert(ped~=0,T('distance'))
 local pos=GetEntityCoords(ped);local selected,best=nil,Config.TV.RenderDistance
 for _,screen in ipairs(Config.TV.Screens) do
  local distance=#(pos-screen.coords)
  if (screen.bucket or 0)==GetPlayerRoutingBucket(src) and distance<=best then selected=screen;best=distance end
 end
 assert(selected,'Cần đứng gần TV đăng ký đã cấu hình trước khi gửi yêu cầu')
 return selected
end
function Registration.issue(src,reqId,targetIdentifier)
 Permissions.require(src);assert(DFP.validId(reqId) and Security.text(targetIdentifier,100),'Invalid session')
 local screenId=Registration.nearestScreen(src).id
 return Security.with({'shared-screen'},function()
  assert(not DB.single("SELECT session_id FROM df_plate_sessions WHERE status='rolling' AND completed_at>NOW(3) LIMIT 1"),'TV đang quay phiên khác')
  local officer,officerName=Bridge.identity(src)
  local req=DB.single("SELECT * FROM df_plate_requests WHERE request_id=? AND officer_identifier=? AND status='pending' AND target_identifier=? AND expires_at>NOW()",{reqId,officer,targetIdentifier});assert(req,T('expired'))
  local target=Bridge.findOnline(req.target_identifier);assert(target and Security.distance(src,target,Config.RequestDistance),T('distance'))
  local owner,ownerName=Bridge.identity(target);local regId,sessionId=DB.uuid(),DB.uuid();local plate
  for _=1,Config.MaxGenerateAttempts do
   local candidate=Generator.next();local q={}
   -- Conditional insert + request_id UNIQUE + FK guarantees one issuance per request.
   DB.step(q,[[INSERT INTO df_plate_registrations(id,request_id,plate_number,owner_identifier,owner_name_snapshot,issued_by_identifier,issued_by_name_snapshot,status) SELECT ?,request_id,?,?,?,?,?,'unassigned' FROM df_plate_requests WHERE request_id=? AND status='pending' AND target_identifier=? AND officer_identifier=? AND expires_at>NOW()]],{regId,candidate,owner,ownerName,officer,officerName,reqId,owner,officer})
   DB.guard(q,'SELECT COUNT(*)=1 FROM df_plate_registrations WHERE id=? AND request_id=?',{regId,reqId})
   DB.step(q,"UPDATE df_plate_requests SET status='issued',accepted_at=NOW() WHERE request_id=? AND status='pending'",{reqId})
   DB.step(q,"INSERT INTO df_plate_deliveries(delivery_id,registration_id,owner_identifier,status) VALUES (?,?,?,'pending_delivery')",{DB.uuid(),regId,owner})
   DB.step(q,"INSERT INTO df_plate_sessions(session_id,screen_id,registration_id,started_at,completed_at,duration_ms,status,bucket) VALUES (?,?,?,NOW(3),DATE_ADD(NOW(3),INTERVAL ? MICROSECOND),?,'rolling',?)",{sessionId,screenId,regId,Config.RollDuration*1000,Config.RollDuration,GetPlayerRoutingBucket(src)})
   History.step(q,regId,owner,officer,'accepted',nil,reqId)
   History.step(q,regId,officer,owner,'issued',nil,candidate)
   if DB.transaction(q) then plate=candidate;break end
   -- Retry a genuine plate collision only. Do not retry DB outage/expired request.
   if not DB.single('SELECT id FROM df_plate_registrations WHERE plate_number=?',{candidate}) then break end
  end
  assert(plate,'Không thể lưu biển số; hãy kiểm tra database')
  local data=Registration.latest(GetPlayerRoutingBucket(src))
  Registration.broadcast(data)
  TriggerClientEvent('dfp:invalidate',-1)
  TriggerClientEvent('dfp:requestState',src,{id=reqId,status='rolling',session=data})
  return {status='rolling',id=regId,session=data,message='Đã xác nhận. Biển số đang mở lần lượt trên màn hình.'}
 end)
end
function Registration.latest(bucket)
 return DB.single([[SELECT s.session_id sessionId,s.screen_id screenId,s.bucket,r.plate_number plate,r.owner_name_snapshot owner,s.duration_ms duration,GREATEST(0,TIMESTAMPDIFF(MICROSECOND,s.started_at,NOW(3))/1000) elapsed,s.status FROM df_plate_sessions s JOIN df_plate_registrations r ON r.id=s.registration_id WHERE s.bucket=? ORDER BY s.started_at DESC LIMIT 1]],{bucket or 0})
end
function Registration.broadcast(data)
 if not data then return end
 for _,p in ipairs(GetPlayers()) do
  local src=tonumber(p);local ped=GetPlayerPed(src)
  if ped~=0 and GetPlayerRoutingBucket(src)==tonumber(data.bucket) then
   for _,s in ipairs(Config.TV.Screens) do
    if (s.bucket or 0)==tonumber(data.bucket) and #(GetEntityCoords(ped)-s.coords)<=Config.TV.RenderDistance+10 then TriggerClientEvent('dfp:screen',src,data);break end
   end
  end
 end
end
function Registration.revoke(src,id,reason)
 Permissions.require(src,Config.SeniorGrade);assert(DFP.validId(id) and Security.text(reason,255) and #reason>=5,'Nhập lý do thu hồi ít nhất 5 ký tự')
 return Security.with({'plate:'..id},function()
  local old=DB.single('SELECT status,owner_identifier FROM df_plate_registrations WHERE id=?',{id});assert(old and old.status~='revoked','Không có hồ sơ hợp lệ')
  local q={};DB.step(q,"UPDATE df_plate_registrations SET status='revoked',revoked_at=NOW() WHERE id=? AND status<>'revoked'",{id})
  History.step(q,id,Bridge.identity(src),old.owner_identifier,'revoked',old.status,'revoked',reason)
  assert(DB.transaction(q),'Không thể thu hồi');TriggerClientEvent('dfp:invalidate',-1)
  return {message='Đã thu hồi hồ sơ. Biển xe là chứng cứ, không tự xóa biển GTA.'}
 end)
end
function Registration.list(src,d,history)
 Permissions.require(src);if history then Permissions.require(src,Config.SeniorGrade) end
 d=type(d)=='table' and d or {};local page=math.max(1,math.min(10000,math.floor(tonumber(d.page) or 1)))
 local where,args={},{};local function add(sql,val) where[#where+1]=sql;args[#args+1]=val end
 if Security.text(d.term,100) then
  local q='%'..d.term..'%'
  if history then where[#where+1]='(actor_identifier LIKE ? OR target_identifier LIKE ? OR action LIKE ? OR registration_id LIKE ?)'
  else where[#where+1]='(plate_number LIKE ? OR owner_identifier LIKE ? OR owner_name_snapshot LIKE ? OR issued_by_identifier LIKE ? OR issued_by_name_snapshot LIKE ? OR vehicle_id LIKE ?)' end
  for _=1,history and 4 or 6 do args[#args+1]=q end
 end
 if not history and ({unassigned=true,installed=true,revoked=true})[d.status] then add('status=?',d.status) end
 if d.from and d.from:match('^%d%d%d%d%-%d%d%-%d%d$') then add((history and 'created_at' or 'issued_at')..'>=?',d.from..' 00:00:00') end
 if d.to and d.to:match('^%d%d%d%d%-%d%d%-%d%d$') then add((history and 'created_at' or 'issued_at')..'<=?',d.to..' 23:59:59') end
 local sorts=history and {created_at=true,action=true,actor_identifier=true} or {issued_at=true,plate_number=true,owner_identifier=true,status=true,vehicle_id=true}
 local sort=sorts[d.sort] and d.sort or (history and 'created_at' or 'issued_at')
 local suffix=#where>0 and (' WHERE '..table.concat(where,' AND ')) or ''
 local t=history and 'df_plate_history' or 'df_plate_registrations'
 local count=DB.single('SELECT COUNT(*) total FROM '..t..suffix,args).total
 local paging={};for i,v in ipairs(args) do paging[i]=v end;paging[#paging+1]=Config.PageSize;paging[#paging+1]=(page-1)*Config.PageSize
 local rows=DB.query((history and 'SELECT * FROM ' or 'SELECT *, (SELECT status FROM df_plate_deliveries WHERE registration_id=df_plate_registrations.id) delivery_status FROM ')..t..suffix..' ORDER BY '..sort..(d.dir=='asc' and ' ASC' or ' DESC')..',id DESC LIMIT ? OFFSET ?',paging)
 local stats=DB.single("SELECT COUNT(*) total,COALESCE(SUM(status<>'revoked'),0) active,COALESCE(SUM(status='installed'),0) installed,COALESCE(SUM(status='unassigned'),0) unassigned,COALESCE(SUM(DATE(issued_at)=UTC_DATE()),0) today FROM df_plate_registrations")
 stats.pending=DB.single("SELECT COUNT(*) total FROM df_plate_requests WHERE status IN ('pending','accepted') AND expires_at>NOW()").total
 return {rows=rows,total=count,page=page,pageSize=Config.PageSize,stats=stats}
end
