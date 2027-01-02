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

## 5. Foundational Upstream Stack Standards

- **Kernel, Boot & Firmware (Linux Kernel, GRUB, coreboot, OpenFirmware):** enforce clean hardware/policy separation, verified boot (`shim`/UKI/measured boot), ACPI/devicetree bounds checking, and atomic A/B boot-slot updates.
- **Toolchain, Build & VCS (GCC, LLVM/Clang, GNU Binutils, GNU Make, Git, Rust):** build with `-Wall -Werror`/sanitizers (`ASan`/`UBSan`) or `#![forbid(unsafe_code)]`, deterministic `SOURCE_DATE_EPOCH` outputs, clean DAG build rules, and atomic Git hygiene.
- **Core Userspace & IPC (glibc, D-Bus, systemd, GNU Coreutils, util-linux, GNU Bash):** honor locale/NSS/ABI boundaries, typed D-Bus interfaces, unit readiness/socket activation, POSIX/GNU streaming CLI parity, and `set -euo pipefail` shell safety.
- **Auth & Cryptography (sudo, PAM, OpenSSL, GnuTLS, OpenSSH):** least-privilege escalation, constant-time crypto primitives, TLS 1.3 + certificate pinning/revocation, zeroized key buffers, and no hardcoded credentials.
- **Networking & Compression (NetworkManager, systemd-networkd, nftables, iptables, WireGuard, cURL, zlib):** declarative netlink/DNS/VPN state, default-deny `nftables` rulesets, bounded HTTP/TLS timeouts & redirects, and zip-slip/zlib-bomb size limits.
- **Graphics, Audio & UI (Mesa3D, Wayland, X.Org Server, PipeWire, PulseAudio, GTK, Qt):** Wayland-first compositor/protocol hygiene with clean XWayland fallback, low-latency PipeWire graph routing, HiDPI/accessibility (`AT-SPI`) support, and non-blocking UI loops.
- **LFS & GNU Base System (GMP/MPFR/MPC, Meson/Ninja/Autotools/pkgconf/Bison/Flex/M4, Python/Perl/Tcl/Gawk/Sed/Grep/Diffutils/Findutils, Tar/Bzip2/XZ/Zstd/LZ4/file/PCRE2, e2fsprogs/kmod/procps-ng/psmisc/shadow/libxcrypt/libcap/attr/acl, ncurses/readline/iproute2/inetutils/sysvinit/sysklogd/man-db/kbd/vim/iana-etc):** maintain ABI/CLI parity, deterministic build-system outputs, bounded decompression/regex limits, xattr/ACL/capability preservation, and FHS `/etc/protocols` + `/etc/services` + man-db indexing.

## 4. Programming Principles → Review Checklist

- **KISS/YAGNI:** no speculative abstractions or unused options; delete dead code rather than deprecating silently.
- **DRY:** shared parsing/formatting/validation lives in one place; duplicated logic across modules is a defect.
- **Interface segregation:** small focused traits/APIs; consumers depend only on what they use.
- **Open/closed & Liskov:** extend via new variants/modules, not by editing settled contracts; subtypes honor base contracts.
- **Composition over inheritance:** prefer composed structs/traits over deep class hierarchies.
- **Information hiding:** private fields + narrow public API; no pub-everything modules.
- **Optimize for deletion:** every module should be removable without breaking the rest of the fleet contract.
