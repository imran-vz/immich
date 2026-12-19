#![forbid(unsafe_code)]

mod codegen;
mod record_proxy;
mod zod_meta;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

fn workspace_root() -> Result<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .map(PathBuf::from)
        .context("xtask manifest has no parent directory")
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = workspace_root()?;
    match args.first().map(String::as_str) {
        Some("codegen") => {
            let check = args.iter().any(|arg| arg == "--check");
            codegen::run(&root, check)
        }
        Some("codegen-api") => {
            let check = args.iter().any(|arg| arg == "--check");
            codegen::api::run(&root, check)
        }
        Some("zod-meta") => zod_meta::run(&root),
        Some("record-proxy") => record_proxy::run(&root, &args[1..]),
        Some("key-order") => codegen::key_order::run(&root, &args[1..]),
        Some(other) => bail!("unknown xtask command: {other}"),
        None => bail!(
            "usage: cargo xtask codegen|codegen-api [--check] | key-order [--merge] <dir>... | zod-meta | record-proxy --listen <addr> --upstream <addr> --out <dir>"
        ),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
