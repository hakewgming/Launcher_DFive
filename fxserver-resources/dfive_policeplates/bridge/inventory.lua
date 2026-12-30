Inventory={}
function Inventory.kind()
 if Config.Inventory~='auto' then return Config.Inventory end
 if GetResourceState('ox_inventory')=='started' then return 'ox' end
 if GetResourceState('qb-inventory')=='started' then return 'qb' end
 return 'unsupported'
end
function Inventory.slots(src)
 local k=Inventory.kind()
 if k=='ox' then return exports.ox_inventory:Search(src,'slots',Config.Item) or {} end
 if k=='qb' then return exports['qb-inventory']:GetItemsByName(src,Config.Item) or {} end
 if k=='custom' then return exports[Config.InventoryCustomResource]:PlateSlots(src) end
 error('Inventory metadata không được hỗ trợ')
end
function Inventory.has(src,id,token)
 for _,v in pairs(Inventory.slots(src)) do
  local m=v.metadata or v.info or {}
  if v.name==Config.Item and m.plateId==id and (not token or m.deliveryToken==token) then return v.slot,m end
 end
end
function Inventory.add(src,meta)
 local k=Inventory.kind()
 if k=='ox' then return exports.ox_inventory:AddItem(src,Config.Item,1,meta) end
 if k=='qb' then return exports['qb-inventory']:AddItem(src,Config.Item,1,false,meta,'dfive_policeplates') end
 if k=='custom' then return exports[Config.InventoryCustomResource]:AddPlate(src,meta) end
 return false
end
function Inventory.remove(src,slot,meta)
 local k=Inventory.kind()
 if k=='ox' then return exports.ox_inventory:RemoveItem(src,Config.Item,1,meta,slot) end
 if k=='qb' then return exports['qb-inventory']:RemoveItem(src,Config.Item,1,slot,'dfive_policeplates') end
 if k=='custom' then return exports[Config.InventoryCustomResource]:RemovePlate(src,slot,meta) end
 return false
end
