# Nghiệm thu tích hợp trên staging

Ngày lập: 03/11/2026. Mọi ca dưới đây **chưa chạy trên FXServer thực**. Dùng ít nhất 3 client, cùng schema và đúng version resource mà server production sử dụng. Ghi log SQL, console server/client, video TV và inventory trước/sau; không nghiệm thu chỉ bằng hình ảnh UI.

| Ca | Cách thử | Kết quả bắt buộc |
|---|---|---|
| Police hợp lệ | Police vào ca, mở lệnh và desk | Server trả quyền, menu tải hồ sơ thật |
| Không phải Police | Gọi lệnh và tự phát RPC dashboard/roll/revoke | Từ chối tất cả, database không đổi |
| Off-duty/grade | Off-duty; sau đó officer thường gọi revoke/config | Từ chối theo duty/grade/ACE |
| Hai công dân trùng tên | Tạo 2 nhân vật trùng tên; chọn từng CID | Chỉ đúng CID nhận lời mời; server ID/khoảng cách đúng |
| Công dân đi xa | Mời rồi đi >3m/đổi bucket trước chấp nhận hoặc trước quay | Yêu cầu hủy; không cấp biển |
| Từ chối | Công dân từ chối, replay nút/event accept | Không quay được, không cấp item |
| Timeout | Chờ >30 giây không phản hồi; thử lại accept | Hết hạn, audit lưu trạng thái |
| Hai Police | Hai police mời cùng CID trong cùng frame | Chỉ một yêu cầu còn hiệu lực |
| Hai phiên quay | Hai yêu cầu hợp lệ, cùng lúc nhấn quay | Một phiên kênh TV; phiên còn lại bị từ chối, không cấp ngầm |
| Collision | Trên test branch ép generator trả biển đã có rồi biển mới | UNIQUE rollback lần đầu, retry giới hạn; đúng một hồ sơ |
| Mất database | Ngắt MySQL lúc request/roll/install/ack item | Báo lỗi, không trạng thái nửa transaction; delivery không rõ cần đối soát |
| Inventory đầy | Lấp đầy inventory rồi quay | Registration vẫn giữ; pending_delivery, claim sau khi trống |
| Disconnect khi quay | Công dân rời sau lúc server đã commit | Biển không mất; delivery chờ, đăng nhập lại claim an toàn |
| Restart khi quay | Restart resource và restart FXServer | Request dở hủy; session/registration đã commit giữ lại; TV hiện kết quả đúng |
| Item bị sao chép | Sao chép item cùng plateId/token trên staging | Chỉ hồ sơ unassigned của đúng owner dùng được; sau installed mọi bản sao vô hiệu |
| Gắn một biển hai xe | Hai client/callback gửi installBegin/Finish liên tục | Khóa hồ sơ/xe; chỉ một xe được đổi |
| Không sở hữu xe | Dùng item gần xe người khác, xe ambient/rental | Từ chối nếu không có owned row và binding hợp lệ |
| Giả biển client | Đặt biển clone lên entity khác, gửi net ID | Từ chối thiếu BindVehicle khớp database ID |
| Network ID đổi | Despawn/respawn xe, bind mới từ garage | Hồ sơ đi theo stable database ID, nonce/entity cũ bị từ chối |
| Xe despawn | Xóa xe trong progress | Hủy, không consume, không đổi database |
| Hủy/di chuyển/chết | X hoặc đi >1.5m, xe chạy, player chết | Hủy, không consume item |
| Progress giả | Gọi installFinish ngay sau Begin | Server từ chối khi chưa đủ duration |
| Garage lưu biển cũ | Queue save props cũ lúc lắp; thử cất/lấy xe sau đổi | Transaction xung đột rollback hoặc hook xử lý queue; biển mới không bị ghi đè |
| Keys/impound/trunk | Đổi biển, khóa/mở/cất/lấy/tịch thu/trả xe, kiểm tra đồ cốp | Không mất keys, tuning, ownership, inventory hoặc record |
| Ngoài render distance | Ra/vào vùng TV nhiều lần; resmon | Không Wait(0) render ở xa, không tăng số DUI/prop liên tục |
| Render target lỗi | Cấu hình target sai và MLO có resource dùng tvscreen | Log lỗi có giới hạn; không treo; xử lý xung đột trước triển khai |
| Hai TV cùng model | Đặt 2 TV ở khoảng cách khác nhau | Cùng session/kết quả; không nhận là hai màn độc lập |
| Vào giữa animation | Client C đi vào ở khoảng 800ms | Snapshot bắt kịp, không quay lại toàn bộ 14000ms |
| Cleanup | Stop resource khi đang xem/lắp/ở NUI | DUI, prop local, render target do resource sở hữu, NUI focus đều dọn |
| Server restart | Backup rồi restart với đủ trạng thái pending/delivered/installed/revoked | Hồ sơ đầy đủ; không tự hồi sinh request, không tự cấp lại delivery chưa rõ |
| Đối soát delivery | Crash giữa AddItem và SQL ack; item trong túi hoặc chuyển stash | Đúng token được nhận diện; không tự AddItem khi chưa chứng minh chưa giao |
| Cấu hình admin | Chỉnh duration/timeout, restart; officer thường tự gọi configSave | Lưu bền giá trị hợp lệ, không lộ webhook, không vượt quyền |
| Phân giải | 1280×720, 1920×1080, 2560×1080, 3440×1440 | Menu không vượt màn, bảng cuộn, popup dễ đọc |
| Thời gian/sound | Đo video theo frame ở nhiều client, click audio preview | Animation 14 giây mặc định; native sound nhẹ; kết quả thống nhất |

Chỉ đổi Config.Vehicle.IntegrationsVerified=true sau khi các ca liên quan garage/keys/impound/schema đã có bằng chứng đạt. Giữ nguyên false khi chưa có integration.
