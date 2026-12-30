Frameworks = Frameworks or {}
Frameworks.qbx = function()
 return {
  get=function(src)
   local p=exports.qbx_core:GetPlayer(src); if not p then return end
   local d=p.PlayerData
   return { raw=p,id=d.citizenid,name=(d.charinfo.firstname..' '..d.charinfo.lastname),job=d.job.name,grade=d.job.grade.level,duty=d.job.onduty,license=d.license }
  end,
  money=function(p,k) return p.raw.Functions.GetMoney(k) end,
  debit=function(p,k,n,r) return p.raw.Functions.RemoveMoney(k,n,r)==true end,
  credit=function(p,k,n,r) return p.raw.Functions.AddMoney(k,n,r)==true end,
 }
end
