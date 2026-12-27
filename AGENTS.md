# AGENTS.md

- Read `.agents/skills/sigmaos-upload-maintenance/SKILL.md` before changing code, manifests, tests, or documentation.
- Enforce `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`, SigmaOS identity only, single `main` branch, and zero hardcoded secrets.
- Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test` before committing.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
