mod pe_icon;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_WINDOWS_ICO: &[u8] = include_bytes!("../../../assets/rInstaller_Logo.ico");

use clap::{Parser, Subcommand};
use rinstaller_core::crypto::{generate_keypair, key_fingerprint, sha256_bytes, sign_bytes};
use rinstaller_core::manifest::{
    AppManifest, EMBEDDED_MANIFEST_REL_PATH, FileKind, RELEASE_SCHEMA_VERSION, ReleaseManifest,
    TargetRelease, parse_changelog_for_version, parse_legal_markdown,
};
use rinstaller_core::rpkg::{RpkgBuildInput, assemble_sfx, build_rpkg};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "rpack",
    version,
    about = "Package cross-language apps for rInstaller"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a starter rinstaller.toml manifest in the current directory.
    Init {
        #[arg(long, default_value = "rinstaller.toml")]
        output: PathBuf,
    },
    /// Generate an Ed25519 signing keypair for release verification.
    Keygen,
    /// Package the application into an .rpkg bundle, rinstaller-release.json, and optional SFX installer.
    Build {
        /// Path to rinstaller.toml manifest.
        #[arg(short, long, default_value = "rinstaller.toml")]
        manifest: PathBuf,
        /// Target triple label (e.g. x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu).
        #[arg(short, long, default_value_t = default_target())]
        target: String,
        /// Output directory for packaged artifacts.
        #[arg(short, long, default_value = "dist-rinstaller")]
        out_dir: PathBuf,
        /// Optional path to a compiled rinstaller-stub binary for the target to produce an SFX installer.
        #[arg(long)]
        stub: Option<PathBuf>,
        /// Optional path to a compiled rinstaller-control binary to pack into the app root folder.
        #[arg(long)]
        control: Option<PathBuf>,
        /// Optional path to a .ico file for the Windows SFX -setup.exe file icon.
        #[arg(long)]
        icon: Option<PathBuf>,
        /// Optional hex-encoded Ed25519 private key (or set RINSTALLER_SIGNING_KEY env var).
        #[arg(long)]
        signing_key: Option<String>,
        /// Optional path to a Keep-a-Changelog markdown file for release notes.
        #[arg(long)]
        release_notes: Option<PathBuf>,
    },
}

fn default_target() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { output } => cmd_init(&output)?,
        Commands::Keygen => cmd_keygen(),
        Commands::Build {
            manifest,
            target,
            out_dir,
            stub,
            control,
            icon,
            signing_key,
            release_notes,
        } => {
            let resolved_key = signing_key.or_else(|| std::env::var("RINSTALLER_SIGNING_KEY").ok());
            cmd_build(
                &manifest,
                &target,
                &out_dir,
                stub.as_deref(),
                control.as_deref(),
                icon.as_deref(),
                resolved_key.as_deref(),
                release_notes.as_deref(),
            )?
        }
    }
    Ok(())
}

fn cmd_init(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if output.exists() {
        return Err(format!("{} already exists", output.display()).into());
    }
    let template = r#"[app]
id = "com.example.myapp"
name = "MyApp"
version = "0.1.0"
publisher = "Your Name"
description = "Cross-language application packaged with rInstaller"
license = "MIT"
homepage = "https://github.com/owner/repo"
release_channel = "stable"

[package]
source_dir = "./dist"
entrypoint = "myapp"
# icon = "assets/icon.png"         # Optional in-app & shortcut icon (PNG/SVG); defaults to rInstaller logo
# setup_icon = "assets/setup.ico"  # Optional Windows -setup.exe icon (.ico); defaults to rInstaller icon
lib_dirs = ["lib"]                 # Use [] if all .dll/.so files are in source_dir root
compression_level = 6

[install]
default_scope = "user"             # "user" or "machine"
add_to_path = true
create_desktop_shortcut = true
create_menu_shortcut = true
preserve_user_data_on_uninstall = true
keep_rollback_snapshot = true

[updater]
provider = "github"
repo = "owner/repo"
channels = ["stable"]              # Add "beta", "nightly", etc. if publishing multi-channel releases
include_prereleases = false
# public_key = "<hex-ed25519-public-key>"
# changelog_file = "CHANGELOG.md"

# [legal]
# require_acceptance = true
# terms_file = "TERMS.md"
# terms_effective_date = "Effective 2027-01-01"
# privacy_file = "PRIVACY.md"
# privacy_updated_date = "Last Updated 2027-01-01"
# privacy_contact = "privacy@example.com"

[[highlights]]
category = "Deployment"
badge = "Verified"
title = "Atomic Installs & Delta Updates"
description = "Per-file SHA-256 verification and incremental byte-range updates via GitHub Releases."
meta_tag = "rInstaller"

[uninstall_feedback]
enabled = true
reasons = [
  "Switching to another tool",
  "Performance or stability",
  "Disk or memory usage",
  "Temporary or test install",
]

[ui]
theme = "dark"
"#;
    fs::write(output, template)?;
    println!("Created {}", output.display());
    Ok(())
}

