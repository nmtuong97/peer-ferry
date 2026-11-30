# Hướng dẫn đóng góp

[English](../../CONTRIBUTING.md) · [Tiếng Việt](CONTRIBUTING.md)

Cảm ơn bạn đã tham gia phát triển PeerFerry. Issue và pull request bằng tiếng Anh hoặc tiếng Việt đều được chào đón. Với thay đổi hành vi chung, cung cấp đủ bối cảnh để người đóng góp và maintainer hiểu được tác động ở cả hai ngôn ngữ.

1. Tìm issue hiện có. Thảo luận trước khi thay đổi lớn về kiến trúc, giao thức hoặc bảo mật.
2. Fork hoặc tạo nhánh có phạm vi rõ ràng; tách thay đổi không liên quan.
3. Viết commit có ý nghĩa (khuyến khích Conventional Commits, không bắt buộc).
4. Bổ sung kiểm thử phù hợp và cách tái lập. Không tuyên bố test chưa chạy là thành công.
5. Cập nhật tài liệu cả hai ngôn ngữ trong cùng PR khi hành vi thay đổi. Tuân thủ [hướng dẫn dịch thuật](../TRANSLATIONS.md).
6. Mở PR theo mẫu, ghi giới hạn và phản hồi review.

Dùng Rust stable và chạy `cargo build --all-targets`, `cargo test --all-targets`, `cargo clippy --all-targets`. CI chạy Linux, macOS và Windows. Test tích hợp dùng transport/runtime giả lập; kiểm thử thiết bị thật tách riêng tại [DEVICE_TEST.md](DEVICE_TEST.md). Dùng dữ liệu giả lập; không đưa khóa, thông tin xác thực, trạng thái cục bộ và artifact riêng tư vào Git.

Khi gửi đóng góp, bạn xác nhận có quyền cung cấp nội dung đó theo [giấy phép MIT](../../LICENSE) của dự án. Xác định mã và dependency bên thứ ba, giữ thông báo bản quyền và tuân thủ điều khoản tương ứng. Chào đón đóng góp có AI hỗ trợ, nhưng người đóng góp vẫn chịu trách nhiệm về tính đúng đắn, bảo mật và giấy phép.

Tuân thủ [quy tắc ứng xử](CODE_OF_CONDUCT.md). Báo lỗ hổng riêng tư theo [chính sách bảo mật](SECURITY.md).
