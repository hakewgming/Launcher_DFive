-- MANUAL ONLY. Back up owned_vehicles and stop garage/vehicle writers FIRST.
-- Inspect SHOW CREATE TABLE owned_vehicles; if it already has a stable unique id,
-- set Config.Vehicle.Key to that column instead of running this example.
-- Do not add a second AUTO_INCREMENT column if your table already has one.
ALTER TABLE owned_vehicles ADD COLUMN df_vehicle_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT, ADD UNIQUE INDEX df_vehicle_id_unique(df_vehicle_id);
-- First resolve duplicate plates; this index must succeed before enabling installs.
-- SELECT plate,COUNT(*) FROM owned_vehicles GROUP BY plate HAVING COUNT(*)>1;
-- ALTER TABLE owned_vehicles ADD UNIQUE INDEX df_plate_unique(plate);
