function D.Inventory()
 return MySQL.query.await([[SELECT v.*,i.quantity,i.reserved,i.incoming,i.sold,i.cost_value,
 (i.quantity-i.reserved) AS available,IF(i.quantity>0,FLOOR(i.cost_value/i.quantity),v.wholesale) AS average_cost
 FROM df_dealer_vehicles v JOIN df_dealer_inventory i ON i.model=v.model ORDER BY v.label]])
end
exports('GetVehicleStock',function(model) return MySQL.single.await('SELECT *,quantity-reserved AS available FROM df_dealer_inventory WHERE model=?',{model}) end)
exports('GetVehiclePrice',function(model) return MySQL.scalar.await('SELECT retail FROM df_dealer_vehicles WHERE model=?',{model}) end)
exports('GetDealerInventory',D.Inventory)
exports('GetDealerBalance',function() return D.Bank.balance() end)
D.routes.catalog=function(src,d)
 local p=D.Require(src,'configure'); DF.Assert(IsPlayerAceAllowed(src,Config.AdminAce),'Danh mục chỉ admin')
 return D.Lock('operations',function()
 if d.model then
  DF.Assert(type(d.model)=='string' and #d.model<=64 and d.model:match('^[%w_]+$'),'Model không hợp lệ')
  DF.Assert(type(d.label)=='string' and #d.label>0 and #d.label<=100,'Tên xe không hợp lệ')
  DF.Assert(DF.Int(d.wholesale,1,1000000000) and DF.Int(d.retail,1,2000000000) and DF.Int(d.supply,0,100000),'Giá hoặc lượng không hợp lệ')
  DF.Assert(DF.Int(d.cooldown or 30,0,86400),'Cooldown không hợp lệ')
  DF.Assert(type(d.image or '')=='string' and #(d.image or '')<=255 and not (d.image or ''):find('%.%.'),'Asset không hợp lệ')
  DF.Assert((d.image or '')=='' or (d.image:match('^assets/[%w_%-%.]+$')),'Chỉ dùng asset nội bộ')
  MySQL.insert.await([[INSERT INTO df_dealer_vehicles(model,label,brand,category,wholesale,retail,supply,cooldown,image,active,suggested) VALUES(?,?,?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE label=VALUES(label),brand=VALUES(brand),category=VALUES(category),wholesale=VALUES(wholesale),retail=VALUES(retail),supply=VALUES(supply),cooldown=VALUES(cooldown),image=VALUES(image),active=VALUES(active),suggested=VALUES(suggested)]],{d.model,d.label,tostring(d.brand or ''):sub(1,64),tostring(d.category or 'car'):sub(1,32),d.wholesale,d.retail,d.supply,d.cooldown or 30,(d.image and d.image~='') and d.image or 'assets/vehicle.svg',d.active~=false,d.retail})
  MySQL.insert.await('INSERT IGNORE INTO df_dealer_inventory(model) VALUES(?)',{d.model})
  D.Audit(p.id,'catalog_update',d); D.Refresh()
 end
 return D.Inventory()
 end)
end

D.routes.stockHistory=function(src,d)
 D.Require(src,'view')
 return MySQL.query.await([[SELECT a.txid,a.actor,a.action,a.detail,a.created_at FROM df_dealer_audit_logs a
 WHERE a.txid IN (SELECT id FROM df_dealer_import_orders WHERE model=? UNION SELECT id FROM df_dealer_sales WHERE model=?)
 AND a.action IN ('import_reserved','import_arrived','sale_completed','cancel','refund_completed','payment_rejected_release')
 ORDER BY a.id DESC LIMIT 100]],{d.model,d.model})
end
