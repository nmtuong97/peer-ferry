# Quickstart — macOS and Windows

[English](QUICKSTART.md) · [Tiếng Việt](vi/QUICKSTART.md)

**Experimental candidate.** Do not use private or production data. Check the [CI runs](https://github.com/nmtuong97/peer-ferry/actions) before building. See [architecture](ARCHITECTURE.md) for security limits.

## 1. Install dependencies

Install [Rust](https://rustup.rs/) stable (Cargo, Rust compiler), [LocalSend CLI](https://github.com/localsend/localsend/releases/tag/v1.19.0) v1.19.0 or a verified compatible version, and [Codex CLI](https://github.com/openai/codex). Sign in to Codex on each device. On Mac: `brew install localsend-cli`. On Windows download the native executable and put it on PATH, or pass its absolute path during setup. For Codex on Windows use native `codex.exe`, not a .cmd/.bat wrapper. If necessary locate the native executable installed by your Codex distribution.

Check `localsend-cli --version`, `localsend-cli --help`, `codex --version`, `codex exec --help`, `rustc --version` and `cargo --version`. The worker requires supported exec flags including read-only, ephemeral, ignore-user-config and output-last-message.

On both devices:

```sh
git clone https://github.com/nmtuong97/peer-ferry.git
cd peer-ferry
git switch feat/technical-mvp
cargo build --all-targets
cargo test --all-targets
cargo install --path .
peerferry --version
```

After merge, use main or the reviewed commit instead of the feature branch. Cargo bin directory must be on PATH. Restart your terminal if necessary.

### Platform helpers (optional)

Run from the checked-out repository, after installing Rust and the dependencies above:

| Action | macOS (Terminal) | Windows (PowerShell) |
| --- | --- | --- |
| Test and install native binary | `bash scripts/macos.sh build` | `.\scripts\windows.ps1 -Action build` |
| Initialize node (one time, shared secret prompt) | `bash scripts/macos.sh init` | `.\scripts\windows.ps1 -Action init` |
| Register user MCP | `bash scripts/macos.sh register` | `.\scripts\windows.ps1 -Action register` |
| Send one test message and poll authenticated ACK | `bash scripts/macos.sh ping 180` | `.\scripts\windows.ps1 -Action ping -TimeoutSeconds 180` |

The helpers do not install third-party software or enable remote execution. On Windows use the native EXE paths with `-LocalSendPath` and `-CodexPath` if necessary. On macOS use `PEERFERRY_LOCALSEND` and `PEERFERRY_CODEX` for custom executable paths. Both accept `PEERFERRY_BIN` to select an already downloaded binary. The build action installs into the Cargo bin directory; no sudo is required. Generate the shared secret privately before init. Do not initialize twice. Run ping only after starting both receivers and daemons, and pair on the first transfer as described below. Timeout is **not verified**, not a reason to resubmit. The helpers are also in [scripts/](../scripts/).

## 2. Pair configuration

Generate a secret on Mac:

```sh
peerferry secret
peerferry init --node mac --peer windows
```

Enter the generated 64-character hex secret at the hidden prompt. Privately transfer it to Windows (do not paste it into Codex/chat, logs or command arguments).

On Windows PowerShell:

```powershell
peerferry init --node windows --peer mac
```

Enter the same secret. If required add `--localsend "C:\path\localsend-cli.exe" --codex "C:\path\codex.exe"` to init. Each peer uses the exact receiver alias PeerFerry-mac or PeerFerry-windows by default. An optional `--target <peer-LAN-IP>` at init selects an IP instead (may be ambiguous when both senders run; prefer unique alias). IP changes require local config update with processes stopped.

Run on both:

```sh
peerferry doctor
peerferry register
codex mcp list
```

Registration writes a user-level STDIO MCP configuration pointing to the absolute installed binary and its data directory. If the MCP name is already registered, inspect it before using `codex mcp remove peerferry` and registering again. Restart Codex to load the server.

## 3. Start transport

On **each** device, open two terminals. Run `peerferry receiver` in one and `peerferry daemon` in the other. Both devices must be on the same trusted LAN. The LocalSend GUI or another receiver using TCP 53317 may conflict. Allow LocalSend on the private network; discovery uses UDP 53317. Do not forward ports or disable your firewall. PeerFerry uses separate LocalSend identities and config directories for RX (53317) and TX (53318).

In a third Mac terminal:

```sh
peerferry send "Hello from Mac"
```

On Windows receiver, verify the sender is PeerFerry-mac-tx and press P to accept and pair. When Mac receives the Windows acknowledgment, verify PeerFerry-windows-tx and press P there too. Allow a retry if a pairing prompt times out. Pairing is per sender identity; it must persist across restart. Do not use open auto-accept or browser sharing. Pairing alone is not protocol authentication; the shared secret is also checked.

Run `peerferry list` on Windows. On Mac use `peerferry get <UUID-returned-by-send>` to see state delivered. Repeat in reverse. LocalSend exit zero is not sufficient; confirm the PeerFerry acknowledgment.

## 4. MCP usage

Start a fresh Codex session on either machine. Ask:

> Use peerferry peer_info, send_message to send a greeting, then get_message with the returned ID. If queued or awaiting_ack, report the current state without claiming delivery.

Ask Codex to call delegate_task with a small text-only analysis question. Save its returned task ID. This does not launch a worker by itself.

## 5. Local worker (optional; read first)

Use a dedicated low-privilege OS account/worker environment without sensitive files, credentials other than required Codex authentication, other enabled tools, or access to confidential projects. Read-only Codex sandbox is **not** a guarantee that unrelated files cannot be read. Inbound prompts remain untrusted, and Codex sends information to its model provider. Do not enable automation on an account containing sensitive accessible information. No remote task can enable execution.

On the receiving Mac:

```sh
mkdir -p "$HOME/peerferry-worker-empty"
peerferry run-task <inbound-task-UUID> --workspace "$HOME/peerferry-worker-empty"
```

On receiving Windows:

```powershell
New-Item -ItemType Directory -Force "$HOME\peerferry-worker-empty"
peerferry run-task <inbound-task-UUID> --workspace "$HOME\peerferry-worker-empty"
```

Review the displayed request and type APPROVE. Or explicitly enable a locally bounded automatic batch (here max 2 tasks, 120s idle, 180s per task):

```sh
peerferry worker --workspace <absolute-empty-workspace> --max-tasks 2 --idle-timeout-secs 120 --timeout-secs 180 --enable-remote-execution
```

The daemon must remain running. Poll the original task using `peerferry get <UUID>` or MCP get_task_result. The result is untrusted text. No automatic recursion, write-enabled tasks or session injection are supported. Cancellation is not implemented; stopping the worker may leave an interrupted task. Use `peerferry recover` after verifying the original process is stopped. Never resubmit automatically after unknown.

## 6. Troubleshooting and removal

- `peerferry doctor` shows data directory, config status and executable version checks. It does not test LAN reachability or pairing.
- If queued: check receiver, daemon, exact alias, local network permissions, and P pairing on both devices. The transport adapter retries with exponential backoff, maximum 12 attempts or 24h expiry, then delivery_unknown.
- Separate LocalSend RX/TX config directories live under the PeerFerry data directory. Do not copy certificates/keys into Git; do not delete them casually, or pairing will need to be repeated.
- Stop receiver/daemon/worker with Ctrl+C; verify no child process remains. To unregister: `codex mcp remove peerferry`. To remove executable: `cargo uninstall peerferry`. To erase local state, first stop all processes, identify the exact dedicated data directory with doctor, back up anything needed, and delete it manually. This removes pairing key, database, and identity files. Both peers need reconfiguration when rotating keys.
- Source installation and foreground processes are the initial supported workflow. Background auto-start/installers are not included.

Continue to the [device validation plan](DEVICE_TEST.md).
