-- DFive Client-Side Anti-Cheat Protection
local reportedFlags = {}

local blacklistedWeaponHashes = {}
for _, weaponName in ipairs(DFiveAC.BlacklistedWeapons) do
    blacklistedWeaponHashes[GetHashKey(weaponName)] = weaponName
end

local function reportOnce(key, category, reason, severity)
    if reportedFlags[key] then return end
    reportedFlags[key] = true
    TriggerServerEvent("dfive_ac:server:report", category, reason, severity or "CRITICAL")
end

-- Periodic client integrity & cheat checks
CreateThread(function()
    -- Wait for player spawn before starting checks to avoid false positives
    Wait(15000)

    while true do
        Wait(3000)
        local ped = PlayerPedId()
        if DoesEntityExist(ped) and not IsEntityDead(ped) then
            local playerId = PlayerId()

            -- 1. Anti-Spectate
            if DFiveAC.ClientChecks.AntiSpectate and NetworkIsInSpectatorMode() then
                reportOnce("spectate", "CHEAT", "Unauthorized Spectator Mode detected", "CRITICAL")
            end

            -- 2. Anti-Thermal / Night Vision (when not in helicopter/plane)
            if DFiveAC.ClientChecks.AntiThermalNightVision and not IsPedInAnyHeli(ped) and not IsPedInAnyPlane(ped) then
                if GetUsingseethrough() or GetUsingnightvision() then
                    reportOnce("vision", "CHEAT", "Unauthorized Thermal/Night Vision detected", "ALERT")
                end
            end

            -- 3. Anti-Godmode / Invincible
            if DFiveAC.ClientChecks.AntiGodmode then
                if GetPlayerInvincible(playerId) or GetPlayerInvincible_2(playerId) then
                    reportOnce("godmode", "CHEAT", "Player invincibility (Godmode) detected", "CRITICAL")
                end
            end

            -- 4. Anti-Blacklisted Weapons
            if DFiveAC.ClientChecks.AntiBlacklistedWeapons then
                local weaponHash = GetSelectedPedWeapon(ped)
                if blacklistedWeaponHashes[weaponHash] then
                    RemoveWeaponFromPed(ped, weaponHash)
                    reportOnce(
                        "weapon_" .. tostring(weaponHash),
                        "WEAPON",
                        "Equipped blacklisted weapon: " .. blacklistedWeaponHashes[weaponHash],
                        "CRITICAL"
                    )
                end
            end

            -- 5. Anti-Weapon Damage Modifier
            if DFiveAC.ClientChecks.AntiDamageModifier then
                local dmgMod = GetPlayerWeaponDamageModifier(playerId)
                if dmgMod > DFiveAC.ClientChecks.MaxWeaponDamageModifier then
                    reportOnce(
                        "dmgmod",
                        "CHEAT",
                        string.format("Weapon damage modifier exploit detected (%.2fx)", dmgMod),
                        "CRITICAL"
                    )
                end
            end

            -- 6. Anti-Invisible (outside interior/cutscene)
            if DFiveAC.ClientChecks.AntiInvisible and not IsEntityVisible(ped) and not IsCutscenePlaying() then
                if GetEntityAlpha(ped) < 100 then
                    reportOnce("invisible", "CHEAT", "Player invisibility hack detected", "ALERT")
                end
            end
        end
    end
end)

-- Anti-SuperJump check (runs faster while jumping)
CreateThread(function()
    Wait(15000)
    while true do
        Wait(1000)
        if DFiveAC.ClientChecks.AntiSuperJump then
            local playerId = PlayerId()
            if IsPedJumping(PlayerPedId()) and IsPedInAnyVehicle(PlayerPedId(), false) == false then
                local speed = GetEntityVelocity(PlayerPedId()).z
                if speed > 14.0 then
                    reportOnce("superjump", "CHEAT", "SuperJump velocity exploit detected", "CRITICAL")
                end
            end
        end
    end
end)
