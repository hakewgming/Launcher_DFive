Deliveries={}
function Deliveries.meta(reg,d)
 return {plate=reg.plate_number,plateId=reg.id,deliveryToken=d.delivery_id,ownerCitizenId=reg.owner_identifier,ownerName=reg.owner_name_snapshot,issuedBy=reg.issued_by_identifier,issuedByName=reg.issued_by_name_snapshot,issuedAt=reg.issued_iso,status='unassigned',statusLabel='Chưa gắn',description='BIỂN SỐ ĐỊNH DANH · '..reg.plate_number..' · '..reg.owner_name_snapshot}
end
function Deliveries.attempt(reg)
 return Security.with({'delivery:'..reg.id},function()
  local src=Bridge.findOnline(reg.owner_identifier);if not src or reg.status~='unassigned' then return false end
  if DB.single('SELECT session_id FROM df_plate_sessions WHERE registration_id=? AND completed_at>NOW(3) LIMIT 1',{reg.id}) then return false end
  local d=DB.single('SELECT * FROM df_plate_deliveries WHERE registration_id=?',{reg.id});if not d then return false end
  if d.status=='delivered' then return true end
  local slot=Inventory.has(src,reg.id,d.delivery_id)
  if slot then
   DB.update("UPDATE df_plate_deliveries SET status='delivered',delivered_at=NOW() WHERE delivery_id=?",{d.delivery_id});return true
  end
  -- No safe universal way to prove absence across stashes/offline inventory after a crash.
  if d.status~='pending_delivery' then return false end
  if DB.update("UPDATE df_plate_deliveries SET status='processing',attempts=attempts+1 WHERE delivery_id=? AND status='pending_delivery'",{d.delivery_id})~=1 then return false end
  if Bridge.identity(src)~=reg.owner_identifier then return false end
  local ok,result=pcall(Inventory.add,src,Deliveries.meta(reg,d))
  if ok and result==true then
   DB.update("UPDATE df_plate_deliveries SET status='delivered',delivered_at=NOW() WHERE delivery_id=? AND status='processing'",{d.delivery_id})
   return true
  end
  -- Explicit false is a known failure; exception is uncertain and never auto-reissued.
  if ok and result==false then DB.update("UPDATE df_plate_deliveries SET status='pending_delivery' WHERE delivery_id=? AND status='processing'",{d.delivery_id}) end
  return false
 end)
end
function Deliveries.claim(src)
 local cid=Bridge.identity(src);assert(cid,'Chưa tải nhân vật')
 local rows=DB.query([[SELECT r.*,DATE_FORMAT(r.issued_at,'%Y-%m-%dT%H:%i:%sZ') issued_iso FROM df_plate_registrations r JOIN df_plate_deliveries d ON r.id=d.registration_id WHERE r.owner_identifier=? AND r.status='unassigned' AND d.status IN ('pending_delivery','processing','reconcile') LIMIT 10]],{cid})
 local n=0;for _,r in ipairs(rows) do if Deliveries.attempt(r) then n=n+1 end end
 if Config.ConsumeItem then
  for _,item in pairs(Inventory.slots(src)) do
   local m=item.metadata or item.info or {}
   if DFP.validId(m.plateId) then
    local r=DB.single("SELECT d.delivery_id FROM df_plate_registrations r JOIN df_plate_deliveries d ON r.id=d.registration_id WHERE r.id=? AND r.owner_identifier=? AND r.status='installed'",{m.plateId,cid})
    if r and r.delivery_id==m.deliveryToken and Inventory.remove(src,item.slot,m) then DB.update('UPDATE df_plate_integrations SET item_cleanup=0 WHERE registration_id=?',{m.plateId}) end
   end
  end
 end
 return {message='Đã đối soát '..n..' hồ sơ. Trạng thái chưa rõ cần Admin kiểm tra.'}
end
function Deliveries.reconcile(src,id,action,reason)
 assert(Permissions.admin(src),T('denied'));assert(DFP.validId(id) and (action=='pending_delivery' or action=='delivered') and Security.text(reason,255) and #reason>=5,'Thiếu lý do đối soát')
 return Security.with({'delivery:'..id},function()
  local q={};DB.step(q,"UPDATE df_plate_deliveries SET status=?,delivered_at=IF(?='delivered',NOW(),NULL) WHERE registration_id=? AND status IN ('processing','reconcile')",{action,action,id})
  History.step(q,id,Bridge.identity(src),nil,'delivery_reconciled',nil,action,reason)
  assert(DB.transaction(q),'Không lưu được đối soát');return {message='Đã lưu quyết định đối soát'}
 end)
end
function Deliveries.use(src,item)
 local meta=item and (item.metadata or item.info)
 if meta and DFP.validId(meta.plateId) then TriggerClientEvent('dfp:beginInstall',src,meta.plateId);return end
 local options={}
 for _,v in pairs(Inventory.slots(src)) do local m=v.metadata or v.info or {};if DFP.validId(m.plateId) then options[#options+1]={id=m.plateId,plate=m.plate} end end
 TriggerClientEvent('dfp:installSelect',src,options)
end
