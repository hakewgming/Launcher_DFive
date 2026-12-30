Keys={}
function Keys.plateChanged(src,payload)
 if Config.KeysAdapter=='qb-vehiclekeys' or Config.KeysAdapter=='auto' then
  if GetResourceState('qbx_vehiclekeys')=='started' then
   pcall(function() exports.qbx_vehiclekeys:GiveKeys(src,payload.newPlate,true) end)
  elseif GetResourceState('qb-vehiclekeys')=='started' then
   TriggerClientEvent('dfp:keysChanged',src,payload.oldPlate,payload.newPlate)
   TriggerClientEvent('vehiclekeys:client:SetOwner',src,payload.newPlate)
  end
 end
 TriggerEvent('dfive_policeplates:server:keysChanged',src,payload)
end
