//! Integration tests for sigmaos-upload.
//!
//! `SIGMAOS_CURL` points at a stub script that records argv and emits a
//! canned provider response — exercises the full upload() path offline.

use sigmaos_upload_lib as su;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard(Vec<(&'static str, Option<String>)>);

impl EnvGuard {
    fn set(vars: &[(&'static str, Option<String>)]) -> Self {
        let saved: Vec<_> = vars
            .iter()
            .map(|(k, _)| (*k, std::env::var(k).ok()))
            .collect();
        for (k, v) in vars {
            match v {
                Some(val) => std::env::set_var(k, val),
                None => std::env::remove_var(k),
            }
        }
        EnvGuard(saved)
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (k, v) in self.0.drain(..) {
            match v {
                Some(val) => std::env::set_var(k, val),
                None => std::env::remove_var(k),
            }
        }
    }
}

fn tempdir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let d = std::env::temp_dir().join(format!("upload-test-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

/// Stub curl: appends argv to $STUB_LOG, prints $STUB_RESPONSE.
fn stub_curl(dir: &Path, response: &str) -> PathBuf {
    let log = dir.join("argv.log");
    let script = dir.join("curl-stub.sh");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\necho \"$@\" >> {}\nprintf '%s' '{}'\n",
            log.display(),
            response.replace('\'', "'\\''")
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }
    script
}

#[test]
fn provider_lookup_and_unknown() {
    assert!(su::provider("catbox").is_ok());
    assert!(su::provider("transfer").is_ok());
    assert!(su::provider("0x0").is_ok());
    assert!(su::provider("fileio").is_ok());
    assert!(matches!(
        su::provider("nope"),
        Err(su::UploadError::UnknownProvider(_))
    ));
}

#[test]
fn build_command_catbox_multipart() {
    let p = su::provider("catbox").unwrap();
    let (args, url) = su::build_command(p, Path::new("/tmp/f.bin"), &su::UploadOpts::default());
    assert_eq!(url, "https://catbox.moe/user/api.php");
    assert!(args.windows(2).any(|w| w == ["-F", "reqtype=fileupload"]));
    assert!(args.iter().any(|a| a == "fileToUpload=@/tmp/f.bin"));
    assert!(args.last().unwrap().starts_with("https://"));
}

#[test]
fn build_command_transfer_put_embeds_name() {
    let p = su::provider("transfer").unwrap();
    let opts = su::UploadOpts {
        remote_name: Some("pic.png".into()),
        ..Default::default()
    };
    let (args, url) = su::build_command(p, Path::new("/tmp/x"), &opts);
    assert_eq!(url, "https://transfer.sh/pic.png");
    assert!(args.windows(2).any(|w| w == ["-T", "/tmp/x"]));
}

#[test]
fn build_command_fileio_uses_file_field() {
    let p = su::provider("fileio").unwrap();
    let (args, _) = su::build_command(p, Path::new("/tmp/f"), &su::UploadOpts::default());
    assert!(args.iter().any(|a| a == "file=@/tmp/f"));
    assert!(!args.iter().any(|a| a.starts_with("fileToUpload")));
}

#[test]
fn parse_response_plain_url() {
    let p = su::provider("catbox").unwrap();
    assert_eq!(
        su::parse_response(p, "https://files.catbox.moe/abc.png\n").unwrap(),
        "https://files.catbox.moe/abc.png"
    );
    assert!(su::parse_response(p, "not a url").is_err());
}

#[test]
fn parse_response_json_link() {
    let p = su::provider("fileio").unwrap();
    let body = r#"{"success":true,"link":"https://file.io/xyz/download"}"#;
    assert_eq!(
        su::parse_response(p, body).unwrap(),
        "https://file.io/xyz/download"
    );
    assert!(su::parse_response(p, "{}").is_err());
}

#[test]
fn validate_file_rejects_missing_and_dir() {
    let p = su::provider("catbox").unwrap();
    assert!(su::validate_file(Path::new("/nonexistent-xyz"), p).is_err());
    assert!(su::validate_file(Path::new("/tmp"), p).is_err());
}

#[test]
fn validate_file_size_cap_env_override() {
    let _lock = ENV_LOCK.lock().unwrap();
    let dir = tempdir("cap");
    let f = dir.join("big.bin");
    fs::write(&f, vec![0u8; 100]).unwrap();
    let p = su::provider("catbox").unwrap();
    let _g = EnvGuard::set(&[("SIGMAOS_UPLOAD_MAX_BYTES", Some("50".into()))]);
    assert!(matches!(
        su::validate_file(&f, p),
        Err(su::UploadError::TooLarge { .. })
    ));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn upload_end_to_end_with_stub_curl() {
    let _lock = ENV_LOCK.lock().unwrap();
    let dir = tempdir("e2e");
    let f = dir.join("hello.txt");
    fs::write(&f, "hello world").unwrap();
    let stub = stub_curl(&dir, "https://files.catbox.moe/hello.txt\n");
    let _g = EnvGuard::set(&[("SIGMAOS_CURL", Some(stub.display().to_string()))]);
    let r = su::upload("catbox", &f, &su::UploadOpts::default()).unwrap();
    assert_eq!(r.url, "https://files.catbox.moe/hello.txt");
    assert_eq!(r.provider, "catbox");
    assert_eq!(r.bytes, 11);
    // argv was recorded
    let log = fs::read_to_string(dir.join("argv.log")).unwrap();
    assert!(log.contains("reqtype=fileupload"));
    assert!(log.contains("fileToUpload"));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn upload_fileio_json_response() {
    let _lock = ENV_LOCK.lock().unwrap();
    let dir = tempdir("fio");
    let f = dir.join("doc.pdf");
    fs::write(&f, "pdf").unwrap();
    let stub = stub_curl(&dir, r#"{"success":true,"link":"https://file.io/abc"}"#);
    let _g = EnvGuard::set(&[("SIGMAOS_CURL", Some(stub.display().to_string()))]);
    let r = su::upload("fileio", &f, &su::UploadOpts::default()).unwrap();
    assert_eq!(r.url, "https://file.io/abc");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn upload_bad_response_is_error() {
    let _lock = ENV_LOCK.lock().unwrap();
    let dir = tempdir("bad");
    let f = dir.join("x.bin");
    fs::write(&f, "x").unwrap();
    let stub = stub_curl(&dir, "ERROR: quota exceeded");
    let _g = EnvGuard::set(&[("SIGMAOS_CURL", Some(stub.display().to_string()))]);
    assert!(matches!(
        su::upload("catbox", &f, &su::UploadOpts::default()),
        Err(su::UploadError::BadResponse(_))
    ));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn upload_missing_curl_is_clean_error() {
    let _lock = ENV_LOCK.lock().unwrap();
    let dir = tempdir("nocurl");
    let f = dir.join("x");
    fs::write(&f, "x").unwrap();
    let _g = EnvGuard::set(&[("SIGMAOS_CURL", Some("/nonexistent/curl".into()))]);
    assert!(matches!(
        su::upload("catbox", &f, &su::UploadOpts::default()),
        Err(su::UploadError::NoCurl)
    ));
    fs::remove_dir_all(&dir).ok();
}
