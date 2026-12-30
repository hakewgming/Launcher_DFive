# Tích hợp framework, garage, tiền và keys

## Ma trận adapter

| Cấu hình | Adapter | Ràng buộc |
|---|---|---|
| Framework qb | qb-core GetCoreObject/GetPlayer | PlayerData, Functions Money và Save chuẩn |
| Framework qbx | qbx_core GetPlayer | Qbox player Functions và bảng players.money mặc định |
| Framework esx | es_extended getSharedObject | xPlayer accounts, ESX.SavePlayer |
| Garage qb | SQL player_vehicles | license,citizenid,vehicle,hash,mods,plate,garage,state,fuel,engine,body,id |
| Garage qbx | qbx_vehicles exports | CreatePlayerVehicle/GetVehicleIdByPlate/GetPlayerVehicle/DeletePlayerVehicles |
| Garage esx | SQL owned_vehicles | owner,plate,vehicle,type,stored; stored=1 là đang trong garage |
| Garage custom | ExternalResource exports | Không dùng fallback sang schema mặc định |
| Keys auto | qbx_vehiclekeys hoặc qb-vehiclekeys | Garage thường cấp keys lúc spawn; adapter phụ cho delivery tùy biến |
| Bank internal | SQL business wallet | Nạp vốn từ bank người chơi; số dư khởi đầu 0 |
| Bank qb-banking | GetAccountBalance/AddMoney/RemoveMoney | Tạo sẵn society account, result boolean chuẩn |
| Bank Renewed-Banking | getAccountMoney/addAccountMoney/removeAccountMoney | Tạo account và xác minh version đang dùng trả boolean |
| Bank esx_society | esx_addonaccount:getSharedAccount | Shared account society_cardealer đã tồn tại |

Không có giả định qbx_garages hay qb-garages chia sẻ cùng schema. Chọn đúng adapter của quyền sở hữu, không chỉ dựa tên resource garage. Với garage có cột thêm NOT NULL không có default, chọn custom. Startup kiểm tra các cột cần thiết nhưng không tự migration bảng garage.

## Hook bắt buộc trước khi bật hoàn tiền

Tại **server** garage, sau khi xác minh người yêu cầu là chủ xe và trước khi chuyển xe ra trạng thái OUT/spawn/cấp keys, thêm kiểm tra:

```lua
local accepted = exports['dfive_cardealer']:MarkVehicleDelivered(plate, ownerIdentifier)
if not accepted then
    -- Dừng quy trình lấy xe: đơn đang hoàn tiền hoặc chủ xe không khớp.
    return
end
-- Tiếp tục quy trình garage vốn có.
```

`ownerIdentifier` là CitizenID của QB/QBX hoặc full character identifier của ESX, không phải license chung hay server ID. Export cho phép xe không xuất phát từ dfive_cardealer đi qua. Với xe đại lý, chỉ đơn Completed đúng chủ được đi tiếp. Một khi đánh dấu delivered, không tự gỡ cờ khi cất lại garage: xe đã sử dụng không được hoàn bằng hệ thống này.

Hook phải chạy cho **mọi đường đưa xe ra ngoài**, gồm impound/admin/custom spawn nếu chúng được phép đối với xe này. Kiểm tra race lấy xe với hoàn tiền trước khi bật `RefundsEnabled=true`. Nếu garage không thể can thiệp luồng cấp xe, giữ hoàn tiền tắt. Không chỉnh cờ delivered bằng SQL khi chưa xác minh xe thực tế.

Xe bán được tạo state GARAGED (1), mods/model/plate/fuel đầy đủ. Khách rút xe ở garage thật. QBX dùng API `CreatePlayerVehicle` với model/citizenid/garage/props, không trực tiếp ghi bảng qbx. Keys dùng hệ thống garage đang cài. Custom delivery có thể gọi server-only:

```lua
exports['dfive_cardealer']:GiveDealerKeys(source, entity, plate)
```

Export kiểm tra đơn Completed, chủ xe và biển entity; không có network event cho client tự cấp chìa khóa.

## Custom adapter contract

Đặt `Config.ExternalResource` tên resource server được tin cậy. Chỉ chọn các driver cần custom; không cần implement phương thức của driver không dùng.

- `DealerBalance(account) -> number`: số dư thực.
- `DealerTransfer(key, account, signedAmount) -> boolean`: âm là trừ, dương cộng. Key `transaction:step` phải unique; gọi lặp key không được làm lại. `false` chỉ khi xác nhận **không có side effect**; lỗi/timeout có thể đã thực hiện phải throw để khóa uncertain.
- `BuyerTransfer(key, source, signedAmount) -> boolean`: tương tự, kiểm tra nhân viên/người mua thật sự được dùng tài khoản doanh nghiệp. Không lấy tên tài khoản tùy ý từ client.
- `FindOwnership(sale) -> vehicleId|true|false`: phải xác minh plate, model và chủ sở hữu; xung đột phải throw, không trả xe của người khác.
- `CreateOwnership(transaction, sale, props) -> true, vehicleId`: durable, idempotent theo transaction hoặc plate; false chỉ khi chắc chắn chưa insert gì.
- `CanRefund(sale) -> boolean`: xác minh xe chưa nhận, nguyên chủ, đang garaged, không có entity lưu hành.
- `RevokeOwnership(transaction, sale) -> boolean`: chỉ gỡ xe nguyên chủ, chưa nhận, không có entity đang lưu hành. Xe đã gỡ bởi cùng transaction trả true; xung đột phải throw.
- `GiveKeys(source, entity, plate) -> boolean`: cấp chìa khóa theo keys đang dùng.

Không dùng adapter mẫu tự trả true; cần triển khai theo resource thực của server. API không có kết quả chắc chắn tuyệt đối không được biến timeout thành false.

## Kiểm tra framework đã tùy biến

QB/QBX có hệ thống tiền inventory/item money: sửa `bridge/banking.lua` và `D.PersistPlayer` để kiểm tra lưu bền đúng nơi. Core RemoveMoney không đại diện hệ thống tiền khác. Với ESX nhiều character, giữ nguyên full identifier từ xPlayer. Các server có garage đặt tên khác phải đổi DefaultGarage; state/stored khác phải dùng adapter custom.

## Nguồn API tham khảo

- https://docs.qbox.re/resources/qbx_vehicles/exports/server
- https://docs.qbox.re/developers
- https://docs.qbcore.org/qbcore-documentation/qbcore-resources/qb-banking
- https://github.com/qbcore-framework/qb-docs/blob/main/qb-core/player-data.md
- https://docs.esx-framework.org/en/esx_core/es_extended/server/xplayer
- https://github.com/citizenfx/fivem/blob/master/ext/native-decls/server/CreateVehicleServerSetter.md

Các resource có thể đổi API. File bridge được tách riêng để đối chiếu version đang chạy; chưa có kiểm thử tương thích live trong gói này.
