#![forbid(unsafe_code)]

//! SigmaOS-upload — CLI entry point.
//!
//! Commands:
//!   sigmaos-upload providers            list providers + caps
//!   sigmaos-upload info PROVIDER        provider details
//!   sigmaos-upload dry-run FILE [opts]  print curl argv without executing
//!   sigmaos-upload upload FILE [opts]   upload and print share URL
//!       [--provider NAME] [--expire REQTIME] [--name REMOTE] [-- extra curl args]
//!   sigmaos-upload status               environment status
//!   sigmaos-upload doctor               diagnostics
//!   sigmaos-upload --help
//!
//! Env: SIGMAOS_CURL, SIGMAOS_UPLOAD_PROVIDER, SIGMAOS_UPLOAD_MAX_BYTES,
//!      CATBOX_USERHASH (optional account hash for catbox.moe).

use sigmaos_upload_lib as su;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> &'static str {
    "usage:\n\
     \x20 sigmaos-upload providers\n\
     \x20 sigmaos-upload info PROVIDER\n\
     \x20 sigmaos-upload dry-run FILE [--provider P] [--expire T] [--name N] [-- ARGS...]\n\
     \x20 sigmaos-upload upload FILE [same options]\n\
     \x20 sigmaos-upload status\n\
     \x20 sigmaos-upload doctor\n\
     \x20 sigmaos-upload --help"
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-upload: {msg}");
    ExitCode::FAILURE
}

/// Parse upload options after FILE; returns (provider_name, opts).
fn parse_opts(args: &[String]) -> Result<(String, su::UploadOpts), ExitCode> {
    let mut provider = su::default_provider_name();
    let mut opts = su::UploadOpts::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--provider" | "-p" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(fail("--provider needs a name"));
                };
                provider = v.clone();
            }
            "--expire" | "-e" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(fail("--expire needs a value (1h/12h/24h/72h)"));
                };
                opts.expire = Some(v.clone());
            }
            "--name" | "-n" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(fail("--name needs a remote filename"));
                };
                opts.remote_name = Some(v.clone());
            }
            "--" => {
                opts.extra_args.extend(args[i + 1..].iter().cloned());
                break;
            }
            other => return Err(fail(format!("unknown option: {other}"))),
        }
        i += 1;
    }
    Ok((provider, opts))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!("{}", usage());
        return ExitCode::FAILURE;
    };
    match cmd.as_str() {
        "providers" => {
            for p in su::PROVIDERS {
                println!(
                    "{:<9} {:<8} {:<40} cap {} MB",
                    p.name,
                    if p.transport == su::Transport::MultipartPost {
                        "POST"
                    } else {
                        "PUT"
                    },
                    p.description,
                    p.max_bytes / (1024 * 1024)
                );
            }
            ExitCode::SUCCESS
        }
        "info" => {
            let Some(name) = args.get(1) else {
                eprintln!("{}", usage());
                return ExitCode::FAILURE;
            };
            match su::provider(name) {
                Ok(p) => {
                    println!("name:        {}", p.name);
                    println!("description: {}", p.description);
                    println!("endpoint:    {}", p.endpoint);
                    println!("transport:   {:?}", p.transport);
                    println!("response:    {:?}", p.response);
                    println!("size cap:    {} bytes", su::size_cap(p));
                    println!("notes:       {}", p.notes);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "dry-run" | "upload" => {
            let Some(file) = args.get(1) else {
                eprintln!("{}", usage());
                return ExitCode::FAILURE;
            };
            let path = PathBuf::from(file);
            let (pname, opts) = match parse_opts(&args[2..]) {
                Ok(v) => v,
                Err(c) => return c,
            };
            let p = match su::provider(&pname) {
                Ok(p) => p,
                Err(e) => return fail(e),
            };
            if let Err(e) = su::validate_file(&path, p) {
                return fail(e);
            }
            let (argv, url) = su::build_command(p, &path, &opts);
            if cmd == "dry-run" {
                println!("# {}", url);
                for a in argv {
                    println!("{}", shell_quote(&a));
                }
                return ExitCode::SUCCESS;
            }
            match su::upload(&pname, &path, &opts) {
                Ok(r) => {
                    println!("{}", r.url);
                    eprintln!("# {} bytes via {}", r.bytes, r.provider);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "status" => {
            println!("{}", su::status());
            ExitCode::SUCCESS
        }
        "doctor" => {
            for line in su::doctor() {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        "-h" | "--help" | "help" => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-upload: unknown command: {other}\n{}", usage());
            ExitCode::FAILURE
        }
    }
}

/// Minimal shell quoting for dry-run display.
fn shell_quote(s: &str) -> String {
    if s.chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}
