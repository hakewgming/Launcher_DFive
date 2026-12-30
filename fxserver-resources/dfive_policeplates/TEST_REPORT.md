# Kết quả kiểm tra · 03/11/2026

Bản: 1.2.0 RC3. Trạng thái: **staging / cần nghiệm thu tích hợp**.

| Kiểm tra đã thực hiện | Kết quả | Phạm vi bằng chứng |
|---|---|---|
| Cú pháp Lua | PASS | Biên dịch loadfile bằng liblua5.4, mọi file resource được manifest tải |
| Cú pháp JavaScript | PASS | node --check, toàn bộ html/js |
| Lua unit | 18/18 PASS | Mocks FiveM/inventory/DB; quyền, khoảng cách/bucket, sinh 20.000 biển, blacklist, locks/rate limit, SQL identifier, delivery, timing/nonce/end position |
| UI contract | 12/12 PASS | Node VM + DOM giả lập; NUI HTTPS không vào demo, preview có cờ, escape tên, hyphen, 14000ms, catch-up/replay/invalid payload |
| Mô hình transaction | 6/6 PASS | SQLite FK guard rollback, UNIQUE plate/request, request hết hạn, xung đột xe, JSON giữ tuning, token chống tái lắp |
| Liên kết file / ID HTML | PASS | Script/CSS/preview targets tồn tại; ID dùng trong JS có trong HTML |
| Cấu trúc ZIP | PASS | Một thư mục resource, không node_modules, không credential, có source + SQL + preview + docs/tests |

**Không đánh đồng SQLite model test với chạy SQL migration trên MySQL/MariaDB thực.** SQL MySQL, oxmysql, OneSync natives, framework API, inventory persistence, garage/keys/impound, TV named target, phối hợp nhiều client, jitter/FPS và MLO chưa chạy thực tế.

Không có browser binary tại môi trường kiểm tra để render/screenshot hoặc nghiệm thu visual/responsive. UI đã kiểm tra hợp đồng DOM và liên kết tĩnh, không tuyên bố pixel-perfect hay đạt FPS mục tiêu.

Tất cả ca nghiệm thu thực tế, điều kiện và kết quả mong đợi nằm trong TEST_MATRIX.md. Không có dòng nào được đánh dấu “đã đạt trên FiveM” khi chưa có bằng chứng.
