DFP = { Version='1.2.0-rc3' }
function DFP.validPlate(p) return type(p)=='string' and p:match('^[A-Z][A-Z]%-%d%d%d%d%d$')~=nil end
function DFP.validId(p) return type(p)=='string' and #p==36 and p:match('^[%x%-]+$')~=nil end
