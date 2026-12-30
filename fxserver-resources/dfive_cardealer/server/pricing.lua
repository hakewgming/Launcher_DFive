D.routes.price=function(src,d)
 local p=D.Require(src,'price')
 DF.Assert(DF.Int(d.price,1,2000000000),'Giá phải là số nguyên dương')
 return D.Lock('operations',function()
  local v=MySQL.single.await('SELECT * FROM df_dealer_vehicles WHERE model=?',{d.model})
  DF.Assert(v and d.price>=math.ceil(v.wholesale*Config.MinPriceMultiplier) and d.price<=math.floor(v.wholesale*Config.MaxPriceMultiplier),'Giá ngoài giới hạn')
  local tx=D.UUID(); local approved=not Config.RequirePriceApproval
  local queries={{query='INSERT INTO df_dealer_price_history(id,model,old_price,new_price,actor,status) VALUES(?,?,?,?,?,?)',values={tx,d.model,v.retail,d.price,p.id,approved and 'Approved' or 'Pending'}}}
  if approved then queries[#queries+1]={query='UPDATE df_dealer_vehicles SET retail=? WHERE model=?',values={d.price,d.model}} end
  DF.Assert(MySQL.transaction.await(queries),'Không lưu được giá')
  D.Audit(p.id,'price_proposed',{price=d.price,model=d.model},tx); D.Refresh(); return true
 end)
end
D.routes.approvePrice=function(src,d)
 local p=D.Require(src,'approve')
 return D.Lock('operations',function()
  local h=MySQL.single.await("SELECT * FROM df_dealer_price_history WHERE id=? AND status='Pending'",{d.id})
  DF.Assert(h and h.actor~=p.id,'Người duyệt phải khác người đề xuất')
  local v=MySQL.single.await('SELECT wholesale,retail FROM df_dealer_vehicles WHERE model=?',{h.model})
  DF.Assert(v and v.retail==h.old_price and h.new_price>=v.wholesale*Config.MinPriceMultiplier and h.new_price<=v.wholesale*Config.MaxPriceMultiplier,'Giá nguồn đã thay đổi, tạo đề xuất mới')
  DF.Assert(MySQL.transaction.await({
   {query="UPDATE df_dealer_price_history SET status='Approved',approver=? WHERE id=?",values={p.id,h.id}},
   {query='UPDATE df_dealer_vehicles SET retail=? WHERE model=?',values={h.new_price,h.model}}
  }),'Không duyệt được giá')
  D.Audit(p.id,'price_approved',h,h.id); D.Refresh(); return true
 end)
end
