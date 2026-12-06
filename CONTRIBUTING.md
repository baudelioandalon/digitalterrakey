# Contributing to CRIPTOKEY

Thank you for your interest in contributing to **CRIPTOKEY**.

## Governance & Merge Approval

CRIPTOKEY is maintained under a sole-owner governance model enforced via [`.github/CODEOWNERS`](.github/CODEOWNERS):

- Direct pushes and force pushes to `main` are disabled.
- All external and internal changes must be submitted via a **Pull Request** targeting `main`.
- Every PR requires a passing CI run (`.github/workflows/ci.yml`) and explicit approval from `@baudelioandalon` before merge.

## Development Workflow

1. Fork the repository and create a focused topic branch from `main`.
2. Ensure all changes preserve CRIPTOKEY's zero-retention, fail-closed entropy, and zero-PII (`LFPDPPP` / `GDPR`) invariants.
3. Keep `criptokey-domain` (`--no-default-features`), `criptokey-crypto`, and `criptokey-wave` cleanly compilable to `wasm32-unknown-unknown`.
4. Run the full verification gate locally before opening your Pull Request:

```bash
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown -p criptokey-domain --no-default-features
cargo check --target wasm32-unknown-unknown -p criptokey-crypto
cargo check --target wasm32-unknown-unknown -p criptokey-wave
```

## Pull Request Guidelines

- Keep commit messages imperative, concise, and technical.
- Include unit or integration tests for new cryptographic, spatial, ingestor, or API behavior.
- Never commit `.env` files, real API keys, FaceCheck HMAC secrets, or SQLite database artifacts.

## License

By submitting a contribution, you agree that your work will be licensed under the [Apache License, Version 2.0](LICENSE).
