# Tổng quan dự án

[English](../../PROJECT_BRIEF.md) · [Tiếng Việt](PROJECT_BRIEF.md)

## Sứ mệnh

Giúp các AI Agent trên thiết bị tin cậy của người dùng phối hợp mà không phải sao chép thủ công prompt, file và kết quả qua lại.

## Người dùng và phạm vi ban đầu

Lập trình viên có một máy macOS và một máy Windows cùng mạng nội bộ, sử dụng Codex CLI. Hai thiết bị có vai trò ngang hàng; bên giao việc chỉ điều phối nhiệm vụ tương ứng.

## Kiến trúc dự kiến

- **Giao diện MCP:** server STDIO cục bộ, tham số có kiểu và kết quả có cấu trúc.
- **Dịch vụ Node:** inbox/outbox bền vững, trạng thái nhiệm vụ, kiểm soát chính sách và vòng đời worker độc lập với từng phiên MCP.
- **Adapter truyền tải:** bắt đầu bằng LocalSend CLI chính thức; kiểm chứng ghép đôi, gửi/nhận đồng thời, file hoàn tất và ngữ nghĩa lỗi trên cả hai nền tảng. Không mặc định receiver tương tác có thể chạy dịch vụ không cần giám sát.
- **Adapter runtime:** trước tiên dùng giao diện non-interactive được Codex CLI hỗ trợ. Không điều khiển phiên tương tác không liên quan hay né chính sách nhà cung cấp.
- **Lưu trữ:** dự kiến SQLite cục bộ và vùng lưu payload riêng.
- **Hướng triển khai:** Rust-first, native runtime theo kiến trúc adapter; ghi lại quyết định về ngôn ngữ và dependency trước khi triển khai. Có thể dùng prototype nhỏ để xác minh giả định tích hợp.

## Phạm vi MVP

Công cụ dự kiến: `peer_info`, `send_message`, `list_messages`, `delegate_task`, `get_task_status`, `get_task_result` và `cancel_task` (chỉ khi hỗ trợ hủy). Tên và contract chưa ổn định.

Bản ứng viên v0.1.0 sử dụng các module Rust trong một crate, envelope XChaCha20-Poly1305, SQLite, LocalSend CLI và MCP STDIO. Chưa hỗ trợ hủy; `peerferry recover` đánh dấu tác vụ gián đoạn là chưa rõ kết quả. MVP phải chứng minh truyền hai chiều, ACK tương ứng, chống xử lý trùng qua khởi động lại, kịch bản offline/kết nối lại và tác vụ Codex read-only được bật rõ ràng có thể trả kết quả. Truyền thành công không đồng nghĩa xử lý nhiệm vụ thành công. Phân biệt trạng thái đang xếp hàng, đã giao, đang chạy, thành công, thất bại và chưa rõ.

## Ranh giới bảo mật

Payload nhận được không đáng tin cho tới khi được xác thực, kiểm tra và cấp quyền. Discovery, alias và cùng mạng không chứng minh danh tính. Xác thực thông điệp, chống replay, giới hạn dữ liệu, áp dụng chính sách workspace/quyền cục bộ; không biến nội dung thông điệp thành lệnh shell tùy ý. Tắt thực thi từ xa theo mặc định. Giới hạn retry, thời gian, đồng thời và độ sâu giao việc. Giữ thông tin xác thực cục bộ, loại bỏ dữ liệu nhạy cảm khỏi log.

## Ngoài phạm vi MVP

Điều phối cloud trung tâm, remote shell không giới hạn, truy cập workspace từ xa tùy ý, swarm đệ quy tự động, tự sửa firewall, mở dịch vụ ra Internet công cộng và cam kết AI inference offline. Các nền tảng, runtime và transport khác thuộc giai đoạn sau.

## Điều kiện phát hành

Không công bố tự động hóa liên thiết bị đã hoạt động trước khi thử nghiệm trên macOS và Windows thực tế. Ghi rõ phiên bản dependency đã kiểm thử, giới hạn, cách cài/gỡ, bảo mật và quy trình xác minh có thể tái lập. Xem [lộ trình](../../ROADMAP.md).
