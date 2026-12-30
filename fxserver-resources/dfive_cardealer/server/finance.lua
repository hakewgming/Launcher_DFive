D.routes.finance=function(src,d)
 D.Require(src,'finance')
 local days=tonumber(d.days) or 30; DF.Assert(DF.Int(days,1,366),'Khoảng ngày không hợp lệ')
 local from=tonumber(d.from) or (os.time()-days*86400); local untilAt=tonumber(d.to) or os.time()
 DF.Assert(DF.Int(from,0,4102444800) and DF.Int(untilAt,from,4102444800) and untilAt-from<=366*86400,'Khoảng báo cáo tối đa 366 ngày')
 local params={from,untilAt}
 local where=" status='Completed' AND completed_at BETWEEN FROM_UNIXTIME(?) AND FROM_UNIXTIME(?) "
 return {
  balance=D.Bank.balance(),
  totals=MySQL.single.await('SELECT COALESCE(SUM(price),0) revenue,COALESCE(SUM(cost),0) cogs,COALESCE(SUM(price-cost),0) profit,COUNT(*) count FROM df_dealer_sales WHERE '..where,params),
  daily=MySQL.query.await("SELECT DATE(completed_at) day,SUM(price) revenue,SUM(price-cost) profit,COUNT(*) count FROM df_dealer_sales WHERE "..where..' GROUP BY DATE(completed_at) ORDER BY day',params),
  top=MySQL.query.await('SELECT model,COUNT(*) count,SUM(price) revenue FROM df_dealer_sales WHERE '..where..' GROUP BY model ORDER BY count DESC LIMIT 10',params),
  employees=MySQL.query.await('SELECT seller_name,COUNT(*) count,SUM(price) revenue FROM df_dealer_sales WHERE '..where..' GROUP BY seller,seller_name ORDER BY count DESC LIMIT 10',params),
  inventory=MySQL.scalar.await('SELECT COALESCE(SUM(cost_value),0) FROM df_dealer_inventory'),
  periods=MySQL.single.await([[SELECT COALESCE(SUM(IF(completed_at>=CURDATE(),price,0)),0) today,COALESCE(SUM(IF(completed_at>=DATE_SUB(NOW(),INTERVAL 7 DAY),price,0)),0) week,COALESCE(SUM(IF(completed_at>=DATE_FORMAT(NOW(),'%Y-%m-01'),price,0)),0) month FROM df_dealer_sales WHERE status='Completed']])
 }
end
D.routes.deposit=function(src,d)
 local p=D.Require(src,'finance'); DF.Assert(Config.Banking=='internal','Nạp qua hệ thống banking đang cấu hình')
 DF.Assert(DF.Int(d.amount,1,1000000000),'Số tiền không hợp lệ')
 return D.Lock('operations',function()
  local tx=D.UUID()
  MySQL.insert.await('INSERT INTO df_dealer_fundings(id,actor,amount) VALUES(?,?,?)',{tx,p.id,d.amount})
  D.PlayerMoney(tx,'deposit',p.id,'bank',-d.amount)
  MySQL.query.await('CALL df_dealer_fund(?)',{tx}); D.Refresh(); return {id=tx}
 end)
end
D.routes.export=function(src,d)
 D.Require(src,'finance')
 local rows=MySQL.query.await('SELECT id,model,price,cost,buyer_name,seller_name,status,method,created_at,completed_at FROM df_dealer_sales ORDER BY created_at DESC LIMIT 5000')
 local lines={'Order ID,Model,Price,Cost,Buyer,Seller,Status,Method,Created,Completed'}
 for _,r in ipairs(rows) do
  local cells={}
  for _,key in ipairs({'id','model','price','cost','buyer_name','seller_name','status','method','created_at','completed_at'}) do
   local v=tostring(r[key] or ''):gsub('"','""')
   if v:match('^[=+@%-]') then v="'"..v end -- CSV formula injection
   cells[#cells+1]='"'..v..'"'
  end
  lines[#lines+1]=table.concat(cells,',')
 end
 return table.concat(lines,'\r\n')
end
