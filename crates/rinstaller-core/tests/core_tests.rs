use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};

use rinstaller_core::crypto::{
    generate_keypair, key_fingerprint, sha256_bytes, sign_bytes, verify_signature,
};
use rinstaller_core::diff::UpdatePlan;
use rinstaller_core::manifest::{
    AppManifest, FileEntry, FileKind, parse_changelog_for_version, parse_legal_markdown,
};
use rinstaller_core::receipt::InstalledFile;
use rinstaller_core::rpkg::{
    RpkgBuildInput, assemble_sfx, build_rpkg, decompress_and_verify_chunk, extract_rpkg_all,
    read_sfx_footer,
};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rinstaller_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn manifest_toml_roundtrip_and_validation() {
    let toml = r#"
[app]
id = "com.example.demo"
name = "DemoApp"
version = "1.2.3"

[package]
source_dir = "./dist"
entrypoint = "bin/demo"
lib_dirs = ["lib"]

[updater]
provider = "github"
repo = "user/demo"
"#;
    let parsed = AppManifest::from_toml_str(toml).expect("valid manifest");
    assert_eq!(parsed.app.id, "com.example.demo");
    assert_eq!(parsed.app.version.to_string(), "1.2.3");
    assert_eq!(parsed.package.lib_dirs, vec!["lib"]);
    assert_eq!(parsed.updater.unwrap().repo, "user/demo");
}

#[test]
fn crypto_sign_and_verify() {
    let (priv_hex, pub_hex) = generate_keypair();
    let payload = b"rinstaller-release-manifest-bytes";
    let sig = sign_bytes(&priv_hex, payload).unwrap();
    verify_signature(&pub_hex, payload, &sig).expect("valid signature");

    let tampered = b"rinstaller-release-manifest-tampered";
    assert!(verify_signature(&pub_hex, tampered, &sig).is_err());
}

