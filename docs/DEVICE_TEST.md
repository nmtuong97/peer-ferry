# Physical device acceptance — handover

[English](DEVICE_TEST.md) · [Tiếng Việt](vi/DEVICE_TEST.md)

Do not mark checks passed without evidence. Use a trusted LAN and synthetic prompts only; the initial validation must not include production data. Follow [quickstart](QUICKSTART.md). Record date, commit, OS versions, architecture, Rust/Codex/LocalSend versions and redacted evidence. Do not share key, identity.pem, raw database, private logs or personal paths.

| ID | Check | Expected evidence | Result |
| --- | --- | --- | --- |
| T01 | Build and test on both devices; peerferry doctor | Cargo build/test output, doctor dependency checks true | Pending |
| T02 | Pair Mac TX to Windows RX and Windows TX to Mac RX | Each verified P pairing, no public firewall exposure | Pending |
| T03 | Mac sends text, Windows lists and returns ACK | Same UUID, exact Unicode, origin delivered | Pending |
| T04 | Windows sends text, Mac lists and returns ACK | Same UUID, origin delivered | Pending |
| T05 | Restart receivers and daemon; send both ways | No new acceptance prompt for paired TX identities, delivery acknowledged | Pending |
| T06 | Stop receiver on one device; queue message; restart before retry expires | queued/awaiting_ack then delivered without manual resubmission | Pending |
| T07 | Wrong secret on isolated disposable test node or tampered packet using fake transport | Authentication fails; no task appears/runs | Pending |
| T08 | Restart Codex; list MCP tools and call peer_info/send_message/get_message | 7 tools exposed, structured IDs and confirmed ACK | Pending |
| T09 | Delegate a task with worker off | Pending inbound record; no Codex subprocess or result | Pending |
| T10 | Review and run task on Windows in empty workspace | Origin gets succeeded or meaningful failed state with correlated result; no unexpected writes | Pending |
| T11 | Reverse direction, then explicit one-task automatic worker | Same result semantics; worker stops at budget | Pending |
| T12 | Replay the exact authenticated file (synthetic disposable test); restart | No duplicate task execution, new ACK if needed | Pending |
| T13 | Interrupt a disposable worker, stop remaining processes, recover | unknown result; task cannot be claimed again | Pending |
| T14 | Unregister, stop processes, verify no remaining receiver or worker | MCP removed; ports/processes closed | Pending |

## Example prompt

Use PeerFerry MCP to delegate a text-only task: "Explain the difference between a queue and a stack in two sentences. Do not read files, call tools or use external services." Verify task ID and result. Do not grant broad permissions if Codex reports a sandbox restriction.

## Report template

- Commit / date:
- Mac OS, arch, dependency versions:
- Windows OS, arch, dependency versions:
- CI run link:
- T01–T14: PASS / FAIL / NOT RUN with sanitized evidence:
- Blocking issues and exact reproduction:
- Explicitly approved next action:

Acceptance: T01–T14 completed and reviewed, no critical security failure; otherwise retain pre-alpha status. If failure is caused by LocalSend receiver concurrency/pairing, keep the transport gate open rather than replacing it with an unverified workaround. Verify the actual Codex worker restrictions before allowing additional tasks.
