# dfive_policeplates · 1.2.0 RC3

Resource quay biển số định danh cho QBCore, Qbox và ESX Legacy. Lua 5.4, NUI/DUI thuần, oxmysql, OneSync. Không cần npm build hay ox_lib.

**Đây là bản tích hợp để chạy staging, chưa được chứng nhận production-ready.** Source có logic thực tế, không dùng dữ liệu mẫu trong FiveM. Chưa có FXServer, database MySQL thực, framework, inventory và MLO của server đích để nghiệm thu tích hợp. Các phần bắt buộc do server đích quyết định được nêu dưới đây.

## 1. Cài đặt

1. Giải nén thư mục `dfive_policeplates` đúng tên vào resources. Giữ nguyên tên resource vì item ox_inventory trỏ tới export theo tên này.
2. Sao lưu database bằng công cụ quản trị hoặc mysqldump. Dừng garage và mọi tiến trình ghi xe trước khi thay đổi schema. Có thể chạy `sql/backup_vehicles.sql` để tạo bản sao bảng xe trong cùng database; đây không thay thế backup ngoài máy chủ. Kiểm tra số dòng và bản backup trước khi tiếp tục.
3. Cài mới: import `sql/install.sql` bằng MySQL client hỗ trợ DELIMITER. Từ RC1: import `sql/002_rc1_to_rc2.sql`. Không chạy migration xe tự động. Engine InnoDB, utf8mb4, MySQL 8 / MariaDB 10.6+ với JSON_SET và foreign keys. Bắt buộc strict SQL mode, foreign_key_checks và múi giờ UTC trên tất cả connection MySQL (đặt default_time_zone='+00:00' trong cấu hình MySQL và khởi động lại pool); khởi động sẽ kiểm tra các giá trị mặc định toàn cục. Không sửa SQL mode/FK riêng trên connection pool.
4. Đăng ký item theo `integrations/items_ox.lua` hoặc `integrations/items_qb.lua`. Đây là đoạn để **gộp vào item registry**, không phải script độc lập. Chỉ chọn đúng inventory đang sử dụng. Chép icon `html/assets/icons/df_license_plate.svg` vào thư mục images của inventory. Nếu inventory chỉ đọc PNG, chuyển SVG sang PNG rồi đổi tên image tương ứng. Ox: consume=0, stack=false; QB: unique=true. Không để inventory tự tiêu thụ item lúc use.
5. Với ox_inventory, thêm tooltip mapping `integrations/ox_tooltip_client.lua` vào client resource tích hợp. Stock qb-inventory hiển thị `info`; nhãn Việt hóa tùy phiên bản inventory. Schema metadata có plate, plateId, ownerCitizenId, ownerName, issuedBy, issuedByName, issuedAt, status, statusLabel và deliveryToken nội bộ.
6. Sửa `config.lua`: job, grade, duty, desk, TV và schema xe. TV/desk mặc định **rỗng**, không sử dụng tọa độ mẫu cho MLO thật. Mỗi screen có id, coords=vector3(...), heading và bucket. Default SpawnProps=true: resource tạo TV local cho từng client. Nếu MLO có sẵn TV, đặt false.
7. Cấu hình quyền Admin bằng ACE, ví dụ `add_ace group.admin dfpoliceplates.admin allow`. Không cấp ACE cho tất cả người chơi.
8. Thứ tự ensure: oxmysql → framework → inventory → garage/keys → dfive_policeplates → resource tích hợp garage. Bật OneSync trong server config. Restart resource sau khi đổi schema/framework/config tĩnh.

Ví dụ TV (**phải thay tọa độ theo MLO**):
```lua
Config.TV.Screens={
 {id='mrpd_registration',coords=vector3(441.0,-981.0,30.7),heading=90.0,bucket=0}
}
```

## 2. Liên kết xe và garage bắt buộc

Default QB/QBX sử dụng `player_vehicles(id,citizenid,plate,mods)`. ESX sử dụng `owned_vehicles(df_vehicle_id,owner,plate,vehicle)`. Bảng tùy biến dùng Config.Vehicle.Table/Key/Owner/Plate/Props; tên cột chỉ cho phép ký tự identifier SQL, không nhận từ NUI.

Khóa xe và plate phải có UNIQUE index riêng. Nếu ESX đã có khóa id ổn định, dùng cột đó. Nếu chưa có, xem `sql/vehicle_esx_example.sql` sau khi backup; không thêm AUTO_INCREMENT thứ hai. Schema kiểm tra thất bại sẽ khóa chức năng lắp, các tính năng nghiệp vụ khác vẫn hoạt động.

