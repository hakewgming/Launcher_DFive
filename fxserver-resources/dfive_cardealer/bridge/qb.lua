Frameworks = Frameworks or {}
Frameworks.qb = function()
 local core = exports['qb-core']:GetCoreObject()
 return {
  get = function(src)
   local p=core.Functions.GetPlayer(src); if not p then return end
   local d=p.PlayerData
   return { raw=p, id=d.citizenid, name=((d.charinfo.firstname or '')..' '..(d.charinfo.lastname or '')), job=d.job.name, grade=d.job.grade.level, duty=d.job.onduty, license=d.license }
  end,
  money = function(p,kind) return p.raw.Functions.GetMoney(kind) end,
  debit = function(p,kind,n,reason) return p.raw.Functions.RemoveMoney(kind,n,reason)==true end,
  credit = function(p,kind,n,reason) return p.raw.Functions.AddMoney(kind,n,reason)==true end,
 }
end
