local esx
Bridge.adapters.esx={
 init=function() esx=exports.es_extended:getSharedObject() end,
 player=function(src) return esx.GetPlayerFromId(src) end,
 identity=function(p) return p.identifier,p.getName() end,
 job=function(p) local j=p.getJob();return j.name,tonumber(j.grade) or 0,p.get(Config.ESXDutyKey)==true,j.grade_name=='boss' end,
 search=function(term) local q='%'..term..'%';return DB.query("SELECT identifier,CONCAT(COALESCE(firstname,''),' ',COALESCE(lastname,'')) name FROM users WHERE identifier LIKE ? OR CONCAT(firstname,' ',lastname) LIKE ? LIMIT ?",{q,q,Config.SearchLimit}) end,
 usable=function(fn) esx.RegisterUsableItem(Config.Item,function(src) fn(src,nil) end) end
}