#[test]
fn rpkg_build_extract_range_and_sfx() {
    let dir = temp_dir("rpkg_sfx");
    let src_dir = dir.join("src");
    fs::create_dir_all(src_dir.join("lib")).unwrap();

    let bin_bytes = b"#!/bin/sh\necho hello v1\n";
    let lib_bytes = b"shared-library-binary-content-repeated-repeated-repeated";
    fs::write(src_dir.join("app"), bin_bytes).unwrap();
    fs::write(src_dir.join("lib/libcore.so"), lib_bytes).unwrap();

    let rpkg_path = dir.join("demo.rpkg");
    let app_path = src_dir.join("app");
    let lib_path = src_dir.join("lib/libcore.so");
    let inputs = vec![
        RpkgBuildInput {
            relative_path: "app".into(),
            disk_path: &app_path,
            executable: true,
            kind: FileKind::Binary,
        },
        RpkgBuildInput {
            relative_path: "lib/libcore.so".into(),
            disk_path: &lib_path,
            executable: false,
            kind: FileKind::Library,
        },
    ];

    let built = build_rpkg(&inputs, &rpkg_path, 3).expect("build rpkg");
    assert_eq!(built.files.len(), 2);

    // Verify single-chunk range read + decompression + checksum verification
    let target_entry = &built.files[1];
    let mut rpkg_file = File::open(&rpkg_path).unwrap();
    rpkg_file
        .seek(SeekFrom::Start(target_entry.offset))
        .unwrap();
    let mut chunk = vec![0u8; target_entry.compressed_size as usize];
    rpkg_file.read_exact(&mut chunk).unwrap();

    let single_out = dir.join("single/lib/libcore.so");
    decompress_and_verify_chunk(&chunk, target_entry, &single_out).expect("chunk verify");
    assert_eq!(fs::read(&single_out).unwrap(), lib_bytes);

    // Verify checksum mismatch detection
    let mut bad_entry = target_entry.clone();
    bad_entry.sha256 = sha256_bytes(b"wrong");
    assert!(decompress_and_verify_chunk(&chunk, &bad_entry, &dir.join("bad")).is_err());

    // Verify SFX assembly & extraction from payload_offset
    let fake_stub = dir.join("stub.bin");
    fs::write(&fake_stub, b"FAKE_EXECUTABLE_STUB_HEADER_BYTES").unwrap();
    let sfx_path = dir.join("demo-setup");
    assemble_sfx(&fake_stub, &rpkg_path, &sfx_path).expect("assemble sfx");

    let footer = read_sfx_footer(&sfx_path)
        .unwrap()
        .expect("sfx footer present");
    let mut sfx_file = File::open(&sfx_path).unwrap();
    let extract_dir = dir.join("extracted");
    let extracted = extract_rpkg_all(&mut sfx_file, footer.payload_offset, &extract_dir).unwrap();
    assert_eq!(extracted.len(), 2);
    assert_eq!(fs::read(extract_dir.join("app")).unwrap(), bin_bytes);
    assert_eq!(
        fs::read(extract_dir.join("lib/libcore.so")).unwrap(),
        lib_bytes
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn update_plan_diff_and_coalesced_ranges() {
    let installed = vec![
        InstalledFile {
            path: "bin/app".into(),
            sha256: "hash_old_app".into(),
            size: 100,
            executable: true,
            kind: FileKind::Binary,
        },
        InstalledFile {
            path: "lib/unchanged.so".into(),
            sha256: "hash_same".into(),
            size: 500,
            executable: false,
            kind: FileKind::Library,
        },
        InstalledFile {
            path: "assets/old_name.png".into(),
            sha256: "hash_moved".into(),
            size: 200,
            executable: false,
            kind: FileKind::Resource,
        },
        InstalledFile {
            path: "assets/obsolete.txt".into(),
            sha256: "hash_obsolete".into(),
            size: 50,
            executable: false,
            kind: FileKind::Resource,
        },
    ];

    let target = vec![
        FileEntry {
            path: "bin/app".into(),
            sha256: "hash_new_app".into(),
            size: 120,
            compressed_size: 80,
            offset: 100,
            executable: true,
            kind: FileKind::Binary,
        },
        FileEntry {
            path: "lib/unchanged.so".into(),
            sha256: "hash_same".into(),
            size: 500,
            compressed_size: 300,
            offset: 180,
            executable: false,
            kind: FileKind::Library,
        },
        FileEntry {
            path: "assets/new_name.png".into(),
            sha256: "hash_moved".into(),
            size: 200,
            compressed_size: 150,
            offset: 480,
            executable: false,
            kind: FileKind::Resource,
        },
        FileEntry {
            path: "assets/added.json".into(),
            sha256: "hash_added".into(),
            size: 40,
            compressed_size: 30,
            offset: 630,
            executable: false,
            kind: FileKind::Resource,
        },
    ];

    let plan = UpdatePlan::compute(&installed, &target);
    assert_eq!(plan.unchanged.len(), 1);
    assert_eq!(plan.unchanged[0].path, "lib/unchanged.so");
    assert_eq!(plan.moved.len(), 1);
    assert_eq!(plan.moved[0].0, "assets/old_name.png");
    assert_eq!(plan.moved[0].1.path, "assets/new_name.png");
    assert_eq!(plan.download.len(), 2);
    assert_eq!(
        plan.remove,
        vec!["assets/old_name.png", "assets/obsolete.txt"]
    );
    assert_eq!(plan.download_compressed_bytes(), 110);

    // 100..179 and 630..659 are separated by > 64 bytes -> 2 ranges; with max_gap 500 -> 1 range
    assert_eq!(plan.coalesced_ranges(64), vec![(100, 179), (630, 659)]);
    assert_eq!(plan.coalesced_ranges(500), vec![(100, 659)]);
}

#[test]
fn changelog_parser_and_key_fingerprint() {
    let md = r#"# Changelog
## [1.3.0] - 2026-12-29
### Perf
- Reduced cold-start memory footprint by 18%.
### Security
- Updated bundled TLS certificate store.

## [1.2.0] - 2026-12-01
### Added
- Old note.
"#;
    let ver = semver::Version::parse("1.3.0").unwrap();
    let notes = parse_changelog_for_version(md, &ver);
    assert_eq!(notes.len(), 2);
    assert_eq!(notes[0].category, "Perf");
    assert_eq!(notes[1].category, "Security");

    let fp = key_fingerprint("9f4a11223344556677889900aabbccdd11223344556677889900aabbccddc21e")
        .unwrap();
    assert_eq!(fp, "ed25519:9f4a…c21e");
}

#[test]
fn legal_markdown_parsing() {
    let md = r#"
## 1. Grant of License
Example Dev grants you a revocable license.

## 2. Restrictions
Do not redistribute modified payloads.
"#;
    let sections = parse_legal_markdown(md);
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].title, "1. Grant of License");
    assert!(sections[0].body.contains("revocable license"));
    assert_eq!(sections[1].title, "2. Restrictions");
}

