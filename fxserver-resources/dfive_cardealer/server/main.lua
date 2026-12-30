local rate,active = {},{}
D.routes.snapshot=function(src)
 local p=D.Require(src,'view'); D.sessions[src]=true
 local permissions={}
 for key in pairs(Config.Permissions) do permissions[key]=D.Has(src,key) end
 return {vehicles=D.Inventory(),employee={id=p.id,name=p.name,grade=p.grade,job=p.job},permissions=permissions,
  balance=D.Bank.balance(),today=MySQL.scalar.await("SELECT COALESCE(SUM(price),0) FROM df_dealer_sales WHERE status='Completed' AND completed_at>=CURDATE()"),
  banking=Config.Banking,garage=Config.DefaultGarage,framework=D.framework,version=DF.Version,refundsEnabled=Config.RefundsEnabled,allowBusinessBuyer=Config.AllowBusinessBuyer,lowStock=Config.LowStock,
  priceHistory=MySQL.query.await('SELECT * FROM df_dealer_price_history ORDER BY created_at DESC LIMIT 100')}
end
D.routes.orders=function(src,d)
 D.Require(src,'view')
 local page=tonumber(d.page) or 1; DF.Assert(DF.Int(page,1,10000),'Trang không hợp lệ')
 local q=tostring(d.search or ''):sub(1,100)
 local status=tostring(d.status or ''):sub(1,32)
 local from=tonumber(d.from) or 0; local to=tonumber(d.to) or 4102444800
 DF.Assert(DF.Int(from,0,4102444800) and DF.Int(to,from,4102444800),'Khoảng thời gian không hợp lệ')
 local where="WHERE (buyer_name LIKE ? OR id LIKE ?) AND (?='' OR status=?) AND created_at BETWEEN FROM_UNIXTIME(?) AND FROM_UNIXTIME(?)"
 local p={'%'..q..'%','%'..q..'%',status,status,from,to}
 local count=MySQL.scalar.await('SELECT COUNT(*) FROM df_dealer_sales '..where,p)
 p[#p+1]=(page-1)*20
 return {total=count,rows=MySQL.query.await('SELECT * FROM df_dealer_sales '..where..' ORDER BY created_at DESC LIMIT 20 OFFSET ?',p),
 imports=MySQL.query.await('SELECT * FROM df_dealer_import_orders ORDER BY created_at DESC LIMIT 100'),
 fundings=D.Has(src,'finance') and MySQL.query.await('SELECT * FROM df_dealer_fundings ORDER BY created_at DESC LIMIT 50') or {}}
end
RegisterNetEvent('dfive_cardealer:request',function(id,name,data)
 local src=source
 if not DF.Int(id,1,2147483647) or type(name)~='string' or #name>32 or type(data)~='table' then return end
 local now=GetGameTimer(); local r=rate[src] or {start=now,n=0}
 if now-r.start>10000 then r={start=now,n=0} end
 r.n=r.n+1; rate[src]=r
 if r.n>25 or active[src] then TriggerClientEvent('dfive_cardealer:response',src,id,{ok=false,error='Gửi yêu cầu quá nhanh'}); return end
 if #json.encode(data)>8192 then return end
 active[src]=true
 local who=D.Player(src); local identifier=who and who.id
 local ok,result=xpcall(function() return D.Call(name,src,data) end,debug.traceback)
 active[src]=nil
 local current=D.Player(src)
 if not current or current.id~=identifier then return end -- source ID reuse guard
 if not ok then print(('[dfive_cardealer] %s source=%s: %s'):format(name,src,tostring(result))) end
 local msg=ok and nil or tostring(result):match('^[^\n]+')
 TriggerClientEvent('dfive_cardealer:response',src,id,{ok=ok,data=ok and result or nil,error=msg})
end)
AddEventHandler('playerDropped',function()
 local src=source; D.sessions[src]=nil; rate[src]=nil; active[src]=nil
 if D.EndTest then D.EndTest(src) end
end)
MySQL.ready(function()
 local ok,err=xpcall(function()
  D.InitFramework(); D.Garage.check(); D.Bank.balance()
  local procedures=MySQL.scalar.await([[SELECT COUNT(*) FROM information_schema.ROUTINES WHERE ROUTINE_SCHEMA=DATABASE() AND ROUTINE_NAME IN ('df_dealer_import','df_dealer_arrive','df_dealer_reserve','df_dealer_cancel','df_dealer_complete','df_dealer_fund','df_dealer_refund_begin','df_dealer_refund_finish','df_dealer_abort_unpaid')]])
  DF.Assert(tonumber(procedures)==9,'SQL migration chưa cài đủ stored procedures')
  for idx,v in ipairs(DealerCatalog) do
   MySQL.insert.await([[INSERT IGNORE INTO df_dealer_vehicles(model,label,brand,category,wholesale,retail,supply,cooldown,permission,image,suggested) VALUES(?,?,?,?,?,?,?,?,?,?,?)]],{v.model,v.label,v.brand,v.category,v.wholesale,v.retail,v.supply,v.cooldown,v.permission,'assets/car-'..(idx-1)..'.webp',v.retail})
   MySQL.insert.await('INSERT IGNORE INTO df_dealer_inventory(model) VALUES(?)',{v.model})
  end
  MySQL.insert.await("INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) SELECT txid,'system','restart_uncertain',step FROM df_dealer_transactions WHERE state='prepared'")
  MySQL.update.await("UPDATE df_dealer_transactions SET state='uncertain' WHERE state='prepared'")
  D.ready=true
  print('[dfive_cardealer] Ready: '..D.framework..' / garage '..D.garage..' / bank '..Config.Banking)
 end,debug.traceback)
 if not ok then print('^1[dfive_cardealer] STARTUP FAILED (trading disabled): '..tostring(err)..'^0') end
end)
CreateThread(function()
 while true do
  Wait(10000)
  if D.ready and not D.locks.operations then
   local ok,err=pcall(function() D.Lock('operations',function()
    local expired=MySQL.query.await("SELECT id FROM df_dealer_sales WHERE status IN ('Pending','Awaiting Payment') AND expires_at<=?",{os.time()})
    for _,s in ipairs(expired) do MySQL.query.await('CALL df_dealer_cancel(?,?)',{s.id,'system:expiry'}) end
    local due=MySQL.query.await("SELECT id FROM df_dealer_import_orders WHERE status='In Transit' AND due_at<=?",{os.time()})
    for _,o in ipairs(due) do MySQL.query.await('CALL df_dealer_arrive(?)',{o.id}) end
    if #expired>0 or #due>0 then D.Refresh() end
   end) end)
   if not ok then print('[dfive_cardealer] Worker: '..tostring(err)) end
  end
 end
end)
function D.EndTest(src)
 local t=D.tests[src]; if not t then return end
 D.tests[src]=nil
 if DoesEntityExist(t.entity) then DeleteEntity(t.entity) end
 if GetPlayerName(src) then
  SetPlayerRoutingBucket(src,t.bucket)
  local ped=GetPlayerPed(src); if ped~=0 then SetEntityCoords(ped,t.coords.x,t.coords.y,t.coords.z,false,false,false,false) end
  TriggerClientEvent('dfive_cardealer:endTest',src)
 end
end
D.routes.testDrive=function(src,d)
 D.Require(src,'view')
 DF.Assert(Config.TestDrive.enabled and not D.tests[src],'Không thể lái thử lúc này')
 DF.Assert((D.testCooldown[src] or 0)<os.time(),'Chưa hết thời gian chờ lái thử')
 local v=MySQL.single.await('SELECT model FROM df_dealer_vehicles WHERE model=? AND active=1',{d.model}); DF.Assert(v,'Mẫu xe không hợp lệ')
 local c=Config.TestDrive.coords
 local entity=CreateVehicleServerSetter(joaat(v.model),'automobile',c.x,c.y,c.z,c.w)
 DF.Assert(entity and entity~=0,'Không tạo được xe, kiểm tra model')
 local bucket=60000+src; SetRoutingBucketPopulationEnabled(bucket,false)
 D.tests[src]={entity=entity,bucket=GetPlayerRoutingBucket(src),coords=GetEntityCoords(GetPlayerPed(src))}
 SetEntityRoutingBucket(entity,bucket); SetPlayerRoutingBucket(src,bucket)
 SetEntityCoords(GetPlayerPed(src),c.x,c.y,c.z,false,false,false,false)
 D.testCooldown[src]=os.time()+Config.TestDrive.cooldown
 SetTimeout(Config.TestDrive.seconds*1000,function() if D.tests[src] and D.tests[src].entity==entity then D.EndTest(src) end end)
 return {net=NetworkGetNetworkIdFromEntity(entity),seconds=Config.TestDrive.seconds}
end
D.routes.endTest=function(src) D.EndTest(src); return true end
RegisterCommand('dealerresolve',function(src,args)
 if src==0 then print('Use in-game admin UI: Cấu hình > Đối soát, with evidence.') return end
 TriggerClientEvent('dfive_cardealer:open',src)
end,true)
AddEventHandler('onResourceStop',function(res)
 if res~=GetCurrentResourceName() then return end
 for src in pairs(D.tests) do D.EndTest(src) end
end)
