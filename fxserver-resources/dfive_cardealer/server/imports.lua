D.routes.import=function(src,d)
 local p=D.Require(src,'import')
 DF.Assert(type(d.model)=='string' and DF.Int(d.quantity,1,Config.MaxImport),'Số lượng không hợp lệ')
 return D.Lock('operations',function()
  local v=MySQL.single.await('SELECT * FROM df_dealer_vehicles WHERE model=? AND active=1',{d.model})
  DF.Assert(v and D.Has(src,v.permission),'Mẫu xe không được phép nhập')
  DF.Assert(v.wholesale*d.quantity<=Config.ImportLimit,'Vượt hạn mức phiếu nhập')
  local tx=D.UUID()
  local delay=Config.ImportMode=='instant' and 0 or Config.DeliverySeconds
  MySQL.query.await('CALL df_dealer_import(?,?,?,?,?,?,?)',{tx,d.model,d.quantity,p.id,tostring(d.note or ''):sub(1,255),delay,Config.Banking=='internal'})
  if Config.Banking~='internal' then D.Bank.change(tx,'import_payment',-v.wholesale*d.quantity) end
  MySQL.update.await("UPDATE df_dealer_import_orders SET status='In Transit' WHERE id=? AND status='Processing'",{tx})
  if delay==0 then MySQL.query.await('CALL df_dealer_arrive(?)',{tx}) end
  D.Audit(p.id,'import_paid',{model=d.model,quantity=d.quantity,total=v.wholesale*d.quantity},tx)
  D.Refresh(); return {id=tx}
 end)
end
function D.ResumeImport(src,tx)
 D.Require(src,'import')
 local o=MySQL.single.await('SELECT * FROM df_dealer_import_orders WHERE id=?',{tx})
 DF.Assert(o,'Không tìm thấy đơn')
 if o.status=='Processing' then
  if Config.Banking~='internal' then D.Bank.change(tx,'import_payment',-o.total) end
  MySQL.update.await("UPDATE df_dealer_import_orders SET status='In Transit' WHERE id=?",{tx})
 end
 if o.due_at<=os.time() then MySQL.query.await('CALL df_dealer_arrive(?)',{tx}) end; D.Refresh(); return true
end
