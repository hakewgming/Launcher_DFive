-- BACKUP database first. For an existing RC1 installation.

CREATE TABLE IF NOT EXISTS df_plate_schema(name VARCHAR(32) PRIMARY KEY,version INT NOT NULL);
CREATE TABLE IF NOT EXISTS df_plate_truth(id TINYINT PRIMARY KEY) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
INSERT IGNORE INTO df_plate_truth(id) VALUES (1);
CREATE TABLE IF NOT EXISTS df_plate_assertions(id CHAR(36) PRIMARY KEY,ok TINYINT NOT NULL,FOREIGN KEY(ok) REFERENCES df_plate_truth(id)) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS df_plate_integrations(registration_id CHAR(36) PRIMARY KEY,status VARCHAR(20) NOT NULL DEFAULT 'pending',attempts INT NOT NULL DEFAULT 0,item_cleanup TINYINT NOT NULL DEFAULT 0,last_error VARCHAR(255),updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
DELIMITER $$
DROP PROCEDURE IF EXISTS dfp_migrate_002$$
CREATE PROCEDURE dfp_migrate_002()
BEGIN
 IF NOT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='df_plate_registrations' AND column_name='request_id') THEN
  ALTER TABLE df_plate_registrations ADD request_id CHAR(36) NULL, ADD UNIQUE INDEX uq_request(request_id);
 END IF;
 IF NOT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='df_plate_registrations' AND column_name='install_token') THEN
  ALTER TABLE df_plate_registrations ADD install_token CHAR(36) NULL;
 END IF;
 IF NOT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='df_plate_registrations' AND column_name='old_plate') THEN
  ALTER TABLE df_plate_registrations ADD old_plate VARCHAR(16) NULL;
 END IF;
 IF NOT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='df_plate_sessions' AND column_name='duration_ms') THEN
  ALTER TABLE df_plate_sessions ADD duration_ms INT NOT NULL DEFAULT 1600, ADD bucket INT NOT NULL DEFAULT 0;
 END IF;
 IF NOT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='df_plate_vehicle_history' AND column_name='props_snapshot') THEN
  ALTER TABLE df_plate_vehicle_history ADD props_snapshot LONGTEXT NULL;
 END IF;
 UPDATE df_plate_deliveries SET status='pending_delivery' WHERE status='pending';
 INSERT INTO df_plate_schema(name,version) VALUES ('core',2) ON DUPLICATE KEY UPDATE version=2;
END$$
CALL dfp_migrate_002()$$
DROP PROCEDURE dfp_migrate_002$$
DELIMITER ;
