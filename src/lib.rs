//! SigmaOS-upload — file upload / share service client.
//!
//! Provider abstraction for public file-hosting services (catbox.moe,
//! transfer.sh, 0x0.st, file.io). Validates files, builds correct `curl`
//! invocations per provider, executes them (delegate — no HTTP stack of our
//! own), and parses provider-specific responses into share URLs.
//!
//! Test hooks:
//! - `SIGMAOS_CURL`      path to curl binary (stub in tests)
//! - `SIGMAOS_UPLOAD_PROVIDER`  default provider name
//! - `SIGMAOS_UPLOAD_MAX_BYTES` default size cap override

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors raised by the upload client.
#[derive(Debug, Clone, PartialEq)]
pub enum UploadError {
    /// I/O failure.
    Io(String),
    /// `curl` binary missing.
    NoCurl,
    /// Unknown provider name.
    UnknownProvider(String),
    /// File validation failed.
    InvalidFile(String),
    /// File exceeds provider size cap.
    TooLarge {
        /// Actual size in bytes.
        size: u64,
        /// Cap in bytes.
        max: u64,
    },
    /// curl exited non-zero.
    CurlFailed {
        /// Exit status.
        code: i32,
        /// stderr tail.
        stderr: String,
    },
    /// Response did not contain a usable URL.
    BadResponse(String),
}

impl fmt::Display for UploadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UploadError::Io(m) => write!(f, "io: {m}"),
            UploadError::NoCurl => write!(f, "curl not found on PATH"),
            UploadError::UnknownProvider(p) => write!(f, "unknown provider: {p}"),
            UploadError::InvalidFile(m) => write!(f, "invalid file: {m}"),
            UploadError::TooLarge { size, max } => {
                write!(f, "file too large: {size} bytes > {max} byte cap")
            }
            UploadError::CurlFailed { code, stderr } => {
                write!(f, "curl failed ({code}): {stderr}")
            }
            UploadError::BadResponse(r) => write!(f, "unparseable response: {r}"),
        }
    }
}

impl std::error::Error for UploadError {}

/// Upload transport style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// `curl -F` multipart form POST.
    MultipartPost,
    /// `curl -T/--upload-file` HTTP PUT.
    HttpPut,
}

/// Response body → URL extraction style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseKind {
    /// Body is the URL itself (trimmed).
    PlainUrl,
    /// JSON body containing `"link":"..."` (file.io).
    JsonLink,
}

/// A file-hosting provider.
#[derive(Debug, Clone)]
pub struct Provider {
    /// Short name used on the CLI (`catbox`, `transfer`, ...).
    pub name: &'static str,
    /// Human description.
    pub description: &'static str,
    /// Upload endpoint (PUT providers may embed `{name}` placeholder).
    pub endpoint: &'static str,
    /// Transport style.
    pub transport: Transport,
    /// Response parsing style.
    pub response: ResponseKind,
    /// Max file size in bytes (0 = unlimited/unknown).
    pub max_bytes: u64,
    /// Optional extra curl args baked in (e.g. catbox userhash comes from env).
    pub notes: &'static str,
}

/// Built-in provider table.
pub const PROVIDERS: &[Provider] = &[
    Provider {
        name: "catbox",
        description: "catbox.moe — permanent-ish storage",
        endpoint: "https://catbox.moe/user/api.php",
        transport: Transport::MultipartPost,
        response: ResponseKind::PlainUrl,
        max_bytes: 200 * 1024 * 1024,
        notes: "Supports reqtime/expire options; USERHASH env for account",
    },
    Provider {
        name: "transfer",
        description: "transfer.sh — simple PUT",
        endpoint: "https://transfer.sh/{name}",
        transport: Transport::HttpPut,
        response: ResponseKind::PlainUrl,
        max_bytes: 10 * 1024 * 1024 * 1024,
        notes: "URL path includes original filename",
    },
    Provider {
        name: "0x0",
        description: "0x0.st — minimal PUT paste/file host",
        endpoint: "https://0x0.st",
        transport: Transport::HttpPut,
        response: ResponseKind::PlainUrl,
        max_bytes: 512 * 1024 * 1024,
        notes: "PUT to root; optional ?expires=Nh via extra args",
    },
    Provider {
        name: "fileio",
        description: "file.io — one-time download links",
        endpoint: "https://file.io",
        transport: Transport::MultipartPost,
        response: ResponseKind::JsonLink,
        max_bytes: 2 * 1024 * 1024 * 1024,
        notes: "Single-download semantics; link expires after first fetch",
    },
];

