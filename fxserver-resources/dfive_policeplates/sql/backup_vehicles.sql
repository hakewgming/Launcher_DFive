-- Run BEFORE vehicle schema migrations while vehicle/garage writers are stopped.
-- Full backup via mysqldump remains recommended. This creates timestamped in-DB copies.
DELIMITER $$
DROP PROCEDURE IF EXISTS dfp_backup_vehicles$$
CREATE PROCEDURE dfp_backup_vehicles()
BEGIN
 DECLARE stamp VARCHAR(32);
 SET stamp=DATE_FORMAT(UTC_TIMESTAMP(),'%Y%m%d_%H%i%s');
 IF EXISTS(SELECT 1 FROM information_schema.tables WHERE table_schema=DATABASE() AND table_name='player_vehicles') THEN
  SET @dfp_sql=CONCAT('CREATE TABLE dfp_backup_qb_',stamp,' LIKE player_vehicles'); PREPARE s FROM @dfp_sql; EXECUTE s; DEALLOCATE PREPARE s;
  SET @dfp_sql=CONCAT('INSERT INTO dfp_backup_qb_',stamp,' SELECT * FROM player_vehicles'); PREPARE s FROM @dfp_sql; EXECUTE s; DEALLOCATE PREPARE s;
 END IF;
 IF EXISTS(SELECT 1 FROM information_schema.tables WHERE table_schema=DATABASE() AND table_name='owned_vehicles') THEN
  SET @dfp_sql=CONCAT('CREATE TABLE dfp_backup_esx_',stamp,' LIKE owned_vehicles'); PREPARE s FROM @dfp_sql; EXECUTE s; DEALLOCATE PREPARE s;
  SET @dfp_sql=CONCAT('INSERT INTO dfp_backup_esx_',stamp,' SELECT * FROM owned_vehicles'); PREPARE s FROM @dfp_sql; EXECUTE s; DEALLOCATE PREPARE s;
 END IF;
 SELECT stamp backup_suffix;
END$$
CALL dfp_backup_vehicles()$$
DROP PROCEDURE dfp_backup_vehicles$$
DELIMITER ;
