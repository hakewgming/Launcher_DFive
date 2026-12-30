RegisterNUICallback('close',function(_,cb) C.Close(); cb({ok=true}) end)
RegisterNUICallback('request',function(d,cb)
 if type(d)~='table' or type(d.action)~='string' then cb({ok=false,error='Invalid request'}); return end
 if d.action=='preview' then
  local ok,err=pcall(C.Preview,d.data or {}); cb({ok=ok,error=not ok and tostring(err) or nil}); return
 elseif d.action=='rotate' then
  if C.cam then C.Rotate(tonumber(d.data and d.data.delta) or 0) end
  cb({ok=true}); return
 elseif d.action=='stopPreview' then C.CleanupPreview(); cb({ok=true}); return end
 local result=C.Request(d.action,d.data)
 if d.action=='testDrive' and result.ok then
  C.Close(); C.test=true
  local net=result.data.net; local deadline=GetGameTimer()+6000
  while not NetworkDoesEntityExistWithNetworkId(net) and GetGameTimer()<deadline do Wait(100) end
  if NetworkDoesEntityExistWithNetworkId(net) then
   local vehicle=NetToVeh(net); SetPedIntoVehicle(PlayerPedId(),vehicle,-1)
   SetVehicleEngineOn(vehicle,true,true,false)
   SendNUIMessage({type='test',data={seconds=result.data.seconds}})
  else C.Request('endTest',{}); result={ok=false,error='Không tải được xe lái thử'} end
 end
 cb(result)
end)
RegisterNetEvent('dfive_cardealer:endTest',function() C.test=false; SendNUIMessage({type='testEnd'}) end)
RegisterCommand('dealerendtest',function() if C.test then C.Request('endTest',{}) end end,false)
