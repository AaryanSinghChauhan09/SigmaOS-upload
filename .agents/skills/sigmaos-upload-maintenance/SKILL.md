---
name: sigmaos-upload-maintenance
description: Maintain SigmaOS-upload (system): File upload / share service client
---

# SigmaOS-upload Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-upload` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-upload` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Beta`
- **Primary Language:** `Rust` · **Source Files:** 2 (551 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `file-upload`, `share-links`, `provider-abstraction`
- **Depends On:** None declared
- **Test Evidence:** 12 tests via stub-curl SIGMAOS_CURL (argv record + canned responses); dry-run/info/providers e2e verified; clippy -D warnings clean
- **Next Milestone:** upload.conf provider prefs; more providers (pixeldrain/tmpfiles); sha256 in result

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`

## 3. Domain Rules & Open-Source OS Parity (Init System & Service Supervision)

- **Competitor Parity Benchmarks (Internal Reference Only):** Devuan init-freedom, systemd unit/socket activation, OpenRC dependency graphs, runit/s6 lightweight supervision, FreeBSD rc.d.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Separate mechanism (process supervision, socket activation) from policy (service enablement, targets) without hardcoding PID-1 assumptions.
  - Avoid deadlocks and priority inversion in dependency startup; fail fast on cyclic or missing service units.
  - Enforce least-privilege service execution, clean signal/exit-code handling, and structured logging.
  - Maintain swappable init unit parity across systemd, OpenRC, runit, and s6.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Ensure unit/service lifecycle transitions are covered by isolated AAA tests.
- [ ] Verify dependency ordering and cyclic-graph rejection tests pass.
- [ ] Document swappable init integration in `STATUS.md` and `wiki/`.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
