Bridge={adapters={}}
function Bridge.init()
 local kind=Config.Framework
 if kind=='auto' then
  if GetResourceState('qbx_core')=='started' then kind='qbx'
  elseif GetResourceState('qb-core')=='started' then kind='qbcore'
  elseif GetResourceState('es_extended')=='started' then kind='esx' end
 end
 assert(Bridge.adapters[kind],'Không tìm thấy framework QB/QBX/ESX')
 Bridge.kind=kind; Bridge.adapter=Bridge.adapters[kind];Bridge.adapter.init()
end
function Bridge.player(src) return Bridge.adapter and Bridge.adapter.player(src) end
function Bridge.identity(src)
 local p=Bridge.player(src);if not p then return end
 return Bridge.adapter.identity(p)
end
function Bridge.job(src)
 local p=Bridge.player(src);if not p then return end
 return Bridge.adapter.job(p)
end
function Bridge.findOnline(cid)
 for _,s in ipairs(GetPlayers()) do local src=tonumber(s);if Bridge.identity(src)==cid then return src end end
end
function Bridge.search(src,term)
 assert(type(term)=='string' and #term>=2 and #term<=80,'Nhập ít nhất 2 ký tự')
 local rows=Bridge.adapter.search(term)
 for _,r in ipairs(rows) do
  r.source=Bridge.findOnline(r.identifier);r.online=r.source~=nil
  if r.source then
   local p=GetPlayerPed(src);local t=GetPlayerPed(r.source)
   if p~=0 and t~=0 and GetPlayerRoutingBucket(src)==GetPlayerRoutingBucket(r.source) then r.distance=math.floor(#(GetEntityCoords(p)-GetEntityCoords(t))*10)/10 end
  end
  r.registrations=DB.single('SELECT COUNT(*) AS total FROM df_plate_registrations WHERE owner_identifier=?',{r.identifier}).total
 end
 return rows
end
