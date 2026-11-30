# PeerFerry

**Nhiều thiết bị. Một đội ngũ AI Agent.**

[English](README.md) · [Tiếng Việt](README.vi.md)

[![Giấy phép: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

PeerFerry là dự án mã nguồn mở đang ở giai đoạn đầu, hướng tới kết nối các AI Agent trên những thiết bị cá nhân. Mục tiêu là cho phép Agent trao đổi thông điệp, giao nhiệm vụ và trả kết quả qua mạng nội bộ tin cậy mà không cần máy chủ PeerFerry trung tâm.

## Trạng thái dự án

**Pre-alpha / bản ứng viên Technical MVP.** Đã triển khai mã Rust, MCP STDIO, adapter LocalSend, giao tiếp SQLite và worker Codex bật chủ động. Chưa có bản ổn định hoặc xác nhận kiểm chứng thành công trên Mac–Windows thật. Xem [CI](https://github.com/nmtuong97/peer-ferry/actions) và [kịch bản kiểm thử thiết bị](docs/vi/DEVICE_TEST.md).

## Bắt đầu

Cài Rust stable, LocalSend CLI chính thức v1.19.0 và Codex CLI native. Build từ source bằng `cargo install --path .`. Đọc [hướng dẫn cài đặt](docs/vi/QUICKSTART.md) để cấu hình hai máy, ghép đôi danh tính LocalSend, chạy receiver/daemon và đăng ký MCP. Đọc [kiến trúc và threat model](docs/vi/ARCHITECTURE.md) trước khi bật tác vụ từ xa.

## Mục tiêu ban đầu

- macOS và Windows là hai thiết bị ngang hàng; mỗi máy đều có thể giao hoặc nhận việc.
- MCP làm giao diện cho AI Client, trước tiên là Codex CLI.
- LocalSend CLI là adapter truyền tải đầu tiên trong mạng nội bộ.
- Hàng đợi bền vững, xác thực thiết bị, xác nhận đã nhận và chống xử lý trùng.
- Chỉ thực thi nhiệm vụ từ xa khi được bật rõ ràng, giới hạn workspace và ngân sách thực thi.
- Tài liệu tiếng Anh và tiếng Việt ngay từ đầu.

## Kiến trúc dự kiến

```mermaid
flowchart LR
    A[Codex trên macOS] --> B[MCP + dịch vụ cục bộ]
    B <--> C[Truyền tải LocalSend]
    C <--> D[Truyền tải LocalSend]
    D <--> E[MCP + dịch vụ cục bộ]
    E <---> F[Codex trên Windows]
```

Mỗi thiết bị quản lý cấu hình và trạng thái nhiệm vụ riêng. MCP cung cấp công cụ cho Agent; dịch vụ cục bộ quản lý giao nhận và tùy chọn thực thi nhiệm vụ. LocalSend chỉ là tầng truyền tải, không phải công cụ thực thi từ xa hay điều phối Agent.

PeerFerry hướng tới local-first, không đồng nghĩa AI hoạt động hoàn toàn offline: Codex và các nhà cung cấp model khác có thể cần Internet, tài khoản và hạn mức riêng.

## Tài liệu

| Nội dung | English | Tiếng Việt |
| --- | --- | --- |
| Tổng quan | [Brief](PROJECT_BRIEF.md) | [Tổng quan](docs/vi/PROJECT_BRIEF.md) |
| Lộ trình | [Roadmap](ROADMAP.md) | [Lộ trình](docs/vi/ROADMAP.md) |
| Đóng góp | [Guide](CONTRIBUTING.md) | [Hướng dẫn](docs/vi/CONTRIBUTING.md) |
| Bảo mật | [Policy](SECURITY.md) | [Bảo mật](docs/vi/SECURITY.md) |
| Cộng đồng | [Code of conduct](CODE_OF_CONDUCT.md) | [Quy tắc ứng xử](docs/vi/CODE_OF_CONDUCT.md) |

Xem thêm [hướng dẫn dịch thuật](docs/TRANSLATIONS.md), [quy tắc dành cho Agent](AGENTS.md) và [nhật ký thay đổi](CHANGELOG.md).

## Đóng góp

Chào đón ý tưởng, báo lỗi, tài liệu, bản dịch và đóng góp mã nguồn. Vui lòng đọc hướng dẫn đóng góp và bảo mật trước khi tham gia. Không đăng thông tin xác thực hoặc dữ liệu nhiệm vụ riêng tư.

## Giấy phép và dự án liên quan

PeerFerry sử dụng [giấy phép MIT](LICENSE). Dependency và mã nguồn bên thứ ba được tích hợp vẫn giữ giấy phép và thông báo bản quyền gốc.

Các dự án độc lập liên quan: [LocalSend](https://github.com/localsend/localsend), [Codex CLI](https://github.com/openai/codex) và [Model Context Protocol](https://modelcontextprotocol.io/). PeerFerry không phải sản phẩm chính thức của các dự án hoặc nhà phát triển đó.
