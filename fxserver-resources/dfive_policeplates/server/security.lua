Security={cooldowns={},locks={}}
function Security.rate(src,key,seconds)
 local k=tostring(src)..':'..key;local now=GetGameTimer()
 if (Security.cooldowns[k] or 0)>now then return false end
 Security.cooldowns[k]=now+seconds*1000;return true
end
function Security.distance(a,b,limit)
 if not a or not b or GetPlayerRoutingBucket(a)~=GetPlayerRoutingBucket(b) then return false end
 local pa,pb=GetPlayerPed(a),GetPlayerPed(b)
 return pa~=0 and pb~=0 and #(GetEntityCoords(pa)-GetEntityCoords(pb))<=limit
end
function Security.with(keys,fn)
 for _,k in ipairs(keys) do assert(not Security.locks[k],T('busy')) end
 for _,k in ipairs(keys) do Security.locks[k]=true end
 local ok,result=xpcall(fn,debug.traceback)
 for _,k in ipairs(keys) do Security.locks[k]=nil end
 if not ok then error(result) end
 return result
end
function Security.text(x,max) return type(x)=='string' and #x>0 and #x<=max end
function Security.ident(x) assert(type(x)=='string' and x:match('^[%a_][%w_]*$'),'Invalid SQL identifier');return '`'..x..'`' end
AddEventHandler('playerDropped',function()
 local prefix=tostring(source)..':'
 for k in pairs(Security.cooldowns) do if k:sub(1,#prefix)==prefix then Security.cooldowns[k]=nil end end
end)
