---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-upload (system, Rust).
---

# SigmaOS-upload — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-upload` (`Init System & Service Supervision`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `systemd` / `sysvinit` / Devuan `openrc`/`runit` unit separation and `policy-rc.d` discipline
- **Linux Mint Benchmark:** Linux Mint desktop session service readiness, non-blocking startup, and clear service diagnostics
- **Contract:** `provides`: `file-upload`, `share-links`, `provider-abstraction` · `depends_on`: none

## 2. Debian-Derived Engineering Practices

- **Debian Policy & `debhelper` sequencing:** keep build/install steps ordered and idempotent — configure → build → check → install → binary — so any stage can be re-run safely (inspired by `dh` sequencer guarantees).
- **`debian/rules`-style fail-fast:** validate inputs (package names, versions, paths, architectures) before any mutation; reject `..` traversal, absolute-path escapes, and malformed version strings up front.
- **Maintainer-script safety:** any install/remove/upgrade hook logic must be idempotent, tolerate re-entry, and never leave the system half-configured — model `postinst`/`prerm`/`postrm` failure semantics (`set -e`, explicit `exit 0` on missing state).
- **`dpkg` field semantics:** honor `Depends`/`Pre-Depends`/`Recommends`/`Suggests`/`Enhances` distinctions and `Provides`/`Replaces`/`Breaks`/`Conflicts`/`Essential` semantics when declaring component relationships in `COMPONENT.toml` `[contract]`.
- **Epoch & version discipline:** compare versions with epoch:upstream-revision semantics; never treat `1.0-1` and `1.0` as equal; reject non-debian-policy version strings.
- **`watch`/`uscan` upstream tracking:** record upstream project + version-check URL in the manifest/wiki so point-release parity sweeps are repeatable.
- **Quilt-style patch hygiene:** keep local changes as minimal, reviewable, revertible patches with clear rationale — never vendor silently diverged upstream code without attribution notes.
- **`lintian`-class static checks:** run the repo's linter/formatter/clippy-equivalent and treat warnings as release blockers, matching `lintian`'s zero-warning release gate (`--pedantic`-class strictness for release candidates).
- **Diversion & conffile awareness:** respect admin-edited config files (conffiles, diversions) — tools must merge/prompt rather than clobber local modifications.
- **Reproducible builds:** honor `SOURCE_DATE_EPOCH`; normalize timestamps, ownership, and file ordering in any generated artifact (debian `reproducible-builds` + `.buildinfo`/diffoscope conventions).
- **`debootstrap`/`mmdebstrap` bootstrap discipline:** any image/rootfs assembly must start from a pinned, signed base and verify checksums/signatures before layering components — never assemble from unverified tarballs.
- **Local archive hygiene (`apt-ftparchive`/`reprepro`/`dpkg-scanpackages`):** generated package indexes must be deterministic, sorted, and regenerated after every artifact change; never hand-edit `Packages`/`Release` indices.
- **`debconf` preseeding:** noninteractive installs must accept `DEBIAN_FRONTEND=noninteractive` + debconf-set-selections-style defaults; never block on interactive prompts in automation paths.
- **`ucf`/`dpkg-divert`/`dpkg-statoverride` semantics:** when a component ships files that may be admin-modified or shadowed, model the conffile/diversion/statoverride lifecycle explicitly instead of blind overwrite.
- **`deborphan`/`debfoster` dependency hygiene:** declared dependencies must be minimal and justified; document why each `depends_on` entry is required (Depends vs Recommends vs Suggests).
- **`apt-listchanges`/`apt-listbugs` upgrade-review discipline:** user-visible behavior changes must be summarized in `CHANGELOG.md`/`NEWS` before release, matching Debian's changelog-driven upgrade review flow.
- **`debdiff`/`dpkg-vendor` point-release review:** when tracking an upstream reference, diff point releases and record intentional deviations; silent drift is a defect.
- **`debhelper` compat-level pinning:** build/packaging glue must declare an explicit compat level and use only the `dh_*` sequence commands appropriate to it — no implicit latest-compat assumptions.
- **`dpkg-architecture` multiarch discipline:** parameterize host/build/target triplets (`x86_64-linux-gnu`, `aarch64-linux-gnu`) and install paths (`/usr/lib/<triplet>`) cleanly instead of hardcoding `amd64` or `/usr/lib64`.
- **`policy-rc.d` & `deb-systemd-helper` init-freedom:** decouple service enablement/policy from PID-1 mechanism; honor `policy-rc.d` and support `systemd`, `OpenRC`, `runit`, and `s6` contracts.
- **`dpkg-trigger` deferred hook batching:** coalesce repeated post-install updates (icon caches, MIME DB, initramfs, ldconfig) into idempotent triggers rather than running N times per transaction.
- **`apt-pinning` & `needrestart` upgrade safety:** honor explicit suite/pocket priorities (`trixie` vs `trixie-sigmaos`) and signal reboot-required / service-restart state atomically after upgrades.
- **`debsums` & `dpkg-statoverride` integrity:** verify installed file checksums and preserve explicit admin permission overrides across upgrades.
- **`DEBIAN-GAPS.md` & `verify-deb-policy.sh` gap tracking:** maintain `DEBIAN-GAPS.md` (via `SigmaOS/scripts/generate_debian_gaps_md.py`) and verify built `.deb` packages against `SigmaOS-pkgs-deb/tests/verify-deb-policy.sh` (control fields, DEP-5 `copyright`, compressed changelogs/manpages, and `DEBIAN/conffiles`).

