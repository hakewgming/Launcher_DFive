-- DFive Server-Side Anti-Cheat & Anti-Exploit Protection
-- Webhook URL is read ONLY from server.cfg convar (never exposed to clients):
--   set dfive_ac_webhook "https://discord.com/api/webhooks/..."

local RESOURCE_NAME = GetCurrentResourceName()
local BAN_FILE = "bans.json"

local entityCounters = {}
local explosionCounters = {}
local ptfxCounters = {}
local bans = {}

-- Precompute hash sets for O(1) lookups
local blacklistedVehicleHashes = {}
for _, name in ipairs(DFiveAC.BlacklistedVehicles) do
    blacklistedVehicleHashes[GetHashKey(name)] = name
end

local blacklistedObjectHashes = {}
for _, name in ipairs(DFiveAC.BlacklistedObjects) do
    blacklistedObjectHashes[GetHashKey(name)] = name
end

local function loadBans()
    local raw = LoadResourceFile(RESOURCE_NAME, BAN_FILE)
    if raw and raw ~= "" then
        local ok, parsed = pcall(json.decode, raw)
        if ok and type(parsed) == "table" then
            bans = parsed
        end
    end
end

local function saveBans()
    SaveResourceFile(RESOURCE_NAME, BAN_FILE, json.encode(bans, { indent = true }), -1)
end

loadBans()

local function isBypassed(src)
    if not src or src <= 0 then return true end
    return IsPlayerAceAllowed(src, DFiveAC.BypassAce)
end

local function getPlayerIdentifiersMap(src)
    local ids = {
        steam = "N/A",
        license = "N/A",
        discord = "N/A",
        ip = "N/A",
        list = {},
    }
    for _, id in ipairs(GetPlayerIdentifiers(src)) do
        table.insert(ids.list, id)
        if id:sub(1, 6) == "steam:" then
            ids.steam = id
        elseif id:sub(1, 8) == "license:" then
            ids.license = id
        elseif id:sub(1, 8) == "discord:" then
            ids.discord = "<@" .. id:sub(9) .. ">"
        elseif id:sub(1, 3) == "ip:" then
            ids.ip = id:sub(4)
        end
    end
    return ids
end

local function sendDiscordLog(title, description, color, fields)
    local webhook = GetConvar("dfive_ac_webhook", "")
    if webhook == "" then return end

    local payload = {
        username = "DFive Anti-Cheat",
        embeds = {
            {
                title = title,
                description = description,
                color = color or 16711680,
                fields = fields or {},
                footer = { text = "DFive Server Anti-Cheat • " .. os.date("!%Y-%m-%d %H:%M:%S UTC") },
            }
        }
    }

    PerformHttpRequest(webhook, function() end, "POST", json.encode(payload), {
        ["Content-Type"] = "application/json"
    })
end

local function punishPlayer(src, category, reason, severity)
    if isBypassed(src) then return end
    local playerName = GetPlayerName(src) or ("ID:" .. tostring(src))
    local ids = getPlayerIdentifiersMap(src)
    local action = (severity == "CRITICAL") and DFiveAC.Action or "kick"

    print(string.format("^1[DFive-AC] [%s] %s (ID:%d) | %s | Action: %s^0",
        category, playerName, src, reason, action))

    sendDiscordLog(
        string.format("🛡️ DFive Anti-Cheat [%s]", category),
        string.format("**%s** (Server ID: `%d`) triggered anti-cheat protection.", playerName, src),
        severity == "CRITICAL" and 16711680 or 16753920,
        {
            { name = "Reason", value = reason, inline = false },
            { name = "Action", value = string.upper(action), inline = true },
            { name = "Discord", value = ids.discord, inline = true },
            { name = "License", value = "`" .. ids.license .. "`", inline = false },
            { name = "Steam", value = "`" .. ids.steam .. "`", inline = true },
        }
    )

    if action == "ban" then
        table.insert(bans, {
            name = playerName,
            reason = reason,
            category = category,
            identifiers = ids.list,
            bannedAt = os.date("!%Y-%m-%dT%H:%M:%SZ"),
        })
        saveBans()
        DropPlayer(src, "[DFive Anti-Cheat] Bạn đã bị cấm khỏi máy chủ. Lý do: " .. reason)
    else
        DropPlayer(src, "[DFive Anti-Cheat] Bạn đã bị ngắt kết nối. Lý do: " .. reason)
    end
end

DFiveACServer = {
    PunishPlayer = punishPlayer,
    IsBypassed = isBypassed,
    SendDiscordLog = sendDiscordLog,
}

local function checkRateLimit(bucket, src, cfg)
    local now = os.time()
    local entry = bucket[src]
    if not entry or (now - entry.start) >= cfg.windowSec then
        bucket[src] = { count = 1, start = now }
        return false
    end
    entry.count = entry.count + 1
    return entry.count > cfg.max
end

-- 1. Enforce bans on player connecting
AddEventHandler("playerConnecting", function(name, setKickReason, deferrals)
    local src = source
    deferrals.defer()
    Wait(0)

    local playerIds = GetPlayerIdentifiers(src)
    for _, ban in ipairs(bans) do
        if type(ban.identifiers) == "table" then
            for _, bannedId in ipairs(ban.identifiers) do
                for _, pid in ipairs(playerIds) do
                    if pid == bannedId then
                        deferrals.done("[DFive Anti-Cheat] Tài khoản của bạn đã bị cấm. Lý do: " .. (ban.reason or "Cheating"))
                        return
                    end
                end
            end
        end
    end

    deferrals.done()
end)

