DF = DF or {}
DF.Version = '1.0.0'
DF.Statuses = { 'Pending', 'Awaiting Payment', 'Processing', 'Completed', 'Cancelled', 'Refunded' }
DF.Int = function(v, lo, hi)
 return type(v) == 'number' and v == v and v % 1 == 0 and v >= lo and v <= hi
end
DF.Assert = function(ok, message) if not ok then error(message, 0) end end