## 3. Packaging, FHS & Identity Rules

- Keep unit mechanism separate from policy; avoid PID-1 lock-in and test cyclic dependency rejection.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **Overlay `.deb` contract:** components that ship binaries must provide `debian/changelog` + `debian/copyright` (DEP-5) + `scripts/build-deb.sh` (`--output=DIR`, `--debug`; version from first `debian/changelog` stanza; payload under `/usr/bin` + `/usr/share/doc/<pkg>/`; `Depends: libc6` minimum) and register in `SigmaOS-pkgs-deb/tests/smoke-debs.sh`. Payload binaries MUST be `sigmaos-`-prefixed — never the upstream tool name (file-collision with real Debian packages; precedent: `sigmaos-devscripts` rename). Full contract: `sigmaos-pkgs-deb-maintenance` skill.
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md` (internal parity docs/skills may reference benchmarks).
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.

## 4. Programming Principles → Concrete Checks

- **SRP/Modularity:** one module = one reason to change; split parsing, policy, and I/O into separate units.
- **Fail-fast:** return typed errors (`thiserror`/`Result`) at boundaries; never swallow errors or `unwrap()` in library paths.
- **Secure defaults & least privilege:** default-deny, minimal file modes (0600/0640), no world-writable state.
- **Atomic ops:** write temp-file + fsync + rename for state mutations; no partial writes on crash.
- **Race-free/deadlock-free:** avoid shared mutable state; document lock ordering where locks are unavoidable.
- **Defensive programming:** validate all external input; assume malformed data, missing files, and hostile paths.
- **Reproducibility:** deterministic output for identical input + `SOURCE_DATE_EPOCH`; no wall-clock or hashmap-order leakage.
- **SemVer discipline:** `COMPONENT.toml` version moves only on contract-visible change; document breaking changes.
- **GRASP & Coupling:** assign responsibilities to the Information Expert/Creator/Controller; enforce Low Coupling, High Cohesion, and Law of Demeter (no train-wreck chaining across internals).
- **Mechanism vs. Policy & CQS:** separate mechanism (execution/I/O) from policy (config/rules), and keep Queries side-effect-free (CQS/CQRS).
- **Systems & Power of Ten:** bound all loops, queues, and allocations; check every return value; prefer Zero-Copy slicing, Locality of Reference, Mechanical Sympathy, and Priority Inversion Avoidance.
- **Evolution & Simplicity:** apply Gall's Law (grow complex systems from working simple ones), Rule of Three (extract on 3rd duplication), and Composition over Configuration.

## 5. GNU & Linux Standards

- **GNU CLI & streaming discipline:** support `--help`, `--version`, and `--` end-of-options; avoid arbitrary line-length or buffer limits; keep streaming I/O binary-safe (`OsStr`/byte slices) with O(1) memory where possible.
- **POSIX & GNU parity:** honor `POSIXLY_CORRECT`, `LC_ALL`/`LANG` (`C`/`POSIX` vs UTF-8), exact exit-status conventions (e.g., `0`/`1`/`2`/`125`/`126`/`127`), and clean `SIGPIPE` / `EPIPE` handling.
- **Linux kernel & `/proc`/`/sys` hygiene:** probe `/proc` and `/sys` non-blockingly, handle missing optional kernel interfaces gracefully, and prefer namespaces/`seccomp`/AppArmor/`nftables` least-privilege confinement.
