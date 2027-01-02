# SigmaOS-upload

File upload / share service client

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `file-upload`, `share-links`, `provider-abstraction`
- **Depends on:** none declared
- **Test evidence:** `12 tests via stub-curl SIGMAOS_CURL (argv record + canned responses); dry-run/info/providers e2e verified; clippy -D warnings clean`
- **Next milestone:** upload.conf provider prefs; more providers (pixeldrain/tmpfiles); sha256 in result

## Overview

File upload / share service client for SigmaOS. A provider abstraction over
public file-hosting services with correct per-provider `curl` invocations,
file validation, and response parsing — no HTTP stack of its own.

## Providers

| Name | Service | Transport | Cap |
| --- | --- | --- | --- |
| `catbox` | catbox.moe | multipart POST (`reqtype=fileupload`, optional `userhash`, `reqtime` expiry) | 200 MB |
| `transfer` | transfer.sh | HTTP PUT (`-T`, filename in URL path) | ~10 GB |
| `0x0` | 0x0.st | HTTP PUT | 512 MB |
| `fileio` | file.io | multipart POST (`file=@`, `autoDelete`) | 2 GB |

## Usage

```sh
sigmaos-upload providers                  # list providers + caps
sigmaos-upload info catbox                # provider details
sigmaos-upload dry-run pic.png            # print curl argv, no upload
sigmaos-upload upload report.pdf --provider transfer --name q4.pdf
sigmaos-upload upload clip.txt --expire 24h        # catbox reqtime
sigmaos-upload status / doctor
```

The share URL is printed to stdout; diagnostics to stderr.

## Options

- `--provider NAME` / `-p` — provider (default: `$SIGMAOS_UPLOAD_PROVIDER` or `catbox`)
- `--expire REQTIME` / `-e` — catbox expiry (`1h`/`12h`/`24h`/`72h`)
- `--name NAME` / `-n` — remote filename for PUT providers (transfer.sh)
- `-- ARGS...` — extra raw curl args appended verbatim

## Environment

| Variable | Purpose |
| --- | --- |
| `SIGMAOS_CURL` | curl binary override (testing) |
| `SIGMAOS_UPLOAD_PROVIDER` | default provider name |
| `SIGMAOS_UPLOAD_MAX_BYTES` | global size-cap override |
| `CATBOX_USERHASH` | catbox.moe account hash (optional; anonymous works) |

## Safety

- `validate_file` rejects missing paths, non-regular files, unreadable files,
  and files over the provider cap **before** any network call.
- curl runs with `-f` (HTTP errors → non-zero) and `--connect-timeout 30`.
- No credentials are stored; `CATBOX_USERHASH` comes from the environment.

## Testing

```sh
cargo test                                # 12 tests, stub curl via SIGMAOS_CURL
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

Tests use a stub `curl` script (records argv, emits canned provider
responses) — the full `upload()` path is exercised offline, including the
file.io JSON-link parser and error paths.

## Known limits

- Delegates transport to `curl` — requires curl on PATH (or `SIGMAOS_CURL`).
- Provider endpoints/caps are hardcoded; services change — `providers` output
  is the source of truth at runtime.
- No resume, no progress bar beyond curl's own, no checksum verification of
  the uploaded bytes.
- `parse_response` for file.io is a targeted `"link"` extractor, not full
  JSON parsing.

## See Also

- curl(1) — transport delegate
- catbox.moe / transfer.sh / 0x0.st / file.io API docs

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-upload)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
