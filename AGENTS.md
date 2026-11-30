# PeerFerry — agent instructions / Quy tắc dành cho Agent

## Read first

Read [PROJECT_BRIEF.md](PROJECT_BRIEF.md), [ROADMAP.md](ROADMAP.md), [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) before changes. Do not treat planned capabilities as implemented.

## Engineering rules

- Favor small, typed, testable interfaces; keep MCP, transport, runtime and storage separate. Prefer Rust for the production runtime; document any alternative.
- Keep macOS and Windows parity. Use platform adapters for paths, processes and services. Avoid hardcoded user paths.
- Never bypass sandbox, approvals, provider policy or peer authorization. Remote task execution must be explicitly enabled locally and limited to an authorized workspace.
- Validate inbound data, bound resource use, use durable state and idempotency, and distinguish delivery ACK from task completion.
- Do not execute arbitrary received commands. Do not store secrets, real identity keys, task payloads or generated private artifacts in Git. Use synthetic test fixtures.
- Preserve MIT for original project code and comply with all third-party licenses, including Apache-2.0 notices if incorporating LocalSend code.
- Update English and Vietnamese public docs together. Report exact tests run, failures and unverified platforms. Do not claim production readiness without end-to-end evidence.

## Quy tắc tương ứng

- Đọc tổng quan, lộ trình, hướng dẫn đóng góp và bảo mật trước khi sửa. Không coi tính năng dự kiến là đã có.
- Ưu tiên interface nhỏ, có kiểu, dễ test; tách MCP, transport, runtime và storage. Ưu tiên Rust cho runtime production; ghi rõ khi chọn hướng khác.
- Bảo đảm tương thích macOS/Windows; dùng adapter cho đường dẫn, process và service. Không hardcode đường dẫn cá nhân.
- Không né sandbox, phê duyệt, chính sách nhà cung cấp hoặc xác thực peer. Chỉ thực thi tác vụ từ xa khi bật cục bộ rõ ràng và trong workspace đã cấp quyền.
- Kiểm tra đầu vào, giới hạn tài nguyên, lưu trạng thái bền vững và chống trùng; phân biệt ACK giao nhận với hoàn thành nhiệm vụ.
- Không chạy lệnh tùy ý nhận từ xa. Không commit bí mật, khóa danh tính, payload thật hay artifact riêng tư. Dùng fixture giả lập.
- Giữ MIT cho mã gốc dự án và tuân thủ giấy phép bên thứ ba, bao gồm notice Apache-2.0 nếu tích hợp mã LocalSend.
- Cập nhật tài liệu Anh–Việt cùng nhau. Báo cáo đúng test đã chạy, lỗi và nền tảng chưa kiểm chứng. Không tuyên bố production-ready khi chưa có bằng chứng end-to-end.
