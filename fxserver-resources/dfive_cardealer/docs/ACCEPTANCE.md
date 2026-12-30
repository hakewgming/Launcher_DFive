# Kiểm thử staging trước khi mở server

Chuẩn bị ba môi trường riêng QB/QBX/ESX, dữ liệu test, hai nhân viên, hai người mua, bank/garage/keys đúng version. Không dùng database live cho test tự động. Snapshot backup trước khi fault injection.

## Kiểm tra tự động

```bash
cd web && npm ci && npm run build
cd ..
python3 -m pip install -r tests/requirements.txt
python3 tests/run_lua.py
cd web && npx playwright install chromium && node ../tests/ui.cjs
cd ..
# Trong database test trống: chạy sql/install.sql rồi tests/database.sql bằng client hỗ trợ DELIMITER.
# Test đồng thời, database tên df_dealer_test*:
DEALER_TEST_DB=df_dealer_test DEALER_TEST_USER=test DEALER_TEST_PASSWORD=your_test_password python3 tests/concurrency.py
```

`database.sql` dùng fixture testcar/ids cố định; tạo database trống mới mỗi lần chạy. Không chạy lại bằng cách xóa audit/disable trigger. Test concurrency dùng model và ids ngẫu nhiên, 32 worker cạnh tranh 1 xe, đúng một worker thành công; inventory quantity=1, reserved=1.

## Ma trận bắt buộc trong FiveM

| Nhóm | Ca kiểm thử | Điều kiện đạt |
|---|---|---|
| Khởi động | Thiếu oxmysql, procedures, garage schema hoặc bank | Không cho giao dịch, log chỉ rõ lỗi |
| Quyền | Trainee gọi event import/price/sell/refund trực tiếp | Server từ chối, tiền/kho không đổi |
| Quyền | Off-duty, sai job, bị blocked, ACE admin | Khớp config; thay quyền có hiệu lực ngay |
| Input | Model lạ, giá âm/string/NaN, lượng 0/fraction/rất lớn | Từ chối trước debit |
| Input | Gửi lại cùng request_id báo giá | Không tạo reservation hay sale thứ hai |
| Kho | Hai nhân viên bán đồng thời xe cuối | Một sale khả dụng, không reserved vượt quantity |
| Kho | Nhập thêm cùng model khác giá vốn | Giá vốn bình quân và tồn kho chính xác |
| Nhập | Không đủ vốn/cooldown/supply/grade | Không mất tiền, không tăng kho |
| Nhập | Delivery, restart trước/sau due_at | Một lần nhận hàng; incoming về đúng số |
| Giá | Giá ngoài policy, sửa giá từ NUI DevTools | Server từ chối |
| Giá | Tự duyệt, stale proposal | Từ chối; quản lý khác duyệt đúng giá nguồn |
| Bán | Buyer/seller đi xa, sai routing bucket, seller mất job | Không bắt đầu thanh toán |
| Bán | Từ chối/hết hạn | Giữ chỗ được nhả đúng một lần |
| Bán | Double accept, replay event, cùng đơn từ buyer khác | Một debit, một ownership, một business credit |
| Tiền | Cash/bank không đủ | Hủy đơn chưa thu và nhả giữ chỗ |
| Tiền | Debit thành công, core Save lỗi/timeout | uncertain; không cấp xe tiếp |
| Ownership | Qbox API trả lỗi/DB garage thiếu cột | Khóa xử lý, không tạo xe ma |
| Crash | Stop ngay trước/sau mỗi step charge/ownership/credit/complete | Journal giữ được; không tự lặp uncertain |
| Disconnect | Buyer rời sau debit, source ID được người khác dùng | Không debit/cấp cho người chơi mới |
| Refund | Cùng lúc garage lấy xe và quản lý hoàn | Hook chặn một bên, không vừa nhận xe vừa nhận tiền |
| Refund | Xe đã nhận/cất lại/chuyển chủ/khách offline | Không hoàn tự động |
| Refund | Gọi hoàn hai lần, crash sau revoke/refund | Một lần thu hồi, một lần hoàn |
| Keys | Khách rút xe đã mua ở garage | Đúng ownership, keys hoạt động; không duplicate entity |
| Native | Xem, đổi màu, xoay camera, đóng UI, stop resource | Dọn camera/entity/focus |
| Lái thử | Hết giờ, end command, disconnect, restart | Không ownership; dọn xe, trả bucket và vị trí |
| NUI | 1920×1080, 1366×768, ultrawide | Không tràn ngang che thao tác; scroll dùng được |
| NUI | Esc, trang lazy, tìm kiếm và phân trang | Đóng không phủ gameplay, không listener còn sót |
| Báo cáo | Một import, một sale, một refund | Phân biệt doanh thu/giá vốn/lãi/số dư đúng |
| Đồng bộ | Hai nhân viên đang mở menu | Snapshot kho đổi sau mutation; không cần đóng mở lại |
| Audit | UPDATE/DELETE audit, CSV tên bắt đầu bằng =/+/@/- | Trigger chặn; CSV không chạy formula |

## Hiệu năng

Dùng `resmon 1` khi đóng menu, đứng xa/gần marker, mở grid và preview/test drive. Ghi cấu hình máy, số player, entity count, network payload và DB latency. Không có con số FPS/resmon được công bố khi chưa đo trên FXServer.

Server không có query mỗi frame; worker 10 giây, permission cache tối đa 5 giây (invalidate khi sửa quyền), snapshot chỉ theo thao tác/mutation, gần marker mới Wait(0). Preview local chỉ tạo khi yêu cầu. Các mutation hiện được serialize trong resource theo khóa operations; khi bận trả thông báo thay vì xếp hàng vô hạn. Với server có khối lượng giao dịch cao, đo throughput trước khi thay cơ chế khóa; giữ nguyên DB row locks và journal.
