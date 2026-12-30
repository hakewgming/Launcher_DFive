local handlers={}
handlers.open=function(src)
 Permissions.require(src);assert(Permissions.desk(src),'Không ở bàn nghiệp vụ')
 local cid,name=Bridge.identity(src)
 return {roles=Permissions.roles(src),officer={identifier=cid,name=name},screens=Config.TV.Screens,version=DFP.Version}
end
handlers.search=function(src,d) Permissions.require(src);return Bridge.search(src,d.term) end
handlers.request=function(src,d) return Requests.create(src,d.identifier) end
handlers.respond=function(src,d) return Requests.respond(src,d.id,d.accept) end
handlers.dashboard=function(src,d) return Registration.list(src,d,false) end
handlers.history=function(src,d) return Registration.list(src,d,true) end
handlers.revoke=function(src,d) return Registration.revoke(src,d.id,d.reason) end
handlers.claim=function(src) return Deliveries.claim(src) end
handlers.installBegin=function(src,d) return Vehicles.begin(src,d.id,d.net) end
handlers.installFinish=function(src,d) return Vehicles.complete(src,d.token) end
handlers.installCancel=function(src) Vehicles.pending[src]=nil;return {} end
handlers.sync=function(src)
 local data=Registration.latest(GetPlayerRoutingBucket(src));if not data then return {} end
 local near=false;local ped=GetPlayerPed(src)
 if ped~=0 then for _,s in ipairs(Config.TV.Screens) do if (s.bucket or 0)==GetPlayerRoutingBucket(src) and #(GetEntityCoords(ped)-s.coords)<=Config.TV.RenderDistance+10 then near=true end end end
 if near and tonumber(data.bucket)==GetPlayerRoutingBucket(src) then return data end
 return {}
end
handlers.config=function(src)
 assert(Permissions.admin(src),T('denied'))
 return {duration=Config.RollDuration,revealInterval=Config.CharacterRevealInterval,requestTimeout=Config.RequestTimeout,framework=Bridge.kind,inventory=Inventory.kind(),vehicleReady=Vehicles.available,integrationVerified=Config.Vehicle.IntegrationsVerified,version=DFP.Version,screens=Config.TV.Screens}
