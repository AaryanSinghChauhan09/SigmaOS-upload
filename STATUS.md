# STATUS — SigmaOS-upload

## State: Beta (implemented)

Real Rust implementation of a multi-provider file upload client.
Verified offline via stub-curl e2e (argv recording + canned responses) and
live CLI surface (providers/info/dry-run/status/doctor).

## What works

- 4 providers: catbox (multipart+reqtime+userhash), transfer.sh (PUT+name),
  0x0.st (PUT), file.io (multipart+JSON link)
- Per-provider Transport (MultipartPost/HttpPut) and ResponseKind
  (PlainUrl/JsonLink)
- validate_file: exists/is_file/readable/size-cap (env-overridable)
- build_command: pure argv builder, correct per-provider field names
  (fileToUpload vs file), {name} URL templating
- parse_response: plain URL + targeted "link" JSON extraction
- upload(): full path validate→build→spawn→parse with typed UploadError
- CLI: providers/info/dry-run/upload/status/doctor
- 12 tests; clippy -D warnings clean; fmt clean

## Known limits

- curl delegate only (no HTTP stack); needs curl on PATH
- Hardcoded endpoints/caps; no resume/progress/checksum
- file.io link extraction is targeted, not full JSON

## Next milestones

- Config file (~/.config/sigmaos/upload.conf) for provider prefs
- More providers (bashupload, tmpfiles.org, pixeldrain)
- Optional SHA-256 of uploaded bytes in result
