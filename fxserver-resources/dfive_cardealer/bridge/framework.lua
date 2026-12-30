D = { routes={}, ready=false, sessions={}, locks={}, tests={}, testCooldown={} }
function D.UUID() return MySQL.scalar.await('SELECT UUID()') end
function D.InitFramework()
 local f=Config.Framework
 if f=='auto' then
  if GetResourceState('qbx_core')=='started' then f='qbx'
  elseif GetResourceState('qb-core')=='started' then f='qb'
  elseif GetResourceState('es_extended')=='started' then f='esx' end
 end
 DF.Assert(Frameworks[f], 'Không tìm thấy framework; kiểm tra Config.Framework')
 D.framework=f; D.fw=Frameworks[f]()
 D.garage=Config.Garage=='auto' and f or Config.Garage
end
function D.Player(src) return D.fw and D.fw.get(tonumber(src)) end
function D.Find(id)
 for _,src in ipairs(GetPlayers()) do local p=D.Player(src); if p and p.id==id then return tonumber(src),p end end
end
function D.Lock(key,fn)
 DF.Assert(not D.locks[key], 'Giao dịch đang xử lý, vui lòng chờ')
 D.locks[key]=true
 local result=table.pack(xpcall(fn,debug.traceback))
 D.locks[key]=nil
 if not result[1] then error(result[2],0) end
 return table.unpack(result,2,result.n)
end
function D.Near(src,other)
 local ped=GetPlayerPed(src); if ped==0 then return false end
 if GetPlayerRoutingBucket(src)~=0 then return false end
 local c=GetEntityCoords(ped)
 if #(c-Config.Showroom)>Config.OpenDistance then return false end
 if other then
  local op=GetPlayerPed(other)
  return op~=0 and GetPlayerRoutingBucket(other)==0 and #(c-GetEntityCoords(op))<=Config.BuyerDistance
 end
 return true
end
function D.Call(name,src,data)
 DF.Assert(D.ready,'Hệ thống chưa sẵn sàng')
 DF.Assert(D.routes[name],'Chức năng không hợp lệ')
 return D.routes[name](src,data or {})
end
function D.Refresh()
 for src in pairs(D.sessions) do
  if D.Player(src) then TriggerClientEvent('dfive_cardealer:dirty',src) else D.sessions[src]=nil end
 end
end

-- Wait for framework's own save; never edits money columns behind framework memory.
function D.PersistPlayer(p,kind)
 if D.framework=='esx' then
  local finished=promise.new()
  exports.es_extended:getSharedObject().SavePlayer(p.raw,function() finished:resolve(true) end)
  SetTimeout(8000,function() finished:reject('ESX SavePlayer timeout') end)
  Citizen.Await(finished)
 else
  local expected=D.fw.money(p,kind)
  p.raw.Functions.Save()
  local deadline=GetGameTimer()+8000
  repeat
   local saved=MySQL.scalar.await('SELECT JSON_UNQUOTE(JSON_EXTRACT(money,?)) FROM players WHERE citizenid=?',{'$.'..kind,p.id})
   if tonumber(saved)==expected then return end
   Wait(100)
  until GetGameTimer()>deadline
  error('Player save chưa xác nhận: cần đối soát ngân hàng',0)
 end
end
