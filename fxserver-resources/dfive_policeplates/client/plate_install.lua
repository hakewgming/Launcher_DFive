local selected,busy,cancelled
local function nearEnd(veh,ped)
 local pos=GetEntityCoords(ped);local min,max=GetModelDimensions(GetEntityModel(veh))
 local f=GetEntityBoneIndexByName(veh,'bumper_f');local r=GetEntityBoneIndexByName(veh,'bumper_r')
 local front=f~=-1 and GetWorldPositionOfEntityBone(veh,f) or GetOffsetFromEntityInWorldCoords(veh,0.0,max.y,0.0)
 local rear=r~=-1 and GetWorldPositionOfEntityBone(veh,r) or GetOffsetFromEntityInWorldCoords(veh,0.0,min.y,0.0)
 return math.min(#(pos-front),#(pos-rear))<=Config.InstallEndDistance
end
RegisterNetEvent('dfp:beginInstall',function(id)
 if DFP.validId(id) and not busy then selected=id;DFPNotify('Đứng trước hoặc sau xe, nhấn E để lắp biển. X để hủy.') end
end)
RegisterNetEvent('dfp:installSelect',function(options)
 if #options==1 then selected=options[1].id;DFPNotify('Nhấn E ở đầu hoặc đuôi xe để lắp '..options[1].plate)
 elseif #options>1 then SetNuiFocus(true,true);SendNUIMessage({type='itemSelect',data=options})
 else DFPNotify(T('item')) end
end)
RegisterNUICallback('selectItem',function(d,cb) selected=d.id;SetNuiFocus(false,false);cb({ok=true}) end)
RegisterNetEvent('dfp:installCancelled',function() cancelled=true end)
CreateThread(function()
 while true do
  local wait=500
  if selected and not busy then
   wait=0;local ped=PlayerPedId();local pos=GetEntityCoords(ped);local veh=GetClosestVehicle(pos.x,pos.y,pos.z,5.0,0,70)
   if IsControlJustPressed(0,73) then selected=nil end
   if veh~=0 and nearEnd(veh,ped) then
    DFPDraw3D(pos+vector3(0,0,.35),'[E] LẮP BIỂN SỐ · [X] HỦY')
    if IsControlJustPressed(0,38) then
     busy=true;cancelled=false
     local r=DFPRpc('installBegin',{id=selected,net=VehToNet(veh)})
     if r.ok then
      TaskStartScenarioInPlace(ped,'WORLD_HUMAN_VEHICLE_MECHANIC',0,true)
      local start=GetGameTimer();SendNUIMessage({type='progress',duration=r.data.duration})
      while GetGameTimer()-start<r.data.duration do
       Wait(0)
       if cancelled or IsControlJustPressed(0,73) or not DoesEntityExist(veh) or not nearEnd(veh,ped) or #(GetEntityCoords(ped)-pos)>1.5 or IsEntityDead(ped) then cancelled=true;break end
      end
      ClearPedTasks(ped);SendNUIMessage({type='progressEnd'})
      local done=DFPRpc(cancelled and 'installCancel' or 'installFinish',{token=r.data.token})
      DFPNotify(done.ok and (done.data.message or 'Đã hủy thao tác') or done.error)
     else DFPNotify(r.error) end
     busy=false;selected=nil
    end
   end
  end
  Wait(wait)
 end
end)
exports('usePlate',function(data,slot)
 -- ox_inventory useItem validates the real slot on its own server; no consumption here.
 exports.ox_inventory:useItem(data,function(used)
  if used then local m=used.metadata or data.metadata or {};if m.plateId then selected=m.plateId end end
 end)
end)
local function apply(veh,p)
 if veh~=0 and DoesEntityExist(veh) and DFP.validPlate(p) then SetVehicleNumberPlateText(veh,p) end
end
RegisterNetEvent('dfp:vehiclePlate',function(net,p) apply(NetToVeh(net),p) end)
AddStateBagChangeHandler('dfpPlate',nil,function(bag,_,p)
 CreateThread(function()
  for _=1,50 do local ent=GetEntityFromStateBagName(bag);if ent~=0 then apply(ent,p);return end;Wait(100) end
 end)
end)
RegisterNetEvent('dfp:keysChanged',function(old,new)
 if Config.KeysAdapter=='qb-vehiclekeys' then TriggerEvent('vehiclekeys:client:SetOwner',new) end
 TriggerEvent('dfive_policeplates:client:keysChanged',old,new)
end)
