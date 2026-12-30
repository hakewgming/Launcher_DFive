Generator={}
function Generator.next()
 local chars='ABCDEFGHIJKLMNOPQRSTUVWXYZ'
 for _=1,Config.MaxGenerateAttempts do
  local a,b=math.random(26),math.random(26);local prefix=chars:sub(a,a)..chars:sub(b,b)
  local p=prefix..'-'..('%05d'):format(math.random(0,99999));local blocked=false
  for _,v in ipairs(Config.ReservedPrefixes) do if v==prefix then blocked=true end end
  for _,v in ipairs(Config.ReservedPlates) do if v==p then blocked=true end end
  if not blocked then return p end
 end
 error('Không thể sinh biển số với cấu hình giới hạn hiện tại')
end
