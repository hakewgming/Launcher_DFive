function C.LoadModel(model)
 local hash=joaat(model)
 DF.Assert(IsModelInCdimage(hash) and IsModelValid(hash),'Model chưa được cài trên server')
 RequestModel(hash); local deadline=GetGameTimer()+6000
 while not HasModelLoaded(hash) and GetGameTimer()<deadline do Wait(50) end
 DF.Assert(HasModelLoaded(hash),'Model timeout'); return hash
end
function C.CleanupPreview()
 if C.cam then RenderScriptCams(false,true,200,true,true); DestroyCam(C.cam,false); C.cam=nil end
 if C.preview and DoesEntityExist(C.preview) then DeleteEntity(C.preview) end
 C.preview=nil
end
function C.Rotate(delta)
 C.angle=(C.angle or 0)+math.max(-0.5,math.min(0.5,delta))
 local c=Config.Preview; local a=C.angle
 SetCamCoord(C.cam,c.x+math.cos(a)*5.3,c.y+math.sin(a)*5.3,c.z+1.5)
 PointCamAtCoord(C.cam,c.x,c.y,c.z+0.5)
end
function C.Preview(d)
 DF.Assert(type(d.model)=='string','Model không hợp lệ')
 -- Only choose models returned by server snapshot; local-only preview has no ownership.
 local r=C.Request('snapshot',{}); DF.Assert(r.ok,'Không đủ điều kiện xem trước')
 local found=false; for _,v in ipairs(r.data.vehicles) do if v.model==d.model and v.active==1 then found=true end end
 DF.Assert(found,'Model ngoài danh mục')
 C.CleanupPreview(); local hash=C.LoadModel(d.model); local c=Config.Preview
 C.preview=CreateVehicle(hash,c.x,c.y,c.z,c.w,false,false)
 DF.Assert(C.preview~=0,'Không tạo được preview')
 SetEntityInvincible(C.preview,true); FreezeEntityPosition(C.preview,true)
 SetVehicleDoorsLocked(C.preview,2); SetEntityCollision(C.preview,false,false)
 SetVehicleColours(C.preview,tonumber(d.color) or 0,tonumber(d.color) or 0)
 SetVehicleNumberPlateText(C.preview,'PREVIEW')
 C.cam=CreateCam('DEFAULT_SCRIPTED_CAMERA',true); C.angle=0.6; C.Rotate(0)
 RenderScriptCams(true,true,200,true,true); SetModelAsNoLongerNeeded(hash)
end
CreateThread(function()
 for _,v in ipairs(Config.Displays) do
  local ok,hash=pcall(C.LoadModel,v.model)
  if ok then
   local c=v.coords; local e=CreateVehicle(hash,c.x,c.y,c.z,c.w,false,false)
   if e~=0 then C.display[#C.display+1]=e; SetVehicleDoorsLocked(e,2); SetEntityInvincible(e,true); FreezeEntityPosition(e,true); SetVehicleNumberPlateText(e,'DUALFATE') end
   SetModelAsNoLongerNeeded(hash)
  end
 end
end)
