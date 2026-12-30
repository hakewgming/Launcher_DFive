D.permissionCache = {}
function D.Has(src,permission)
 local p=D.Player(src); if not p then return false end
 if IsPlayerAceAllowed(src,Config.AdminAce) then return true end
 if p.job~=Config.Job or (Config.RequireDuty and not p.duty) then return false end
 local cached=D.permissionCache[p.id]
 if not cached or cached.expires<os.time() then
  cached={row=MySQL.single.await('SELECT blocked,permissions FROM df_dealer_employees WHERE identifier=?',{p.id}) or false,expires=os.time()+5}
  D.permissionCache[p.id]=cached
 end
 local row=cached.row
 if row then
  if row.blocked==1 then return false end
  local ok,over=pcall(json.decode,row.permissions or '{}')
  if ok and over and type(over[permission])=='boolean' then return over[permission] end
 end
 local min=Config.Permissions[permission]; return min~=nil and p.grade>=min
end
function D.Require(src,perm)
 DF.Assert(D.Has(src,perm),'Bạn không có quyền '..perm)
 DF.Assert(D.Near(src),'Bạn phải ở showroom, cùng routing bucket')
 return D.Player(src)
end
exports('HasDealerPermission',D.Has)
D.routes.employees=function(src,d)
 local p=D.Require(src,'employees')
 if d.identifier then
  DF.Assert(type(d.identifier)=='string' and #d.identifier<=100 and d.identifier~=p.id,'Identifier không hợp lệ')
  local targetSrc,target=D.Find(d.identifier)
  DF.Assert(target and target.job==Config.Job,'Nhân viên phải online và có job cardealer')
  local permissions={}
  for key,val in pairs(d.permissions or {}) do DF.Assert(Config.Permissions[key]~=nil and type(val)=='boolean','Quyền không hợp lệ'); permissions[key]=val end
  MySQL.insert.await([[INSERT INTO df_dealer_employees(identifier,name,blocked,permissions) VALUES(?,?,?,?) ON DUPLICATE KEY UPDATE name=VALUES(name),blocked=VALUES(blocked),permissions=VALUES(permissions)]],{target.id,target.name,d.blocked==true,json.encode(permissions)})
  D.permissionCache[target.id]=nil
  D.Audit(p.id,'employee_permissions',d); D.Refresh()
 end
 return MySQL.query.await('SELECT * FROM df_dealer_employees ORDER BY name')
end
