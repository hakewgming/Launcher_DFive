local dui,renderId,near,settingUp,active,lastSync=false,nil,false,false,nil,0
local objects={};local soundedId=nil;local syncing=false;local rtOwned=false;local retryAt=0
local function present(d,transit)
 if not d or not d.plate then return end
 if Config.Audio.Enabled and soundedId~=d.sessionId and (tonumber(d.elapsed) or 0)<d.duration then
  soundedId=d.sessionId
  local initial=tonumber(d.elapsed) or 0
  CreateThread(function()
   local start=GetGameTimer()-initial
   local step=d.duration/7
   for i=1,6 do
    local at=i*step
    local delay=at-(GetGameTimer()-start)
    if delay>0 then Wait(delay);if near then PlaySoundFrontend(-1,Config.Audio.Tick,Config.Audio.SoundSet,false) end end
   end
   local delay=d.duration-(GetGameTimer()-start);if delay>0 then Wait(delay);if near then PlaySoundFrontend(-1,Config.Audio.Complete,Config.Audio.SoundSet,false) end end
  end)
 end
 active=d;active.localAt=GetGameTimer();active.elapsed=(tonumber(d.elapsed) or 0)+(transit or 0)
 if dui then SendDuiMessage(dui,json.encode({type='roll',data=active})) end
end
local function setup()
 if dui or settingUp or GetGameTimer()<retryAt then return end
 settingUp=true;retryAt=GetGameTimer()+10000
 local model=joaat(Config.TV.Model)
 if not IsModelInCdimage(model) then settingUp=false;return end
 RequestModel(model);local start=GetGameTimer()
 while not HasModelLoaded(model) and GetGameTimer()-start<5000 do Wait(50) end
 if not HasModelLoaded(model) then settingUp=false;return end
 if Config.TV.SpawnProps then
  for _,s in ipairs(Config.TV.Screens) do
   if not objects[s.id] then local obj=CreateObjectNoOffset(model,s.coords.x,s.coords.y,s.coords.z,false,false,false);SetEntityHeading(obj,s.heading or 0.0);FreezeEntityPosition(obj,true);objects[s.id]=obj end
  end
 end
 SetModelAsNoLongerNeeded(model)
 local r=Config.TV.Resolution
 local obj=CreateDui(('https://cfx-nui-%s/html/tv.html?live=1'):format(GetCurrentResourceName()),r.width,r.height)
 start=GetGameTimer();while not IsDuiAvailable(obj) and GetGameTimer()-start<5000 do Wait(50) end
 if not IsDuiAvailable(obj) then DestroyDui(obj);settingUp=false;return end
 if not IsNamedRendertargetRegistered(Config.TV.RenderTarget) then RegisterNamedRendertarget(Config.TV.RenderTarget,false);rtOwned=true end
 if not IsNamedRendertargetLinked(model) then LinkNamedRendertarget(model) end
 renderId=GetNamedRendertargetRenderId(Config.TV.RenderTarget)
 if not renderId or renderId<=0 or not IsNamedRendertargetLinked(model) then
  print('[dfive_policeplates] Render target unavailable; verify model/MLO');DestroyDui(obj);settingUp=false;return
 end
 local txd=CreateRuntimeTxd('dfp_tv_'..GetCurrentResourceName())
 CreateRuntimeTextureFromDuiHandle(txd,'screen',GetDuiHandle(obj));dui=obj;settingUp=false
 -- Document-ready handshake retries via periodic state synchronization, not new DUI creation.
 Wait(250)
 if active then local d={};for k,v in pairs(active) do d[k]=v end;d.elapsed=d.elapsed+GetGameTimer()-d.localAt;SendDuiMessage(dui,json.encode({type='roll',data=d})) end
end
RegisterNetEvent('dfp:screen',function(d)
 -- Timestamp is database elapsed time, never compare different clients' GetGameTimer values.
 present(d,0)
 if near then lastSync=0 end -- immediate RTT-corrected snapshot follows
end)
CreateThread(function()
 while true do
  local pos=GetEntityCoords(PlayerPedId());near=false
  for _,s in ipairs(Config.TV.Screens) do if #(pos-s.coords)<=Config.TV.RenderDistance then near=true;break end end
  if near then
   if not dui and not settingUp then CreateThread(setup) end
   if not syncing and GetGameTimer()-lastSync>2000 then
    syncing=true;lastSync=GetGameTimer()
    CreateThread(function()
     local started=GetGameTimer();local r=DFPRpc('sync')
     if r.ok and r.data.plate then present(r.data,(GetGameTimer()-started)/2)
     elseif r.ok then active=nil;if dui then SendDuiMessage(dui,json.encode({type='idle'})) end end
     syncing=false
    end)
   end
  end
  Wait(500)
 end
end)
CreateThread(function()
 while true do
  if near and dui and renderId then
   SetTextRenderId(renderId);SetScriptGfxDrawOrder(4);SetScriptGfxDrawBehindPausemenu(true)
   DrawSprite('dfp_tv_'..GetCurrentResourceName(),'screen',.5,.5,1.0,1.0,0.0,255,255,255,255)
   SetTextRenderId(GetDefaultScriptRendertargetRenderId());SetScriptGfxDrawBehindPausemenu(false);Wait(0)
  else Wait(500) end
 end
end)
AddEventHandler('onResourceStop',function(r)
 if r~=GetCurrentResourceName() then return end
 if dui then DestroyDui(dui) end
 for _,obj in pairs(objects) do if DoesEntityExist(obj) then DeleteObject(obj) end end
 if rtOwned and IsNamedRendertargetRegistered(Config.TV.RenderTarget) then ReleaseNamedRendertarget(Config.TV.RenderTarget) end
end)
