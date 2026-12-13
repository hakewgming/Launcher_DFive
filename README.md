# DFive Launcher

Custom GTA V / VMP Desktop Launcher kết hợp hai lớp kiến trúc:

1. **DFive Desktop Launcher (`Tauri v2 + Rust + React + TypeScript`)**:
   - Giao diện **Full-bleed Hero + Dark Glassmorphism** không viền (frameless), bo góc mềm, chuyển ảnh nền mượt mà khi chọn thẻ bên phải.
   - **Direct Connect** thẳng vào 1 máy chủ chính (ẩn danh sách server công cộng).
   - **Đăng nhập tài khoản riêng** (`Username / Password` gọi API backend tùy biến, có sẵn chế độ Demo khi chưa cấu hình API).
   - **Auto-Detect GTA V** (quét Windows Registry Steam / Epic Games / Rockstar Games + chọn thư mục thủ công) và tự đồng bộ `CitizenFX.ini`.
   - **Auto-Updater** tích hợp thanh tiến trình ngay trên nút **CHƠI NGAY / PLAY**, hỗ trợ cả **GitHub Releases** và **CDN Manifest JSON** (kiểm tra SHA-256).
   - **Cài đặt nhanh**: xóa cache (`DFive.app/data/cache`, `server-cache`, `server-cache-priv`), tùy chỉnh tham số khởi chạy, chuyển ngôn ngữ **Tiếng Việt / English**.
   - **Discord Rich Presence** tích hợp sẵn trong Rust backend.

2. **VMP Core Rebrand Blueprint (`vmp-rebrand/`)**:
   - Bộ script tự động clone [`v-mp/vmp`](https://github.com/v-mp/vmp) và đổi thương hiệu trong `code/client/launcher/LauncherConfig.h` (`VMP` → `DFive`, `vmp://` → `dfive://`, đổi `CFX_UPDATER_URL` sang CDN của bạn).
   - Mẫu `manifest.example.json` để host bản cập nhật trên VPS / Cloudflare R2 / S3.

---

## Cấu trúc thư mục

```text
Launcher_DFive/
├── public/artworks/          # Ảnh nền Hero GTA V / Server (3 artwork chất lượng cao)
├── src/                      # Frontend React + TypeScript
│   ├── components/           # LeftRail, TopBar, HeroSection, FeedStack, SettingsOverlay, UpdatesOverlay, LoginModal
│   ├── config/               # launcher.config.ts (IP Server, Auth API, CDN, Discord App ID, News/Changelog)
│   ├── i18n/                 # Ngôn ngữ Tiếng Việt (mặc định) & English
│   ├── services/             # tauriBridge.ts & authApi.ts
│   └── styles/               # launcher.css (Dark Glassmorphism)
├── src-tauri/                # Backend Rust (Tauri v2)
│   └── src/                  # game.rs, server.rs, updater.rs, discord_rpc.rs, config.rs
└── vmp-rebrand/              # Script rebrand mã nguồn C++ v-mp/vmp + mẫu manifest CDN
```

---

## Hướng dẫn cấu hình nhanh

Mở file [`src/config/launcher.config.ts`](src/config/launcher.config.ts) và chỉnh các thông số của bạn:

1. **Server chính (Direct Connect)**:
   - Đổi `mainServer.host` và `mainServer.port` sang IP/Domain FXServer hoặc VMP Server của bạn.
2. **API Đăng nhập tài khoản riêng**:
   - Điền `authApi.baseUrl` (ví dụ `https://api.dfive.vn/v1`).
   - Endpoint mặc định: `POST /auth/login` nhận `{ username, password }` và trả về:
     ```json
     {
       "token": "jwt_or_session_token",
       "user": {
         "id": "1",
         "username": "player1",
         "displayName": "Nguyen Van A",
         "role": "Citizen"
       }
     }
     ```
   - Khi để trống `authApi.baseUrl`, Launcher tự bật **Demo Mode** để bạn test giao diện ngay.
3. **Discord Rich Presence**:
   - Tạo ứng dụng tại [Discord Developer Portal](https://discord.com/developers/applications) và điền Application ID vào `discord.appId`.
4. **CDN / GitHub Releases Updater**:
   - Mặc định dùng GitHub Releases (`hakewgming/Launcher_DFive`). Bạn có thể chuyển sang `CDN Manifest JSON` ngay trong mục **Cài đặt nhanh** hoặc sửa trong `launcher.config.ts`.

---

## Chạy thử & Đóng gói `.exe`

### 1. Chạy giao diện trên trình duyệt (Web Preview)
```bash
npm install
npm run dev
```

### 2. Chạy ứng dụng Desktop Tauri (Windows)
Yêu cầu: [Node.js 20+](https://nodejs.org/), [Rust](https://rustup.rs/), và Microsoft C++ Build Tools (WebView2 có sẵn trên Windows 10/11).
```bash
npm install
npm run tauri:dev
```

### 3. Build bộ cài `.exe` / `.msi`
```bash
npm run tauri:build
```
File cài đặt sẽ xuất hiện tại `src-tauri/target/release/bundle/nsis/`.

---

## Rebrand mã nguồn C++ `v-mp/vmp` sang `DFive`

Trên máy Windows đã cài Visual Studio 2022 (Desktop development with C++):

```powershell
.\vmp-rebrand\scripts\rebrand-vmp.ps1 `
  -BrandName "DFive" `
  -Protocol "dfive" `
  -UpdaterUrl "https://cdn.dfive.vn/updates"
```

Script sẽ tự động clone `v-mp/vmp` vào `vmp-rebrand/vmp-src/`, cập nhật `code/client/launcher/LauncherConfig.h`, sau đó bạn chỉ cần build bằng `fxd.ps1` và đưa `DFive.exe` lên GitHub Releases hoặc CDN theo cấu trúc [`vmp-rebrand/manifest.example.json`](vmp-rebrand/manifest.example.json).