DFClient={callbacks={},seq=0,open=false,invited=false,inviteId=nil}
function DFPNotify(message) SendNUIMessage({type='notice',message=message}) end
RegisterNetEvent('dfp:notice',DFPNotify)
function DFPRpc(action,data)
 DFClient.seq=DFClient.seq%2147483646+1;local id=DFClient.seq;local p=promise.new()
 DFClient.callbacks[id]=p;TriggerServerEvent('dfp:rpc',id,action,data or {})
 SetTimeout(20000,function() if DFClient.callbacks[id] then DFClient.callbacks[id]=nil;p:resolve({ok=false,error='Server không phản hồi. Hãy kiểm tra trạng thái hồ sơ trước khi thử lại.'}) end end)
 return Citizen.Await(p)
end
RegisterNetEvent('dfp:rpcResult',function(id,ok,data)
 local p=DFClient.callbacks[id];if not p then return end
 DFClient.callbacks[id]=nil;p:resolve(ok and {ok=true,data=data} or {ok=false,error=data})
end)
function DFPOpen()
 local r=DFPRpc('open')
 if not r.ok then DFPNotify(r.error);return end
 DFClient.open=true;SetNuiFocus(true,true);SendNUIMessage({type='open',data=r.data})
end
RegisterCommand(Config.Command,DFPOpen,false)
RegisterNUICallback('close',function(_,cb)
 DFClient.open=false
 if not DFClient.invited then SetNuiFocus(false,false) end
 SendNUIMessage({type='close'});cb({ok=true})
end)
for _,action in ipairs({'search','request','respond','dashboard','history','revoke','claim','config','configSave','deliveries','reconcile','integrationRetry'}) do
 RegisterNUICallback(action,function(data,cb)
  local r=DFPRpc(action,data)
  if action=='respond' and r.ok then
   DFClient.invited=false;SetNuiFocus(DFClient.open,DFClient.open)
   if r.data and r.data.session then SendNUIMessage({type='requestState',data={id=data.id,status='rolling',session=r.data.session}}) end
  end
  cb(r)
 end)
end
RegisterNetEvent('dfp:invalidate',function() if DFClient.open then SendNUIMessage({type='invalidate'}) end end)
AddEventHandler('onResourceStop',function(r) if r==GetCurrentResourceName() then SetNuiFocus(false,false);ClearPedTasks(PlayerPedId()) end end)
