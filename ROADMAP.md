# Roadmap

[English](ROADMAP.md) · [Tiếng Việt](docs/vi/ROADMAP.md)

This is a proposed sequence, not a release-date commitment.

| Milestone | Scope | Status |
| --- | --- | --- |
| M0 — Foundation | MIT, bilingual documentation, contribution and security policies, project brief | Initialized |
| M1 — Transport spike | Real macOS/Windows pairing, concurrent send/receive, ACK, failure and restart tests | Planned |
| M2 — Messaging MVP | Node identity, durable queue, authenticated messages, MCP tools and local CLI | Implemented candidate; validation pending |
| M3 — Delegation MVP | Opt-in Codex worker, read-only tasks, correlated results and budgets | Implemented candidate; device validation pending; cancellation deferred |
| M4 — Distribution | Cross-platform CI, source installation, diagnostics and native build artifacts | CI configured; service installation and releases deferred |
| Later | Additional transports, runtimes, platforms, artifacts and optional desktop UI | Exploratory |

## Acceptance gates

- M1: verify official LocalSend behavior on both operating systems; record blockers and choose a compatible transport adapter.
- M2: verify two-way messaging, offline delivery/retry, replay rejection, deduplication and restart recovery.
- M3: verify a real read-only task in both directions, no execution by default, and predictable failure behavior.
- M4: publish versioned artifacts only after platform checks, license review and documented security limitations.

Milestones may change through public discussion. See the [project brief](PROJECT_BRIEF.md).
