Vehicles={pending={},bindings={},schema=nil,available=false}
function Vehicles.init()
 local v=Config.Vehicle;local profile=v.Profile=='auto' and (Bridge.kind=='esx' and 'esx' or 'qb') or v.Profile
 local s=profile=='esx' and {table='owned_vehicles',key='df_vehicle_id',owner='owner',plate='plate',props='vehicle'} or {table='player_vehicles',key='id',owner='citizenid',plate='plate',props='mods'}
 for _,pair in ipairs({{'Table','table'},{'Key','key'},{'Owner','owner'},{'Plate','plate'},{'Props','props'}}) do if v[pair[1]]~='' then s[pair[2]]=v[pair[1]] end end
 for _,x in pairs(s) do Security.ident(x) end
 local cols=DB.query('SELECT COLUMN_NAME name FROM INFORMATION_SCHEMA.COLUMNS WHERE TABLE_SCHEMA=DATABASE() AND TABLE_NAME=?',{s.table});local found={}
 for _,c in ipairs(cols) do found[c.name]=true end
 for _,c in pairs({s.key,s.owner,s.plate,s.props}) do assert(found[c],'Schema xe thiếu cột '..c..'; xem migration/schema adapter') end
 local idx=DB.query('SELECT INDEX_NAME name,NON_UNIQUE non_unique,GROUP_CONCAT(COLUMN_NAME ORDER BY SEQ_IN_INDEX) cols FROM INFORMATION_SCHEMA.STATISTICS WHERE TABLE_SCHEMA=DATABASE() AND TABLE_NAME=? GROUP BY INDEX_NAME,NON_UNIQUE',{s.table})
 local uniqueKey,uniquePlate=false,false
 for _,i in ipairs(idx) do if tonumber(i.non_unique)==0 then if i.cols==s.key then uniqueKey=true end;if i.cols==s.plate then uniquePlate=true end end end
 assert(uniqueKey and uniquePlate,'Cần UNIQUE cho khóa xe ổn định và plate; kiểm tra backup/migration')
 Vehicles.schema=s;Vehicles.available=true
end
function Vehicles.lookup(plate,cid)
 assert(Vehicles.available,'Vehicle adapter chưa sẵn sàng')
 local s=Vehicles.schema
 return DB.single(('SELECT %s vehicle_key,%s old_plate,%s props FROM %s WHERE %s=? AND %s=?'):format(Security.ident(s.key),Security.ident(s.plate),Security.ident(s.props),Security.ident(s.table),Security.ident(s.plate),Security.ident(s.owner)),{plate,cid})
end
function Vehicles.validEntity(src,veh)
 local ped=GetPlayerPed(src)
 if veh==0 or ped==0 or not DoesEntityExist(veh) or GetEntityType(veh)~=2 or GetEntityRoutingBucket(veh)~=GetPlayerRoutingBucket(src) then return false end
 if #(GetEntityCoords(ped)-GetEntityCoords(veh))>Config.InstallDistance+1 then return false end
 if not Config.Vehicle.AllowedTypes[GetVehicleType(veh)] then return false end
 if GetEntitySpeed(veh)>Config.InstallMaxSpeed or GetEntityHealth(ped)<=0 then return false end
 if GetVehiclePedIsIn(ped,false)~=0 then return false end
 if Config.InstallRequireEmptySeat and GetPedInVehicleSeat(veh,-1)~=0 then return false end
 -- Server native offsets/bones are not universal. Heading projection proves end proximity.
 local delta=GetEntityCoords(ped)-GetEntityCoords(veh);local h=math.rad(GetEntityHeading(veh))
 local longitudinal=-delta.x*math.sin(h)+delta.y*math.cos(h)
 local lateral=delta.x*math.cos(h)+delta.y*math.sin(h)
 return math.abs(longitudinal)>=0.8 and math.abs(longitudinal)<=6.0 and math.abs(lateral)<=math.min(1.6,Config.InstallEndDistance)
