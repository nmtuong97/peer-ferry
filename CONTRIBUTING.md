# Contributing

[English](CONTRIBUTING.md) · [Tiếng Việt](docs/vi/CONTRIBUTING.md)

Thank you for helping build PeerFerry. English and Vietnamese issues and pull requests are welcome. For changes to shared behavior, include enough context for maintainers and contributors in either language to understand the impact.

1. Search existing issues. Discuss significant architecture, protocol or security changes before implementation.
2. Fork or create a focused branch; keep unrelated changes separate.
3. Use descriptive commits (Conventional Commits encouraged, not mandatory).
4. Add appropriate tests and document how to reproduce them. Never claim an unrun test passed.
5. Update both documentation languages in the same PR when behavior changes. Follow [translation guidelines](docs/TRANSLATIONS.md).
6. Open a PR using the template, describe limitations, and respond to review.

Use Rust stable and run `cargo build --all-targets`, `cargo test --all-targets`, and `cargo clippy --all-targets`. CI runs on Linux, macOS and Windows. Integration tests use fake transport/runtime; physical-device checks are separate in [DEVICE_TEST.md](docs/DEVICE_TEST.md). Use synthetic data and keep secrets, credentials, local state and private artifacts out of Git.

By submitting a contribution, you represent that you have the right to submit it under the project's [MIT license](LICENSE). Identify third-party code and dependencies, preserve their notices and comply with their terms. AI-assisted contributions are welcome, but the contributor remains responsible for correctness, security and licensing.

Follow the [code of conduct](CODE_OF_CONDUCT.md). Report security vulnerabilities privately using the [security policy](SECURITY.md).
