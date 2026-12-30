D.Bank = {}
local function rawBalance()
 if Config.Banking=='internal' then return tonumber(MySQL.scalar.await('SELECT balance FROM df_dealer_accounts WHERE id=1')) end
 if Config.Banking=='qb-banking' then
  DF.Assert(exports['qb-banking']:GetAccount(Config.Society),'Tài khoản doanh nghiệp qb-banking chưa tồn tại')
  return exports['qb-banking']:GetAccountBalance(Config.Society)
 end
 if Config.Banking=='Renewed-Banking' then return exports['Renewed-Banking']:getAccountMoney(Config.Society) end
 if Config.Banking=='esx_society' then
  local p=promise.new()
  TriggerEvent('esx_addonaccount:getSharedAccount',Config.ESXSociety,function(a) p:resolve(a and a.money or false) end)
  SetTimeout(3000,function() p:resolve(false) end)
  local n=Citizen.Await(p); DF.Assert(n~=false,'Society account không khả dụng'); return n
 end
 return exports[Config.ExternalResource]:DealerBalance(Config.Society)
end
function D.Bank.balance()
 local n=rawBalance()
 DF.Assert(type(n)=='number' and n==n and n>=0,'Bank adapter không trả số dư hợp lệ')
 return n
end
function D.Bank.change(tx,step,amount)
 DF.Assert(Config.Banking~='internal','Internal wallet chỉ thay đổi qua SQL transaction')
 return D.Effect(tx,step,function()
  local add=amount>0; local n=math.abs(amount)
  if Config.Banking=='qb-banking' then
   if add then return exports['qb-banking']:AddMoney(Config.Society,n,tx)==true end
   return exports['qb-banking']:RemoveMoney(Config.Society,n,tx)==true
  elseif Config.Banking=='Renewed-Banking' then
   if add then return exports['Renewed-Banking']:addAccountMoney(Config.Society,n)==true end
   return exports['Renewed-Banking']:removeAccountMoney(Config.Society,n)==true
  elseif Config.Banking=='esx_society' then
   local p=promise.new()
   TriggerEvent('esx_addonaccount:getSharedAccount',Config.ESXSociety,function(a)
    if not a or (not add and a.money<n) then p:resolve(false); return end
    if add then a.addMoney(n) else a.removeMoney(n) end; p:resolve(true)
   end)
   SetTimeout(3000,function() p:reject('Society timeout: cần đối soát') end)
   return Citizen.Await(p)
  end
  return exports[Config.ExternalResource]:DealerTransfer(tx..':'..step,Config.Society,amount)==true
 end,{amount=amount,account=Config.Society})
end
function D.PlayerMoney(tx,step,id,kind,amount)
 return D.Effect(tx,step,function()
  local src,p=D.Find(id); DF.Assert(p,'Người thanh toán phải online để tiếp tục')
  return D.Lock('player:'..id,function()
   if kind=='business' then
    DF.Assert(Config.AllowBusinessBuyer,'Thanh toán doanh nghiệp bị tắt')
    return exports[Config.ExternalResource]:BuyerTransfer(tx..':'..step,src,amount)==true
   end
   DF.Assert(kind=='cash' or kind=='bank','Phương thức không hợp lệ')
   local ok
   if amount<0 then ok=D.fw.debit(p,kind,-amount,'dfive_cardealer:'..tx) else ok=D.fw.credit(p,kind,amount,'dfive_cardealer:'..tx) end
   if not ok then return false end
   D.PersistPlayer(p,kind)
   return true
  end)
 end,{identifier=id,method=kind,amount=amount})
end
