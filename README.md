# DFive Launcher — Dual Fate Roleplay

Desktop Launcher chính thức dành cho **Dual Fate Roleplay (DFive)**, xây dựng trên nền tảng **Tauri v2 + Rust + React + TypeScript**.

## Tính năng nổi bật

- **Giao diện Full-bleed Hero + Dark Glassmorphism**: Cửa sổ không viền (frameless), bo góc mềm, logo **Dual Fate Roleplay / DF** tích hợp đồng bộ, đổi ảnh nền mượt mà khi chọn các thẻ tin tức/sự kiện bên phải.
- **Direct Connect 1 máy chủ chính**: Kết nối thẳng vào server Dual Fate Roleplay (`dfive://connect/<ip>:<port>`), ẩn hoàn toàn danh sách server công cộng.
- **Đăng nhập tài khoản riêng**: Hỗ trợ API backend `Username / Password` (có sẵn chế độ Demo khi chưa cấu hình URL API).
- **Auto-Detect GTA V & đồng bộ cấu hình**: Tự động quét đường dẫn GTA V từ Registry (Steam / Epic Games / Rockstar Games) hoặc chọn thủ công.
- **Auto-Updater tích hợp**: Thanh tiến trình chạy trực tiếp ngay trên nút **CHƠI NGAY / PLAY**, hỗ trợ cả **GitHub Releases** và **CDN Manifest JSON** (kiểm tra SHA-256).
- **Cài đặt nhanh**: Xóa cache client (`DFive.app/data/cache`, `server-cache`, `server-cache-priv`), tùy chỉnh tham số khởi chạy, chuyển ngôn ngữ **Tiếng Việt / English**.
- **Discord Rich Presence**: Tự động hiển thị trạng thái đang ở Launcher / đang chơi tại Dual Fate Roleplay.

---

## Cấu trúc thư mục

```text
Launcher_DFive/
├── .github/workflows/        # GitHub Actions tự động build bộ cài Windows .exe / .msi
├── cdn/                      # Mẫu manifest.example.json cho Auto-Updater qua CDN
├── public/
│   ├── artworks/             # Ảnh nền Hero GTA V
│   └── brand/                # Logo Dual Fate Roleplay (dfive-wordmark.png & dfive-icon.png)
├── src/                      # Frontend React + TypeScript
│   ├── components/           # LeftRail, TopBar, HeroSection, FeedStack, SettingsOverlay, UpdatesOverlay, LoginModal
│   ├── config/               # launcher.config.ts (IP Server, Auth API, CDN, Discord App ID, News/Changelog)
│   ├── i18n/                 # Ngôn ngữ Tiếng Việt (mặc định) & English
│   ├── services/             # tauriBridge.ts & authApi.ts
│   └── styles/               # launcher.css (Dark Glassmorphism)
└── src-tauri/                # Backend Rust (Tauri v2) + icon Windows (.ico/.png)
    └── src/                  # game.rs, server.rs, updater.rs, discord_rpc.rs, config.rs
```

---

## Cấu hình nhanh

Mở [`src/config/launcher.config.ts`](src/config/launcher.config.ts) để chỉnh thông tin server của bạn:

1. **Server chính**: sửa `mainServer.host` và `mainServer.port`.
2. **API đăng nhập**: điền `authApi.baseUrl` (ví dụ `https://api.dfive.vn/v1`).
3. **Discord Rich Presence**: điền Application ID tại `discord.appId`.
4. **CDN / GitHub Releases**: chọn chế độ ngay trong mục **Cài đặt nhanh** hoặc sửa trong `launcher.config.ts` (xem mẫu tại [`cdn/manifest.example.json`](cdn/manifest.example.json)).

---

## Chạy thử & Build `.exe`

```bash
# Chạy xem trước giao diện web
npm install
npm run dev

# Chạy ứng dụng Desktop Tauri trên Windows
npm run tauri:dev

# Đóng gói bộ cài Windows (.exe / .msi)
npm run tauri:build
```

Mỗi khi push lên GitHub hoặc mở Pull Request, workflow [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml) sẽ tự động biên dịch bộ cài **NSIS `.exe`**, **`.msi`** và file chạy trực tiếp **`dfive-launcher.exe`** để tải về trong tab **Actions** (và tự động phát hành tại **Releases** khi merge vào `main`).