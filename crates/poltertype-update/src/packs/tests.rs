use std::io::{Read, Write};
use std::net::TcpListener;

use ed25519_dalek::{Signer, SigningKey};
use flate2::Compression;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};

use std::collections::HashMap;
use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use super::consts::PACK_FORMAT;
use super::install::{install_pack_from, remove_pack};
use super::install_pack;
use super::signing::{packs_signing_payload, verify_packs_with};
use super::types::{Pack, PackFile, PackManifest, PackProgress};
use crate::enums::UpdateError;

fn hex_of(bytes: &[u8]) -> String {
    crate::download::hex(&Sha256::digest(bytes))
}

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
    enc.write_all(bytes).unwrap();
    enc.finish().unwrap()
}

/// Serve `routes` (path → body) over HTTP on localhost until dropped.
fn serve(routes: Vec<(String, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { break };
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_owned();
            let body = routes
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, b)| b.clone());
            let (status, body) = match body {
                Some(b) => ("200 OK", b),
                None => ("404 Not Found", Vec::new()),
            };
            let _ = write!(
                s,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(&body);
        }
    });
    base
}

fn pack_for(base: &str, stem: &str, files: &[(&str, &[u8])]) -> (Pack, Vec<(String, Vec<u8>)>) {
    let mut routes = Vec::new();
    let mut out = Vec::new();
    for (name, plain) in files {
        let packed = gz(plain);
        routes.push((format!("/{name}.gz"), packed.clone()));
        out.push(PackFile {
            name: (*name).to_owned(),
            url: format!("{base}/{name}.gz"),
            sha256: hex_of(&packed),
            size: packed.len() as u64,
        });
    }
    let _ = stem;
    (Pack { files: out }, routes)
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pt-pack-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn a_pack_downloads_verifies_unpacks_and_lands_under_wordlists() {
    // The server must exist before the manifest names its address, and the
    // routes before the server: bind first, fill routes through a second pass.
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = probe.local_addr().unwrap();
    drop(probe);
    let base = format!("http://{addr}");
    let (pack, routes) = pack_for(
        &base,
        "nl_nl",
        &[("nl_nl.fst", b"FSTBYTES"), ("nl_nl-stop.txt", b"de\nik\n")],
    );
    let listener = TcpListener::bind(addr).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { break };
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_owned();
            let body = routes
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, b)| b.clone());
            let body = body.unwrap_or_default();
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(&body);
        }
    });

    let root = tmp("ok");
    let mut last = PackProgress { done: 0, total: 0 };
    install_pack_from("nl_nl", &pack, &root, &base, &mut |p| last = p).unwrap();
    assert_eq!(
        std::fs::read(root.join("wordlists/nl_nl.fst")).unwrap(),
        b"FSTBYTES"
    );
    assert_eq!(
        std::fs::read(root.join("wordlists/nl_nl-stop.txt")).unwrap(),
        b"de\nik\n"
    );
    assert_eq!(last.done, last.total);
    assert!(last.total > 0);
    assert!(
        std::fs::read_dir(root.join("wordlists"))
            .unwrap()
            .all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".part")),
        "no .part file may survive"
    );
    remove_pack("nl_nl", &root).unwrap();
    assert!(!root.join("wordlists/nl_nl.fst").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_wrong_checksum_installs_nothing() {
    let base = serve(vec![("/nl_nl.fst.gz".into(), gz(b"EVIL"))]);
    let pack = Pack {
        files: vec![PackFile {
            name: "nl_nl.fst".into(),
            url: format!("{base}/nl_nl.fst.gz"),
            sha256: "0".repeat(64),
            size: 10,
        }],
    };
    let root = tmp("bad");
    let err = install_pack_from("nl_nl", &pack, &root, &base, &mut |_| {}).unwrap_err();
    assert!(matches!(err, UpdateError::ChecksumMismatch { .. }), "{err}");
    assert!(!root.join("wordlists/nl_nl.fst").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn names_and_hosts_outside_the_pack_are_refused_before_any_download() {
    let root = tmp("refuse");
    let file = |name: &str, url: &str| Pack {
        files: vec![PackFile {
            name: name.into(),
            url: url.into(),
            sha256: "0".repeat(64),
            size: 1,
        }],
    };
    let prefix = "https://github.com/Just-Code-NET/PolterType/releases/download/";
    for (name, url) in [
        ("../../autostart/evil.fst", format!("{prefix}x")),
        ("sv_se.fst", format!("{prefix}x")),
        ("nl_nl.fst", "https://evil.example/nl_nl.fst.gz".to_owned()),
    ] {
        let err = install_pack("nl_nl", &file(name, &url), &root, &mut |_| {}).unwrap_err();
        assert!(matches!(err, UpdateError::InvalidPack(_)), "{name}: {err}");
    }
    assert!(
        !root.exists(),
        "a refused pack must not even create its directory"
    );
}

#[test]
fn the_pack_index_signature_covers_every_field_and_is_not_the_release_signature() {
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let mut manifest = PackManifest {
        schema: 1,
        format: PACK_FORMAT,
        packs: HashMap::from([(
            "nl_nl".to_owned(),
            Pack {
                files: vec![PackFile {
                    name: "nl_nl.fst".into(),
                    url: "https://github.com/Just-Code-NET/PolterType/releases/download/v1/nl_nl.fst.gz".into(),
                    sha256: "ab".repeat(32),
                    size: 5,
                }],
            },
        )]),
        signature: None,
    };
    let sig = key.sign(&packs_signing_payload(&manifest).unwrap());
    manifest.signature = Some(BASE64.encode(sig.to_bytes()));
    verify_packs_with(&manifest, &key.verifying_key()).unwrap();

    let mut forged = manifest.clone();
    forged.packs.get_mut("nl_nl").unwrap().files[0].sha256 = "cd".repeat(32);
    assert!(verify_packs_with(&forged, &key.verifying_key()).is_err());
    let mut forged = manifest.clone();
    forged.format += 1;
    assert!(verify_packs_with(&forged, &key.verifying_key()).is_err());

    let unsigned = PackManifest {
        signature: None,
        ..manifest.clone()
    };
    assert!(matches!(
        verify_packs_with(&unsigned, &key.verifying_key()),
        Err(UpdateError::UnsignedManifest)
    ));
    assert!(
        String::from_utf8(packs_signing_payload(&manifest).unwrap())
            .unwrap()
            .starts_with("poltertype-packs-v1\n"),
        "domain separation from poltertype-manifest-v1"
    );
}
