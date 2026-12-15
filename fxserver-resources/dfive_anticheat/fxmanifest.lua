fx_version 'cerulean'
game 'gta5'

name 'dfive_anticheat'
author 'DFive Team'
description 'DFive Server-Side & Client-Side Anti-Cheat, Anti-Exploit & Anti-Dump Protection'
version '1.1.0'

ui_page 'ui/antidump.html'

files {
    'ui/antidump.html'
}

shared_scripts {
    'config.lua'
}

-- NOTE: Never list protected_client/*.lua here!
-- They are loaded strictly on the server and streamed once per session via server/antidump.lua.
client_scripts {
    'client/main.lua',
    'client/antidump.lua'
}

server_scripts {
    'server/main.lua',
    'server/antidump.lua'
}
