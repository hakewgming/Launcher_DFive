# Báo cáo kiểm tra gói 1.0.0

Ngày thực hiện: 03/11/2026.

| Kiểm tra | Kết quả | Phạm vi |
|---|---|---|
| TypeScript strict + Vite production | PASS | React 18, build có lazy chunks, dist đóng gói |
| Lua 5.4 parse | PASS | Toàn bộ file Lua bằng Lua 5.4 (Lupa) |
| Lua journal/quyền/locking/input | 19 PASS | Mocks API, thực thi source thật |
| MariaDB install + procedure regression | 27 PASS | MariaDB 10.11/InnoDB bootstrap; import/reserve/complete/refund/funding/constraints/audit |
| Chromium NUI navigation | PASS | 7 trang, 6 thẻ xe, tìm kiếm/không có kết quả, chặn giao dịch preview, popup báo giá, Esc; 1920×1080 và 1366×768, không pageerror |
| Race 32 DB connections | CHƯA CHẠY | Có tests/concurrency.py; runtime không cho mở DB socket |
| FXServer integration QB/QBX/ESX | CHƯA CHẠY | Không có server game/framework đang chạy |
| Banking/garage/keys của server người dùng | CHƯA CHẠY | Cần staging theo docs/ACCEPTANCE.md |
| FPS/resmon/load nhiều người chơi | CHƯA ĐO | Không đưa con số giả định |

Các kiểm tra PASS không thay thế kiểm thử tích hợp. Ảnh render nội bộ chỉ phục vụ QA, không đóng gói như ảnh chụp trong game. Gói không được mô tả là đã chứng nhận production trên mọi framework.
