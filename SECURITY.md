# Security policy

[English](SECURITY.md) · [Tiếng Việt](docs/vi/SECURITY.md)

## Supported versions

PeerFerry is pre-alpha. There are no supported production releases or security maintenance guarantees yet.

## Reporting a vulnerability

Do not open a public issue containing exploit details, credentials, private payloads or personally identifying logs. Use [GitHub private vulnerability reporting](https://github.com/nmtuong97/peer-ferry/security/advisories/new) if enabled. If unavailable, contact the [maintainer](https://github.com/nmtuong97) through an available private channel; share sensitive details only after confirming a private channel.

Provide affected commit/version, environment, expected/actual behavior, impact, and safe reproduction using synthetic data. Coordinate disclosure with maintainers. No response or fix deadline is promised.

## Security expectations for implementation

- Explicit enrollment and authentication; never trust a peer solely by alias, IP or LAN membership.
- Remote task execution off by default; local policy determines permitted runtime, workspace and capabilities.
- Treat inbound prompts, files and results as untrusted input; validate, reject replay and duplicate execution, and limit size, time and concurrency.
- Do not execute arbitrary remote shell strings, silently grant privileges, leak secrets or expose services to the public Internet by default.
- Review third-party code and dependency licenses. Document threat model and known limitations before shipping.
