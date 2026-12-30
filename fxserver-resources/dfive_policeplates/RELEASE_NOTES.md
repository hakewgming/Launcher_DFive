# 1.2.0 RC3

- Công dân gần nhất xác nhận để tự quay.
- TV và Dashboard mở từng chữ hoặc số cách nhau 2 giây. Dấu gạch giữ cố định.
- Giao item khi phiên quay hoàn tất. Nâng cấp từ RC2 dùng schema SQL hiện tại.

# 1.1.0 RC2

- Thay đường truyền UI bằng RPC có response/timeout, server gating và quyền theo vai trò; sửa lỗi HTTPS tự kích hoạt demo.
- Tách adapter QB/QBX/ESX, tra cứu nhân vật online/offline theo schema mặc định; CID làm khóa, khoảng cách/bucket do server tính.
- Yêu cầu có expiry, sweep hủy khi ra xa, khóa công dân/cảnh sát/request, trạng thái chấp thuận hiển thị trong Dashboard.
- Cấp biển transaction với UNIQUE plate/request, FK assertion rollback có điều kiện, history/delivery/session cùng commit; chỉ retry collision xác thực.
- TV prop tự spawn tùy config, một DUI tái sử dụng, một kênh cùng model, snapshot elapsed MySQL/RTT, requestAnimationFrame ≤2 giây, cleanup và GTA soundset.
- Delivery processing/reconcile có token, nhận lại/đối soát an toàn; không tự cấp lại khi kết quả AddItem không rõ.
- Lắp đặt server Begin/Finish, thời gian/nonce, entity binding từ garage, ownership, inventory, stationary/end proximity, props optimistic concurrency, JSON_SET, snapshot backup, hook outbox, statebag.
- Dashboard có bộ lọc, sort/pagination, trạng thái giao item, revoke, lịch sử, cấu hình vận hành và đối soát admin.
- Hai browser preview độc lập; item examples, schema backup/migration, unit/UI/model tests và matrix nghiệm thu.

Đây là bản staging/integration, chưa phải bản production đã nghiệm thu. Adapter garage/keys tùy server và render target MLO vẫn cần xác minh thực tế; xem README.
