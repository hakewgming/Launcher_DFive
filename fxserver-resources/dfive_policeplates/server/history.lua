History={}
function History.step(q,reg,actor,target,action,old,new,reason)
 DB.step(q,'INSERT INTO df_plate_history(registration_id,actor_identifier,target_identifier,action,old_value,new_value,reason) VALUES (NULLIF(?,\'\'),?,?,?,?,?,?)',{reg or '',actor or '',target or '',action,old or '',new or '',reason or ''})
end
function History.add(reg,actor,target,action,old,new,reason)
 local q={};History.step(q,reg,actor,target,action,old,new,reason);assert(DB.transaction(q),'Audit write failed')
 if Config.Webhook~='' then PerformHttpRequest(Config.Webhook,function() end,'POST',json.encode({username='DF Police Plates',content=('%s | %s | %s'):format(action,actor or '',reg or '')}),{['Content-Type']='application/json'}) end
end
