# Hướng dẫn cài đặt đồng bộ `dfive_cardealer` & `dfive_policeplates` (Dual Fate Roleplay)

Hai resource đã được đổi tên chuẩn hệ sinh thái DFive và đấu nối đồng bộ 2 chiều với nhau cùng `qb-core`, `qb-policejob` và `qb-vehiclekeys`:

- **`dfive_cardealer`**: Showroom bán xe, quản lý tồn kho/nhập xe/doanh thu. Khi bán xe cấp biển tạm `DFxxxxxx` (tự kiểm tra không trùng biển trong `df_plate_registrations`), và tự động cập nhật biển mới trong `df_dealer_sales` + audit log ngay khi người chơi lắp biển số cảnh sát cấp.
- **`dfive_policeplates`**: Hệ thống cấp & đăng ký biển số chính thức (`AA-00000`) cho `qb-policejob` (`job = 'police'`, yêu cầu On-Duty), đồng bộ trực tiếp sang `player_vehicles`, `dfive_cardealer` (`exports['dfive_cardealer']:PlateChanged`) và `qb-vehiclekeys` / `qbx_vehiclekeys`.

---

## Bước 1: Chạy SQL trên MySQL / MariaDB
Import lần lượt 2 file SQL sau vào database QBCore của bạn (bằng HeidiSQL / DBeaver / `mysql` CLI):
1. `fxserver-resources/dfive_cardealer/sql/install.sql`
2. `fxserver-resources/dfive_policeplates/sql/install.sql`

> **Lưu ý:** Bảng `player_vehicles` của QBCore cần có khóa `PRIMARY KEY (id)` và `UNIQUE KEY (plate)` (mặc định QBCore đã có sẵn `plate` index; nếu chưa là UNIQUE thì chạy `ALTER TABLE player_vehicles ADD UNIQUE INDEX uq_player_vehicles_plate (plate);`).

---

## Bước 2: Thêm Item biển số & Job đại lý xe
1. **Thêm item `df_license_plate`**:
   - Nếu dùng `qb-inventory`: copy mục trong `dfive_policeplates/integrations/items_qb.lua` vào `qb-core/shared/items.lua`.
   - Nếu dùng `ox_inventory`: copy mục trong `dfive_policeplates/integrations/items_ox.lua` vào `ox_inventory/data/items.lua` (export đã được đổi sẵn thành `dfive_policeplates.usePlate`).
2. **Kiểm tra job `cardealer`** trong `qb-core/shared/jobs.lua` (mặc định QBCore đã có job `cardealer` grade `0..4`).

---

## Bước 3: Thứ tự `ensure` trong `server.cfg`
Chép 2 thư mục `dfive_cardealer` và `dfive_policeplates` vào `resources/[dfive]/`, sau đó đảm bảo thứ tự trong `server.cfg`:

```cfg
ensure oxmysql
ensure dfive_bridge
ensure qb-core
ensure qb-policejob
ensure qb-vehiclekeys

# Hệ thống đại lý xe & cấp biển số cảnh sát DFive (đồng bộ 2 chiều)
ensure dfive_cardealer
ensure dfive_policeplates
```

---

## Bước 4: Quyền Admin & Lệnh sử dụng
- **Admin ACE (tùy chọn trong `server.cfg`):**
  ```cfg
  add_ace group.admin df.cardealer.admin allow
  add_ace group.admin dfpoliceplates.admin allow
  ```
- **Đại lý xe (`job = cardealer`, On-Duty):** đứng tại showroom PDM hoặc gõ `/cardealer`.
- **Cảnh sát (`job = police`, On-Duty):** gõ `/policeplates` để mở bảng cấp biển số cho công dân ở gần.
- **Export tra cứu cho `qb-policejob` / MDT:**
  - `exports['dfive_policeplates']:GetVehiclePlateInfo(plate)` → trả về hồ sơ đăng ký (chủ xe, cán bộ cấp, biển cũ/mới, thời gian lắp).
  - `exports['dfive_policeplates']:ResolvePlate(oldPlate)` → truy ngược biển cũ sang biển mới nhất.
