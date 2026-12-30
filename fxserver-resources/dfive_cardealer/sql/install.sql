-- MySQL 8 / MariaDB 10.6+, InnoDB. Run entire file including DELIMITER blocks.
CREATE TABLE IF NOT EXISTS df_dealer_accounts (
 id TINYINT PRIMARY KEY, balance BIGINT NOT NULL DEFAULT 0, CHECK(balance >= 0)
) ENGINE=InnoDB;
INSERT IGNORE INTO df_dealer_accounts VALUES(1,0);
CREATE TABLE IF NOT EXISTS df_dealer_vehicles (
 model VARCHAR(64) PRIMARY KEY, label VARCHAR(100) NOT NULL, brand VARCHAR(64) NOT NULL,
 category VARCHAR(32) NOT NULL, wholesale BIGINT NOT NULL, retail BIGINT NOT NULL, suggested BIGINT NOT NULL DEFAULT 0,
 image VARCHAR(255) NOT NULL DEFAULT 'assets/vehicle.svg', supply INT NOT NULL DEFAULT 0,
 cooldown INT NOT NULL DEFAULT 30, permission VARCHAR(32) NOT NULL DEFAULT 'import',
 active BOOLEAN NOT NULL DEFAULT 1, last_import BIGINT NOT NULL DEFAULT 0,
 CHECK(wholesale > 0 AND retail > 0 AND supply >= 0)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_inventory (
 model VARCHAR(64) PRIMARY KEY, quantity INT NOT NULL DEFAULT 0, reserved INT NOT NULL DEFAULT 0,
 incoming INT NOT NULL DEFAULT 0, sold INT NOT NULL DEFAULT 0, cost_value BIGINT NOT NULL DEFAULT 0,
 FOREIGN KEY(model) REFERENCES df_dealer_vehicles(model),
 CHECK(quantity >= 0 AND reserved >= 0 AND reserved <= quantity AND incoming >= 0 AND cost_value >= 0)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_import_orders (
 id CHAR(36) PRIMARY KEY, model VARCHAR(64) NOT NULL, quantity INT NOT NULL, unit_cost BIGINT NOT NULL,
 total BIGINT NOT NULL, actor VARCHAR(100) NOT NULL, note VARCHAR(255) NOT NULL DEFAULT '',
 status VARCHAR(32) NOT NULL, due_at BIGINT NOT NULL, created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
 FOREIGN KEY(model) REFERENCES df_dealer_vehicles(model), INDEX(status,due_at)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_sales (
 id CHAR(36) PRIMARY KEY, request_id VARCHAR(64) NOT NULL UNIQUE,
 model VARCHAR(64) NOT NULL, price BIGINT NOT NULL, cost BIGINT NOT NULL DEFAULT 0,
 buyer VARCHAR(100) NOT NULL, buyer_name VARCHAR(100) NOT NULL, seller VARCHAR(100) NOT NULL,
 seller_name VARCHAR(100) NOT NULL, method VARCHAR(16) NOT NULL, status VARCHAR(32) NOT NULL,
 approved_by VARCHAR(100), plate VARCHAR(8) NOT NULL UNIQUE, vehicle_id INT,
 expires_at BIGINT NOT NULL, delivered BOOLEAN NOT NULL DEFAULT 0,
 created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP, completed_at TIMESTAMP NULL,
 FOREIGN KEY(model) REFERENCES df_dealer_vehicles(model),
 INDEX(buyer), INDEX(seller), INDEX(status,created_at), INDEX(completed_at)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_transactions (
 id BIGINT AUTO_INCREMENT PRIMARY KEY, txid CHAR(36) NOT NULL, step VARCHAR(32) NOT NULL,
 state VARCHAR(16) NOT NULL, detail LONGTEXT, updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
 UNIQUE KEY(txid,step), INDEX(state)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_price_history (
 id CHAR(36) PRIMARY KEY, model VARCHAR(64) NOT NULL, old_price BIGINT NOT NULL, new_price BIGINT NOT NULL,
 actor VARCHAR(100) NOT NULL, approver VARCHAR(100), status VARCHAR(16) NOT NULL,
 created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP, FOREIGN KEY(model) REFERENCES df_dealer_vehicles(model)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_employees (
 identifier VARCHAR(100) PRIMARY KEY, name VARCHAR(100) NOT NULL, blocked BOOLEAN NOT NULL DEFAULT 0,
 permissions LONGTEXT, updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_audit_logs (
 id BIGINT AUTO_INCREMENT PRIMARY KEY, txid VARCHAR(64), actor VARCHAR(100) NOT NULL,
 action VARCHAR(64) NOT NULL, detail LONGTEXT NOT NULL, created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
 INDEX(txid), INDEX(actor), INDEX(created_at)
) ENGINE=InnoDB;
CREATE TABLE IF NOT EXISTS df_dealer_fundings (
 id CHAR(36) PRIMARY KEY, actor VARCHAR(100) NOT NULL, amount BIGINT NOT NULL,
 status VARCHAR(16) NOT NULL DEFAULT 'Processing', created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB;
DELIMITER $$
DROP TRIGGER IF EXISTS df_audit_no_update$$
CREATE TRIGGER df_audit_no_update BEFORE UPDATE ON df_dealer_audit_logs FOR EACH ROW
BEGIN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Audit log is append-only'; END$$
DROP TRIGGER IF EXISTS df_audit_no_delete$$
CREATE TRIGGER df_audit_no_delete BEFORE DELETE ON df_dealer_audit_logs FOR EACH ROW
BEGIN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Audit log is append-only'; END$$
DROP PROCEDURE IF EXISTS df_dealer_import$$
CREATE PROCEDURE df_dealer_import(IN tx CHAR(36), IN m VARCHAR(64), IN qty INT, IN who VARCHAR(100), IN memo VARCHAR(255), IN delay_seconds INT, IN internal_bank BOOLEAN)
BEGIN
 DECLARE cost BIGINT; DECLARE stock INT; DECLARE last_at BIGINT; DECLARE cd INT; DECLARE bal BIGINT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT wholesale,supply,last_import,cooldown INTO cost,stock,last_at,cd FROM df_dealer_vehicles WHERE model=m AND active=1 FOR UPDATE;
 IF cost IS NULL OR qty < 1 OR qty > 100 OR stock < qty OR UNIX_TIMESTAMP()-last_at < cd THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Danh mục, số lượng hoặc cooldown không hợp lệ'; END IF;
 IF internal_bank THEN
 SELECT balance INTO bal FROM df_dealer_accounts WHERE id=1 FOR UPDATE;
 IF bal < cost*qty THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Không đủ vốn kinh doanh'; END IF;
 UPDATE df_dealer_accounts SET balance=balance-cost*qty WHERE id=1;
 END IF;
 INSERT INTO df_dealer_import_orders(id,model,quantity,unit_cost,total,actor,note,status,due_at) VALUES(tx,m,qty,cost,cost*qty,who,memo,'Processing',UNIX_TIMESTAMP()+delay_seconds);
 UPDATE df_dealer_vehicles SET supply=supply-qty,last_import=UNIX_TIMESTAMP() WHERE model=m;
 UPDATE df_dealer_inventory SET incoming=incoming+qty WHERE model=m;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,who,'import_reserved',JSON_OBJECT('model',m,'qty',qty,'cost',cost*qty));
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_arrive$$
CREATE PROCEDURE df_dealer_arrive(IN tx CHAR(36))
BEGIN
 DECLARE st VARCHAR(32); DECLARE m VARCHAR(64); DECLARE qty INT; DECLARE val BIGINT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,model,quantity,total INTO st,m,qty,val FROM df_dealer_import_orders WHERE id=tx FOR UPDATE;
 IF st='In Transit' THEN
 UPDATE df_dealer_inventory SET incoming=incoming-qty,quantity=quantity+qty,cost_value=cost_value+val WHERE model=m;
 UPDATE df_dealer_import_orders SET status='Completed' WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,'system','import_arrived',m);
 END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_reserve$$
CREATE PROCEDURE df_dealer_reserve(IN tx CHAR(36), IN req VARCHAR(64), IN m VARCHAR(64), IN val BIGINT, IN buyer_id VARCHAR(100), IN buyer_label VARCHAR(100), IN seller_id VARCHAR(100), IN seller_label VARCHAR(100), IN pay VARCHAR(16), IN tag VARCHAR(8), IN expiry BIGINT, IN needs_approval BOOLEAN)
BEGIN
 DECLARE qty INT; DECLARE held INT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT quantity,reserved INTO qty,held FROM df_dealer_inventory WHERE model=m FOR UPDATE;
 IF qty IS NULL OR qty-held < 1 THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Xe đã hết hàng'; END IF;
 INSERT INTO df_dealer_sales(id,request_id,model,price,buyer,buyer_name,seller,seller_name,method,status,plate,expires_at)
 VALUES(tx,req,m,val,buyer_id,buyer_label,seller_id,seller_label,pay,IF(needs_approval,'Pending','Awaiting Payment'),tag,expiry);
 UPDATE df_dealer_inventory SET reserved=reserved+1 WHERE model=m;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,seller_id,'quote',JSON_OBJECT('buyer',buyer_id,'price',val,'model',m));
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_cancel$$
CREATE PROCEDURE df_dealer_cancel(IN tx CHAR(36), IN who VARCHAR(100))
BEGIN
 DECLARE st VARCHAR(32); DECLARE m VARCHAR(64);
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,model INTO st,m FROM df_dealer_sales WHERE id=tx FOR UPDATE;
 IF st IN ('Pending','Awaiting Payment') THEN
 UPDATE df_dealer_inventory SET reserved=reserved-1 WHERE model=m;
 UPDATE df_dealer_sales SET status='Cancelled' WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,who,'cancel',m);
 END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_complete$$
CREATE PROCEDURE df_dealer_complete(IN tx CHAR(36), IN internal_bank BOOLEAN)
BEGIN
 DECLARE st VARCHAR(32); DECLARE m VARCHAR(64); DECLARE val BIGINT; DECLARE qty INT; DECLARE cv BIGINT; DECLARE c BIGINT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,model,price INTO st,m,val FROM df_dealer_sales WHERE id=tx FOR UPDATE;
 IF st='Processing' THEN
 IF NOT EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='charge' AND state='applied') OR NOT EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='ownership' AND state='applied') THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Thiếu xác nhận thanh toán hoặc quyền sở hữu'; END IF;
 SELECT quantity,cost_value INTO qty,cv FROM df_dealer_inventory WHERE model=m FOR UPDATE;
 SET c=FLOOR(cv/qty);
 UPDATE df_dealer_inventory SET quantity=quantity-1,reserved=reserved-1,sold=sold+1,cost_value=cost_value-c WHERE model=m;
 IF internal_bank THEN UPDATE df_dealer_accounts SET balance=balance+val WHERE id=1; END IF;
 UPDATE df_dealer_sales SET status='Completed',cost=c,completed_at=CURRENT_TIMESTAMP WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,'system','sale_completed',JSON_OBJECT('price',val,'cost',c));
 END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_fund$$
CREATE PROCEDURE df_dealer_fund(IN tx CHAR(36))
BEGIN
 DECLARE val BIGINT; DECLARE st VARCHAR(16);
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT amount,status INTO val,st FROM df_dealer_fundings WHERE id=tx FOR UPDATE;
 IF st='Processing' AND EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='deposit' AND state='applied') THEN
 UPDATE df_dealer_accounts SET balance=balance+val WHERE id=1;
 UPDATE df_dealer_fundings SET status='Completed' WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,'system','funds_deposited',val);
 END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_refund_begin$$
