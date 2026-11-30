# Technical architecture and threat model

[English](ARCHITECTURE.md) · [Tiếng Việt](vi/ARCHITECTURE.md)

## Design

The initial Rust implementation is one binary with modular interfaces: config, protocol, store, transport, worker, MCP and CLI. Splitting crates later is possible without changing the network envelope. No central service or network listener beyond LocalSend is introduced. The MCP server is local STDIO and SQLite is the inter-process mailbox. The daemon scans incoming files, commits verified messages and sends outbox packets. The receiver is the official LocalSend interactive CLI. Worker is separately activated by the local operator; it has no remote control surface. All peer information is statically configured in this candidate.

## Envelope v1

Files ending in .pf contain JSON {version, nonce, ciphertext}. Nonce and ciphertext are hex; nonce is a random 24-byte XChaCha20-Poly1305 nonce. A 32-byte randomly generated secret is manually shared between exactly two peers. The authenticated associated data is peerferry-envelope-v1. The encrypted JSON contains version, UUID, sender, recipient, kind, creation time, correlation UUID, text and optional result outcome. Kinds: message, task, ack, result. Only text (16,000 UTF-8 bytes) is accepted; file payload limit is 256 KiB, TTL 24 hours, allowed future clock skew 5 minutes. Every retry gets a fresh nonce and a new temporary filename but preserves message ID. No automatic key exchange, rotation or forward secrecy.

## Delivery and execution semantics

Outgoing: queued -> awaiting_ack -> delivered, or delivery_unknown when retries expire. A task result changes the origin's record to succeeded/failed/unknown; late ACK cannot overwrite a final result. Delivered means durable receipt on the peer, not running or completed. Inbound task: pending -> running -> succeeded/failed/unknown. Duplicate IDs with identical content are not executed twice; duplicates are acknowledged again. Different content under the same ID is rejected. An ACK must correlate to an outgoing non-ACK; a result must correlate to an outgoing task and be unique. Transactions persist the record and ACK/result together. A crash after claiming a task leads to unknown, not automatic execution again. This is at-least-once packet delivery with deduplication, not exactly-once external effects.

## Adapters

- LocalSend CLI v1.19.0: native process, directed send with --to, distinct TX and RX XDG_CONFIG_HOME and ports. PeerFerry checks application ACK; a transport exit code alone is not delivery. Dedicated inbox and encrypted temporary outgoing file. Incomplete/invalid packets do not trigger actions; stale invalid packets are removed. Receiver is interactive, must be kept running, and requires pairing.
- Codex CLI: native subprocess; local operator chooses empty workspace and read-only policy, no unattended execution by default. Per-task approval or explicit bounded batch (1–10 tasks, idle and task limits up to 600 seconds). Noninteractive exec reads prompt from file/stdin, returns final text. No provider policy bypass or remote executable/arguments/workspace selection. It ignores interactive user config for worker isolation, disables PeerFerry MCP, and uses no persistent session. Do not use this option if your own local configuration is required to enforce security controls. Managed requirements and execution rules are not intentionally bypassed. Use a dedicated account and verify actual restrictions.
- MCP: JSON-RPC over newline-delimited STDIO; initialize, ping, tools/list, tools/call. Seven tools return text JSON plus structuredContent, with bounded request size and validated tool arguments. This is a minimal implementation, not a full MCP SDK or certification. No notifications for inbound messages; clients poll.

## Threat model and limitations

Assume an attacker can observe LAN traffic, spoof aliases/IPs, deliver arbitrary files or replay old packets. A mismatched key, wrong direction, tampered ciphertext, malformed IDs and expired packets fail verification. Pair only the intended LocalSend TX device. Do not accept arbitrary senders. Confidentiality/integrity of envelopes does not protect metadata, local DB, process memory, traffic timing, device compromise, or keys stolen from either peer. Shared key holders can impersonate their counterpart; both peers must be trusted. Unix data directories use 0700 and key file 0600; Windows relies on the user's profile ACLs. SQLite stores plaintext task/result history. Back up and restrict the data directory. There is no retention/cleanup policy for history yet. Disk and file flooding by trusted/paired senders remains possible.

A remote prompt is untrusted and may attempt prompt injection or disclosure. Read-only sandbox limits writes, not all reads/network effects. Worker result is sent to the peer and model provider may receive data. Dedicated low-privilege account, no confidential data, no other powerful integrations, and human review are required for initial tests. Direct child timeout is bounded, but descendant process termination is not guaranteed across OSes. No task cancellation, remote shell, file attachments, dynamic peer discovery, auto-start service, multi-peer routing or live session steering in this candidate. No token/cost cap is enforced; time and task budgets limit execution attempts, not provider billing.

## Verification

CI compiles and tests Linux/macOS/Windows when permitted; unit/integration tests simulate transport and Codex. Native LocalSend/Codex and real device behavior still require the [device test](DEVICE_TEST.md). CI success does not prove live integration. Dependencies use compatible version ranges until a reviewed Cargo.lock is generated and committed. No release is declared.
