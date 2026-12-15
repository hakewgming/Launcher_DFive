-- Ví dụ script client được bảo vệ chống dump (KHÔNG khai báo trong fxmanifest.lua).
-- File này chỉ nằm trên server, được stream 1 lần qua XOR khi người chơi vào game,
-- chạy trực tiếp trong bộ nhớ rồi xóa sạch chuỗi nguồn khỏi Lua heap.

CreateThread(function()
    -- Đặt các logic client nhạy cảm của server bạn tại đây
    print("[DFive-Protected] Protected client module loaded securely in memory.")
end)
