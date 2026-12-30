# dfive_cardealer · Dual Fate Roleplay

Resource FiveM: quản lý nhập xe, kho, giá bán, báo giá được khách xác nhận, đăng ký quyền sở hữu, doanh thu và audit. NUI React 18 / TypeScript / Vite, tiếng Việt, Inter và ảnh lưu nội bộ. Màu #C5EE7A / #111A17.

## Cài đặt

1. Giải nén thư mục `dfive_cardealer` vào `resources/[dual-fate]/`. Giữ nguyên tên resource.
2. Bật OneSync. Chuẩn bị oxmysql, **một** framework và garage đang hoạt động. Chạy toàn bộ `sql/install.sql` trong database server, bằng client hỗ trợ `DELIMITER` (HeidiSQL, DBeaver, mysql). Có stored procedures và triggers; user SQL cần quyền tạo các đối tượng này lúc cài. Dùng MySQL 8 hoặc MariaDB 10.6 trở lên.
3. Tạo job `cardealer` trong framework. Grade: 0 học việc, 1 bán hàng, 2 thương lượng, 3 quản lý, 4 chủ. Cấu hình `Config.Job` nếu job của server khác. Bật on-duty khi `RequireDuty=true`. Job được quản lý bởi framework; bảng nhân viên của resource chỉ lưu quyền ghi đè và trạng thái chặn.
4. Chỉnh `config.lua`: framework auto/manual, showroom, garage thật, NPC, chế độ nhập, banking, keys. `DefaultGarage='pillboxgarage'` là giá trị mẫu cho QB; **phải đổi sang ID garage thực của server**, đặc biệt trên QBX/ESX. Không tự động sửa database của garage.
5. Start framework, garage/keys/banking và oxmysql trước `ensure dfive_cardealer`. Xem dòng `Ready` trên console. Nếu adapter/schema/SQL thiếu, giao dịch bị khóa và có lỗi trên console.
6. Trong game dùng `/cardealer` hoặc phím E tại vị trí PDM. Quản lý grade 3+ vào Doanh thu → Nạp vốn. Mặc định vốn bằng 0, không tự tạo tiền miễn phí.
7. Cấp ACE admin nếu cần chỉnh danh mục/đối soát: `add_ace group.admin df.cardealer.admin allow`. Các role vẫn có kiểm tra khoảng cách showroom. Command `/dealerresolve` dùng ACE `command.dealerresolve` để mở menu; quyền thao tác thực sự do server kiểm tra lại.

`web/dist` đã build sẵn, không cần Node khi chạy FiveM. Có thể bỏ thư mục source web, tests, docs trên máy vận hành nếu giữ dist và các file Lua/SQL cần thiết. Không đổi tên hay xóa thư mục resource đang có giao dịch dang dở.

## Luồng sử dụng

- **Nhập xe:** chọn mẫu từ danh mục server → số lượng → xem tổng chi phí → xác nhận. Không có ô tự nhập spawncode/giá vốn cho nhân viên. `instant` nhận ngay; `delivery` theo `due_at` lưu DB. Nếu offline lúc đến hạn, worker nhận hàng sau khi resource start lại. Nhà cung cấp có lượng hữu hạn; admin bổ sung trong Cấu hình.
- **Kho:** số lượng vật lý, khả dụng (=quantity-reserved), giữ chỗ, đang nhập và đã bán. Giá vốn bình quân gia quyền; không lấy giá nhập mới ghi đè giá vốn của toàn bộ kho. Tab Chi tiết có biến động kho, xem xe native và lái thử.
- **Giá:** giới hạn theo wholesale và Config; giá vốn có thể khác wholesale hiện tại. Đề xuất giá nằm chờ một quản lý **khác người đề xuất** duyệt. `RequirePriceApproval=false` cho phép áp dụng trực tiếp. Khi giá nguồn đổi, đề xuất cũ bị từ chối. Giá bán đề xuất của nhà cung cấp lưu riêng ở `suggested`.
- **Bán:** chọn khách gần showroom → giá → tiền mặt/ngân hàng → tạo báo giá. Giá thương lượng chỉ được server chấp nhận trong giới hạn. Vượt mức giảm của grade phải có quản lý khác duyệt; không được bán dưới mức giá tối thiểu. Xe được giữ ngay khi lập báo giá, hết hạn/hủy tự nhả kho. Khách đồng ý mới trừ tiền.
- **Giao:** xe đã mua được lưu **trong garage**, không spawn một bản xe nữa tại quầy. Khách nhận xe qua garage hiện có; hệ thống garage cấp chìa khóa như bình thường. `Config.Delivery` dành cho adapter giao xe tùy biến, resource mặc định không sử dụng để spawn xe bán. Điều này tránh một xe vừa nằm garage vừa xuất hiện ở showroom.
- **Lái thử:** xe server trong bucket riêng, 60 giây mặc định; `/dealerendtest` kết thúc sớm. Không insert vào bảng ownership. Kết thúc/mất kết nối/stop resource dọn entity và trả người chơi về showroom.
- **Đơn:** chi tiết, duyệt giảm giá, hủy đơn chưa thu tiền, tiếp tục đơn gặp lỗi và xuất tối đa 5.000 giao dịch gần nhất ra CSV. Có lọc tên khách, trạng thái, khoảng ngày và phân trang 20 đơn.
- **Doanh thu:** hôm nay/7 ngày/30 ngày hoặc khoảng ngày tối đa 366 ngày; số dư, doanh thu, COGS, lãi gộp, số xe, giá trị kho và bảng xếp hạng. `Lãi gộp = giá bán - giá vốn bình quân tại thời điểm hoàn tất`. Báo cáo loại trừ đơn Refunded; không phải hệ thống kế toán chốt kỳ hay lợi nhuận ròng sau mọi chi phí.
- **Hoàn tiền:** mặc định tắt để bảo vệ tương thích garage. Cài hook tại `docs/INTEGRATIONS.md` rồi bật `RefundsEnabled`. Chỉ xe chưa nhận, còn đúng người sở hữu, đang nằm garage; khách phải online. Thu hồi ownership trước khi hoàn tiền. Không cho xóa audit hay thay đổi đơn đã hoàn.

