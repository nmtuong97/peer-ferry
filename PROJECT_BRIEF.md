# Project brief

[English](PROJECT_BRIEF.md) · [Tiếng Việt](docs/vi/PROJECT_BRIEF.md)

## Mission

Make it possible for AI agents on a user's trusted devices to cooperate without manually copying prompts, files and results between computers.

## Initial users and scope

Developers with a macOS and a Windows machine on the same local network, running Codex CLI. Both peers have equal roles; a task originator is the coordinator for that task only.

## Proposed architecture

- **MCP interface:** local STDIO server, typed tool arguments and structured results.
- **Node service:** persistent inbox/outbox, task state, policy enforcement and worker lifecycle independent of a particular MCP session.
- **Transport adapter:** start with official LocalSend CLI; verify pairing, sender/receiver concurrency, file completion and error semantics on both platforms. Do not assume its interactive receiver supports unattended service operation.
- **Runtime adapter:** initially Codex CLI via its supported non-interactive interface. Do not automate unrelated interactive sessions or bypass provider policies.
- **Storage:** proposed local SQLite state and separate payload storage.
- **Implementation direction:** Rust-first, adapter-based native runtime; language choice and dependency decisions should be documented before implementation. A small prototype may be used to validate integration assumptions.

## MVP contract

Proposed tools: `peer_info`, `send_message`, `list_messages`, `delegate_task`, `get_task_status`, `get_task_result`, and `cancel_task` (only when cancellation is supported). Tool names and contracts are not stable yet.

Implementation candidate v0.1.0 uses Rust modules in a single crate, XChaCha20-Poly1305 envelopes, SQLite, LocalSend CLI and STDIO MCP. Cancellation is deferred; `peerferry recover` marks interrupted tasks unknown. The MVP must demonstrate both directions of delivery, a correlated acknowledgment, deduplication across restarts, an offline/reconnect scenario, and an explicitly enabled read-only Codex task returning a result. Transport success does not prove task success. Results must distinguish queued, delivered, running, succeeded, failed and unknown states.

## Security boundaries

A received payload is untrusted until authenticated, validated and authorized. Device discovery, aliases and network proximity do not establish identity. Authenticate messages, use replay protection, restrict inputs and sizes, enforce local workspace/permission policies, and do not turn message content into arbitrary shell commands. Remote execution is disabled by default. Bound retries, time, concurrency and delegation depth. Keep credentials local and redact sensitive logs.

## Non-goals for MVP

Central cloud coordination, unrestricted remote shell, arbitrary remote workspace access, autonomous recursive swarms, automatic firewall changes, public-Internet exposure and claims of offline AI inference. Support for additional platforms, runtimes and transports is future work.

## Release gate

Do not advertise working cross-device automation until tested with real macOS and Windows nodes. Document tested dependency versions, limitations, install/uninstall, security behavior and reproducible verification. See the [roadmap](ROADMAP.md).