end
handlers.configSave=function(src,d)
 assert(Permissions.admin(src),T('denied'));local timeout=tonumber(d.requestTimeout)
 assert(timeout and timeout>=10 and timeout<=60,'Cấu hình ngoài giới hạn')
 Config.RequestTimeout=math.floor(timeout)
 local data=json.encode({duration=Config.RollDuration,requestTimeout=Config.RequestTimeout})
 assert(SaveResourceFile(GetCurrentResourceName(),'runtime-settings.json',data,#data),'Không lưu được cấu hình')
 History.add(nil,Bridge.identity(src),nil,'settings_changed',nil,data)
 return {message='Đã lưu cấu hình vận hành'}
end
handlers.deliveries=function(src)
 assert(Permissions.admin(src),T('denied'))
 return DB.query("SELECT d.*,r.plate_number,r.owner_name_snapshot FROM df_plate_deliveries d JOIN df_plate_registrations r ON r.id=d.registration_id WHERE d.status<>'delivered' ORDER BY d.created_at DESC LIMIT 100")
end
handlers.reconcile=function(src,d) return Deliveries.reconcile(src,d.id,d.action,d.reason) end
handlers.integrationRetry=function(src,d) assert(Permissions.admin(src),T('denied'));assert(DFP.validId(d.id),'Invalid ID');Vehicles.integrate(d.id);return {message='Đã thử lại hook tích hợp'} end
local cooldown={search=.5,dashboard=.25,history=.5,request=3,roll=2,claim=5,installBegin=1,installFinish=.5,installCancel=.2,sync=1,open=1,respond=.25,config=1,configSave=2,revoke=1,deliveries=1,reconcile=2,integrationRetry=2}
RegisterNetEvent('dfp:rpc',function(id,action,data)
 local src=source
 if type(id)~='number' or id<1 or id>2147483647 or not handlers[action] then return end
 if not Security.rate(src,action,cooldown[action] or 1) then TriggerClientEvent('dfp:rpcResult',src,id,false,'Thao tác quá nhanh');return end
 local original=Bridge.identity(src)
 local ok,result=xpcall(function()
  assert(DB.ready,'Database/framework chưa sẵn sàng')
  assert(original,'Chưa tải nhân vật')
  if action~='respond' and action~='claim' and action~='sync' and not action:match('^install') then Permissions.require(src) end
  assert(type(data)=='table','Invalid payload')
  return handlers[action](src,data) or {}
 end,debug.traceback)
 if not ok then
  print(('[dfive_policeplates] %s src=%s: %s'):format(action,src,tostring(result)))
  result=(tostring(result):match('^[^\n]+') or T('failed')):gsub('^.-:%d+: ','')
 end
 -- Do not deliver a response to a reused server ID after a character reconnect.
 if ok and ({request=true,respond=true,roll=true,revoke=true,installFinish=true,reconcile=true,configSave=true})[action] and Config.Webhook~='' then
  PerformHttpRequest(Config.Webhook,function(code) if code<200 or code>=300 then print('[dfive_policeplates] webhook failed: '..code) end end,'POST',json.encode({username='DF Police Plates',content=action..' | actor='..original}),{['Content-Type']='application/json'})
 end
 if original and Bridge.identity(src)==original then TriggerClientEvent('dfp:rpcResult',src,id,ok,result) end
end)
MySQL.ready(function()
 CreateThread(function()
  local ok,err=xpcall(function()
   local settings=DB.single('SELECT @@GLOBAL.foreign_key_checks fk,@@GLOBAL.sql_mode mode,TIMESTAMPDIFF(SECOND,UTC_TIMESTAMP(),NOW()) utc_offset')
   assert(tonumber(settings.utc_offset)==0,'All MySQL pool sessions must use UTC timezone')
   assert(tonumber(settings.fk)==1,'MySQL foreign_key_checks must be enabled')
   assert(settings.mode:find('STRICT_TRANS_TABLES',1,true) or settings.mode:find('STRICT_ALL_TABLES',1,true),'MySQL strict mode is required')
   assert(Config.VehicleOwnership=='owner','Only owner vehicle policy is implemented');Bridge.init();Config.CharacterRevealInterval=math.floor(math.max(500,math.min(10000,tonumber(Config.CharacterRevealInterval) or 2000)));Config.RollDuration=7*Config.CharacterRevealInterval
   local raw=LoadResourceFile(GetCurrentResourceName(),'runtime-settings.json')
   if raw then local good,d=pcall(json.decode,raw);if good and d then Config.RequestTimeout=math.max(10,math.min(60,tonumber(d.requestTimeout) or 30)) end end
   assert(DB.single("SELECT version FROM df_plate_schema WHERE name='core'").version==2,'Import SQL migration 002')
   local q={}
   DB.step(q,"UPDATE df_plate_requests SET status='cancelled' WHERE status IN ('pending','accepted','issuing')")
   DB.step(q,"UPDATE df_plate_deliveries SET status='reconcile' WHERE status='processing'")
   DB.step(q,"UPDATE df_plate_sessions SET status='complete' WHERE completed_at<=NOW(3)")
   assert(DB.transaction(q),'Recovery failed')
   local vOk,vErr=pcall(Vehicles.init);if not vOk then print('[dfive_policeplates] installation disabled: '..tostring(vErr)) end
   Bridge.adapter.usable(function(src,item) local good,e=pcall(Deliveries.use,src,item);if not good then print('[dfive_policeplates] usable item: '..tostring(e)) end end)
   DB.ready=true;print('[dfive_policeplates] '..DFP.Version..' ready; staging validation required')
  end,debug.traceback)
  if not ok then print('[dfive_policeplates] STARTUP FAILED: '..tostring(err)) end
 end)
end)
CreateThread(function()
 while true do
  Wait(1000)
  if DB.ready then
   local ok,err=pcall(function() Requests.sweep();Vehicles.sweep()
    local completed=DB.query([[SELECT r.*,s.session_id,DATE_FORMAT(r.issued_at,'%Y-%m-%dT%H:%i:%sZ') issued_iso FROM df_plate_sessions s JOIN df_plate_registrations r ON r.id=s.registration_id WHERE s.status='rolling' AND s.completed_at<=NOW(3) LIMIT 10]])
    for _,reg in ipairs(completed) do
     DB.update("UPDATE df_plate_sessions SET status='complete' WHERE session_id=? AND completed_at<=NOW(3)",{reg.session_id})
     local delivered,why=pcall(Deliveries.attempt,reg)
     if not delivered then print('[dfive_policeplates] delivery deferred: '..tostring(why)) end
    end end)
   if not ok then print('[dfive_policeplates] maintenance deferred: '..tostring(err)) end
  end
 end
end)
CreateThread(function()
 while true do
  Wait(30000)
  if DB.ready then
   local ok,err=pcall(function()
    for _,s in ipairs(GetPlayers()) do local src=tonumber(s);if Bridge.identity(src) then Deliveries.claim(src) end end
    local jobs=DB.query("SELECT registration_id FROM df_plate_integrations WHERE status='pending' AND attempts<20 LIMIT 10")
    for _,j in ipairs(jobs) do Vehicles.integrate(j.registration_id) end
   end)
   if not ok then print('[dfive_policeplates] recovery worker: '..tostring(err)) end
  end
 end
end)
RegisterCommand('dfplateclaim',function(src) if src>0 and DB.ready and Security.rate(src,'claim',5) then local ok,r=pcall(Deliveries.claim,src);TriggerClientEvent('dfp:notice',src,ok and r.message or T('failed')) end end,false)
AddEventHandler('playerDropped',function() Vehicles.pending[source]=nil end)