## Banking

`internal` là tài khoản kinh doanh riêng trong `df_dealer_accounts`, không tự nhận là số dư qb-banking. Nạp vốn chuyển tiền thật từ bank cá nhân sang ví doanh nghiệp; bán xe cộng vào ví; nhập/hoàn trừ ví bằng SQL transaction. Owner không có nút tạo tiền. Có adapter chọn rõ `qb-banking`, `Renewed-Banking`, `esx_society`, `custom`; khi chọn external, nhập và bán dùng API tài khoản đó thay vì ví nội bộ. Không tự chuyển sang ví khác khi adapter lỗi.

Thanh toán khách doanh nghiệp mặc định tắt; bật chỉ khi custom adapter `BuyerTransfer` kiểm tra quyền sử dụng tài khoản, số dư và idempotency theo transaction key. Nhân viên không được chọn một society bất kỳ từ NUI. UI tiêu chuẩn cung cấp cash/bank.

## Độ an toàn và giới hạn kiểm chứng

Các thay đổi tiền/kho nội bộ trong procedure là SQL transaction có row locks. Banking người chơi, society ngoài DB và qbx_vehicles là các bước ngoài transaction đó: resource dùng write-ahead journal, reservation, unique order/request/plate, từng bước idempotent và đối soát. **Không tuyên bố toàn bộ giao dịch atomic hoặc exactly-once trên mọi API ngoài.**

Framework mặc định được yêu cầu lưu người chơi sau khi đổi tiền; QB/QBX chờ `players.money` xác nhận, ESX chờ SavePlayer callback. Server có tiền được thay bằng inventory/custom bank cần sửa money adapter tương ứng, không dùng mặc định để đoán schema. Khi không xác minh được save, đơn bị khóa `uncertain`.

Đã kiểm tra build TypeScript/Vite, Lua 5.4, journal/quyền bằng mocks, procedures bằng MariaDB 10.11 và điều hướng NUI Chromium. **Chưa chạy FXServer, chưa chứng nhận trên server QB/QBX/ESX thực, chưa benchmark FPS/resmon và chưa chạy race test 32 kết nối** trong môi trường bàn giao này. Xem `docs/TEST-REPORT.md` và chạy `docs/ACCEPTANCE.md` trên staging trước khi mở giao dịch công khai.

## Source / Build

```bash
cd web
npm ci
npm run build
npm run dev
# mở URL Vite kèm ?preview để xem UI có dữ liệu minh họa
```

Trong FiveM không có fallback mock dữ liệu. Chỉ `?preview` ngoài FiveM mới bật dữ liệu minh họa và từ chối mọi thao tác giao dịch. Không có browser-demo.html.

Ảnh thẻ xe hiện là ảnh minh họa lấy từ mẫu tham chiếu người dùng, **không phải ảnh đúng các xe GTA trong danh mục mặc định**. Có nhãn minh họa; xem native dùng đúng model. Thay `web/public/assets/car-*.webp` bằng ảnh xe của server, build lại. Catalog mặc định dùng 6 xe GTA gốc, không đòi addon BMW/Mercedes. Logo Dual Fate lấy từ ảnh tham chiếu, nên dùng logo gốc độ phân giải cao nếu cần bản sắc nét hơn. Font Inter đóng gói theo OFL; Lucide theo ISC.

## API server

```lua
exports['dfive_cardealer']:GetVehicleStock('sultan') -- table hoặc nil, available không âm
exports['dfive_cardealer']:GetVehiclePrice('sultan') -- retail DB
exports['dfive_cardealer']:GetDealerBalance() -- ví đang được cấu hình
exports['dfive_cardealer']:GetDealerInventory()
exports['dfive_cardealer']:HasDealerPermission(source, 'sell')
```

Exports chỉ gọi từ resource server tin cậy. Mọi mutation từ NUI được xác minh lại. Chi tiết adapter và phục hồi giao dịch ở `docs/INTEGRATIONS.md`, `docs/RECOVERY.md`.
