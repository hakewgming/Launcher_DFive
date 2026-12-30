Config = {}
Config.Framework='auto' -- auto/qbcore/qbx/esx
Config.PoliceJobs={police=true}
Config.RequireOnDuty=true
Config.MinGrade=0
Config.SeniorGrade=3
Config.BossGrade=4
Config.AdminAce='dfpoliceplates.admin'
Config.ESXDutyKey='onDuty' -- xPlayer.get(key); nil FAILS CLOSED when duty required
Config.Command='policeplates'
Config.RequestTimeout=30
Config.AcceptedTimeout=60
Config.RequestDistance=3.0
Config.SearchLimit=20
Config.PageSize=20
Config.CharacterRevealInterval=2000 -- milliseconds per letter/digit; hyphen stays fixed
Config.RollDuration=7*Config.CharacterRevealInterval -- derived; 14 seconds by default
Config.RequireNearestCitizen=true -- selected CID must match nearest player, never silently substitute
Config.PlateFormat='AA-00000' -- fixed eight character format; not free-form regex
Config.ReservedPrefixes={'XX','ZZ'}
Config.ReservedPlates={}
Config.MaxGenerateAttempts=12
Config.InteractionDistance=2.5
Config.RequireDeskProximity=false
Config.Desks={} -- vector3(...) from your real MLO
Config.TV={Model='prop_tv_flat_01',RenderTarget='tvscreen',Resolution={width=1280,height=720},RenderDistance=20.0,SpawnProps=true,Screens={
 -- {id='mrpd_registration',coords=vector3(441.0,-981.0,30.7),heading=90.0,bucket=0}
}}
-- All configured same-model TVs share ONE channel. One concurrent roll per channel.
Config.InstallDuration=4000
Config.InstallDistance=2.6
Config.InstallEndDistance=2.3
Config.InstallMaxSpeed=0.5
Config.InstallRequireEmptySeat=true
Config.Item='df_license_plate'
Config.ConsumeItem=true
Config.Inventory='auto' -- auto/ox/qb/custom; ESX needs metadata-capable inventory
Config.InventoryCustomResource=''
Config.VehicleOwnership='owner' -- owner only; custom policy requires custom adapter
Config.Vehicle={
 Profile='auto', -- qb/esx/custom; auto = qb for QB/QBX, esx for ESX
 Table='',Key='',Owner='',Plate='plate',Props='', -- custom SQL identifiers, validated
 -- QB default: player_vehicles, id, citizenid, plate, mods
 -- ESX default: owned_vehicles, df_vehicle_id, owner, plate, vehicle
 -- Persistent ESX key migration is supplied separately; back up before applying.
 RequireIntegrationApproval=true,
 IntegrationsVerified=true, -- verified for DFive QBCore + dfive_cardealer + qb-vehiclekeys
 RequireEntityBinding=false, -- works seamlessly with standard qb-garages while verifying DB ownership & plate lock
 AllowedTypes={automobile=true,bike=true,boat=true},
 MaxPropsBytes=262144
}
Config.GarageAdapter='hooks' -- hooks: dfive_cardealer listens to PlateChanged & local event
Config.KeysAdapter='qb-vehiclekeys' -- auto-supports qb-vehiclekeys & qbx_vehiclekeys gracefully
Config.IntegrationResource='dfive_cardealer' -- durable hook: exports.dfive_cardealer:PlateChanged(payload) -> true
Config.IntegrationEvent='dfive_policeplates:server:plateChanged'
Config.Webhook='' -- server config only; never exposed to NUI
Config.Locale='vi'
Config.Audio={Enabled=true,SoundSet='HUD_FRONTEND_DEFAULT_SOUNDSET',Tick='NAV_UP_DOWN',Complete='SELECT'}
Config.Debug=false