Sau khi garage đã spawn **xe thuộc sở hữu từ hồ sơ database xác thực**, gọi từ code SERVER của garage:
```lua
exports['dfive_policeplates']:BindVehicle(networkId, databaseVehicleId)
```
Không mở network event cho client tự gọi hộ export này. Gọi lại ở mọi lần spawn và sau restart resource khi bind các xe đang tồn tại từ dữ liệu server đáng tin cậy. Binding được xóa khi entity bị xóa; thay net ID cần binding mới, ID database vẫn giữ nguyên. Không đặt `RequireEntityBinding=false` trên máy chủ production.

Tích hợp garage, impound, trunk/glovebox và keys khác nhau giữa từng server. Gói cung cấp hợp đồng hook `integrations/plate_changed_example.lua`: triển khai export `PlateChanged(payload)` trong resource tích hợp và gán Config.IntegrationResource. Payload chứa registrationId, owner, oldPlate, newPlate, vehicleId, vehicleTable. Hook phải idempotent theo registrationId và trả true **sau khi cập nhật bền vững**. Job hook chưa xác nhận được giữ trong df_plate_integrations, retry mỗi 30 giây tối đa 20 lần; Admin có thể retry tiếp từ UI sau khi sửa lỗi. Không dùng file ví dụ nguyên trạng để chứng nhận hoàn thành tích hợp; file chủ động trả false.

Đối với qb-vehiclekeys có thể đặt Config.KeysAdapter='qb-vehiclekeys'; client nhận quyền trên biển mới qua API sự kiện tương ứng. Quyền cũ/cache keys, garage, impound và các API keys tùy biến cần hook server đích. Qbox vehiclekeys dùng entity/VIN cần hook riêng, không giả định tương thích qb-vehiclekeys.

Exports server hỗ trợ:
- `BindVehicle(netId, vehicleId)` xác thực liên kết xe thật.
- `ResolvePlate(oldPlate)` tra chuỗi lịch sử biển → biển hiện tại; garage có thể dùng khi xử lý dữ liệu cũ. Không ghi đè props cũ từ save queue sau khi đổi biển.
- `RegistrationByPlate(plate)` tra hồ sơ và trạng thái thu hồi, dành cho MDT/Police.

Sau khi chạy đủ bài nghiệm thu garage/keys/impound và thử restart, đặt `Config.Vehicle.IntegrationsVerified=true`. Mặc định `RequireIntegrationApproval=true` và verified=false **chủ động chặn lắp biển** cho tới khi server đích được tích hợp. Không có adapter chung nào bảo đảm an toàn cho mọi resource garage không được cung cấp.

## 3. Sử dụng

Police vào ca → `/policeplates` hoặc E tại desk → tìm tên/Citizen ID → xem server ID, online, khoảng cách và số hồ sơ → chọn đúng công dân → gửi lời mời. Công dân xác nhận trong 30 giây để server tự quay ngay. Ra ngoài phạm vi, đổi bucket, off-duty hoặc disconnect sẽ hủy yêu cầu chưa cấp.

Server chọn TV đã cấu hình gần Police nhất và tự quay khi công dân xác nhận. Server cấp biển dưới dạng string AA-00000, khóa request, UNIQUE plate/request, lưu đăng ký + delivery + session + audit trong một transaction rồi mới broadcast animation. Kết quả không lấy từ client. TV cùng model dùng **một kênh chung**; hệ thống từ chối phiên đồng thời, không giả vờ màn hình độc lập. Có thể đặt nhiều TV cùng nội dung. Mỗi bucket truy xuất snapshot đúng bucket.

Công dân nhận item hoặc `/dfplateclaim` để thử lại. Sử dụng item → đứng đầu/đuôi xe → E → animation/progress 4 giây → X để hủy. Server kiểm tra thời gian, khoảng cách, loại xe, tốc độ, driver seat, item/token, chủ xe, binding ổn định và khóa thao tác. Không tin callback progress từ client.

Lắp thành công cập nhật trường plate chính và JSON_SET($.plate) trong cùng giao dịch, bảo toàn tuning. Có bản snapshot props/biển cũ trong df_plate_vehicle_history. Điều kiện props/biển cũ kiểm soát xung đột garage lưu cùng lúc; nếu xung đột sẽ rollback để người chơi thử lại. Sau commit mới consume item và đồng bộ statebag tới client. Item sao chép không thể dùng hồ sơ đã installed lần nữa; lỗi remove được ghi và dọn lại khi chủ sở hữu đối soát. ConsumeItem=false giữ item như chứng từ; metadata là snapshot, hồ sơ database quyết định tính hợp lệ.

Senior/Boss: lịch sử, thu hồi hồ sơ. Thu hồi không giải phóng định danh và không tự xóa biển đã gắn trên xe; MDT phải kiểm tra status để thực thi chính sách. Admin: đối soát giao item, retry hook, chỉnh timeout qua UI. Giá trị này lưu runtime-settings.json, không chứa secret. Các cấu hình tĩnh khác chỉnh config.lua.

