CreateThread(function()
 if Config.NPC.enabled then
  local ok,hash=pcall(C.LoadModel,Config.NPC.model)
  if ok then
   local c=Config.NPC.coords
   C.npc=CreatePed(4,hash,c.x,c.y,c.z,c.w,false,true)
   SetEntityInvincible(C.npc,true); FreezeEntityPosition(C.npc,true); SetBlockingOfNonTemporaryEvents(C.npc,true)
   SetModelAsNoLongerNeeded(hash)
  end
 end
 if Config.Interaction=='ox_target' and GetResourceState('ox_target')=='started' then
  C.targetZone=exports.ox_target:addSphereZone({coords=Config.Showroom,radius=1.5,options={{name='df_dealer',label='Quản lý đại lý',icon='fa-solid fa-car',onSelect=C.Open}}})
  return
 elseif Config.Interaction=='qb-target' and GetResourceState('qb-target')=='started' then
  C.targetZone='df_dealer'
  exports['qb-target']:AddCircleZone('df_dealer',Config.Showroom,1.5,{name='df_dealer',useZ=true},{options={{label='Quản lý đại lý',icon='fas fa-car',action=C.Open}},distance=2.5})
  return
 end
 while true do
  local wait=900
  local c=GetEntityCoords(PlayerPedId()); local dist=#(c-Config.Showroom)
  if dist<18 and not C.test then
   wait=0
   if not C.open then
    DrawMarker(2,Config.Showroom.x,Config.Showroom.y,Config.Showroom.z+0.3,0.0,0.0,0.0,0.0,0.0,0.0,0.22,0.22,0.22,197,238,122,180,false,true,2,false,nil,nil,false)
    if dist<2.5 then
     local on,x,y=World3dToScreen2d(Config.Showroom.x,Config.Showroom.y,Config.Showroom.z+0.6)
     if on then
      SetTextScale(0.0,0.32); SetTextFont(4); SetTextCentre(true); SetTextColour(197,238,122,255)
      BeginTextCommandDisplayText('STRING'); AddTextComponentSubstringPlayerName('[E] CarDealer'); EndTextCommandDisplayText(x,y)
     end
     if IsControlJustReleased(0,38) then C.Open() end
    end
   end
  end
  Wait(wait)
 end
end)
