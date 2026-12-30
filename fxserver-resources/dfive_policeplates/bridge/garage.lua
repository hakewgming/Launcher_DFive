Garage={}
function Garage.plateChanged(payload)
 if Config.IntegrationResource~='' then
  if GetResourceState(Config.IntegrationResource)=='started' then
   local ok,ack=pcall(function() return exports[Config.IntegrationResource]:PlateChanged(payload) end)
   assert(ok and ack==true,'PlateChanged hook not acknowledged by '..Config.IntegrationResource)
  else
   print(('[dfive_policeplates] Warning: integration resource %s is not started; plate %s -> %s synced to DB only.'):format(Config.IntegrationResource,tostring(payload.oldPlate),tostring(payload.newPlate)))
  end
 end
 TriggerEvent(Config.IntegrationEvent,payload) -- local server event, never RegisterNetEvent
end
-- Garage integrations may resolve an old plate through this stable alias chain.
exports('ResolvePlate',function(old)
 for _=1,32 do
  local r=DB.single('SELECT new_plate FROM df_plate_vehicle_history WHERE old_plate=? ORDER BY id DESC LIMIT 1',{old})
  if not r then return old end;old=r.new_plate
 end
 return old
end)
