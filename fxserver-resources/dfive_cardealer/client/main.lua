C = {open=false,pending={},seq=0,preview=nil,cam=nil,display={},test=false}
function C.Request(name,data)
 C.seq=C.seq%2147483646+1; local id=C.seq
 local p=promise.new(); C.pending[id]=p
 TriggerServerEvent('dfive_cardealer:request',id,name,data or {})
 SetTimeout(20000,function() if C.pending[id] then C.pending[id]=nil; p:resolve({ok=false,error='Server timeout; kiểm tra đơn trước khi gửi lại'}) end end)
 return Citizen.Await(p)
end
RegisterNetEvent('dfive_cardealer:response',function(id,result)
 if C.pending[id] then local p=C.pending[id]; C.pending[id]=nil; p:resolve(result) end
end)
function C.Close()
 C.open=false; SetNuiFocus(false,false); SendNUIMessage({type='close'})
 if C.CleanupPreview then C.CleanupPreview() end
end
function C.Open()
 if C.open or C.test then return end
 local r=C.Request('snapshot',{})
 if not r.ok then BeginTextCommandThefeedPost('STRING'); AddTextComponentSubstringPlayerName(r.error or 'Không thể mở'); EndTextCommandThefeedPostTicker(false,false); return end
 C.open=true; SetNuiFocus(true,true); SendNUIMessage({type='open',data=r.data})
end
RegisterNetEvent('dfive_cardealer:open',C.Open)
RegisterCommand(Config.Command,C.Open,false)
RegisterNetEvent('dfive_cardealer:dirty',function()
 if C.open then SendNUIMessage({type='dirty'}) end
end)
RegisterNetEvent('dfive_cardealer:quote',function(quote)
 C.open=true; SetNuiFocus(true,true); SendNUIMessage({type='quote',data=quote})
end)
RegisterNetEvent('dfive_cardealer:receipt',function(receipt)
 SendNUIMessage({type='receipt',data=receipt})
 BeginTextCommandThefeedPost('STRING'); AddTextComponentSubstringPlayerName(('Mua xe thành công. Biển %s - Garage: %s'):format(receipt.plate,receipt.garage)); EndTextCommandThefeedPostTicker(false,false)
end)
AddEventHandler('onResourceStop',function(res)
 if res~=GetCurrentResourceName() then return end
 C.Close()
 for _,e in ipairs(C.display) do if DoesEntityExist(e) then DeleteEntity(e) end end
 if C.npc and DoesEntityExist(C.npc) then DeleteEntity(C.npc) end
 if C.targetZone then
  if Config.Interaction=='ox_target' then exports.ox_target:removeZone(C.targetZone)
  elseif Config.Interaction=='qb-target' then exports['qb-target']:RemoveZone(C.targetZone) end
 end
end)
