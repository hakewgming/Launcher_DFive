DB={ready=false}
function DB.query(sql,args) return MySQL.query.await(sql,args or {}) end
function DB.single(sql,args) return MySQL.single.await(sql,args or {}) end
function DB.update(sql,args) return MySQL.update.await(sql,args or {}) end
function DB.insert(sql,args) return MySQL.insert.await(sql,args or {}) end
function DB.uuid() return DB.single('SELECT UUID() id').id end
function DB.transaction(q)
 local ok,result=pcall(MySQL.transaction.await,q)
 return ok and result==true
end
-- A failing FK insert rolls the WHOLE transaction back, including earlier updates.
-- Used when transaction batches cannot directly inspect affectedRows.
function DB.guard(q,condition,args)
 local id=DB.uuid();local vals={id};for _,v in ipairs(args or {}) do vals[#vals+1]=v end
 q[#q+1]={query='INSERT INTO df_plate_assertions(id,ok) SELECT ?,IF(('..condition..'),1,0)',values=vals}
 q[#q+1]={query='DELETE FROM df_plate_assertions WHERE id=?',values={id}}
end
function DB.step(q,sql,args) q[#q+1]={query=sql,values=args or {}} end
