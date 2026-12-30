# Phục hồi và đối soát

## Các trạng thái

Bán: Pending (chờ duyệt giảm) → Awaiting Payment (khách xác nhận) → Processing → Completed. Pending/Awaiting Payment có thể Cancelled. Completed chưa nhận có thể Refunding → Refunded sau hook garage. Refunding là trạng thái kỹ thuật bổ sung để không hoàn tiền hai lần.

Nhập: Processing (giữ nguồn hàng/chờ thanh toán ngoài) → In Transit → Completed. Phiếu lưu due_at Unix seconds. Worker mỗi 10 giây nhận các phiếu đến hạn. Processing không tự hoàn tất sau restart nếu chưa có kết quả banking.

Journal `df_dealer_transactions`: unique `(txid,step)`; prepared ghi trước API, applied khi xác nhận thành công, failed chỉ khi API trả rõ không có side effect, uncertain khi exception hoặc prepared còn lại sau restart.

## Sự cố thường gặp

| Tình huống | Kết quả | Cách xử lý |
|---|---|---|
| Khách thiếu tiền, API trả false | Đơn Cancelled, nhả giữ chỗ bằng procedure | Tạo báo giá mới nếu khách muốn mua lại |
| Đã thu tiền, garage lỗi | Processing, vẫn giữ xe kho, chưa cộng số dư nội bộ | Sửa adapter/schema; kiểm tra journal/ownership, tiếp tục đơn |
| Đã tạo ownership, commit cuối lỗi | Processing, các bước applied được bỏ qua lần tiếp | Kiểm tra ownership đã có đúng plate/chủ, tiếp tục |
| Banking timeout/exception | uncertain, khóa bước, không tự thu/cộng lại | Admin kiểm tra ledger bank bằng transaction key |
| Restart ở khoảng giữa API và ghi applied | prepared được đổi uncertain | Không suy đoán; đối soát rồi mới tiếp tục |
| Đơn giao hàng đang In Transit | due_at còn trong DB | Worker tiếp tục sau start |
| Lỗi trước khi debit nhập external | Processing, incoming giữ nguyên | Bổ sung số dư/sửa bank và tiếp tục; không nhập đơn mới để thay thế đơn cũ |
| Hoàn tiền khi khách offline | Không bắt đầu refund | Khách online rồi thực hiện |
| Lỗi giữa revoke và trả tiền | Refunding, phần đã applied không chạy lại | Xác minh ownership đã thu hồi, khách online và tiếp tục |
| Nạp vốn timeout | Funding Processing với deposit uncertain | Đối soát bank; tiếp tục mã funding sau xác minh |
| Mất kết nối trước đồng ý | Báo giá hết hạn tự nhả giữ chỗ | Khách trở lại thì tạo báo giá mới |
| Mất kết nối sau đồng ý | Mọi giao dịch gắn identifier, không gắn lại source cũ | Tìm theo order, khách đúng identifier online rồi resume |

## Quy trình đối soát

1. Tạm dừng xử lý mã đơn liên quan. Lấy Transaction ID, step, số tiền, identifier và thời gian từ Cấu hình → Nhật ký.
2. Với bank, xem ledger của hệ thống tiền đang dùng; với ownership, đối chiếu garage theo plate, owner, model. Không dùng việc “số dư hiện tại đủ/thiếu” để suy ra một debit trước đây.
3. Admin có ACE `df.cardealer.admin` đến showroom, chọn bước, chọn **Đã thực hiện** chỉ khi có bằng chứng side effect đã hoàn tất; **Chưa thực hiện** chỉ khi chắc chắn chưa xảy ra.
4. Ghi bằng chứng tối thiểu 12 ký tự (reference statement, ticket, ảnh log). Resource append audit của người xử lý. Không sửa trực tiếp trạng thái đơn hay tồn kho.
5. Đến Đơn hàng → Tiếp tục xử lý. Với funding/import, dùng nút tiếp tục đúng dòng. Bước applied được bỏ qua; failed được thử lại. Buyer phải online cho các bước tiền người chơi; resume không tự thay buyer hay số tiền đã chấp nhận.
6. Kiểm tra cuối: một ownership, đúng plate, đúng chủ; một debit; một business credit; quantity/reserved chính xác. Với refund: ownership đã bị gỡ và một credit cho buyer.

Nếu API tùy biến không lưu reference và crash làm không thể xác định side effect, **giữ đơn khóa để điều tra**, không tự tạo xe/tiền để “sửa nhanh”. Khôi phục bằng chứng hoặc xử lý bằng quy trình quản trị có ghi audit. Resource không thể cung cấp exactly-once cho API ngoài không có idempotency/durable receipt.

SQL audit có trigger chặn UPDATE/DELETE thông thường. DBA có quyền DROP/TRUNCATE/disable trigger vẫn có thể phá dữ liệu; dùng DB user ứng dụng quyền tối thiểu và backup ngoài server. Audit append-only không có nghĩa bất biến trước DBA/root.

Không chuyển Framework/Garage/Banking/DefaultGarage khi có giao dịch Processing/Refunding/uncertain. Hoàn tất đối soát, backup, bảo trì rồi mới đổi driver. WAL detail giữ amount/account/identifier để điều tra nhưng driver thay đổi không được tự replay vào tài khoản mới.
