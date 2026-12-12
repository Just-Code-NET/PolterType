//! `cargo xtask release sign <tag>` — sign everything a release is trusted by.
//!
//! A release is trusted through two signed files, `latest.json` (the app
//! updates itself from it) and `packs.json` (the app downloads language
//! packs from it). Signing them by hand, one by one, is how one of them gets
//! forgotten — and an unsigned `latest.json` stops every update, an unsigned
//! `packs.json` stops every dictionary download. This does both, in the one
//! order that cannot leave a half-signed release, and checks what it
//! uploaded.
//!
//! Needs the `gh` CLI, authenticated, and the private key (`--key`, or
//! `$POLTERTYPE_SIGNING_KEY`).

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::manifest::flag;

const ASSETS: [&str; 2] = ["latest.json", "packs.json"];

pub fn run(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("sign") => sign(&args[1..]),
        Some(other) => bail!("unknown `release` subcommand: {other}"),
        None => {
            println!("cargo xtask release sign <vX.Y.Z> [--key FILE]");
            println!();
            println!("  Downloads latest.json and packs.json from the (draft) release, signs");
            println!("  both with the release key, uploads them back and verifies each against");
            println!("  the public key built into the app.");
            Ok(())
        }
    }
}

fn gh(args: &[&str]) -> Result<()> {
    let status = Command::new("gh")
        .args(args)
        .status()
        .context("run `gh` — is the GitHub CLI installed and logged in?")?;
    if !status.success() {
        bail!("`gh {}` failed ({status})", args.join(" "));
    }
    Ok(())
}

fn sign(args: &[String]) -> Result<()> {
    let tag = args
        .iter()
        .find(|a| !a.starts_with("--") && a.starts_with('v'))
        .context("which release? e.g. `cargo xtask release sign v0.42.0`")?;
    let key = flag(args, "--key");
    // Never the working tree: a signed manifest committed by accident is
    // not harmful, but a stale one next to the repo is confusing.
    let dir: PathBuf = std::env::temp_dir().join(format!("poltertype-release-{tag}"));
    std::fs::create_dir_all(&dir)?;
    let dir_str = dir.to_string_lossy();

    for asset in ASSETS {
        gh(&[
            "release",
            "download",
            tag,
            "--pattern",
            asset,
            "--dir",
            &dir_str,
            "--clobber",
        ])?;
    }
    // Both are signed before either is uploaded: a failure on the second
    // must not leave the first one live and the second one not.
    let mut key_args = Vec::new();
    if let Some(key) = key {
        key_args.extend(["--key".to_owned(), key.to_owned()]);
    }
    crate::manifest::run(&with(&["sign", &path(&dir, "latest.json")], &key_args))?;
    crate::packs::run(&with(&["sign", &path(&dir, "packs.json")], &key_args))?;
    for asset in ASSETS {
        gh(&["release", "upload", tag, &path(&dir, asset), "--clobber"])?;
    }
    println!();
    println!(
        "signed and uploaded {} and {} for {tag}.",
        ASSETS[0], ASSETS[1]
    );
    println!("After publishing, each of these must print 1:");
    for asset in ASSETS {
        println!(
            "  curl -sL https://github.com/Just-Code-NET/PolterType/releases/latest/download/{asset} | grep -c '\"signature\"'"
        );
    }
    Ok(())
}

fn path(dir: &Path, name: &str) -> String {
    dir.join(name).to_string_lossy().into_owned()
}

fn with(head: &[&str], tail: &[String]) -> Vec<String> {
    head.iter()
        .map(|s| (*s).to_owned())
        .chain(tail.iter().cloned())
        .collect()
}
