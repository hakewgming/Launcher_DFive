# DFive Anti-Cheat, Anti-Exploit & Anti-Dump (FXServer Resource)

Bảo vệ máy chủ GTA V Roleplay (FXServer / FiveM) trước các bảng hack menu, Lua executor, exploit trực tiếp trong server và **chống dump source file script**.

## Tính năng bảo vệ
1. **Chống Dump Source Script (`Anti-Dump`):**
   - **Dynamic One-Time XOR Script Loader (`server/antidump.lua` & `client/antidump.lua`):** Các file client nhạy cảm đặt trong `protected_client/` và **KHÔNG** khai báo trong `fxmanifest.lua`. Server đọc file trực tiếp trong bộ nhớ, mã hóa XOR theo khóa ngẫu nhiên từng phiên và chỉ gửi **1 lần duy nhất** khi người chơi vào game. Client giải mã, thực thi trong RAM (`load()`) rồi xóa sạch chuỗi nguồn + gọi `collectgarbage()`.
   - **Bẫy gửi lại request (Duplicate Payload Trap):** Nếu công cụ dump/executor cố gọi lại event `dfive_ac:antidump:requestPayload` lần 2 để bắt source, server lập tức **BAN** và báo Discord.
   - **Server Heartbeat Watchdog:** Cứ mỗi 15 giây server gửi nonce kiểm tra; nếu kẻ gian dùng tool dừng/đóng băng `dfive_anticheat` để dump resource, server tự động phát hiện timeout và kick/ban.
   - **Chặn NUI DevTools (`ui/antidump.html`):** Tự động phát hiện mở DevTools soi/dump file HTML/JS/CSS NUI và xử phạt ngay lập tức.
   - **Launcher Anti-Dumper (`src-tauri/src/anticheat.rs`):** Chặn các công cụ dump phổ biến (`RedEngine`, `Eulen`, `Susano`, `FiveM-Dumper`, `StreamDumper`, `OpenIV`, `CodeWalker`, `NinjaRipper`, `RenderDoc`, `Wireshark`, `Fiddler`, `Charles`, `mitmproxy`, `Scylla`, `HxD`, ...).
2. **Chống Hack Menu & Exploit trong Server:**
   - Bẫy và chặn exploit event (Lua Executor / Mod Menu), chống spawn entity/prop/xe/vụ nổ/PTFX crasher, chặn `giveWeaponEvent` / `removeWeaponEvent` / `clearPedTasksEvent`.
   - Phát hiện Godmode, Spectate, SuperJump, Thermal/NightVision, Damage Modifier, Invisible và vũ khí bị cấm.
3. **Log Discord Webhook bảo mật phía Server:** Webhook chỉ lưu trong `server.cfg`, **không bao giờ lộ ra client**.

## Cài đặt vào FXServer
1. Copy thư mục `dfive_anticheat` vào thư mục `resources/` của FXServer.
2. Đặt các file client quan trọng cần chống dump vào `dfive_anticheat/protected_client/` và liệt kê đường dẫn trong `DFiveAC.AntiDump.ProtectedClientFiles` tại `config.lua` (tuyệt đối **không** khai báo chúng trong `fxmanifest.lua`).
3. Thêm các dòng sau vào `server.cfg`:
   ```cfg
   # Đặt Discord Webhook ở đây (chỉ server đọc được, an toàn tuyệt đối)
   set dfive_ac_webhook "https://discord.com/api/webhooks/YOUR_WEBHOOK_ID/YOUR_WEBHOOK_TOKEN"

   # Cấp quyền bỏ qua kiểm tra cho Admin
   add_ace group.admin dfive.anticheat.bypass allow

   # Khởi chạy resource
   ensure dfive_anticheat
   ```

> **Lưu ý nguyên tắc vàng chống dump:** Toàn bộ logic kinh tế (tiền, ngân hàng, inventory, database, webhook, quyền admin) phải nằm trong `server_scripts` vì FXServer không bao giờ gửi file server xuống máy người chơi.
