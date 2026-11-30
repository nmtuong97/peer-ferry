# Kiến trúc kỹ thuật và threat model

[English](../ARCHITECTURE.md) · [Tiếng Việt](ARCHITECTURE.md)

## Thiết kế

Rust runtime ban đầu là một binary với module config, protocol, store, transport, worker, MCP và CLI. Có thể tách crate sau mà không đổi envelope. Không có server trung tâm hay listener mạng ngoài LocalSend. MCP chạy STDIO cục bộ, SQLite làm mailbox liên process. Daemon quét file, lưu thông điệp đã xác thực rồi gửi outbox. Receiver là LocalSend CLI tương tác chính thức. Worker do người vận hành cục bộ bật riêng, không có interface điều khiển từ xa. Thông tin peer cấu hình tĩnh.

## Envelope v1

File .pf chứa JSON {version, nonce, ciphertext}. Nonce và ciphertext dạng hex; nonce XChaCha20-Poly1305 ngẫu nhiên 24 byte. Secret ngẫu nhiên 32 byte được chia sẻ thủ công giữa đúng hai peer. Associated data là peerferry-envelope-v1. JSON mã hóa gồm version, UUID, sender, recipient, kind, thời điểm tạo, UUID tương quan, text và outcome tùy chọn. Kind: message, task, ack, result. Chỉ nhận text tối đa 16.000 byte UTF-8; file tối đa 256 KiB, TTL 24 giờ, sai lệch đồng hồ tương lai tối đa 5 phút. Mỗi retry tạo nonce và tên file tạm mới nhưng giữ message ID. Chưa có key exchange, rotation tự động hoặc forward secrecy.

## Ngữ nghĩa giao nhận và thực thi

Outbound: queued -> awaiting_ack -> delivered hoặc delivery_unknown khi hết retry. Result chuyển task gốc sang succeeded/failed/unknown; ACK muộn không ghi đè kết quả. Delivered là phía nhận đã lưu bền vững, không phải running hoặc hoàn tất. Task inbound: pending -> running -> succeeded/failed/unknown. ID trùng và nội dung giống nhau không thực thi hai lần; ACK lại khi nhận trùng. ID trùng nội dung khác bị từ chối. ACK phải tương ứng outgoing không phải ACK; result phải tương ứng outgoing task và duy nhất. Transaction lưu record cùng ACK/result. Crash sau claim tạo unknown, không chạy lại tự động. Đây là truyền packet at-least-once có deduplication, không đảm bảo exactly-once cho hiệu ứng bên ngoài.

## Adapter

- LocalSend CLI v1.19.0: process native, directed send --to, XDG_CONFIG_HOME và port RX/TX riêng. PeerFerry kiểm tra ACK ứng dụng, exit code transport không đủ. Inbox riêng và file gửi tạm đã mã hóa. File chưa hoàn chỉnh/sai không kích hoạt hành động; file sai cũ được dọn. Receiver tương tác, phải duy trì chạy và ghép đôi.
- Codex CLI: subprocess native; người vận hành chọn workspace trống và chính sách read-only, mặc định không thực thi tự động. Duyệt từng task hoặc bật batch giới hạn (1–10 task, idle/task tối đa 600 giây). Exec đọc prompt qua file/stdin, trả text cuối. Không né chính sách nhà cung cấp hay nhận executable/argument/workspace từ xa. Bỏ cấu hình tương tác người dùng để cách ly worker, tắt MCP PeerFerry và không lưu session. Không dùng tùy chọn này nếu cấu hình cục bộ của bạn cần thiết để áp dụng kiểm soát bảo mật. Không cố tình né managed requirements và execution rules. Dùng tài khoản riêng và xác minh giới hạn thực tế.
- MCP: JSON-RPC theo dòng trên STDIO; initialize, ping, tools/list, tools/call. 7 tool trả JSON dạng text và structuredContent, giới hạn request và kiểm tra argument. Đây là bản tối thiểu, không phải SDK MCP đầy đủ hoặc được chứng nhận. Không có notification inbound; client poll.

## Threat model và giới hạn

Giả định kẻ tấn công có thể quan sát LAN, giả mạo alias/IP, gửi file bất kỳ hoặc replay. Key sai, hướng sai, ciphertext bị sửa, ID sai và packet quá hạn không qua xác thực. Chỉ pair sender TX LocalSend dự kiến, không nhận mọi sender. Mã hóa/xác thực envelope không bảo vệ metadata, DB cục bộ, bộ nhớ process, thời điểm lưu lượng, thiết bị bị chiếm quyền hay khóa bị đánh cắp. Người giữ shared key có thể giả mạo peer còn lại; cần tin cậy cả hai peer. Unix dùng data directory 0700 và key 0600; Windows dựa vào ACL profile. SQLite lưu lịch sử task/result dạng plaintext. Hạn chế truy cập và sao lưu data directory. Chưa có chính sách retention/dọn lịch sử. Thiết bị đã pair có thể gây đầy đĩa.

Prompt từ xa không đáng tin, có thể chèn chỉ dẫn hoặc tìm cách tiết lộ thông tin. Sandbox read-only hạn chế ghi, không chặn mọi truy cập đọc/network. Result gửi peer và model provider có thể nhận dữ liệu. Dùng tài khoản ít quyền riêng, không có dữ liệu mật, không tích hợp tool quyền cao và review thủ công trong thử nghiệm đầu tiên. Giới hạn timeout child trực tiếp, không đảm bảo dừng mọi process con trên mọi OS. Chưa hỗ trợ hủy task, remote shell, file đính kèm, discovery peer động, auto-start, routing nhiều peer hay session steering. Chưa giới hạn token/chi phí; ngân sách thời gian và số task giới hạn lượt thực thi, không giới hạn hóa đơn.

## Kiểm chứng

CI compile/test Linux/macOS/Windows khi được phép; test tích hợp giả lập transport/Codex. Native LocalSend/Codex và thiết bị thật vẫn cần [device test](DEVICE_TEST.md). CI pass không chứng minh tích hợp thật. Dependency dùng dải phiên bản tương thích tới khi tạo và commit Cargo.lock đã review. Chưa công bố release.