#[test]
fn encoded_receipt_roundtrip_and_tamper_detection() {
    use rinstaller_core::manifest::InstallScope;
    use rinstaller_core::receipt::{InstallReceipt, InstalledFile, RECEIPT_SCHEMA_VERSION};

    let tmp = std::env::temp_dir().join(format!("rinst_receipt_test_{}", std::process::id()));
    let path = tmp.join("install-receipt.rdat");
    let receipt = InstallReceipt {
        schema_version: RECEIPT_SCHEMA_VERSION,
        app_id: "com.example.secretapp".into(),
        app_name: "SecretApp".into(),
        version: semver::Version::parse("1.2.3").unwrap(),
        publisher: Some("Example Corp".into()),
        license: Some("MIT".into()),
        homepage: Some("https://example.com".into()),
        bundle_size_bytes: Some(1024),
        scope: InstallScope::User,
        install_dir: "/tmp/secretapp".into(),
        entrypoint: "bin/secretapp".into(),
        installed_at: 1700000000,
        channel: "stable".into(),
        last_verified_at: Some(1700000000),
        last_verify_ok: Some(true),
        rollback: None,
        legal_accepted_at: None,
        terms_sha256: None,
        privacy_sha256: None,
        files: vec![InstalledFile {
            path: "bin/secretapp".into(),
            sha256: "abc123".into(),
            size: 512,
            executable: true,
            kind: FileKind::Binary,
        }],
        shortcuts: Vec::new(),
        symlinks: Vec::new(),
        registry_keys: Vec::new(),
        path_entries: Vec::new(),
        updater: None,
        highlights: Vec::new(),
        feedback_enabled: false,
        feedback_reasons: Vec::new(),
        feedback_submit_url: None,
    };

    receipt.save(&path).unwrap();
    let raw = fs::read(&path).unwrap();
    assert!(raw.starts_with(b"RINST01\0"));
    assert!(!String::from_utf8_lossy(&raw).contains("SecretApp"));

    let loaded = InstallReceipt::load(&path).unwrap();
    assert_eq!(loaded.app_id, "com.example.secretapp");
    assert_eq!(loaded.files.len(), 1);

    // Tamper with 1 byte in the middle -> must fail integrity check
    let mut tampered = raw;
    tampered[32] ^= 0xFF;
    fs::write(&path, tampered).unwrap();
    assert!(InstallReceipt::load(&path).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn rejects_unsafe_relative_paths() {
    use rinstaller_core::manifest::validate_relative_path;

    assert!(validate_relative_path("bin/myapp.exe").is_ok());
    assert!(validate_relative_path("lib/libcore.so").is_ok());

    assert!(validate_relative_path("").is_err());
    assert!(validate_relative_path("../escape").is_err());
    assert!(validate_relative_path("bin/../../etc/passwd").is_err());
    assert!(validate_relative_path("/etc/passwd").is_err());
    assert!(validate_relative_path("\\Windows\\System32\\cmd.exe").is_err());
    assert!(validate_relative_path("C:\\evil.dll").is_err());
    assert!(validate_relative_path("bin/bad\0name").is_err());
}
