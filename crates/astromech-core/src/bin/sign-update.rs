//! Sign `latest.json` (or print a new keypair).
//!
//!   cargo run -p astromech-core --bin sign-update -- --gen
//!   cargo run -p astromech-core --bin sign-update -- --key $ASTROMECH_UPDATE_KEY latest.json
//!   cargo run -p astromech-core --bin sign-update -- --verify latest.json
//!
//! `--verify` checks `latest.json.sig` against the public key built into every install
//! (`update::PUBLIC_KEY_HEX`), as an install does before it trusts the manifest: a release signed
//! with another key is one no install would take.

use anyhow::{bail, Result};
use astromech_core::update;
use clap::Parser;
use std::io::Read;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    /// Print a new secret/public pair (hex) and exit
    #[arg(long)]
    gen: bool,
    /// 32-byte secret seed as hex (`ASTROMECH_UPDATE_KEY`)
    #[arg(long)]
    key: Option<String>,
    /// Check `<file>.sig` against the installs' public key instead of signing
    #[arg(long)]
    verify: bool,
    /// `latest.json` to sign; writes `<file>.sig`
    file: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.gen {
        let mut seed = [0u8; 32];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
        let hex = update::hex(&seed);
        println!("ASTROMECH_UPDATE_KEY={hex}");
        println!("public={}", update::verifying_hex_from_secret(&hex)?);
        return Ok(());
    }
    if args.verify {
        let Some(file) = args.file else { bail!("pass the latest.json path") };
        let sig_file = file.with_file_name(format!("{}.sig", file.file_name().unwrap_or_default().to_string_lossy()));
        let sig = std::fs::read_to_string(&sig_file)?;
        update::verify_manifest_bytes(&update::public_key()?, &std::fs::read(&file)?, sig.trim())?;
        eprintln!("{} is signed with the key every install has", file.display());
        return Ok(());
    }
    let key = args
        .key
        .or_else(|| std::env::var("ASTROMECH_UPDATE_KEY").ok())
        .ok_or_else(|| anyhow::anyhow!("pass --key or set ASTROMECH_UPDATE_KEY"))?;
    let Some(file) = args.file else { bail!("pass the latest.json path") };
    let json = std::fs::read(&file)?;
    let sig = update::sign_bytes(&key, &json)?;
    let out = file.with_file_name(format!("{}.sig", file.file_name().unwrap_or_default().to_string_lossy()));
    std::fs::write(&out, format!("{sig}\n"))?;
    eprintln!("wrote {} (public {})", out.display(), update::verifying_hex_from_secret(&key)?);
    Ok(())
}
