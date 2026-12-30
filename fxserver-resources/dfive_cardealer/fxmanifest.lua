fx_version 'cerulean'
game 'gta5'
lua54 'yes'
name 'dfive_cardealer'
author 'Dual Fate Roleplay'
version '1.0.0'
description 'Server authoritative vehicle dealership with durable transaction journal'
ui_page 'web/dist/index.html'
shared_scripts { 'config.lua', 'shared/constants.lua', 'shared/locales/*.lua' }
server_scripts {
 '@oxmysql/lib/MySQL.lua', 'shared/vehicles.lua',
 'bridge/qb.lua', 'bridge/qbx.lua', 'bridge/esx.lua', 'bridge/framework.lua',
 'bridge/banking.lua', 'bridge/garage.lua', 'bridge/vehiclekeys.lua',
 'server/logs.lua', 'server/permissions.lua', 'server/transactions.lua',
 'server/inventory.lua', 'server/imports.lua', 'server/pricing.lua',
 'server/finance.lua', 'server/sales.lua', 'server/main.lua'
}
client_scripts { 'client/main.lua', 'client/nui.lua', 'client/showroom.lua', 'client/interactions.lua' }
files { 'web/dist/index.html', 'web/dist/assets/*' }
dependencies { 'oxmysql', '/onesync' }
