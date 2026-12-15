-- DFive Anti-Dump Client Loader & Heartbeat Responder
local payloadExecuted = false

local function xorDecodeFromBytes(bytes, key)
    local out = {}
    local keyLen = #key
    for i = 1, #bytes do
        local k = string.byte(key, ((i - 1) % keyLen) + 1)
        out[i] = string.char(bytes[i] ~ k)
    end
    return table.concat(out)
end

-- Receive one-time protected client scripts from server, execute in memory, then wipe immediately
RegisterNetEvent("dfive_ac:antidump:receivePayload")
AddEventHandler("dfive_ac:antidump:receivePayload", function(sessionKey, encodedChunks)
    if payloadExecuted then return end
    payloadExecuted = true

    if type(sessionKey) ~= "string" or type(encodedChunks) ~= "table" then
        return
    end

    for i = 1, #encodedChunks do
        local chunkBytes = encodedChunks[i]
        if type(chunkBytes) == "table" then
            local sourceCode = xorDecodeFromBytes(chunkBytes, sessionKey)
            encodedChunks[i] = nil
            local fn, err = load(sourceCode, "@dfive_protected_" .. tostring(i))
            sourceCode = nil
            if fn then
                local ok, runErr = pcall(fn)
                if not ok then
                    print("^1[DFive-AntiDump] Protected chunk runtime error: " .. tostring(runErr) .. "^0")
                end
            else
                print("^1[DFive-AntiDump] Protected chunk compile error: " .. tostring(err) .. "^0")
            end
        end
    end

    -- Clear references & collect garbage so raw source doesn't linger in Lua heap
    sessionKey = nil
    encodedChunks = nil
    collectgarbage("collect")
end)

-- Answer server heartbeat challenges (proves dfive_anticheat has not been stopped/frozen)
RegisterNetEvent("dfive_ac:antidump:ping")
AddEventHandler("dfive_ac:antidump:ping", function(nonce)
    if type(nonce) == "string" then
        TriggerServerEvent("dfive_ac:antidump:pong", nonce)
    end
end)

-- Receive NUI DevTools detection from hidden NUI page
RegisterNUICallback("dfive_ac_devtools", function(_, cb)
    TriggerServerEvent("dfive_ac:antidump:nuiDevTools")
    cb({ ok = true })
end)

-- Request protected payload once player session is active
CreateThread(function()
    while not NetworkIsSessionStarted() do
        Wait(500)
    end
    Wait(2000)
    TriggerServerEvent("dfive_ac:antidump:requestPayload")
end)