-- 2. Trap & block known Lua executor / hack menu exploit events
for _, eventName in ipairs(DFiveAC.BlacklistedEvents) do
    RegisterNetEvent(eventName)
    AddEventHandler(eventName, function()
        local src = source
        CancelEvent()
        punishPlayer(src, "EXPLOIT", "Triggered blacklisted exploit event: " .. eventName, "CRITICAL")
    end)
end

-- 3. Anti-Entity / Prop / Vehicle Spawn Exploit
AddEventHandler("entityCreating", function(entity)
    if not DoesEntityExist(entity) then return end
    local owner = NetworkGetEntityOwner(entity)
    if not owner or owner <= 0 or isBypassed(owner) then return end

    local model = GetEntityModel(entity)
    local entityType = GetEntityType(entity) -- 1=Ped, 2=Vehicle, 3=Object

    if entityType == 2 and blacklistedVehicleHashes[model] then
        CancelEvent()
        punishPlayer(owner, "ENTITY", "Spawned blacklisted vehicle: " .. blacklistedVehicleHashes[model], "CRITICAL")
        return
    end

    if entityType == 3 and blacklistedObjectHashes[model] then
        CancelEvent()
        punishPlayer(owner, "ENTITY", "Spawned blacklisted object/prop: " .. blacklistedObjectHashes[model], "CRITICAL")
        return
    end

    if checkRateLimit(entityCounters, owner, DFiveAC.EntitySpawnLimit) then
        CancelEvent()
        punishPlayer(owner, "ENTITY", "Mass entity spawn flood detected", "CRITICAL")
    end
end)

-- 4. Anti-Explosion Exploit
AddEventHandler("explosionEvent", function(sender, ev)
    if not sender or sender <= 0 or isBypassed(sender) then return end

    if DFiveAC.BlacklistedExplosions[ev.explosionType] then
        CancelEvent()
        punishPlayer(sender, "EXPLOSION", "Triggered blacklisted explosion type: " .. tostring(ev.explosionType), "CRITICAL")
        return
    end

    if ev.isInvisible or (ev.damageScale and ev.damageScale > 2.0) then
        CancelEvent()
        punishPlayer(sender, "EXPLOSION", "Invisible or high-damage explosion exploit", "CRITICAL")
        return
    end

    if checkRateLimit(explosionCounters, sender, DFiveAC.ExplosionLimit) then
        CancelEvent()
        punishPlayer(sender, "EXPLOSION", "Explosion spam detected", "CRITICAL")
    end
end)

-- 5. Anti-Weapon Give / Remove Exploit
AddEventHandler("giveWeaponEvent", function(sender, data)
    if not sender or sender <= 0 or isBypassed(sender) then return end
    CancelEvent()
    punishPlayer(sender, "WEAPON", "Attempted remote giveWeaponEvent exploit", "CRITICAL")
end)

AddEventHandler("removeWeaponEvent", function(sender, data)
    if not sender or sender <= 0 or isBypassed(sender) then return end
    CancelEvent()
    punishPlayer(sender, "WEAPON", "Attempted remote removeWeaponEvent exploit", "CRITICAL")
end)

AddEventHandler("removeAllWeaponsEvent", function(sender, data)
    if not sender or sender <= 0 or isBypassed(sender) then return end
    CancelEvent()
    punishPlayer(sender, "WEAPON", "Attempted remote removeAllWeaponsEvent exploit", "CRITICAL")
end)

-- 6. Anti-ClearPedTasks (ejecting players from cars) & Anti-PTFX Crasher
AddEventHandler("clearPedTasksEvent", function(sender, data)
    if not sender or sender <= 0 or isBypassed(sender) then return end
    if data and data.immediately then
        CancelEvent()
        punishPlayer(sender, "EXPLOIT", "Attempted ClearPedTasks immediately exploit", "ALERT")
    end
end)

AddEventHandler("ptFxEvent", function(sender, data)
    if not sender or sender <= 0 or isBypassed(sender) then return end
    if checkRateLimit(ptfxCounters, sender, DFiveAC.PtfxLimit) then
        CancelEvent()
        punishPlayer(sender, "EXPLOIT", "Particle FX (PTFX) crasher spam detected", "CRITICAL")
    end
end)

-- 7. Receive verified client-side detections
RegisterNetEvent("dfive_ac:server:report")
AddEventHandler("dfive_ac:server:report", function(category, reason, severity)
    local src = source
    if type(category) ~= "string" or type(reason) ~= "string" then return end
    punishPlayer(src, category, reason, severity or "CRITICAL")
end)

-- Cleanup counters when player disconnects
AddEventHandler("playerDropped", function()
    local src = source
    entityCounters[src] = nil
    explosionCounters[src] = nil
    ptfxCounters[src] = nil
end)

print("^2[DFive-AC] Server-side Anti-Cheat & Anti-Exploit protection loaded.^0")
