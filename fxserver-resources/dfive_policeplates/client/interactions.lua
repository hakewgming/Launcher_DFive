function DFPDraw3D(pos,text)
 SetDrawOrigin(pos.x,pos.y,pos.z,0);SetTextScale(.30,.30);SetTextFont(0);SetTextCentre(true);SetTextOutline();BeginTextCommandDisplayText('STRING');AddTextComponentSubstringPlayerName(text);EndTextCommandDisplayText(0,0);ClearDrawOrigin()
end
CreateThread(function()
 while true do
  local wait=750;local pos=GetEntityCoords(PlayerPedId())
  for _,v in ipairs(Config.Desks) do
   if #(pos-v)<=Config.InteractionDistance then wait=0;DFPDraw3D(v+vector3(0,0,.35),'[E] ĐĂNG KÝ BIỂN SỐ');if IsControlJustReleased(0,38) and not DFClient.open then DFPOpen() end end
  end
  Wait(wait)
 end
end)
