Frameworks = Frameworks or {}
Frameworks.esx = function()
 local esx=exports.es_extended:getSharedObject()
 local function account(k) return k=='cash' and 'money' or k end
 return {
  get=function(src)
   local p=esx.GetPlayerFromId(src); if not p then return end
   local j=p.getJob()
   return {raw=p,id=p.identifier,name=p.getName(),job=j.name,grade=tonumber(j.grade),duty=j.onDuty~=false,license=GetPlayerIdentifierByType(src,'license')}
  end,
  money=function(p,k) local a=p.raw.getAccount(account(k)); return a and a.money or 0 end,
  debit=function(p,k,n,r)
   local a=p.raw.getAccount(account(k)); if not a or a.money<n then return false end
   p.raw.removeAccountMoney(account(k),n,r); return true
  end,
  credit=function(p,k,n,r) p.raw.addAccountMoney(account(k),n,r); return true end,
 }
end