end
function Vehicles.begin(src,id,net)
 assert(DFP.validId(id) and type(net)=='number' and net>0 and net==math.floor(net),'Invalid install')
 assert(not Config.Vehicle.RequireIntegrationApproval or Config.Vehicle.IntegrationsVerified,T('integration'))
 local cid=Bridge.identity(src);assert(cid,'Chưa tải nhân vật')
 local veh=NetworkGetEntityFromNetworkId(net);assert(Vehicles.validEntity(src,veh),T('distance'))
 local old=GetVehicleNumberPlateText(veh):gsub('^%s+',''):gsub('%s+$','')
 return Security.with({'plate:'..id,'vehicle:'..net},function()
  assert(not Vehicles.pending[src],T('busy'))
  local reg=DB.single("SELECT r.*,d.delivery_id FROM df_plate_registrations r JOIN df_plate_deliveries d ON d.registration_id=r.id WHERE r.id=? AND r.owner_identifier=? AND r.status='unassigned' AND d.status='delivered'",{id,cid})
  assert(reg and Inventory.has(src,id,reg.delivery_id),T('item'))
  local owned=Vehicles.lookup(old,cid);assert(owned,'Xe không thuộc quyền sở hữu hoặc không có hồ sơ')
  local bound=Vehicles.bindings[veh]
  assert(not Config.Vehicle.RequireEntityBinding or (bound and bound.key==tostring(owned.vehicle_key) and bound.net==net),'Garage chưa xác minh ID xe bằng BindVehicle')
  for _,p in pairs(Vehicles.pending) do assert(p.id~=id and p.key~=tostring(owned.vehicle_key),T('busy')) end
  local token=DB.uuid();Vehicles.pending[src]={id=id,token=token,net=net,entity=veh,key=tostring(owned.vehicle_key),old=old,cid=cid,start=GetGameTimer(),pos=GetEntityCoords(GetPlayerPed(src))}
  return {token=token,duration=Config.InstallDuration,plate=reg.plate_number}
 end)
