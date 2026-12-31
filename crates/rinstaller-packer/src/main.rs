use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand};
use rinstaller_core::crypto::{generate_keypair, sign_bytes};
use rinstaller_core::manifest::{
    AppManifest, EMBEDDED_MANIFEST_REL_PATH, RELEASE_SCHEMA_VERSION, ReleaseManifest, TargetRelease,
};
use rinstaller_core::rpkg::{RpkgBuildInput, assemble_sfx, build_rpkg};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "rpack", version, about = "Package cross-language apps for rInstaller")]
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
        /// Optional hex-encoded Ed25519 private key (or set RINSTALLER_SIGNING_KEY env var).
        #[arg(long)]
        signing_key: Option<String>,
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
            signing_key,
        } => {
            let resolved_key = signing_key.or_else(|| std::env::var("RINSTALLER_SIGNING_KEY").ok());
            cmd_build(&manifest, &target, &out_dir, stub.as_deref(), resolved_key.as_deref())?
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

[package]
source_dir = "./dist"
entrypoint = "myapp"
lib_dirs = ["lib"]
compression_level = 6

[install]
default_scope = "user"
add_to_path = true
create_desktop_shortcut = true
create_menu_shortcut = true

[updater]
provider = "github"
repo = "owner/repo"
include_prereleases = false
# public_key = "<hex-ed25519-public-key>"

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
    println!("  Private Key (keep secret, pass via --signing-key or RINSTALLER_SIGNING_KEY): {priv_hex}");
}

fn cmd_build(
    manifest_path: &Path,
    target: &str,
    out_dir: &Path,
    stub_path: Option<&Path>,
    signing_key: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let app_manifest = AppManifest::from_file(manifest_path)?;
    let source_dir = manifest_dir.join(&app_manifest.package.source_dir);

    if !source_dir.is_dir() {
        return Err(format!("source_dir '{}' does not exist", source_dir.display()).into());
    }

    let mut owned_inputs: Vec<(String, PathBuf, bool)> = Vec::new();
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

        let executable = is_executable_file(entry.path(), &rel_str, &app_manifest.package.entrypoint);
        owned_inputs.push((rel_str, entry.path().to_path_buf(), executable));
    }

    if owned_inputs.is_empty() {
        return Err(format!("no files found in '{}'", source_dir.display()).into());
    }

    fs::create_dir_all(out_dir)?;

    // Embed serialized AppManifest inside the .rpkg so SFX installers are self-contained.
    let embedded_manifest_tmp = out_dir.join(".tmp-app-manifest.json");
    fs::write(&embedded_manifest_tmp, serde_json::to_string_pretty(&app_manifest)?)?;

    let mut build_inputs: Vec<RpkgBuildInput<'_>> = owned_inputs
        .iter()
        .map(|(rel, disk, exec)| RpkgBuildInput {
            relative_path: rel.clone(),
            disk_path: disk.as_path(),
            executable: *exec,
        })
        .collect();
    build_inputs.push(RpkgBuildInput {
        relative_path: EMBEDDED_MANIFEST_REL_PATH.to_string(),
        disk_path: embedded_manifest_tmp.as_path(),
        executable: false,
    });

    let safe_name = app_manifest.app.name.replace(' ', "-");
    let bundle_filename = format!("{safe_name}-{}-{target}.rpkg", app_manifest.app.version);
    let bundle_path = out_dir.join(&bundle_filename);
    let level = app_manifest.package.compression_level.unwrap_or(6);

    let rpkg_res = build_rpkg(&build_inputs, &bundle_path, level)?;
    let _ = fs::remove_file(&embedded_manifest_tmp);

    // Check if an SFX installer was requested via --stub
    let (setup_asset, setup_sha256) = if let Some(stub) = stub_path {
        let ext = if target.contains("windows") { ".exe" } else { "" };
        let setup_filename = format!("{safe_name}-{}-{target}-setup{ext}", app_manifest.app.version);
        let setup_path = out_dir.join(&setup_filename);
        assemble_sfx(stub, &bundle_path, &setup_path)?;
        let (sha, _) = rinstaller_core::crypto::sha256_file(&setup_path)?;
        (Some(setup_filename), Some(sha))
    } else {
        (None, None)
    };

    let published_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let mut targets = BTreeMap::new();
    targets.insert(
        target.to_string(),
        TargetRelease {
            bundle_asset: bundle_filename.clone(),
            bundle_sha256: rpkg_res.bundle_sha256,
            bundle_size: rpkg_res.bundle_size,
            setup_asset: setup_asset.clone(),
            setup_sha256,
            entrypoint: app_manifest.package.entrypoint.clone(),
            lib_dirs: app_manifest.package.lib_dirs.clone(),
            files: rpkg_res.files,
        },
    );

    let mut release_manifest = ReleaseManifest {
        schema_version: RELEASE_SCHEMA_VERSION,
        app_id: app_manifest.app.id,
        app_name: app_manifest.app.name,
        version: app_manifest.app.version,
        published_at,
        targets,
        signature: None,
    };

    if let Some(priv_key) = signing_key {
        let canonical = release_manifest.canonical_signing_bytes()?;
        release_manifest.signature = Some(sign_bytes(priv_key, &canonical)?);
    }

    let release_json_path = out_dir.join("rinstaller-release.json");
    fs::write(&release_json_path, serde_json::to_string_pretty(&release_manifest)?)?;

    println!("Packaged {} v{} ({target}):", release_manifest.app_name, release_manifest.version);
    println!("  Bundle:   {} ({} bytes, {} files)", bundle_path.display(), rpkg_res.bundle_size, owned_inputs.len());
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
