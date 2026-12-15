# DFive Anti-Cheat (FXServer Resource)

Bảo vệ máy chủ GTA V Roleplay (FXServer / FiveM) trước các bảng hack menu, Lua executor và exploit trực tiếp trong server.

## Tính năng
- **Chặn Exploit Event (Lua Executor / Mod Menu):** Tự động bẫy và cấm người chơi kích hoạt các event khai thác tiền/admin trái phép (`config.lua`).
- **Chống Spawn Entity / Prop / Xe / Vũ khí trái phép:** Chặn spawn xe quân sự, máy bay, lồng/UFO/ramp gây crash, và giới hạn tốc độ spawn (anti-lag/anti-crasher).
- **Chống Explosion & PTFX Crasher:** Chặn nổ vô hình, nổ sát thương cao, spam nổ và spam particle FX.
- **Chống Remote Weapon / ClearPedTasks Exploit:** Chặn kéo người ra khỏi xe hoặc nhét/xóa vũ khí từ xa.
- **Bảo vệ phía Client:** Phát hiện Godmode, Spectate, SuperJump, Thermal/NightVision, Damage Modifier, Invisible và vũ khí bị cấm.
- **Log Discord Webhook bảo mật phía Server:** Webhook chỉ lưu trong `server.cfg`, **không bao giờ lộ ra client**.

## Cài đặt vào FXServer
1. Copy thư mục `dfive_anticheat` vào thư mục `resources/` của FXServer.
2. Thêm các dòng sau vào `server.cfg`:
   ```cfg
   # Đặt Discord Webhook ở đây (chỉ server đọc được, an toàn tuyệt đối)
   set dfive_ac_webhook "https://discord.com/api/webhooks/YOUR_WEBHOOK_ID/YOUR_WEBHOOK_TOKEN"

   # Cấp quyền bỏ qua kiểm tra cho Admin
   add_ace group.admin dfive.anticheat.bypass allow

   # Khởi chạy resource
   ensure dfive_anticheat
   ```
