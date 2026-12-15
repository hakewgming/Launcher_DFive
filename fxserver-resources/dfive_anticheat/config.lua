DFiveAC = {}

-- ACE permission for staff/admins who bypass anti-cheat checks
-- Add in server.cfg: add_ace group.admin dfive.anticheat.bypass allow
DFiveAC.BypassAce = "dfive.anticheat.bypass"

-- Action on CRITICAL violation: "kick" or "ban" (bans saved in bans.json)
DFiveAC.Action = "ban"

-- Rate limits per player (window in seconds)
DFiveAC.EntitySpawnLimit = { max = 12, windowSec = 5 }
DFiveAC.ExplosionLimit = { max = 3, windowSec = 5 }
DFiveAC.PtfxLimit = { max = 6, windowSec = 5 }

-- Known hack menu / Lua executor exploit server events (auto-trap & punish)
DFiveAC.BlacklistedEvents = {
    "esx_truckerjob:pay",
    "esx_fueldelivery:pay",
    "esx_godirtyjob:pay",
    "esx_ranger:pay",
    "esx_garbagejob:pay",
    "esx_pizza:pay",
    "esx_carthief:pay",
    "esx_slotmachine:sv:2",
    "esx_dmvschool:pay",
    "esx_jobs:caution",
    "esx_tankerjob:pay",
    "esx_gopostaljob:pay",
    "AdminMenu:giveBank",
    "AdminMenu:giveCash",
    "AdminMenu:giveDirtyMoney",
    "dqd36JWLRC72k8FDttZ5adUKwvwq9n9m",
    "antilynx8:anticheat",
    "antilynxr4:detect",
    "antilynxr6:detection",
    "ynx8:anticheat",
    "mellotrainer:adminKick",
    "mellotrainer:adminTempBan",
    "lscustoms:payGarage",
    "vrp_slotmachine:server:2",
    "Banca:deposit",
    "bank:deposit",
    "give_back",
    "HCheat:TempDisableDetection",
    "FAC:EzExec",
    "redst0nia:checking",
}

-- Blacklisted weapons (cheaters spawning heavy/explosive weapons)
DFiveAC.BlacklistedWeapons = {
    "WEAPON_RAILGUN",
    "WEAPON_RAILGUNXM3",
    "WEAPON_RPG",
    "WEAPON_HOMINGLAUNCHER",
    "WEAPON_GRENADELAUNCHER",
    "WEAPON_COMPACTLAUNCHER",
    "WEAPON_MINIGUN",
    "WEAPON_RAYMINIGUN",
    "WEAPON_RAYCARBINE",
    "WEAPON_RAYPISTOL",
    "WEAPON_FIREWORK",
    "WEAPON_PROXMINE",
    "WEAPON_STICKYBOMB",
    "WEAPON_PIPEBOMB",
    "WEAPON_EMP_LAUNCHER",
}

-- Blacklisted vehicles (common troll/crasher vehicles)
DFiveAC.BlacklistedVehicles = {
    "hydra",
    "lazer",
    "rhino",
    "khanjali",
    "oppressor",
    "oppressor2",
    "deluxo",
    "cargoplane",
    "cargoplane2",
    "blimp",
    "blimp2",
    "blimp3",
    "jet",
    "titan",
    "tug",
    "kosatka",
    "alkonost",
    "volatol",
    "avenger",
    "chernobog",
    "apc",
    "hunter",
    "savage",
    "akula",
}

-- Blacklisted props/objects (cages, UFOs, ramps, ferris wheels, crash props)
DFiveAC.BlacklistedObjects = {
    "hei_prop_carrier_radar_1_l1",
    "v_res_mexball",
    "prop_rock_1_a",
    "prop_rock_1_b",
    "prop_rock_1_c",
    "prop_rock_1_d",
    "prop_player_gasmask",
    "prop_rock_1_e",
    "prop_rock_1_f",
    "prop_rock_1_g",
    "prop_rock_1_h",
    "prop_test_bunkbed_01",
    "prop_windmill_01",
    "p_spinning_anus_s",
    "stt_prop_ramp_adj_flip_m",
    "stt_prop_ramp_adj_flip_mb",
    "stt_prop_ramp_adj_flip_s",
    "stt_prop_ramp_adj_flip_sb",
    "stt_prop_ramp_adj_hloop",
    "stt_prop_ramp_adj_loop",
    "stt_prop_ramp_jump_l",
    "stt_prop_ramp_jump_m",
    "stt_prop_ramp_jump_s",
    "stt_prop_ramp_jump_xl",
    "stt_prop_ramp_jump_xs",
    "stt_prop_ramp_jump_xxl",
    "stt_prop_stunt_track_dwuturn",
    "prop_gold_cont_01",
    "p_cablecar_s",
    "stt_prop_stunt_tube_l",
    "prop_fnclink_05crnr1",
    "xs_prop_hamburgher_wl",
    "xs_prop_plastic_bottle_wl",
    "prop_container_01a",
    "prop_contnr_pile_01a",
    "ce_xr_ctr2",
    "prop_parking_hut_2",
    "csx_seabed_rock3_",
    "db_apart_03_",
    "db_apart_09_",
    "prop_ferris_car_01",
    "p_ferris_wheel_amo_l",
    "p_ferris_wheel_amo_l2",
}

-- Blacklisted explosion types (e.g. orbital cannon, blimp, train, plane, rocket)
DFiveAC.BlacklistedExplosions = {
    [1] = true,  -- GRENADELAUNCHER
    [2] = true,  -- STICKYBOMB
    [4] = true,  -- ROCKET
    [5] = true,  -- TANKSHELL
    [18] = true, -- BULLET
    [25] = true, -- PROGRAMMABLEAR
    [29] = true, -- BLIMP
    [32] = true, -- PLANE_ROCKET
    [33] = true, -- VEHICLE_BULLET
    [36] = true, -- RAILGUN
    [37] = true, -- BLIMP2
    [38] = true, -- FIREWORK
    [59] = true, -- ORBITAL_CANNON
    [70] = true, -- RAYGUN
}

-- Client-side detection toggles
DFiveAC.ClientChecks = {
    AntiGodmode = true,
    AntiSuperJump = true,
    AntiSpectate = true,
    AntiThermalNightVision = true,
    AntiBlacklistedWeapons = true,
    AntiDamageModifier = true,
    AntiInvisible = true,
    AntiNuiDevTools = true,
    MaxWeaponDamageModifier = 1.5,
}

-- Anti-Dump protection for server script source files
DFiveAC.AntiDump = {
    -- Stream protected client scripts dynamically from server memory (never declared in fxmanifest.lua)
    EnableDynamicLoader = true,
    -- Server-only relative paths inside this resource to deliver once per session via XOR stream
    ProtectedClientFiles = {
        "protected_client/example_protected.lua",
    },
    -- Heartbeat watchdog detects cheaters who stop/freeze dfive_anticheat to dump resources
    EnableHeartbeat = true,
    HeartbeatIntervalSec = 15,
    HeartbeatMaxMissed = 2,
    -- Punish players who open Chromium NUI DevTools to inspect/dump HTML/JS/CSS
    EnableNuiDevToolsTrap = true,
}
