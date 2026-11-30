# Lộ trình

[English](../../ROADMAP.md) · [Tiếng Việt](ROADMAP.md)

Đây là thứ tự dự kiến, không phải cam kết ngày phát hành.

| Mốc | Phạm vi | Trạng thái |
| --- | --- | --- |
| M0 — Nền tảng | MIT, tài liệu song ngữ, chính sách đóng góp và bảo mật, tổng quan dự án | Đã khởi tạo |
| M1 — Kiểm chứng transport | Ghép đôi macOS/Windows thực tế, gửi nhận đồng thời, ACK, thử lỗi và khởi động lại | Dự kiến |
| M2 — Messaging MVP | Danh tính Node, hàng đợi bền vững, xác thực thông điệp, MCP và CLI cục bộ | Đã có code ứng viên; chờ kiểm chứng |
| M3 — Delegation MVP | Worker Codex bật chủ động, nhiệm vụ read-only, kết quả và ngân sách | Đã có code ứng viên; chờ kiểm chứng thiết bị; hoãn hủy |
| M4 — Phân phối | CI đa nền tảng, cài từ source, chẩn đoán và artifact native | Đã cấu hình CI; hoãn cài dịch vụ và release |
| Sau đó | Transport, runtime, nền tảng, artifact bổ sung và desktop UI tùy chọn | Thăm dò |

## Điều kiện nghiệm thu

- M1: xác minh hành vi LocalSend chính thức trên hai hệ điều hành; ghi lại trở ngại và chọn adapter tương thích.
- M2: xác minh thông điệp hai chiều, gửi lại khi offline, chống replay, chống trùng và phục hồi sau restart.
- M3: xác minh tác vụ read-only thực tế theo cả hai chiều, mặc định không thực thi và hành vi lỗi rõ ràng.
- M4: chỉ phát hành artifact có phiên bản sau kiểm tra nền tảng, giấy phép và ghi nhận giới hạn bảo mật.

Các mốc có thể thay đổi qua thảo luận công khai. Xem [tổng quan dự án](PROJECT_BRIEF.md).
