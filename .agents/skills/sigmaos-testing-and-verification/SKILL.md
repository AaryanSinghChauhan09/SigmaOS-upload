---
name: sigmaos-testing-and-verification
description: Isolated autopkgtest-style verification, AAA tests, and safety checks for SigmaOS-upload (Rust).
---

# SigmaOS-upload — Testing & Verification Skill

Apply this skill before finalizing any code, config, or script change in `SigmaOS-upload` (inspired by Debian `autopkgtest`, `piuparts`, and `sbuild` clean-room gates).

## 1. Observed Baseline

- **Language:** `Rust` · **Source Files:** 2 (551 LOC) · **Dedicated Test Files:** 1
- **Rust `#![forbid(unsafe_code)]`:** Enabled

## 2. Test Design Standards (AAA + FIRST)

- Structure every test with explicit **Arrange / Act / Assert** phases and keep tests Fast, Isolated, Repeatable, Self-validating, and Timely (offline, no network).
- **Temp-fixture isolation:** tests run in parallel threads sharing one process — every filesystem fixture must get a unique path per test (test-name arg, atomic counter, or timestamp), never a shared `temp_dir()/name-{pid}` path; shared pid-only dirs race and flake only on faster CI runners.
- Test both happy paths and negative/failure paths: malformed inputs, invalid CLI flags, missing files, permission errors, and boundary values.
- Never add `todo!()`, `unimplemented!()`, or placeholder assertions; every check must execute real implementation code.

## 3. Debian-Derived Verification Gates

- **`autopkgtest`-style isolation:** tests must run against the built artifact in a clean environment — no reliance on dev-machine state, installed peers, or network access.
- **`sbuild` clean-room principle:** the verification gate must pass on a pristine checkout; never depend on uncommitted files, generated caches, or local config.
- **`piuparts` install/test/remove lifecycle:** where the component produces installable artifacts, cover install → configure → remove → purge transitions and re-install over existing state.
- **Differential parity testing:** for tools with an upstream reference, compare stdout/stderr/exit-code and generated artifacts byte-for-byte against the reference implementation on identical fixtures.
- **`debcov`/`lintian` coverage mindset:** every public function, CLI flag, config key, and error path should be exercised; track uncovered surfaces explicitly in `STATUS.md`.
- **Determinism:** pin `SOURCE_DATE_EPOCH` and any time/RNG inputs in tests; assert stable output ordering (sorted keys, no hashmap iteration leakage).
- **Failure injection:** simulate crash-mid-write, truncated state files, corrupt input, and permission-denied paths; verify atomic-rename recovery and fail-fast errors.
- **`autopkgtest` test-kind coverage:** where the component ships an installable artifact, cover `autopkgtest-pkg`-style smoke (install → run → remove) in addition to source-tree unit tests.
- **`piuparts` upgrade-path coverage:** when a package format exists, test upgrade over a previous version (conffile prompts, maintainer-script transitions), not just fresh installs.
- **`sbuild` arch/repro matrix mindset:** record which architectures/feature-flags the verification covers; flag untested combinations honestly in `STATUS.md` rather than implying full coverage.
- **`debci`-style regression gating:** a change that breaks a previously-green check must fail loudly in CI with the failing command and fixture named — no silent skips.
- **GNU coreutils differential & signal checks:** test `SIGPIPE`/`EPIPE` clean exits, `--` end-of-options, binary/non-UTF-8 paths, and `LC_ALL=C` vs `UTF-8` locale behavior.
- **Linux namespace & sandbox isolation:** verify tools degrade gracefully without root, respect `XDG_*` / `NO_COLOR` / `TMPDIR`, and leave no stray temp files.

## 4. Programming Principles → Testable Checks

- **SRP:** unit-test each module boundary independently; integration tests only for real cross-module contracts.
- **Dependency inversion:** inject clocks, RNG, and I/O behind traits so tests stay deterministic and offline.
- **Fail-fast:** assert typed error variants and messages, not panics; `catch_unwind`/panic paths are bugs, not tests.
- **Idempotence:** run mutating operations twice; the second run must be a safe no-op or a clean, documented error.
- **Boundary values:** empty input, max sizes, unicode/UTF-8 edges, `u64::MAX`, off-by-one indices, and malformed encodings.

## 5. Mandatory Verification Gate

Run on the final tree before committing or reporting pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```
