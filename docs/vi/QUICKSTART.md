# Cài đặt nhanh — macOS và Windows

[English](../QUICKSTART.md) · [Tiếng Việt](QUICKSTART.md)

**Bản ứng viên thử nghiệm.** Không sử dụng dữ liệu riêng tư hoặc production. Xem [CI](https://github.com/nmtuong97/peer-ferry/actions) trước khi build. Đọc [kiến trúc và giới hạn bảo mật](ARCHITECTURE.md).

## 1. Cài dependency

Cài [Rust](https://rustup.rs/) stable (Cargo và compiler), [LocalSend CLI](https://github.com/localsend/localsend/releases/tag/v1.19.0) v1.19.0 hoặc phiên bản đã xác minh tương thích và [Codex CLI](https://github.com/openai/codex). Đăng nhập Codex trên mỗi máy. Mac: `brew install localsend-cli`. Windows: tải native executable và thêm vào PATH, hoặc truyền đường dẫn tuyệt đối khi init. Dùng `codex.exe` native thay vì wrapper .cmd/.bat. Nếu cần, tìm binary native trong bản phân phối Codex đã cài.

Kiểm tra `localsend-cli --version`, `localsend-cli --help`, `codex --version`, `codex exec --help`, `rustc --version`, `cargo --version`. Worker cần các flag exec được hỗ trợ: read-only, ephemeral, ignore-user-config và output-last-message.

Trên cả hai máy:

```sh
git clone https://github.com/nmtuong97/peer-ferry.git
cd peer-ferry
git switch feat/technical-mvp
cargo build --all-targets
cargo test --all-targets
cargo install --path .
peerferry --version
```

Sau khi merge, dùng main hoặc commit đã review thay cho nhánh feature. Đảm bảo thư mục Cargo bin thuộc PATH; mở terminal mới nếu cần.

### Script hỗ trợ theo hệ điều hành (tùy chọn)

Chạy trong repository đã checkout, sau khi cài Rust và dependency ở trên:

| Thao tác | macOS (Terminal) | Windows (PowerShell) |
| --- | --- | --- |
| Test và cài binary native | `bash scripts/macos.sh build` | `.\scripts\windows.ps1 -Action build` |
| Khởi tạo node (một lần, nhập shared secret) | `bash scripts/macos.sh init` | `.\scripts\windows.ps1 -Action init` |
| Đăng ký MCP cấp người dùng | `bash scripts/macos.sh register` | `.\scripts\windows.ps1 -Action register` |
| Gửi một message kiểm tra và chờ ACK xác thực | `bash scripts/macos.sh ping 180` | `.\scripts\windows.ps1 -Action ping -TimeoutSeconds 180` |

Script không cài phần mềm bên thứ ba hay bật thực thi từ xa. Windows có thể truyền đường dẫn EXE native bằng `-LocalSendPath` và `-CodexPath`. macOS dùng `PEERFERRY_LOCALSEND` và `PEERFERRY_CODEX` cho đường dẫn tùy chỉnh. Cả hai nhận `PEERFERRY_BIN` để chọn binary đã tải. Build cài vào thư mục Cargo bin, không cần sudo. Tạo khóa dùng chung riêng tư trước init; không init hai lần. Chỉ ping khi đã chạy receiver/daemon hai bên, thực hiện pairing lần đầu theo hướng dẫn bên dưới. Hết thời gian là **chưa kiểm chứng**, không tự gửi lại. Xem [scripts/](../../scripts/).

## 2. Cấu hình ghép đôi

Trên Mac tạo secret:

```sh
peerferry secret
peerferry init --node mac --peer windows
```

Nhập khóa hex 64 ký tự vừa tạo vào prompt ẩn. Chuyển khóa sang Windows qua kênh riêng tư (không paste vào Codex/chat, log hoặc argument).

Trên Windows PowerShell:

```powershell
peerferry init --node windows --peer mac
```

Nhập cùng secret. Nếu cần thêm `--localsend "C:\path\localsend-cli.exe" --codex "C:\path\codex.exe"` khi init. Alias receiver mặc định là PeerFerry-mac hoặc PeerFerry-windows. Có thể chọn `--target <IP-LAN-máy-kia>` khi init, nhưng có thể trùng thiết bị trong discovery khi cả hai sender chạy; ưu tiên alias duy nhất. Khi IP thay đổi, dừng process rồi cập nhật config cục bộ.

Trên cả hai máy:

```sh
peerferry doctor
peerferry register
codex mcp list
```

Register tạo cấu hình MCP STDIO cấp người dùng với đường dẫn binary và data directory tuyệt đối. Nếu đã có tên MCP, kiểm tra trước khi `codex mcp remove peerferry` và đăng ký lại. Khởi động lại Codex.

## 3. Chạy transport

Trên **mỗi** máy mở hai terminal: chạy `peerferry receiver` ở terminal đầu, `peerferry daemon` ở terminal thứ hai. Hai máy cần cùng LAN tin cậy. LocalSend GUI hoặc receiver khác dùng TCP 53317 có thể xung đột. Cho phép LocalSend trên mạng Private; discovery dùng UDP 53317. Không mở port ra Internet hay tắt firewall. PeerFerry tách danh tính và thư mục config LocalSend RX (53317) / TX (53318).

Terminal thứ ba trên Mac:

```sh
peerferry send "Xin chào từ Mac"
```

Trên Windows receiver, xác minh sender là PeerFerry-mac-tx rồi nhấn P để accept và pair. Khi Mac nhận ACK từ Windows, xác minh PeerFerry-windows-tx và nhấn P tương tự. Nếu prompt hết hạn, đợi retry. Pairing theo danh tính sender, phải tồn tại sau restart. Không bật accept mọi thiết bị hoặc chia sẻ qua trình duyệt. Pairing không thay thế xác thực giao thức bằng shared secret.

Chạy `peerferry list` trên Windows. Trên Mac dùng `peerferry get <UUID-do-send-trả-về>` để xem delivered. Thử ngược lại. Exit code 0 của LocalSend không đủ, phải có ACK PeerFerry.

## 4. Dùng MCP

Mở phiên Codex mới trên một trong hai máy. Prompt:

> Sử dụng peerferry peer_info, send_message để gửi lời chào, sau đó gọi get_message với ID trả về. Nếu queued hoặc awaiting_ack, báo trạng thái thực tế, không khẳng định đã giao.

Yêu cầu Codex gọi delegate_task với một câu hỏi phân tích dạng văn bản nhỏ. Ghi task ID. Chỉ giao task không làm worker tự chạy.

## 5. Worker cục bộ (tùy chọn; đọc kỹ)

Dùng tài khoản hệ điều hành ít quyền/môi trường worker riêng, không chứa file nhạy cảm, thông tin xác thực ngoài Codex cần thiết, tool khác hoặc dự án mật. Sandbox read-only **không** đảm bảo không thể đọc file không liên quan. Prompt từ xa không đáng tin; Codex gửi thông tin đến nhà cung cấp model. Không bật automation trên tài khoản có dữ liệu nhạy cảm truy cập được. Task từ xa không thể tự bật thực thi.

Trên Mac nhận:

```sh
mkdir -p "$HOME/peerferry-worker-empty"
peerferry run-task <UUID-task-nhận> --workspace "$HOME/peerferry-worker-empty"
```

Trên Windows nhận:

```powershell
New-Item -ItemType Directory -Force "$HOME\peerferry-worker-empty"
peerferry run-task <UUID-task-nhận> --workspace "$HOME\peerferry-worker-empty"
```

Review task hiển thị, gõ APPROVE. Hoặc bật batch tự động giới hạn tại máy nhận (ví dụ tối đa 2 task, idle 120 giây, 180 giây/task):

```sh
peerferry worker --workspace <workspace-trống-tuyệt-đối> --max-tasks 2 --idle-timeout-secs 120 --timeout-secs 180 --enable-remote-execution
```

Daemon phải đang chạy. Kiểm tra task gốc qua `peerferry get <UUID>` hoặc MCP get_task_result. Kết quả là text không đáng tin. Chưa hỗ trợ đệ quy tự động, ghi file hoặc chèn vào session đang chạy. Chưa hỗ trợ hủy; dừng worker có thể để task gián đoạn. Dùng `peerferry recover` sau khi xác nhận process ban đầu đã dừng. Không tự giao lại task unknown.

## 6. Xử lý lỗi và gỡ cài đặt

- `peerferry doctor` hiển thị data directory, cấu hình và kiểm tra version executable. Không kiểm tra kết nối LAN/pairing.
- Nếu queued: kiểm tra receiver, daemon, alias chính xác, quyền mạng nội bộ và pairing P hai chiều. Adapter retry exponential backoff, tối đa 12 lượt hoặc hết hạn 24 giờ rồi delivery_unknown.
- Config LocalSend RX/TX nằm dưới data directory PeerFerry. Không commit khóa/certificate hoặc xóa tùy tiện vì sẽ phải ghép đôi lại.
- Dừng receiver/daemon/worker bằng Ctrl+C và xác nhận không còn child process. Gỡ MCP: `codex mcp remove peerferry`. Gỡ binary: `cargo uninstall peerferry`. Nếu muốn xóa dữ liệu cục bộ, dừng toàn bộ process, xác định chính xác data directory riêng bằng doctor, sao lưu phần cần thiết rồi tự xóa. Xóa sẽ mất key, database và danh tính LocalSend. Khi đổi key cần cấu hình lại cả hai bên.
- MVP hỗ trợ cài từ source và process foreground. Chưa có auto-start/installer.

Tiếp tục [kịch bản kiểm chứng thiết bị](DEVICE_TEST.md).