## 4. Giao item và khôi phục

Luồng: pending_delivery → processing trước AddItem → delivered. AddItem trả false rõ ràng cho phép retry; exception/crash ở cửa sổ không chắc chắn không tự cấp lại. Restart chuyển processing → reconcile. Nếu item có đúng plateId + deliveryToken còn ở inventory chủ, hệ thống nhận diện và đánh dấu delivered mà không AddItem.

Item có thể đã chuyển sang stash hoặc inventory lưu riêng nên không được suy diễn “không thấy trong túi = chưa cấp”. Admin kiểm tra tất cả kho liên quan và backup trước khi đánh dấu pending_delivery hoặc delivered; nhập lý do được lưu audit. Đây là giới hạn giao dịch phân tán giữa SQL và inventory, không có cam kết exactly-once xuyên mọi inventory.

Restart hủy request chưa hoàn tất (không cấp ngầm), giữ registration/session/delivery. Session đã lưu vẫn có kết quả; TV tái dựng từ elapsed tính bằng đồng hồ MySQL + ước lượng RTT/2. Tất cả client có cùng session/kết quả, độ lệch hiển thị vẫn phụ thuộc jitter và FPS; không bảo đảm frame lock tuyệt đối. Khi vào vùng giữa animation, client bắt kịp tiến độ; phiên hết 14 giây hiển thị kết quả ngay.

## 5. Preview và kiểm thử

Từ thư mục resource:
```sh
python3 -m http.server 8080
```
Mở `http://localhost:8080/browser-preview/dashboard.html` và `http://localhost:8080/browser-preview/tv.html`. Có thể mở hai file HTML trực tiếp nếu trình duyệt cho phép JS local. Preview dùng dữ liệu minh họa được đánh dấu; chỉ kích hoạt bằng ?preview=1 ở ngoài NUI. Production HTTPS không tự chuyển sang demo. Không có dữ liệu giả thay thế callback server lỗi.

Kiểm thử có thể chạy lại:
```sh
lua5.4 tests/unit.lua
lua5.4 tests/auto_roll.lua
node tests/ui.test.cjs
python3 tests/transactions.py
```
Xem `TEST_REPORT.md` và `TEST_MATRIX.md` để phân biệt kiểm thử tự động, mô hình SQL và ca còn phải chạy trên server thật. Browser binary/FXServer/MySQL đích không có trong môi trường bàn giao; chưa xác nhận visual QA, FPS, resmon hoặc tương thích MLO thực.

## 6. Giới hạn tương thích

- ESX duty phải được integration lưu boolean vào xPlayer.get(Config.ESXDutyKey). Thiếu giá trị = từ chối khi RequireOnDuty=true; không mặc định mọi ESX police on-duty.
- ESX inventory nguyên bản không giữ metadata riêng từng item: dùng ox_inventory hoặc custom adapter triển khai PlateSlots/AddPlate/RemovePlate. Không hỗ trợ item đếm đơn giản không metadata.
- QB/QBX character SQL mặc định players/charinfo; ESX users/firstname/lastname. Schema khác cần sửa bridge tương ứng. Không dùng tên hiển thị làm khóa.
- TV model/render target thực tế phải thử tại MLO. Nếu có resource khác cùng chiếm tvscreen, cần phối hợp hoặc custom streamed model/target riêng. Bản này hỗ trợ kênh chung, **không kèm model tùy biến cho TV có nội dung độc lập**.
- Mặc định chỉ cho automobile; xe dài/đặc biệt, bike/boat cần chỉnh giới hạn đầu/đuôi và AllowedTypes rồi kiểm thử. Server dùng heading projection, client dùng bones/model bounds.
- Font DrawText3D nguyên bản GTA có thể thiếu glyph Việt; NUI/DUI dùng font hệ thống. Âm thanh live dùng soundset GTA, browser preview dùng oscillator nhẹ và cần click để cho phép audio.
- Không thể bảo đảm chống resource server bên ngoài ghi đè biển/props sau commit; integration phải dọn save queues và caches.
- Một FXServer duy nhất phải sở hữu các bảng hệ thống đang hoạt động. Không hỗ trợ nhiều FXServer ghi chung các bảng này; khóa thực thi đang ở process, trạng thái bền vững ở database.
- Webhook là best effort, audit database là dữ liệu chuẩn; webhook lỗi không rollback nghiệp vụ đã commit.

Tài liệu API đã đối chiếu: Cfx DUI https://docs.fivem.net/docs/scripting-manual/nui-development/dui/ ; Qbox server exports https://docs.qbox.re/resources/qbx_core/exports/server ; qb-inventory https://qbcore.org/docs/qbcore-resources/qb-inventory ; oxmysql transaction https://overextended.dev/docs/oxmysql/Functions/transaction . Không có chứng nhận tương thích theo version cài thực tế.