/// Default size cap when provider has none.
pub const DEFAULT_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// Look up a provider by name.
pub fn provider(name: &str) -> Result<&'static Provider, UploadError> {
    PROVIDERS
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| UploadError::UnknownProvider(name.to_string()))
}

/// Default provider from `SIGMAOS_UPLOAD_PROVIDER` or "catbox".
pub fn default_provider_name() -> String {
    std::env::var("SIGMAOS_UPLOAD_PROVIDER").unwrap_or_else(|_| "catbox".into())
}

/// Effective size cap for a provider (env override or table value).
pub fn size_cap(p: &Provider) -> u64 {
    std::env::var("SIGMAOS_UPLOAD_MAX_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if p.max_bytes == 0 {
            DEFAULT_MAX_BYTES
        } else {
            p.max_bytes
        })
}

/// Locate the curl binary (`SIGMAOS_CURL` override or PATH).
pub fn find_curl() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SIGMAOS_CURL") {
        let p = PathBuf::from(p);
        return p.is_file().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join("curl");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// Validate a file for upload: exists, regular file, readable, within cap.
pub fn validate_file(path: &Path, p: &Provider) -> Result<u64, UploadError> {
    let meta = fs::metadata(path)
        .map_err(|e| UploadError::InvalidFile(format!("{}: {e}", path.display())))?;
    if !meta.is_file() {
        return Err(UploadError::InvalidFile(format!(
            "{}: not a regular file",
            path.display()
        )));
    }
    let size = meta.len();
    let cap = size_cap(p);
    if size > cap {
        return Err(UploadError::TooLarge { size, max: cap });
    }
    // readability probe
    fs::File::open(path)
        .map_err(|e| UploadError::InvalidFile(format!("{}: {e}", path.display())))?;
    Ok(size)
}

/// Extra provider-specific curl args.
#[derive(Debug, Clone, Default)]
pub struct UploadOpts {
    /// Catbox `reqtime` value (1h/12h/24h/72h).
    pub expire: Option<String>,
    /// Extra raw curl args appended verbatim.
    pub extra_args: Vec<String>,
    /// Custom filename hint for PUT providers (transfer.sh path component).
    pub remote_name: Option<String>,
}

/// Build the curl argv for an upload (pure — testable without network).
/// Returns (argv_without_binary, resolved_url).
pub fn build_command(p: &Provider, file: &Path, opts: &UploadOpts) -> (Vec<String>, String) {
    let file_str = file.to_string_lossy().to_string();
    let mut args: Vec<String> = vec![
        "-sS".into(), // silent but show errors
        "-f".into(),  // fail on HTTP errors
        "--connect-timeout".into(),
        "30".into(),
    ];
    let mut url = p.endpoint.to_string();
    match p.transport {
        Transport::MultipartPost => {
            args.push("-F".into());
            match p.name {
                "catbox" => {
                    args.push("reqtype=fileupload".into());
                    if let Ok(h) = std::env::var("CATBOX_USERHASH") {
                        if !h.is_empty() {
                            args.push("-F".into());
                            args.push(format!("userhash={h}"));
                        }
                    }
                    if let Some(e) = &opts.expire {
                        args.push("-F".into());
                        args.push(format!("reqtime={e}"));
                    }
                }
                "fileio" => {
                    args.push("autoDelete=true".into());
                }
                _ => {}
            }
            // multipart field name differs per provider:
            // catbox.moe wants `fileToUpload`, file.io wants `file`
            let field = if p.name == "fileio" {
                "file"
            } else {
                "fileToUpload"
            };
            args.push("-F".into());
            args.push(format!("{field}=@{file_str}"));
        }
        Transport::HttpPut => {
            if p.name == "transfer" {
                let remote = opts.remote_name.clone().unwrap_or_else(|| {
                    file.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "file".into())
                });
                url = url.replace("{name}", &remote);
            }
            args.push("-T".into());
            args.push(file_str);
        }
    }
    args.extend(opts.extra_args.iter().cloned());
    args.push(url.clone());
    (args, url)
}

