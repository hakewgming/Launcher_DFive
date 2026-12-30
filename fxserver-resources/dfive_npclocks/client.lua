-- Dual Fate Roleplay (DFive) — NPC Vehicle Door Lock Policy
-- Moving / NPC-driven vehicles: UNLOCKED (players can open doors / carjack)
-- Parked / empty NPC vehicles: LOCKED (unless unlocked by player/lockpick or player has keys)

local function hasPlayerKeys(veh)
    if GetResourceState('qb-vehiclekeys') == 'started' then
        local plate = GetVehicleNumberPlateText(veh)
        if plate and plate ~= '' then
            local ok, has = pcall(function()
                return exports['qb-vehiclekeys']:HasKeys(plate)
            end)
            if ok and has then return true end
        end
    end
    if GetResourceState('qbx_vehiclekeys') == 'started' then
        local ok, has = pcall(function()
            return exports.qbx_vehiclekeys:HasKeys(veh)
        end)
        if ok and has then return true end
    end
    return false
end

CreateThread(function()
    while true do
        local ped = PlayerPedId()
        local entering = GetVehiclePedIsTryingToEnter(ped)

        if entering ~= 0 and DoesEntityExist(entering) then
            local driver = GetPedInVehicleSeat(entering, -1)
            local isPlayerOwnedOrDriven = (driver ~= 0 and IsPedAPlayer(driver))
                or IsEntityAMissionEntity(entering)
                or Entity(entering).state.dfiveUnlocked == true
                or hasPlayerKeys(entering)

            if not isPlayerOwnedOrDriven then
                if driver ~= 0 and not IsPedDeadOrDying(driver, true) then
                    -- Xe NPC đang chạy / có tài xế NPC ngồi lái -> mở khóa cửa
                    SetVehicleDoorsLocked(entering, 1)
                    SetVehicleDoorsLockedForAllPlayers(entering, false)
                else
                    -- Xe NPC đậu (không có tài xế NPC) -> khóa cửa
                    local lockStatus = GetVehicleDoorLockStatus(entering)
                    if lockStatus ~= 2 and lockStatus ~= 4 then
                        SetVehicleDoorsLocked(entering, 2)
                    end
                end
            end
            Wait(150)
        else
            Wait(350)
        end
    end
end)
