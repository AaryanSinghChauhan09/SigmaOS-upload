---
name: sigmaos-docs-wiki-and-security
description: Documentation, GitHub Wiki sync, and lintian-style security hygiene for SigmaOS-upload.
---

# SigmaOS-upload — Docs, Wiki & Security Hygiene Skill

Apply this skill when updating documentation, manifests, or CI/workflow files in `SigmaOS-upload` (inspired by Debian Policy, `lintian`, and `debsums`).

## 1. Present Repo Surfaces

- **Tracked Docs & Manifests:** `README.md`, `STATUS.md`, `wiki/Home.md`, `COMPONENT.toml`, `AGENTS.md`, `LICENSE`, `CHANGELOG.md`, `tools-sigmaos.sh`

## 2. Documentation & Wiki Sync

- Keep `README.md`, `STATUS.md`, and `wiki/Home.md` factual and aligned with actual implemented features and test counts — man-page-style accuracy: document what the code does, not what it intends to do.
- Maintain `GPL-3.0-or-later` in `LICENSE`, `COMPONENT.toml`, and `Cargo.toml` (where present).
- Document cross-repo connections (`tools-sigmaos.sh` and `COMPONENT.toml` `[contract]`) and keep `SigmaOS.wiki` consistent.
- **Debian `changelog`/`NEWS.Debian` discipline:** every user-visible change gets a `CHANGELOG.md` entry; describe behavior changes, not commit mechanics.
- **DEP-5-style copyright hygiene:** `LICENSE` must match the manifest; third-party code carries its own notices — never strip attribution.
- **`README` synopsis contract:** document synopsis, options, exit codes, and environment variables exactly as implemented; flag experimental surfaces honestly.
- **DEP-5 `copyright` machine-readability:** where a `copyright`/`NOTICE` file exists, keep it parseable (Machine-readable `Copyright:`/`License:` stanzas) — humans and tools both consume it.
- **`doc-base`-style registration:** if the component ships end-user docs, register them under a stable doc-base ID so help systems/man pages can locate them.
- **`changelog.gz` ship discipline:** generated release artifacts include a compressed changelog entry; docs and shipped metadata must agree on version and date.

## 3. Security & Git Hygiene

- **Zero Hardcoded Secrets:** never commit API keys, tokens, passwords, or private endpoints; read from environment variables or `SigmaOS-secret-manager`.
- **Secure defaults:** default-deny permissions, minimal file modes (0600/0640), no world-writable state, signature/checksum verification on by default.
- **Input hardening:** all external input (CLI args, files, network, IPC) is validated and length-bounded; no `eval`-style dynamic execution of untrusted data.
- **Single `main` Branch:** commit directly to `main` (or merge & delete feature branches after tests pass); rolling-release model (no stale tags/releases).
- **Origin-Leak Audit:** ensure `README.md`, `STATUS.md`, and `wiki/Home.md` contain SigmaOS-native descriptions only; upstream project names may appear only in internal parity/benchmark docs.
- **Supply-chain awareness:** pin dependency versions, prefer versions published >7 days, and record provenance for vendored/generated artifacts.
- **Linux & BSD least-privilege posture:** drop unnecessary capabilities, prefer `nftables` default-deny + AppArmor/seccomp confinement, and document any required privileges in `README.md` and `DEBIAN-GAPS.md`.

## 4. Programming Principles → Review Checklist

- **KISS/YAGNI:** no speculative abstractions or unused options; delete dead code rather than deprecating silently.
- **DRY:** shared parsing/formatting/validation lives in one place; duplicated logic across modules is a defect.
- **Interface segregation:** small focused traits/APIs; consumers depend only on what they use.
- **Open/closed & Liskov:** extend via new variants/modules, not by editing settled contracts; subtypes honor base contracts.
- **Composition over inheritance:** prefer composed structs/traits over deep class hierarchies.
- **Information hiding:** private fields + narrow public API; no pub-everything modules.
- **Optimize for deletion:** every module should be removable without breaking the rest of the fleet contract.