end
function Vehicles.complete(src,token)
 local p=Vehicles.pending[src];assert(p and p.token==token,'Phiên lắp đặt không hợp lệ')
 assert(GetGameTimer()-p.start>=Config.InstallDuration and GetGameTimer()-p.start<=Config.InstallDuration+15000,'Sai thời gian lắp đặt')
 return Security.with({'plate:'..p.id,'vehiclekey:'..p.key},function()
  local cid=Bridge.identity(src);assert(cid==p.cid,'Nhân vật đã thay đổi')
  local veh=NetworkGetEntityFromNetworkId(p.net)
  assert(veh==p.entity and Vehicles.validEntity(src,veh) and #(GetEntityCoords(GetPlayerPed(src))-p.pos)<=1.5,T('distance'))
  assert(GetVehicleNumberPlateText(veh):gsub('^%s+',''):gsub('%s+$','')==p.old,'Biển xe đã thay đổi')
  local reg=DB.single("SELECT r.*,d.delivery_id FROM df_plate_registrations r JOIN df_plate_deliveries d ON d.registration_id=r.id WHERE r.id=? AND r.owner_identifier=? AND r.status='unassigned' AND d.status='delivered'",{p.id,cid})
  assert(reg,T('item'));local slot,meta=Inventory.has(src,p.id,reg.delivery_id);assert(slot,T('item'))
  local owned=Vehicles.lookup(p.old,cid);assert(owned and tostring(owned.vehicle_key)==p.key,'Sai định danh xe')
  local bound=Vehicles.bindings[veh];assert(not Config.Vehicle.RequireEntityBinding or (bound and bound.key==p.key and bound.net==p.net),'Mất liên kết xe ổn định')
  assert(not owned.props or #owned.props<=Config.Vehicle.MaxPropsBytes,'Vehicle props quá lớn')
  if owned.props and owned.props~='' then assert(DB.single('SELECT JSON_VALID(?) valid',{owned.props}).valid==1,'Vehicle props JSON không hợp lệ') end
  local s=Vehicles.schema;local q={};local commitToken=DB.uuid()
  DB.step(q,"UPDATE df_plate_registrations SET status='installed',vehicle_id=?,old_plate=?,installed_at=NOW(),install_token=? WHERE id=? AND status='unassigned' AND owner_identifier=?",{p.key,p.old,commitToken,p.id,cid})
  DB.guard(q,"SELECT COUNT(*)=1 FROM df_plate_registrations WHERE id=? AND status='installed' AND vehicle_id=? AND install_token=?",{p.id,p.key,commitToken})
  -- JSON_SET changes only $.plate. Optimistic full props match rejects a concurrent garage save.
  local sql=('UPDATE %s SET %s=?,%s=JSON_SET(COALESCE(NULLIF(%s,\'\'),\'{}\'),\'$.plate\',?) WHERE %s=? AND %s=? AND %s=? AND COALESCE(%s,\'\')=?'):format(Security.ident(s.table),Security.ident(s.plate),Security.ident(s.props),Security.ident(s.props),Security.ident(s.key),Security.ident(s.owner),Security.ident(s.plate),Security.ident(s.props))
  DB.step(q,sql,{reg.plate_number,reg.plate_number,p.key,cid,p.old,owned.props or ''})
  DB.guard(q,('SELECT COUNT(*)=1 FROM %s WHERE %s=? AND %s=? AND %s=? AND JSON_UNQUOTE(JSON_EXTRACT(%s,\'$.plate\'))=?'):format(Security.ident(s.table),Security.ident(s.key),Security.ident(s.owner),Security.ident(s.plate),Security.ident(s.props)),{p.key,cid,reg.plate_number,reg.plate_number})
  DB.step(q,'INSERT INTO df_plate_vehicle_history(registration_id,vehicle_table,vehicle_key,old_plate,new_plate,actor_identifier,props_snapshot) VALUES (?,?,?,?,?,?,?)',{p.id,s.table,p.key,p.old,reg.plate_number,cid,owned.props or ''})
  History.step(q,p.id,cid,cid,'installed',p.old,reg.plate_number)
  DB.step(q,"INSERT INTO df_plate_integrations(registration_id,status) VALUES (?,'pending')",{p.id})
  assert(DB.transaction(q),'Giao dịch đổi biển thất bại, dữ liệu giữ nguyên')
  Vehicles.pending[src]=nil
  -- Registration is already spent before removal, so copied/stale items cannot install twice.
  if Config.ConsumeItem then
   local ok,res=pcall(Inventory.remove,src,slot,meta)
   if not ok or not res then DB.update("UPDATE df_plate_integrations SET item_cleanup=1 WHERE registration_id=?",{p.id}) end
  end
  Entity(veh).state:set('dfpPlate',reg.plate_number,true)
  TriggerClientEvent('dfp:vehiclePlate',-1,p.net,reg.plate_number)
  Vehicles.integrate(p.id)
  return {message='Đã lắp biển '..reg.plate_number,plate=reg.plate_number}
 end)
end
function Vehicles.integrate(id)
 local r=DB.single('SELECT r.*,h.old_plate,h.vehicle_table FROM df_plate_registrations r JOIN df_plate_vehicle_history h ON h.registration_id=r.id WHERE r.id=? ORDER BY h.id DESC LIMIT 1',{id})
 if not r then return end
 local src=Bridge.findOnline(r.owner_identifier)
 local payload={registrationId=id,owner=r.owner_identifier,oldPlate=r.old_plate,newPlate=r.plate_number,vehicleId=r.vehicle_id,vehicleTable=r.vehicle_table}
 local ok,err=pcall(function() assert(src,'Owner offline; key handoff deferred');Garage.plateChanged(payload);Keys.plateChanged(src,payload) end)
 DB.update('UPDATE df_plate_integrations SET status=?,attempts=attempts+1,last_error=?,updated_at=NOW() WHERE registration_id=?',{ok and 'done' or 'pending',ok and '' or tostring(err):sub(1,255),id})
end
function Vehicles.sweep()
 for src,p in pairs(Vehicles.pending) do
  local veh=NetworkGetEntityFromNetworkId(p.net)
  if GetGameTimer()-p.start>Config.InstallDuration+15000 or not Vehicles.validEntity(src,veh) or Bridge.identity(src)~=p.cid or #(GetEntityCoords(GetPlayerPed(src))-p.pos)>1.5 then
   Vehicles.pending[src]=nil;TriggerClientEvent('dfp:installCancelled',src)
  end
 end
end

-- Trusted local server export; NEVER expose this as a client network event.
exports('BindVehicle',function(net,key)
 assert(DB.ready and Vehicles.available,'Not ready')
 local veh=NetworkGetEntityFromNetworkId(net);assert(veh~=0 and GetEntityType(veh)==2,'Invalid vehicle')
 local s=Vehicles.schema
 local r=DB.single(('SELECT %s plate FROM %s WHERE %s=?'):format(Security.ident(s.plate),Security.ident(s.table),Security.ident(s.key)),{tostring(key)})
 assert(r and r.plate==GetVehicleNumberPlateText(veh):gsub('^%s+',''):gsub('%s+$',''),'Vehicle ID / plate mismatch')
 Vehicles.bindings[veh]={key=tostring(key),net=net};return true
end)
AddEventHandler('entityRemoved',function(entity) Vehicles.bindings[entity]=nil end)
exports('RegistrationByPlate',function(plate)
 assert(DFP.validPlate(plate),'Invalid plate')
 return DB.single('SELECT * FROM df_plate_registrations WHERE plate_number=?',{plate})
end)
-- Police MDT / Radar / CarDealer lookup helper (safe, never throws on non-standard temporary plates)
exports('GetVehiclePlateInfo',function(plate)
 if type(plate)~='string' then return nil end
 local clean=plate:gsub('^%s+',''):gsub('%s+$',''):upper()
 if clean=='' then return nil end
 local resolved=exports['dfive_policeplates']:ResolvePlate(clean)
 return DB.single('SELECT id,plate_number,owner_identifier,owner_name_snapshot,issued_by_name_snapshot,status,vehicle_id,old_plate,issued_at,installed_at FROM df_plate_registrations WHERE plate_number=? OR old_plate=? ORDER BY issued_at DESC LIMIT 1',{resolved,clean})
end)
exports('GetPlayerRegisteredPlates',function(cid)
 if type(cid)~='string' or cid=='' then return {} end
 return DB.query('SELECT id,plate_number,status,vehicle_id,old_plate,issued_at,installed_at FROM df_plate_registrations WHERE owner_identifier=? ORDER BY issued_at DESC',{cid}) or {}
end)
