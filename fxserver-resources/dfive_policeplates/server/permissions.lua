Permissions={}
function Permissions.admin(src) return src>0 and IsPlayerAceAllowed(src,Config.AdminAce) end
function Permissions.check(src,grade)
 if src<=0 then return false end
 if Permissions.admin(src) then return true end
 local job,level,duty,boss=Bridge.job(src)
 return job~=nil and Config.PoliceJobs[job]==true and level>=Config.MinGrade and (not grade or level>=grade or boss) and (not Config.RequireOnDuty or duty)
end
function Permissions.require(src,grade) assert(Permissions.check(src,grade),T('denied')) end
function Permissions.desk(src)
 if not Config.RequireDeskProximity then return true end
 local ped=GetPlayerPed(src);if ped==0 then return false end
 for _,d in ipairs(Config.Desks) do if #(GetEntityCoords(ped)-d)<=Config.InteractionDistance then return true end end
 return false
end
function Permissions.roles(src)
 return {senior=Permissions.check(src,Config.SeniorGrade),admin=Permissions.admin(src)}
end
