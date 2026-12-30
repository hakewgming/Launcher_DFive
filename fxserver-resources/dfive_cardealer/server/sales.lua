local function sale(id)
 DF.Assert(type(id)=='string' and #id==36,'Mã đơn không hợp lệ')
 local s=MySQL.single.await('SELECT * FROM df_dealer_sales WHERE id=?',{id}); DF.Assert(s,'Không tìm thấy đơn'); return s
end
local function notifyBuyer(s)
 local src=D.Find(s.buyer)
 if src then TriggerClientEvent('dfive_cardealer:quote',src,{id=s.id,model=s.model,price=s.price,method=s.method,seller=s.seller_name,expires=s.expires_at}) end
end
D.routes.nearby=function(src)
 D.Require(src,'sell'); local list={}
 for _,n in ipairs(GetPlayers()) do
  n=tonumber(n)
  if n~=src and D.Near(src,n) then local p=D.Player(n); if p then list[#list+1]={source=n,name=p.name,identifier=p.id} end end
 end
 return list
end
D.routes.quote=function(src,d)
 local p=D.Require(src,'sell')
 DF.Assert(type(d.request)=='string' and #d.request>=16 and #d.request<=64,'Request ID không hợp lệ')
 DF.Assert(DF.Int(d.buyer,1,65535) and d.buyer~=src and D.Near(src,d.buyer),'Khách hàng không ở gần showroom')
 local buyer=D.Player(d.buyer); DF.Assert(buyer,'Khách không online')
 DF.Assert(d.method=='bank' or d.method=='cash' or (d.method=='business' and Config.AllowBusinessBuyer),'Phương thức thanh toán không hợp lệ')
 return D.Lock('operations',function()
  local old=MySQL.single.await('SELECT * FROM df_dealer_sales WHERE request_id=?',{d.request})
  if old then DF.Assert(old.seller==p.id,'Request thuộc nhân viên khác'); return {id=old.id} end
  local v=MySQL.single.await('SELECT * FROM df_dealer_vehicles WHERE model=? AND active=1',{d.model})
  DF.Assert(v,'Mẫu xe không hợp lệ')
  local price=d.price or v.retail
  DF.Assert(DF.Int(price,math.ceil(v.wholesale*Config.MinPriceMultiplier),math.floor(v.wholesale*Config.MaxPriceMultiplier)),'Giá ngoài chính sách showroom')
  if price~=v.retail then DF.Assert(D.Has(src,'negotiate'),'Không có quyền thương lượng') end
  local discount=(v.retail-price)/v.retail*100
  local limit=Config.MaxDiscount[p.grade] or 0
  local needs=discount>limit
  local tx=D.UUID(); local plate
  for _=1,20 do
   plate=('DF%06d'):format(math.random(0,999999))
   local exists=MySQL.scalar.await('SELECT 1 FROM df_dealer_sales WHERE plate=?',{plate})
   if not exists then
    local okReg,regExists=pcall(function() return MySQL.scalar.await('SELECT 1 FROM df_plate_registrations WHERE plate_number=?',{plate}) end)
    if okReg and regExists then exists=1 end
   end
   if not exists then
    local stub={plate=plate,buyer=buyer.id,model=d.model}
    -- Any existing garage plate (including another owner's) is a collision.
    local ok,found=pcall(D.Garage.exists,stub)
    if ok and not found then break end
   end
   plate=nil
  end
  DF.Assert(plate,'Không cấp được biển số; kiểm tra garage adapter')
  MySQL.query.await('CALL df_dealer_reserve(?,?,?,?,?,?,?,?,?,?,?,?)',{tx,d.request,d.model,price,buyer.id,buyer.name,p.id,p.name,d.method,plate,os.time()+Config.QuoteSeconds,needs})
  local s=sale(tx); if not needs then notifyBuyer(s) end
  D.Refresh(); return {id=tx,approval=needs}
 end)
end
D.routes.approveQuote=function(src,d)
 local p=D.Require(src,'approve')
 return D.Lock('operations',function()
  local s=sale(d.id); DF.Assert(s.status=='Pending' and s.seller~=p.id and s.expires_at>os.time(),'Đơn đã hết hạn hoặc người duyệt trùng người bán')
  MySQL.update.await("UPDATE df_dealer_sales SET status='Awaiting Payment',approved_by=? WHERE id=? AND status='Pending'",{p.id,s.id})
  D.Audit(p.id,'discount_approved',{price=s.price},s.id); s.status='Awaiting Payment'; notifyBuyer(s); D.Refresh(); return true
 end)
end
function D.ProcessSale(s)
 DF.Assert(s.status=='Processing','Đơn chưa ở trạng thái xử lý')
 local buyerSrc,buyer=D.Find(s.buyer); DF.Assert(buyer,'Khách hàng phải online để tiếp tục')
 local paid,chargeError=pcall(D.PlayerMoney,s.id,'charge',s.buyer,s.method,-s.price)
 if not paid then
  MySQL.query.await('CALL df_dealer_abort_unpaid(?)',{s.id}); D.Refresh(); error(chargeError,0)
 end
 local _,vehicleId=D.Effect(s.id,'ownership',function() return D.Garage.create(s) end,{buyer=s.buyer,model=s.model,plate=s.plate})
 vehicleId=vehicleId or D.Garage.exists(s)
 if type(vehicleId)=='number' then MySQL.update.await('UPDATE df_dealer_sales SET vehicle_id=? WHERE id=?',{vehicleId,s.id}) end
 if Config.Banking~='internal' then D.Bank.change(s.id,'business_credit',s.price) end
 MySQL.query.await('CALL df_dealer_complete(?,?)',{s.id,Config.Banking=='internal'})
 D.Audit(s.seller,'vehicle_registered',{buyer=s.buyer,model=s.model,plate=s.plate,price=s.price,garage=Config.DefaultGarage},s.id)
 TriggerClientEvent('dfive_cardealer:receipt',buyerSrc,{id=s.id,plate=s.plate,garage=Config.DefaultGarage})
 D.Refresh(); return {id=s.id,plate=s.plate,garage=Config.DefaultGarage}
end
D.routes.accept=function(src,d)
 local p=D.Player(src); DF.Assert(p,'Không tìm thấy người chơi')
 return D.Lock('operations',function()
  local s=sale(d.id); DF.Assert(s.buyer==p.id,'Bạn không phải người nhận báo giá')
  if s.status=='Completed' then return {id=s.id,plate=s.plate,garage=Config.DefaultGarage} end
  DF.Assert(s.status=='Awaiting Payment' and s.expires_at>os.time(),'Báo giá hết hạn hoặc đã được xử lý')
  local sellerSrc=D.Find(s.seller)
  DF.Assert(sellerSrc and D.Has(sellerSrc,'sell') and D.Near(sellerSrc,src),'Người bán không còn đủ điều kiện giao dịch')
  local n=MySQL.update.await("UPDATE df_dealer_sales SET status='Processing' WHERE id=? AND status='Awaiting Payment' AND expires_at>?",{s.id,os.time()})
  DF.Assert(n==1,'Đơn đang được xử lý'); s.status='Processing'
  return D.ProcessSale(s)
 end)
end
D.routes.cancel=function(src,d)
 local p=D.Player(src); DF.Assert(p,'Không tìm thấy người chơi')
 return D.Lock('operations',function()
  local s=sale(d.id)
  DF.Assert(s.buyer==p.id or (D.Has(src,'sell') and D.Near(src) and (s.seller==p.id or D.Has(src,'approve'))),'Không có quyền hủy')
  DF.Assert(s.status=='Pending' or s.status=='Awaiting Payment','Không thể hủy đơn đã thanh toán; sử dụng hoàn tiền')
  MySQL.query.await('CALL df_dealer_cancel(?,?)',{s.id,p.id}); D.Refresh(); return true
 end)
end
D.routes.resume=function(src,d)
 local p=D.Require(src,'approve')
 return D.Lock('operations',function()
  local s=MySQL.single.await('SELECT * FROM df_dealer_sales WHERE id=?',{d.id})
  if s then
   if s.status=='Refunding' then return D.ProcessRefund(s) end
   DF.Assert(s.status=='Processing','Đơn không cần tiếp tục'); D.Audit(p.id,'resume',{},s.id); return D.ProcessSale(s)
  end
  local fund=MySQL.single.await('SELECT * FROM df_dealer_fundings WHERE id=?',{d.id})
  if fund then
   DF.Assert(Config.Banking=='internal' and fund.status=='Processing','Phiếu nạp đã hoàn thành')
   D.PlayerMoney(fund.id,'deposit',fund.actor,'bank',-fund.amount)
   MySQL.query.await('CALL df_dealer_fund(?)',{fund.id}); D.Refresh(); return true
  end
  return D.ResumeImport(src,d.id)
 end)
end
function D.ProcessRefund(s)
 DF.Assert(s.status=='Refunding','Đơn không trong quá trình hoàn')
 DF.Assert(D.Find(s.buyer),'Khách phải online để nhận hoàn tiền')
 if Config.Banking~='internal' then D.Bank.change(s.id,'refund_debit',-s.price) end
 D.Effect(s.id,'revoke',function() return D.Garage.revoke(s) end,{buyer=s.buyer,plate=s.plate})
 D.PlayerMoney(s.id,'refund',s.buyer,s.method,s.price)
 MySQL.query.await('CALL df_dealer_refund_finish(?)',{s.id}); D.Refresh(); return true
end
D.routes.refund=function(src,d)
 local p=D.Require(src,'refund'); DF.Assert(Config.RefundsEnabled,'Hoàn tiền bị khóa: cần cài garage release hook và bật Config.RefundsEnabled')
 return D.Lock('operations',function()
  local s=sale(d.id)
  DF.Assert(s.delivered==0 and s.status=='Completed','Chỉ hoàn xe chưa được nhận')
  DF.Assert(D.Find(s.buyer),'Khách phải online để nhận hoàn tiền')
  DF.Assert(D.Garage.canRefund(s),'Xe không còn nguyên chủ hoặc không nằm trong garage')
  DF.Assert(type(d.reason)=='string' and #d.reason>=8,'Nhập lý do hoàn tiền')
  MySQL.query.await('CALL df_dealer_refund_begin(?,?)',{s.id,Config.Banking=='internal'})
  D.Audit(p.id,'refund_requested',{reason=d.reason},s.id); s.status='Refunding'
  return D.ProcessRefund(s)
 end)
end
-- Trusted server export: garages call BEFORE releasing a sold vehicle.
-- Once claimed, refunds through this resource are disabled permanently.
exports('MarkVehicleDelivered',function(plate,buyer)
 if D.locks.operations then return false end
 return D.Lock('operations',function()
  local s=MySQL.single.await('SELECT * FROM df_dealer_sales WHERE plate=?',{plate})
  if not s then return true end -- not a dealer sale
  if s.buyer~=buyer or s.status~='Completed' then return false end
  MySQL.update.await('UPDATE df_dealer_sales SET delivered=1 WHERE id=?',{s.id})
  D.Audit(buyer,'garage_claim',{},s.id); return true
 end)
end)
-- Durable idempotent sync from dfive_policeplates when an officer-issued plate is installed on a vehicle
local function syncPolicePlateChanged(payload)
 if type(payload)~='table' or type(payload.oldPlate)~='string' or type(payload.newPlate)~='string' then return true end
 local oldP=payload.oldPlate:gsub('^%s+',''):gsub('%s+$',''):upper()
 local newP=payload.newPlate:gsub('^%s+',''):gsub('%s+$',''):upper()
 if oldP=='' or newP=='' or oldP==newP then return true end
 local already=MySQL.single.await('SELECT id FROM df_dealer_sales WHERE plate=?',{newP})
 if already then return true end
 local s=MySQL.single.await('SELECT id,buyer,plate FROM df_dealer_sales WHERE plate=?',{oldP})
 if not s then return true end -- vehicle was not bought via dfive_cardealer; acknowledge cleanly
 MySQL.update.await('UPDATE df_dealer_sales SET plate=?,delivered=1 WHERE id=?',{newP,s.id})
 D.Audit(payload.owner or s.buyer,'plate_changed',{oldPlate=oldP,newPlate=newP,registrationId=payload.registrationId},s.id)
 D.Refresh()
 return true
end
exports('PlateChanged',syncPolicePlateChanged)
AddEventHandler('dfive_policeplates:server:plateChanged',function(payload)
 pcall(syncPolicePlateChanged,payload)
end)
