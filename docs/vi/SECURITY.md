# Chính sách bảo mật

[English](../../SECURITY.md) · [Tiếng Việt](SECURITY.md)

## Phiên bản được hỗ trợ

PeerFerry đang ở giai đoạn pre-alpha. Chưa có bản production được hỗ trợ hoặc cam kết duy trì bảo mật.

## Báo cáo lỗ hổng

Không mở issue công khai chứa chi tiết khai thác, thông tin xác thực, payload riêng tư hoặc log định danh cá nhân. Dùng [báo cáo lỗ hổng riêng tư trên GitHub](https://github.com/nmtuong97/peer-ferry/security/advisories/new) nếu đã bật. Nếu không khả dụng, liên hệ [maintainer](https://github.com/nmtuong97) qua kênh riêng có sẵn; chỉ chia sẻ chi tiết nhạy cảm sau khi xác nhận kênh riêng.

Cung cấp commit/phiên bản bị ảnh hưởng, môi trường, hành vi mong đợi/thực tế, tác động và cách tái lập an toàn bằng dữ liệu giả lập. Phối hợp công bố với maintainer. Không cam kết thời hạn phản hồi hoặc sửa lỗi.

## Yêu cầu bảo mật khi triển khai

- Đăng ký và xác thực rõ ràng; không tin thiết bị chỉ vì alias, IP hoặc cùng mạng LAN.
- Tắt thực thi nhiệm vụ từ xa theo mặc định; chính sách cục bộ quyết định runtime, workspace và khả năng được phép.
- Xem prompt, file và kết quả nhận được là đầu vào không tin cậy; kiểm tra, chống replay và thực thi trùng, giới hạn kích thước, thời gian và đồng thời.
- Không thực thi chuỗi shell từ xa tùy ý, âm thầm cấp quyền, làm lộ khóa hoặc mặc định mở dịch vụ ra Internet công cộng.
- Review mã và giấy phép dependency bên thứ ba. Ghi rõ threat model và giới hạn trước phát hành.
