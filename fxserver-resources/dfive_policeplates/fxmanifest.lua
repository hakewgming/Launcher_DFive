fx_version 'cerulean'
game 'gta5'
lua54 'yes'
name 'dfive_policeplates'
author 'Dual Fate'
version '1.2.0-rc3'
ui_page 'html/index.html'
files {'html/*.html','html/css/*.css','html/js/*.js','html/assets/**/*'}
shared_scripts {'config.lua','shared/constants.lua','shared/locales.lua'}
client_scripts {'client/main.lua','client/police.lua','client/requests.lua','client/plate_install.lua','client/tv_dui.lua','client/interactions.lua'}
server_scripts {'@oxmysql/lib/MySQL.lua','bridge/framework.lua','bridge/qbcore.lua','bridge/qbx.lua','bridge/esx.lua','bridge/inventory.lua','bridge/garage.lua','bridge/vehiclekeys.lua','server/database.lua','server/security.lua','server/permissions.lua','server/history.lua','server/plate_generator.lua','server/requests.lua','server/inventory.lua','server/vehicles.lua','server/registration.lua','server/main.lua'}
dependencies {'oxmysql','/onesync'}
