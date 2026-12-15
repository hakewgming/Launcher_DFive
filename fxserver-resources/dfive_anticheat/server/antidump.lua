-- DFive Anti-Dump Server Module
-- 1. Dynamic One-Time XOR Script Loader (protected client files are NEVER in fxmanifest.lua)
-- 2. Duplicate Request Dump-Attempt Trap
-- 3. Server-Side Heartbeat Watchdog (detects resource stoppers / script freezers)
-- 4. NUI DevTools Anti-Dump Trap

local RESOURCE_NAME = GetCurrentResourceName()

local deliveredSessions = {}
local heartbeatState = {} -- [src] = { nonce = string, missed = number, acked = bool }

local function randomKey(len)
    local chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*"
    local out = {}
    for i = 1, len do
        local idx = math.random(1, #chars)
        out[i] = chars:sub(idx, idx)
    end
    return table.concat(out)
end

local function xorEncodeToBytes(input, key)
    local out = {}
    local keyLen = #key
    for i = 1, #input do
        local b = string.byte(input, i)
        local k = string.byte(key, ((i - 1) % keyLen) + 1)
        out[i] = b ~ k
    end
    return out
end

-- Cache protected server-side client scripts at startup (never exposed in fxmanifest)
local protectedScriptsCache = {}
if DFiveAC.AntiDump and DFiveAC.AntiDump.EnableDynamicLoader then
    for _, relPath in ipairs(DFiveAC.AntiDump.ProtectedClientFiles or {}) do
        local content = LoadResourceFile(RESOURCE_NAME, relPath)
        if content and content ~= "" then
            table.insert(protectedScriptsCache, {
                path = relPath,
                code = content,
            })
        else
            print("^3[DFive-AntiDump] Warning: Protected file not found or empty: " .. tostring(relPath) .. "^0")
        end
    end
    print(string.format("^2[DFive-AntiDump] Loaded %d protected client script(s) into server memory.^0", #protectedScriptsCache))
end

-- One-time dynamic script delivery endpoint
RegisterNetEvent("dfive_ac:antidump:requestPayload")
AddEventHandler("dfive_ac:antidump:requestPayload", function()
    local src = source
    if not DFiveAC.AntiDump or not DFiveAC.AntiDump.EnableDynamicLoader then return end

    -- If a player requests the payload a second time in the same session, it's a dump/replay attempt!
    if deliveredSessions[src] then
        if DFiveACServer and DFiveACServer.PunishPlayer then
            DFiveACServer.PunishPlayer(
                src,
                "ANTIDUMP",
                "Duplicate protected script payload request (suspected resource dumper/replay)",
                "CRITICAL"
            )
        end
        return
    end

    deliveredSessions[src] = true

    if #protectedScriptsCache == 0 then
        TriggerClientEvent("dfive_ac:antidump:receivePayload", src, nil, {})
        return
    end

    local sessionKey = randomKey(32)
    local encodedChunks = {}
    for _, item in ipairs(protectedScriptsCache) do
        table.insert(encodedChunks, xorEncodeToBytes(item.code, sessionKey))
    end

    TriggerClientEvent("dfive_ac:antidump:receivePayload", src, sessionKey, encodedChunks)
end)

-- NUI DevTools detection callback from client
RegisterNetEvent("dfive_ac:antidump:nuiDevTools")
AddEventHandler("dfive_ac:antidump:nuiDevTools", function()
    local src = source
    if not DFiveAC.AntiDump or not DFiveAC.AntiDump.EnableNuiDevToolsTrap then return end
    if DFiveACServer and DFiveACServer.PunishPlayer then
        DFiveACServer.PunishPlayer(
            src,
            "ANTIDUMP",
            "Opened NUI DevTools (suspected NUI HTML/JS/CSS source dumping)",
            "CRITICAL"
        )
    end
end)

-- Heartbeat response from client
RegisterNetEvent("dfive_ac:antidump:pong")
AddEventHandler("dfive_ac:antidump:pong", function(nonce)
    local src = source
    local st = heartbeatState[src]
    if not st then return end
    if type(nonce) == "string" and nonce == st.nonce then
        st.acked = true
        st.missed = 0
    else
        if DFiveACServer and DFiveACServer.PunishPlayer then
            DFiveACServer.PunishPlayer(
                src,
                "ANTIDUMP",
                "Invalid anti-cheat heartbeat nonce (suspected client tampering)",
                "CRITICAL"
            )
        end
    end
end)

-- Periodic server-side heartbeat challenge (catches resource stoppers / script freezers)
CreateThread(function()
    if not DFiveAC.AntiDump or not DFiveAC.AntiDump.EnableHeartbeat then return end
    local intervalMs = (DFiveAC.AntiDump.HeartbeatIntervalSec or 15) * 1000
    local maxMissed = DFiveAC.AntiDump.HeartbeatMaxMissed or 2

    while true do
        Wait(intervalMs)
        for _, playerIdStr in ipairs(GetPlayers()) do
            local src = tonumber(playerIdStr)
            if src and src > 0 and deliveredSessions[src] then
                if not (DFiveACServer and DFiveACServer.IsBypassed(src)) then
                    local st = heartbeatState[src]
                    if st and not st.acked then
                        st.missed = st.missed + 1
                        if st.missed >= maxMissed then
                            if DFiveACServer and DFiveACServer.PunishPlayer then
                                DFiveACServer.PunishPlayer(
                                    src,
                                    "ANTIDUMP",
                                    "Anti-cheat heartbeat timeout (resource stopped or frozen)",
                                    "CRITICAL"
                                )
                            end
                            heartbeatState[src] = nil
                        end
                    end

                    if GetPlayerPing(src) > 0 then
                        local nextNonce = randomKey(24)
                        heartbeatState[src] = {
                            nonce = nextNonce,
                            missed = st and st.missed or 0,
                            acked = false,
                        }
                        TriggerClientEvent("dfive_ac:antidump:ping", src, nextNonce)
                    end
                end
            end
        end
    end
end)

AddEventHandler("playerDropped", function()
    local src = source
    deliveredSessions[src] = nil
    heartbeatState[src] = nil
end)
