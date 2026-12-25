local isShutdown = false

local function shutdownSmoothly()
    if isShutdown then return end
    isShutdown = true
    SendLoadingScreenMessage(json.encode({ eventName = 'dfive:shutdown' }))
    Wait(480)
    ShutdownLoadingScreen()
    ShutdownLoadingScreenNui()
end

-- Triggered automatically by QBCore / qb-multicharacter / spawnmanager when character screen or world is ready
AddEventHandler('playerSpawned', function()
    shutdownSmoothly()
end)

RegisterNetEvent('qb-multicharacter:client:chooseChar', function()
    shutdownSmoothly()
end)

RegisterNetEvent('QBCore:Client:OnPlayerLoaded', function()
    shutdownSmoothly()
end)

-- Safety fallback: once the network session is active, never let loading screen hang
CreateThread(function()
    while not NetworkIsSessionStarted() do
        Wait(250)
    end
    Wait(2500)
    shutdownSmoothly()
end)
