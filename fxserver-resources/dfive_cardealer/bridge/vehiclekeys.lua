-- Sold vehicles are delivered GARAGED. Your garage grants keys when spawning the car.
-- This export is server-only for a trusted custom delivery/garage adapter.
function D.GiveKeys(src,entity,plate)
 local k=Config.Keys
 if k=='auto' then
  if GetResourceState('qbx_vehiclekeys')=='started' then k='qbx'
  elseif GetResourceState('qb-vehiclekeys')=='started' then k='qb' else k='none' end
 end
 if k=='qbx' then return exports.qbx_vehiclekeys:GiveKeys(src,entity) end
 if k=='qb' then TriggerClientEvent('vehiclekeys:client:SetOwner',src,plate); return true end
 if k=='custom' then return exports[Config.ExternalResource]:GiveKeys(src,entity,plate) end
 return k=='none'
end
exports('GiveDealerKeys',function(src,entity,plate)
 local p=D.Player(src); if not p then return false end
 local s=MySQL.single.await("SELECT * FROM df_dealer_sales WHERE buyer=? AND plate=? AND status='Completed'",{p.id,plate})
 if not s or not DoesEntityExist(entity) or GetVehicleNumberPlateText(entity):gsub('%s+','')~=plate:gsub('%s+','') then return false end
 return D.GiveKeys(src,entity,plate)
end)