fn cmd_keygen() {
    let (priv_hex, pub_hex) = generate_keypair();
    println!("Ed25519 Keypair Generated:");
    println!("  Public Key  (put in rinstaller.toml [updater].public_key): {pub_hex}");
    println!(
        "  Private Key (keep secret, pass via --signing-key or RINSTALLER_SIGNING_KEY): {priv_hex}"
    );
}

fn resolve_control_binary(
    control_path: Option<&Path>,
    stub_path: Option<&Path>,
    target: &str,
) -> Option<PathBuf> {
    if let Some(p) = control_path {
        return Some(p.to_path_buf());
    }
    let ext = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    let bin_name = format!("rinstaller-control{ext}");
    if let Some(stub_dir) = stub_path.and_then(|s| s.parent()) {
        let candidate = stub_dir.join(&bin_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        let candidate = exe_dir.join(&bin_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn cmd_build(
    manifest_path: &Path,
    target: &str,
    out_dir: &Path,
    stub_path: Option<&Path>,
    control_path: Option<&Path>,
    icon_path: Option<&Path>,
    signing_key: Option<&str>,
    release_notes_path: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let mut app_manifest = AppManifest::from_file(manifest_path)?;
    let source_dir = manifest_dir.join(&app_manifest.package.source_dir);

    // Populate parsed legal sections and SHA-256 hashes from referenced files if present.
    if let Some(legal) = app_manifest.legal.as_mut() {
        if let Some(terms_rel) = legal.terms_file.as_ref() {
            let p = manifest_dir.join(terms_rel);
            if p.is_file() {
                let raw = fs::read_to_string(&p)?;
                legal.terms_sha256 = Some(sha256_bytes(raw.as_bytes()));
                if legal.terms_sections.is_empty() {
                    legal.terms_sections = parse_legal_markdown(&raw);
                }
            }
        }
        if let Some(privacy_rel) = legal.privacy_file.as_ref() {
            let p = manifest_dir.join(privacy_rel);
            if p.is_file() {
                let raw = fs::read_to_string(&p)?;
                legal.privacy_sha256 = Some(sha256_bytes(raw.as_bytes()));
                if legal.privacy_sections.is_empty() {
                    legal.privacy_sections = parse_legal_markdown(&raw);
                }
            }
        }
    }

    if !source_dir.is_dir() {
        return Err(format!("source_dir '{}' does not exist", source_dir.display()).into());
    }

    let mut owned_inputs: Vec<(String, PathBuf, bool, FileKind)> = Vec::new();
    for entry in WalkDir::new(&source_dir).sort_by_file_name() {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry.path().strip_prefix(&source_dir)?;
        let rel_str = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");

        let executable =
            is_executable_file(entry.path(), &rel_str, &app_manifest.package.entrypoint);
        let kind = classify_file(
            &rel_str,
            &app_manifest.package.entrypoint,
            &app_manifest.package.lib_dirs,
            executable,
        );
        owned_inputs.push((rel_str, entry.path().to_path_buf(), executable, kind));
    }

    if owned_inputs.is_empty() {
        return Err(format!("no files found in '{}'", source_dir.display()).into());
    }

    fs::create_dir_all(out_dir)?;

    // Embed serialized AppManifest inside the .rpkg so SFX installers are self-contained.
    let embedded_manifest_tmp = out_dir.join(".tmp-app-manifest.json");
    fs::write(
        &embedded_manifest_tmp,
        serde_json::to_string_pretty(&app_manifest)?,
    )?;

    let mut build_inputs: Vec<RpkgBuildInput<'_>> = owned_inputs
        .iter()
        .map(|(rel, disk, exec, kind)| RpkgBuildInput {
            relative_path: rel.clone(),
            disk_path: disk.as_path(),
            executable: *exec,
            kind: *kind,
        })
        .collect();
    let resolved_control = resolve_control_binary(control_path, stub_path, target);
    let control_agent_name = if target.contains("windows") {
        "rinstaller-agent.exe"
    } else {
        "rinstaller-agent"
    };
    if let Some(ref ctrl_path) = resolved_control {
        build_inputs.push(RpkgBuildInput {
            relative_path: control_agent_name.to_string(),
            disk_path: ctrl_path.as_path(),
            executable: true,
            kind: FileKind::Binary,
        });
    }

    build_inputs.push(RpkgBuildInput {
        relative_path: EMBEDDED_MANIFEST_REL_PATH.to_string(),
        disk_path: embedded_manifest_tmp.as_path(),
        executable: false,
        kind: FileKind::Resource,
    });

    let safe_name = app_manifest.app.name.replace(' ', "-");
    let bundle_filename = format!("{safe_name}-{}-{target}.rpkg", app_manifest.app.version);
    let bundle_path = out_dir.join(&bundle_filename);
    let level = app_manifest.package.compression_level.unwrap_or(6);

    let rpkg_res = build_rpkg(&build_inputs, &bundle_path, level)?;
    let _ = fs::remove_file(&embedded_manifest_tmp);

    // Check if an SFX installer was requested via --stub
    let (setup_asset, setup_sha256) = if let Some(stub) = stub_path {
        let ext = if target.contains("windows") {
            ".exe"
        } else {
            ""
        };
        let setup_filename = format!(
            "{safe_name}-{}-{target}-setup{ext}",
            app_manifest.app.version
        );
        let setup_path = out_dir.join(&setup_filename);

        if target.contains("windows") {
            let tmp_stub = out_dir.join(".tmp-rinstaller-stub.exe");
            fs::copy(stub, &tmp_stub)?;
            let custom_ico_path = icon_path.map(PathBuf::from).or_else(|| {
                app_manifest
                    .package
                    .setup_icon
                    .as_ref()
                    .map(|p| manifest_dir.join(p))
            });
            let ico_bytes: Vec<u8> = if let Some(ref p) = custom_ico_path {
                fs::read(p)?
            } else {
                DEFAULT_WINDOWS_ICO.to_vec()
            };
            if let Err(err) = pe_icon::inject_ico_into_pe(&tmp_stub, &ico_bytes) {
                eprintln!(
                    "warning: could not patch Windows .exe icon ({err}); using stub's built-in icon"
                );
            }
            assemble_sfx(&tmp_stub, &bundle_path, &setup_path)?;
            let _ = fs::remove_file(&tmp_stub);
        } else {
            assemble_sfx(stub, &bundle_path, &setup_path)?;
        }

        let (sha, _) = rinstaller_core::crypto::sha256_file(&setup_path)?;
        (Some(setup_filename), Some(sha))
    } else {
        (None, None)
    };

    let published_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let total_uncompressed_bytes: u64 = rpkg_res.files.iter().map(|f| f.size).sum();
    let file_count = owned_inputs.len();

    let changelog_path = release_notes_path.map(PathBuf::from).or_else(|| {
        app_manifest
            .updater
            .as_ref()
            .and_then(|u| u.changelog_file.as_ref())
            .map(|p| manifest_dir.join(p))
    });
    let release_notes = changelog_path
        .filter(|p| p.is_file())
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|md| parse_changelog_for_version(&md, &app_manifest.app.version))
        .unwrap_or_default();

    let public_key_fingerprint = app_manifest
        .updater
        .as_ref()
        .and_then(|u| u.public_key.as_deref())
        .and_then(key_fingerprint);

    let mut targets = BTreeMap::new();
    targets.insert(
        target.to_string(),
        TargetRelease {
            bundle_asset: bundle_filename.clone(),
            bundle_sha256: rpkg_res.bundle_sha256,
            bundle_size: rpkg_res.bundle_size,
            total_uncompressed_bytes,
            file_count,
            setup_asset: setup_asset.clone(),
            setup_sha256,
            entrypoint: app_manifest.package.entrypoint.clone(),
            lib_dirs: app_manifest.package.lib_dirs.clone(),
            rinstaller_version: env!("CARGO_PKG_VERSION").to_string(),
            built_at: published_at,
            files: rpkg_res.files,
        },
    );

    let mut release_manifest = ReleaseManifest {
        schema_version: RELEASE_SCHEMA_VERSION,
        app_id: app_manifest.app.id,
        app_name: app_manifest.app.name,
        version: app_manifest.app.version,
        published_at,
        release_notes,
        public_key_fingerprint,
        targets,
        signature: None,
    };

    if let Some(priv_key) = signing_key {
        let canonical = release_manifest.canonical_signing_bytes()?;
        release_manifest.signature = Some(sign_bytes(priv_key, &canonical)?);
    } else if app_manifest.updater.is_some() {
        eprintln!(
            "warning: building unsigned release manifest (no --signing-key / RINSTALLER_SIGNING_KEY). Run 'rpack keygen' and set [updater].public_key for Ed25519-verified updates."
        );
    }

    let release_json_path = out_dir.join("rinstaller-release.json");
    fs::write(
        &release_json_path,
        serde_json::to_string_pretty(&release_manifest)?,
    )?;

    println!(
        "Packaged {} v{} ({target}):",
        release_manifest.app_name, release_manifest.version
    );
    println!(
        "  Bundle:   {} ({} bytes, {} files)",
        bundle_path.display(),
        rpkg_res.bundle_size,
        owned_inputs.len()
    );
    if let Some(setup) = setup_asset {
        println!("  Setup:    {}", out_dir.join(setup).display());
    }
    println!("  Manifest: {}", release_json_path.display());

    Ok(())
}

fn is_executable_file(path: &Path, rel_path: &str, entrypoint: &str) -> bool {
    if rel_path == entrypoint {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(path) {
            return (meta.permissions().mode() & 0o111) != 0;
        }
    }
    let _ = path;
    false
}

fn classify_file(
    rel_path: &str,
    entrypoint: &str,
    lib_dirs: &[String],
    executable: bool,
) -> FileKind {
    if rel_path == entrypoint || executable {
        return FileKind::Binary;
    }
    let lower = rel_path.to_ascii_lowercase();
    if lower.ends_with(".dll") || lower.ends_with(".so") || lower.ends_with(".dylib") {
        return FileKind::Library;
    }
    if lib_dirs
        .iter()
        .any(|d| rel_path.starts_with(d.trim_end_matches('/')))
    {
        return FileKind::Library;
    }
    FileKind::Resource
}
