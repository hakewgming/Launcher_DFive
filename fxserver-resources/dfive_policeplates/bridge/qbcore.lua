local core
Bridge.adapters.qbcore={
 init=function() core=exports['qb-core']:GetCoreObject() end,
 player=function(src) return core.Functions.GetPlayer(src) end,
 identity=function(p) local d=p.PlayerData;local c=d.charinfo or {};return d.citizenid,((c.firstname or '')..' '..(c.lastname or '')) end,
 job=function(p) local j=p.PlayerData.job or {};return j.name,tonumber(type(j.grade)=='table' and j.grade.level or j.grade) or 0,j.onduty==true,j.isboss==true end,
 search=function(term)
  local q='%'..term..'%'
  return DB.query([[SELECT citizenid identifier,CONCAT(COALESCE(JSON_UNQUOTE(JSON_EXTRACT(charinfo,'$.firstname')),''),' ',COALESCE(JSON_UNQUOTE(JSON_EXTRACT(charinfo,'$.lastname')),'')) name FROM players WHERE citizenid LIKE ? OR CONCAT(JSON_UNQUOTE(JSON_EXTRACT(charinfo,'$.firstname')),' ',JSON_UNQUOTE(JSON_EXTRACT(charinfo,'$.lastname'))) LIKE ? LIMIT ?]],{q,q,Config.SearchLimit})
 end,
 usable=function(fn) core.Functions.CreateUseableItem(Config.Item,fn) end
}
