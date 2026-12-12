//! `cargo xtask packs` — build, sign and check the language-pack index.
//!
//! `poltertype-core/build.rs` leaves each downloadable dictionary under
//! `target/dist/packs/wordlists/`. Release CI runs `packs build` to gzip
//! them and write an **unsigned** `packs.json`; the maintainer signs it
//! on their own machine, with the same key as `latest.json` and the same
//! reasoning (see `manifest.rs`), then uploads it over the unsigned one.
//!
//! The signed bytes come from `poltertype_update::packs_signing_payload`,
//! the function the app verifies with.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signature, Signer};
use flate2::Compression;
use flate2::write::GzEncoder;
use poltertype_update::{PACK_FORMAT, Pack, PackFile, PackManifest, packs_signing_payload};
use sha2::{Digest, Sha256};

use crate::manifest::{flag, load_signing_key, load_verifying_key, positional};

/// Suffixes of the files one dictionary may have; longest first so
/// `nl_nl-surface.fst` is not read as stem `nl_nl-surface`.
const SUFFIXES: [&str; 4] = ["-surface.fst", "-stop.txt", "-weak.txt", ".fst"];

const RELEASE_URL: &str = "https://github.com/Just-Code-NET/PolterType/releases/download";

pub fn run(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("build") => build(&args[1..]),
        Some("sign") => sign(&args[1..]),
        Some("verify") => verify(&args[1..]),
        Some(other) => bail!("unknown `packs` subcommand: {other}"),
        None => {
            println!("cargo xtask packs <build|sign|verify>");
            println!();
            println!("  build --tag vX.Y.Z [--dist DIR] [--out DIR]");
            println!(
                "                          gzip DIR/packs/wordlists/* into OUT, write OUT/packs.json (unsigned)"
            );
            println!(
                "  sign <packs.json> [--key FILE]   sign in place (key: --key or $POLTERTYPE_SIGNING_KEY)"
            );
            println!("  verify <packs.json> [--key PUBFILE]");
            Ok(())
        }
    }
}

fn stem_of(file: &str) -> Option<&str> {
    SUFFIXES.iter().find_map(|s| file.strip_suffix(s))
}

fn build(args: &[String]) -> Result<()> {
    let tag =
        flag(args, "--tag").context("--tag vX.Y.Z is required: it is in every download URL")?;
    let dist = PathBuf::from(flag(args, "--dist").unwrap_or("target/dist"));
    let out = flag(args, "--out").map_or_else(|| dist.join("packs-out"), PathBuf::from);
    let src = dist.join("packs").join("wordlists");
    std::fs::create_dir_all(&out).with_context(|| format!("create {}", out.display()))?;

    let mut packs: HashMap<String, Pack> = HashMap::new();
    let mut names: Vec<_> = std::fs::read_dir(&src)
        .with_context(|| format!("read {} — build poltertype-core first", src.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let Some(stem) = stem_of(&name) else { continue };
        let asset = format!("pack-{name}.gz");
        let (sha256, size) = gzip(&src.join(&name), &out.join(&asset))?;
        packs
            .entry(stem.to_owned())
            .or_default()
            .files
            .push(PackFile {
                name: name.clone(),
                url: format!("{RELEASE_URL}/{tag}/{asset}"),
                sha256,
                size,
            });
    }
    // A pack without its main FST would never load; refuse to publish one.
    packs.retain(|stem, p| {
        let ok = p.files.iter().any(|f| f.name == format!("{stem}.fst"));
        if !ok {
            eprintln!("skipping `{stem}`: no {stem}.fst");
        }
        ok
    });
    if packs.is_empty() {
        bail!("no language packs found in {}", src.display());
    }
    let manifest = PackManifest {
        schema: 1,
        format: PACK_FORMAT,
        packs,
        signature: None,
    };
    let path = out.join("packs.json");
    std::fs::write(
        &path,
        format!("{}\n", serde_json::to_string_pretty(&manifest)?),
    )?;
    let total: u64 = manifest
        .packs
        .values()
        .map(poltertype_update::pack_download_size)
        .sum();
    println!(
        "{} packs, {:.1} MB to publish → {} (unsigned: run `packs sign`)",
        manifest.packs.len(),
        total as f64 / 1_048_576.0,
        path.display()
    );
    Ok(())
}

/// gzip `from` into `to`; returns the SHA-256 and length of the **output**.
fn gzip(from: &Path, to: &Path) -> Result<(String, u64)> {
    let mut input = BufReader::new(File::open(from).with_context(|| from.display().to_string())?);
    let mut enc = GzEncoder::new(BufWriter::new(File::create(to)?), Compression::best());
    std::io::copy(&mut input, &mut enc)?;
    enc.finish()?.flush()?;
    let bytes = std::fs::read(to)?;
    Ok((format!("{:x}", Sha256::digest(&bytes)), bytes.len() as u64))
}

fn read(path: &Path) -> Result<PackManifest> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not a pack index", path.display()))
}

fn sign(args: &[String]) -> Result<()> {
    let path = positional(args, "packs.json path")?;
    let mut manifest = read(&path)?;
    manifest.signature = None;
    let signing = load_signing_key(flag(args, "--key"))?;
    let signature = signing.sign(&packs_signing_payload(&manifest)?);
    manifest.signature = Some(BASE64.encode(signature.to_bytes()));
    std::fs::write(
        &path,
        format!("{}\n", serde_json::to_string_pretty(&manifest)?),
    )?;
    verify_file(&path, None)?;
    println!("signed and verified: {}", path.display());
    Ok(())
}

fn verify(args: &[String]) -> Result<()> {
    let path = positional(args, "packs.json path")?;
    verify_file(&path, flag(args, "--key"))?;
    println!("signature OK: {}", path.display());
    Ok(())
}

fn verify_file(path: &Path, key: Option<&str>) -> Result<()> {
    let manifest = read(path)?;
    let Some(encoded) = manifest.signature.as_deref() else {
        bail!("{} carries no signature", path.display());
    };
    let raw = BASE64
        .decode(encoded.trim())
        .context("signature is not base64")?;
    let bytes: [u8; 64] = raw
        .as_slice()
        .try_into()
        .map_err(|_| anyhow::anyhow!("signature is {} bytes, want 64", raw.len()))?;
    let mut unsigned = manifest.clone();
    unsigned.signature = None;
    load_verifying_key(key)?
        .verify_strict(
            &packs_signing_payload(&unsigned)?,
            &Signature::from_bytes(&bytes),
        )
        .context("signature does not match this pack index")
}

#[cfg(test)]
mod tests;
