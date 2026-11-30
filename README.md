# PeerFerry

**Different machines. One agent team.**

[English](README.md) · [Tiếng Việt](README.vi.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

PeerFerry is an early-stage, open-source project for connecting AI agents across personal devices. Its goal is to let agents exchange messages, delegate tasks and return results over a trusted local network without requiring a central PeerFerry server.

## Project status

**Pre-alpha / technical MVP candidate.** Rust source, STDIO MCP, LocalSend adapter, SQLite messaging and opt-in Codex worker are implemented. No stable release or successful physical macOS–Windows validation is claimed. Check [CI](https://github.com/nmtuong97/peer-ferry/actions) and follow the [device validation plan](docs/DEVICE_TEST.md).

## Getting started

Install Rust stable, official LocalSend CLI v1.19.0 and native Codex CLI. Build from source with `cargo install --path .`. Follow the [setup guide](docs/QUICKSTART.md) to configure both peers, pair their LocalSend identities, run the receiver and daemon, and register MCP. Read the [architecture and threat model](docs/ARCHITECTURE.md) before enabling remote tasks.

## Initial goals

- macOS and Windows as equal peers; either device can delegate or perform work.
- MCP as the interface for AI clients, initially Codex CLI.
- LocalSend CLI as the first transport adapter for local-network file delivery.
- Durable message queues, authenticated peers, acknowledgments and deduplication.
- Explicit opt-in for remote task execution, constrained workspaces and execution budgets.
- English and Vietnamese documentation from the beginning.

## Proposed architecture

```mermaid
flowchart LR
    A[Codex on macOS] --> B[MCP + local service]
    B <--> C[LocalSend transport]
    C <--> D[LocalSend transport]
    D <--> E[MCP + local service]
    E <---> F[Codex on Windows]
```

Each peer owns its local configuration and task state. MCP exposes operations to agents; the local service handles delivery and optionally runs tasks. LocalSend provides transport, not remote execution or agent orchestration.

PeerFerry aims to be local-first, not necessarily offline AI: Codex and other model providers may require Internet access and their own accounts or quotas.

## Documentation

| Resource | English | Tiếng Việt |
| --- | --- | --- |
| Project brief | [Brief](PROJECT_BRIEF.md) | [Tổng quan](docs/vi/PROJECT_BRIEF.md) |
| Roadmap | [Roadmap](ROADMAP.md) | [Lộ trình](docs/vi/ROADMAP.md) |
| Contributions | [Guide](CONTRIBUTING.md) | [Hướng dẫn](docs/vi/CONTRIBUTING.md) |
| Security | [Policy](SECURITY.md) | [Bảo mật](docs/vi/SECURITY.md) |
| Community | [Code of conduct](CODE_OF_CONDUCT.md) | [Quy tắc ứng xử](docs/vi/CODE_OF_CONDUCT.md) |

See [translation guidelines](docs/TRANSLATIONS.md), [agent instructions](AGENTS.md) and the [changelog](CHANGELOG.md).

## Contributing

Ideas, issues, documentation, translations and code contributions are welcome. Please read the contribution and security policies first. Do not post credentials or real private task payloads.

## License and upstream projects

PeerFerry is licensed under the [MIT License](LICENSE). Third-party dependencies and incorporated code retain their original licenses and notices.

Related independent projects: [LocalSend](https://github.com/localsend/localsend), [Codex CLI](https://github.com/openai/codex), and the [Model Context Protocol](https://modelcontextprotocol.io/). PeerFerry is not an official product of these projects or their maintainers.