/// Extract share URL from provider response body.
pub fn parse_response(p: &Provider, body: &str) -> Result<String, UploadError> {
    match p.response {
        ResponseKind::PlainUrl => {
            let u = body.trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                Ok(u.to_string())
            } else {
                Err(UploadError::BadResponse(body.chars().take(200).collect()))
            }
        }
        ResponseKind::JsonLink => {
            // find "link":"..." — locate key, colon, then quoted value
            if let Some(pos) = body.find("\"link\"") {
                let rest = &body[pos + 6..];
                if let Some(colon) = rest.find(':') {
                    let after = &rest[colon + 1..];
                    if let Some(q1) = after.find('"') {
                        let val = &after[q1 + 1..];
                        if let Some(q2) = val.find('"') {
                            let url = &val[..q2];
                            if url.starts_with("http") {
                                return Ok(url.to_string());
                            }
                        }
                    }
                }
            }
            Err(UploadError::BadResponse(body.chars().take(200).collect()))
        }
    }
}

/// Result of a successful upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadResult {
    /// Share URL returned by the provider.
    pub url: String,
    /// Provider used.
    pub provider: String,
    /// Local file size in bytes.
    pub bytes: u64,
}

/// Perform an upload: validate → build argv → run curl → parse response.
pub fn upload(
    provider_name: &str,
    file: &Path,
    opts: &UploadOpts,
) -> Result<UploadResult, UploadError> {
    let p = provider(provider_name)?;
    let size = validate_file(file, p)?;
    let curl = find_curl().ok_or(UploadError::NoCurl)?;
    let (args, _url) = build_command(p, file, opts);
    let out = Command::new(&curl)
        .args(&args)
        .output()
        .map_err(|e| UploadError::Io(format!("curl: {e}")))?;
    if !out.status.success() {
        return Err(UploadError::CurlFailed {
            code: out.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(400)
                .collect(),
        });
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let url = parse_response(p, &body)?;
    Ok(UploadResult {
        url,
        provider: p.name.to_string(),
        bytes: size,
    })
}

/// Status report for `status`/`doctor`.
pub fn status() -> String {
    let curl = find_curl();
    format!(
        "curl:      {}\ndefault:    {}\nproviders: {}",
        curl.map(|p| p.display().to_string())
            .unwrap_or_else(|| "missing".into()),
        default_provider_name(),
        PROVIDERS.len(),
    )
}

/// Doctor: actionable diagnostics.
pub fn doctor() -> Vec<String> {
    let mut out = Vec::new();
    match find_curl() {
        Some(p) => out.push(format!("curl: {}", p.display())),
        None => out.push("curl not on PATH — install curl".into()),
    }
    out.push(format!("default provider: {}", default_provider_name()));
    if provider(&default_provider_name()).is_err() {
        out.push(format!(
            "SIGMAOS_UPLOAD_PROVIDER={} is not a known provider",
            default_provider_name()
        ));
    }
    if std::env::var_os("CATBOX_USERHASH").is_none() {
        out.push("CATBOX_USERHASH unset (optional — catbox anonymous uploads work)".into());
    }
    for p in PROVIDERS {
        out.push(format!(
            "  {:<9} {} (cap {} MB)",
            p.name,
            p.description,
            p.max_bytes / (1024 * 1024)
        ));
    }
    out
}
