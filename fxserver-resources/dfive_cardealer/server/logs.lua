function D.Audit(actor,action,detail,tx)
 MySQL.insert.await('INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(?,?,?,?)',{tx or '',actor or 'system',action,json.encode(detail or {})})
 local url=GetConvar(Config.WebhookConvar,'')
 if url~='' then
  local message=json.encode({username='Dual Fate CarDealer',allowed_mentions={parse={}},embeds={{title=action,description=('Actor: %s\nTransaction: %s\n```json\n%s\n```'):format(actor or 'system',tx or '',json.encode(detail or {})),color=12971642}}})
  PerformHttpRequest(url,function(code) if code~=204 and code~=200 then print('[dfive_cardealer] Webhook HTTP '..tostring(code)) end end,'POST',message,{['Content-Type']='application/json'})
 end
end