CREATE PROCEDURE df_dealer_refund_begin(IN tx CHAR(36), IN internal_bank BOOLEAN)
BEGIN
 DECLARE st VARCHAR(32); DECLARE val BIGINT; DECLARE used BOOLEAN; DECLARE bal BIGINT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,price,delivered INTO st,val,used FROM df_dealer_sales WHERE id=tx FOR UPDATE;
 IF st='Completed' AND used=0 THEN
 IF internal_bank THEN
 SELECT balance INTO bal FROM df_dealer_accounts WHERE id=1 FOR UPDATE;
 IF bal < val THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Không đủ vốn hoàn tiền'; END IF;
 UPDATE df_dealer_accounts SET balance=balance-val WHERE id=1;
 END IF;
 UPDATE df_dealer_sales SET status='Refunding' WHERE id=tx;
 ELSEIF st <> 'Refunding' THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Chỉ hoàn xe chưa nhận'; END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_refund_finish$$
CREATE PROCEDURE df_dealer_refund_finish(IN tx CHAR(36))
BEGIN
 DECLARE st VARCHAR(32); DECLARE m VARCHAR(64); DECLARE c BIGINT;
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,model,cost INTO st,m,c FROM df_dealer_sales WHERE id=tx FOR UPDATE;
 IF st='Refunding' AND EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='refund' AND state='applied') AND EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='revoke' AND state='applied') THEN
 UPDATE df_dealer_inventory SET quantity=quantity+1,sold=sold-1,cost_value=cost_value+c WHERE model=m;
 UPDATE df_dealer_sales SET status='Refunded' WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,'system','refund_completed',m);
 END IF;
 COMMIT;
END$$
DROP PROCEDURE IF EXISTS df_dealer_abort_unpaid$$
CREATE PROCEDURE df_dealer_abort_unpaid(IN tx CHAR(36))
BEGIN
 DECLARE st VARCHAR(32); DECLARE m VARCHAR(64);
 DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
 START TRANSACTION;
 SELECT status,model INTO st,m FROM df_dealer_sales WHERE id=tx FOR UPDATE;
 IF st='Processing' AND EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='charge' AND state='failed') AND NOT EXISTS(SELECT 1 FROM df_dealer_transactions WHERE txid=tx AND step='ownership') THEN
 UPDATE df_dealer_inventory SET reserved=reserved-1 WHERE model=m;
 UPDATE df_dealer_sales SET status='Cancelled' WHERE id=tx;
 INSERT INTO df_dealer_audit_logs(txid,actor,action,detail) VALUES(tx,'system','payment_rejected_release',m);
 END IF;
 COMMIT;
END$$
DELIMITER ;
