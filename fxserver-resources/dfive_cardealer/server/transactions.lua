-- Durable write-ahead journal around NON-atomic external APIs.
-- prepared/uncertain is never repeated automatically: an admin must inspect external records.
function D.Effect(tx,step,fn,detail)
 local row=MySQL.single.await('SELECT * FROM df_dealer_transactions WHERE txid=? AND step=?',{tx,step})
 if row and row.state=='applied' then return true end
 DF.Assert(not row or row.state=='failed','Bước '..step..' cần đối soát (không được thu/cấp lại)')
 MySQL.insert.await([[INSERT INTO df_dealer_transactions(txid,step,state,detail) VALUES(?,?,'prepared',?) ON DUPLICATE KEY UPDATE state='prepared',detail=VALUES(detail)]],{tx,step,json.encode(detail or {})})
 local ok,result,value=xpcall(fn,debug.traceback)
 if not ok then
  MySQL.update.await("UPDATE df_dealer_transactions SET state='uncertain' WHERE txid=? AND step=?",{tx,step})
  D.Audit('system','effect_uncertain',{step=step,error=tostring(result)},tx)
  D.Refresh()
  error('Giao dịch bị khóa để đối soát: '..step,0)
 end
 local state=result==true and 'applied' or 'failed'
 MySQL.update.await('UPDATE df_dealer_transactions SET state=?,detail=? WHERE txid=? AND step=?',{state,json.encode({input=detail,result=value}),tx,step})
 D.Audit('system','effect_'..state,{step=step,detail=detail},tx)
 DF.Assert(result==true,'Bước '..step..' bị từ chối; đơn được giữ để xử lý lại an toàn')
 return true,value
end
D.routes.reconcile=function(src,d)
 DF.Assert(IsPlayerAceAllowed(src,Config.AdminAce),'Chỉ admin ACE được đối soát')
 local p=D.Require(src,'configure')
 DF.Assert(type(d.tx)=='string' and type(d.step)=='string' and type(d.evidence)=='string' and #d.evidence>=12,'Phải có transaction, step và bằng chứng đối soát')
 DF.Assert(d.state=='applied' or d.state=='failed','State chỉ applied hoặc failed')
 return D.Lock('operations',function()
  local n=MySQL.update.await("UPDATE df_dealer_transactions SET state=? WHERE txid=? AND step=? AND state IN ('prepared','uncertain')",{d.state,d.tx,d.step})
  DF.Assert(n==1,'Bước không có trạng thái mơ hồ')
  D.Audit(p.id,'manual_reconciliation',d,d.tx); return true
 end)
end
D.routes.journal=function(src)
 D.Require(src,'finance')
 return MySQL.query.await("SELECT * FROM df_dealer_transactions WHERE state IN ('prepared','uncertain','failed') ORDER BY id DESC LIMIT 100")
end
