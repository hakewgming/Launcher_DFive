D.Garage = {}
local function props(s) return {model=joaat(s.model),plate=s.plate,fuelLevel=100,engineHealth=1000,bodyHealth=1000} end
function D.Garage.exists(s)
 if D.garage=='qbx' then
  local id=exports.qbx_vehicles:GetVehicleIdByPlate(s.plate)
  if not id then return false end
  local v=exports.qbx_vehicles:GetPlayerVehicle(id)
  DF.Assert(v and v.citizenid==s.buyer and v.modelName==s.model,'Biển số xung đột quyền sở hữu')
  return id
 elseif D.garage=='qb' then
  local v=MySQL.single.await('SELECT id,citizenid,vehicle FROM player_vehicles WHERE plate=?',{s.plate})
  if not v then return false end
  DF.Assert(v.citizenid==s.buyer and v.vehicle==s.model,'Biển số xung đột'); return v.id
 elseif D.garage=='esx' then
  local v=MySQL.single.await('SELECT owner,vehicle FROM owned_vehicles WHERE plate=?',{s.plate})
  if not v then return false end
  local saved=json.decode(v.vehicle or '{}'); DF.Assert(v.owner==s.buyer and tonumber(saved.model)==joaat(s.model),'Biển số xung đột'); return true
 end
 return exports[Config.ExternalResource]:FindOwnership(s)
end
function D.Garage.create(s)
 local exists=D.Garage.exists(s); if exists then return true,exists end
 if D.garage=='qbx' then
  local id,err=exports.qbx_vehicles:CreatePlayerVehicle({model=s.model,citizenid=s.buyer,garage=Config.DefaultGarage,props=props(s)})
  DF.Assert(id,err and err.message or 'QBX từ chối đăng ký xe'); return true,id
 elseif D.garage=='qb' then
  local _,p=D.Find(s.buyer); DF.Assert(p,'Khách phải online')
  local id=MySQL.insert.await([[INSERT INTO player_vehicles(license,citizenid,vehicle,hash,mods,plate,garage,state,fuel,engine,body) VALUES(?,?,?,?,?,?,?,1,100,1000,1000)]],{p.license,s.buyer,s.model,tostring(joaat(s.model)),json.encode(props(s)),s.plate,Config.DefaultGarage})
  return id~=nil,id
 elseif D.garage=='esx' then
  -- Standard esx_vehicleshop schema. Custom garages must select Config.Garage='custom'.
  DF.Assert(Config.ESXStoredColumn=='stored','ESX schema khác: dùng custom adapter')
  local id=MySQL.insert.await("INSERT INTO owned_vehicles(owner,plate,vehicle,type,stored) VALUES(?,?,?,\'car\',1)",{s.buyer,s.plate,json.encode(props(s))})
  return id~=nil,id
 end
 return exports[Config.ExternalResource]:CreateOwnership(s.id,s,props(s))
end
function D.Garage.revoke(s)
 if D.garage=='qbx' then
  local id=D.Garage.exists(s); if not id then return true end
  local v=exports.qbx_vehicles:GetPlayerVehicle(id)
  DF.Assert(v.state==1,'Xe đã ra khỏi garage; không thể hoàn tự động')
  return exports.qbx_vehicles:DeletePlayerVehicles('vehicleId',id)==true
 elseif D.garage=='qb' then
  if not D.Garage.exists(s) then return true end
  return MySQL.update.await('DELETE FROM player_vehicles WHERE plate=? AND citizenid=? AND state=1',{s.plate,s.buyer})==1
 elseif D.garage=='esx' then
  if not D.Garage.exists(s) then return true end
  return MySQL.update.await('DELETE FROM owned_vehicles WHERE plate=? AND owner=? AND stored=1',{s.plate,s.buyer})==1
 end
 return exports[Config.ExternalResource]:RevokeOwnership(s.id,s)==true
end
-- Fail closed if selected schema/export is unavailable; never switches garage automatically on failure.
function D.Garage.check()
 if D.garage=='qb' then MySQL.query.await('SELECT id,license,citizenid,vehicle,hash,mods,plate,garage,state,fuel,engine,body FROM player_vehicles LIMIT 0')
 elseif D.garage=='esx' then MySQL.query.await('SELECT owner,plate,vehicle,type,stored FROM owned_vehicles LIMIT 0')
 elseif D.garage=='qbx' then DF.Assert(GetResourceState('qbx_vehicles')=='started','Thiếu qbx_vehicles')
 else DF.Assert(GetResourceState(Config.ExternalResource)=='started','Thiếu custom garage adapter') end
end

function D.Garage.canRefund(s)
 local id=D.Garage.exists(s); if not id then return false end
 if D.garage=='qbx' then local v=exports.qbx_vehicles:GetPlayerVehicle(id); return v and v.state==1 end
 if D.garage=='qb' then return MySQL.scalar.await('SELECT state FROM player_vehicles WHERE plate=? AND citizenid=?',{s.plate,s.buyer})==1 end
 if D.garage=='esx' then return MySQL.scalar.await('SELECT stored FROM owned_vehicles WHERE plate=? AND owner=?',{s.plate,s.buyer})==1 end
 return exports[Config.ExternalResource]:CanRefund(s)==true
end
