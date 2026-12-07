# Security Policy

## Scope

DigitalTerraKey handles cryptographic key derivation, `Ed25519` beacon signatures, `BLAKE3` Merkle inclusion proofs, anti-replay `HMAC-SHA256` FaceCheck ingestion, and strict zero-retention / zero-PII boundaries (`LFPDPPP` / `GDPR`).

Security-sensitive components include:

- `crates/digitalterrakey-crypto` — 2-character entropy extraction, domain separation (`ARCHITECT:v1`), `Argon2id` / `HKDF` KDFs, `BIP-39` / `SLIP-0010` / `BIP-32` / `X25519` derivation, `ZeroizeOnDrop` memory handling.
- `crates/digitalterrakey-wave` — `Quadkey` precision, Haversine wave propagation, and fail-closed `EntropyHealth` state transitions.
- `crates/digitalterrakey-ingestors` — `FaceCheckVerifier` HMAC verification, timestamp windowing, and replay protection.
- `crates/digitalterrakey-server` — Constant-time API key / forge token checks, session eviction, OpenAPI endpoints, and zero-retention SQLite WAL invariants.

## Reporting a Vulnerability

**Do not open a public GitHub issue for suspected security or cryptographic vulnerabilities.**

Instead, please report vulnerabilities privately via **GitHub Security Advisories** ("Report a vulnerability" under the repository's **Security** tab), email **[security@digitalterrakey.com](mailto:security@digitalterrakey.com)**, or contact `@baudelioandalon` directly with:

1. A clear description of the vulnerability and affected crate(s) or endpoint(s).
2. Steps to reproduce or a minimal proof of concept.
3. Assessment of potential impact (e.g., secret leakage, entropy downgrade, authentication bypass, replay, or PII exposure).

We will acknowledge receipt promptly, coordinate remediation privately, and credit reporters in release advisories (unless anonymity is requested).

## Operational Security Rules

- Never commit real `DIGITALTERRAKEY_BEACON_SEED_HEX`, `DIGITALTERRAKEY_API_KEYS`, `DIGITALTERRAKEY_ADMIN_KEY`, or `DIGITALTERRAKEY_FACECHECK_SECRETS` values.
- Keep `DIGITALTERRAKEY_ALLOW_ANONYMOUS_DERIVE=false` in production deployments.
- Ensure `EntropyHealth::Halted` always fails closed (`HTTP 503`) on key derivation and forge finalization.
- Official project domain: [https://digitalterrakey.com](https://digitalterrakey.com) · Security contact: [security@digitalterrakey.com](mailto:security@digitalterrakey.com) · General contact: [hello@digitalterrakey.com](mailto:hello@digitalterrakey.com) · Repository: [https://github.com/baudelioandalon/digitalterrakey](https://github.com/baudelioandalon/digitalterrakey).
