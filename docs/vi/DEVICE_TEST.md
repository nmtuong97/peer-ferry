# Nghiệm thu thiết bị thật — bàn giao

[English](../DEVICE_TEST.md) · [Tiếng Việt](DEVICE_TEST.md)

Không đánh dấu pass khi chưa có bằng chứng. Chỉ dùng LAN tin cậy, prompt giả lập; không dùng dữ liệu production. Làm theo [quickstart](QUICKSTART.md). Ghi ngày, commit, OS, kiến trúc, phiên bản Rust/Codex/LocalSend và bằng chứng đã ẩn dữ liệu nhạy cảm. Không gửi key, identity.pem, DB thô, log riêng tư hay đường dẫn cá nhân.

| ID | Kiểm tra | Bằng chứng mong đợi | Kết quả |
| --- | --- | --- | --- |
| T01 | Build/test hai máy, peerferry doctor | Output Cargo build/test, dependency check true | Chờ |
| T02 | Pair Mac TX với Windows RX và ngược lại | Xác minh P từng phía, không mở firewall công cộng | Chờ |
| T03 | Mac gửi text, Windows đọc và trả ACK | UUID giống nhau, Unicode đúng, bên gửi delivered | Chờ |
| T04 | Windows gửi text, Mac đọc và trả ACK | UUID giống nhau, delivered | Chờ |
| T05 | Restart receiver và daemon, gửi hai chiều | Không hỏi lại với TX đã pair, ACK thành công | Chờ |
| T06 | Dừng receiver một máy; queue; bật lại trước khi hết retry | queued/awaiting_ack rồi delivered, không giao lại thủ công | Chờ |
| T07 | Key sai trên node thử nghiệm riêng hoặc packet bị sửa bằng fake transport | Xác thực thất bại; không hiện/chạy task | Chờ |
| T08 | Restart Codex, liệt kê MCP và gọi peer_info/send_message/get_message | 7 tool, ID có cấu trúc, ACK | Chờ |
| T09 | Giao task khi worker tắt | Task inbound pending; không có subprocess Codex/result | Chờ |
| T10 | Duyệt và chạy task trên Windows với workspace trống | Bên gửi nhận succeeded hoặc failed có ý nghĩa, result tương quan, không ghi ngoài dự kiến | Chờ |
| T11 | Chiều ngược lại và worker tự động giới hạn một task | Ngữ nghĩa result đúng, worker dừng theo ngân sách | Chờ |
| T12 | Replay chính file xác thực (thử nghiệm giả lập riêng), restart | Không thực thi task trùng, ACK lại nếu cần | Chờ |
| T13 | Ngắt worker thử nghiệm, dừng process còn lại, recover | Result unknown; không claim lại task | Chờ |
| T14 | Gỡ MCP, dừng process, xác minh receiver/worker đã dừng | MCP đã gỡ, port/process đóng | Chờ |

## Prompt mẫu

Dùng PeerFerry MCP giao task dạng text: "Giải thích sự khác nhau giữa queue và stack trong hai câu. Không đọc file, gọi tool hoặc dùng dịch vụ bên ngoài." Xác minh ID và result. Không cấp quyền rộng khi Codex báo giới hạn sandbox.

## Mẫu báo cáo

- Commit / ngày:
- Mac OS, arch, phiên bản dependency:
- Windows OS, arch, phiên bản dependency:
- Link CI run:
- T01–T14: PASS / FAIL / NOT RUN kèm bằng chứng đã ẩn dữ liệu nhạy cảm:
- Lỗi chặn và cách tái lập:
- Hành động tiếp theo được phê duyệt rõ:

Nghiệm thu: T01–T14 hoàn thành và review, không có lỗi bảo mật nghiêm trọng; nếu chưa thì giữ pre-alpha. Nếu LocalSend receiver concurrency/pairing lỗi, giữ gate transport mở thay vì dùng workaround chưa kiểm chứng. Xác minh giới hạn worker Codex thực tế trước khi cho phép thêm task.
