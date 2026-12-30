Bridge.adapters.qbx={
 init=function() end,
 player=function(src) return exports.qbx_core:GetPlayer(src) end,
 identity=function(p) return Bridge.adapters.qbcore.identity(p) end,
 job=function(p) return Bridge.adapters.qbcore.job(p) end,
 search=function(term) return Bridge.adapters.qbcore.search(term) end,
 usable=function(fn) exports.qbx_core:CreateUseableItem(Config.Item,fn) end
}
