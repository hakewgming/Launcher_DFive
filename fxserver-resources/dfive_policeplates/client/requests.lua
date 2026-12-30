RegisterNetEvent('dfp:invite',function(d)
 DFClient.invited=true;DFClient.inviteId=d.id;SetNuiFocus(true,true);SendNUIMessage({type='invite',data=d})
 SetTimeout(d.timeout*1000,function()
  if DFClient.invited and DFClient.inviteId==d.id then DFClient.invited=false;SetNuiFocus(DFClient.open,DFClient.open);SendNUIMessage({type='inviteClosed',id=d.id}) end
 end)
end)
RegisterNetEvent('dfp:inviteClosed',function(id)
 if DFClient.inviteId~=id then return end
 DFClient.invited=false;DFClient.inviteId=nil;SetNuiFocus(DFClient.open,DFClient.open);SendNUIMessage({type='inviteClosed',id=id})
end)
