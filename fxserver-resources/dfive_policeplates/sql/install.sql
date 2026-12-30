CREATE TABLE IF NOT EXISTS df_plate_registrations (
 id CHAR(36) PRIMARY KEY,plate_number VARCHAR(8) NOT NULL UNIQUE,owner_identifier VARCHAR(100) NOT NULL,owner_name_snapshot VARCHAR(150) NOT NULL,issued_by_identifier VARCHAR(100) NOT NULL,issued_by_name_snapshot VARCHAR(150) NOT NULL,status VARCHAR(32) NOT NULL DEFAULT 'unassigned',vehicle_id VARCHAR(100) NULL,issued_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),installed_at DATETIME(3),revoked_at DATETIME(3),created_at DATETIME(3) DEFAULT CURRENT_TIMESTAMP(3),updated_at DATETIME(3) DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),INDEX(owner_identifier),INDEX(status),INDEX(vehicle_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS df_plate_requests (
 request_id CHAR(36) PRIMARY KEY,officer_identifier VARCHAR(100) NOT NULL,target_identifier VARCHAR(100) NOT NULL,status VARCHAR(24) NOT NULL,expires_at DATETIME NOT NULL,accepted_at DATETIME NULL,created_at DATETIME DEFAULT CURRENT_TIMESTAMP,INDEX(target_identifier,status),INDEX(officer_identifier)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS df_plate_history (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,registration_id CHAR(36),actor_identifier VARCHAR(100),target_identifier VARCHAR(100),action VARCHAR(50) NOT NULL,old_value TEXT,new_value TEXT,reason VARCHAR(255),created_at DATETIME DEFAULT CURRENT_TIMESTAMP,INDEX(registration_id),INDEX(created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS df_plate_deliveries (
 delivery_id CHAR(36) PRIMARY KEY,registration_id CHAR(36) NOT NULL UNIQUE,owner_identifier VARCHAR(100) NOT NULL,status VARCHAR(30) NOT NULL,attempts INT NOT NULL DEFAULT 0,delivered_at DATETIME NULL,created_at DATETIME DEFAULT CURRENT_TIMESTAMP,FOREIGN KEY(registration_id) REFERENCES df_plate_registrations(id),INDEX(owner_identifier,status)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS df_plate_sessions (
 session_id CHAR(36) PRIMARY KEY,screen_id VARCHAR(100) NOT NULL,registration_id CHAR(36) NOT NULL,started_at DATETIME(3),completed_at DATETIME(3),status VARCHAR(30),created_at DATETIME DEFAULT CURRENT_TIMESTAMP,INDEX(screen_id,created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;


-- Apply after backing up vehicle tables and testing on staging.
CREATE TABLE IF NOT EXISTS df_plate_vehicle_history (
 id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
 registration_id CHAR(36) NOT NULL, vehicle_table VARCHAR(64) NOT NULL,
 vehicle_key VARCHAR(100) NOT NULL, old_plate VARCHAR(16) NOT NULL,
 new_plate VARCHAR(16) NOT NULL, actor_identifier VARCHAR(100) NOT NULL,
 created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
 INDEX(vehicle_table,vehicle_key), INDEX(old_plate), INDEX(new_plate)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;




-- RC2 MIGRATION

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
