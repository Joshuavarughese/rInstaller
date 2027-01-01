pub mod crypto;
pub mod diff;
pub mod error;
pub mod manifest;
pub mod receipt;
pub mod rpkg;

pub use error::{CoreError, Result};

use std::collections::BTreeMap;

use manifest::TargetRelease;

/// Returns the canonical `<arch>-<os>` target key for the current host.
pub fn default_target() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

fn target_aliases(key: &str) -> &'static [&'static str] {
    match key {
        "x86_64-windows" | "x86_64-pc-windows-msvc" | "x86_64-pc-windows-gnu" => &[
            "x86_64-windows",
            "x86_64-pc-windows-msvc",
            "x86_64-pc-windows-gnu",
        ],
        "aarch64-windows" | "aarch64-pc-windows-msvc" => {
            &["aarch64-windows", "aarch64-pc-windows-msvc"]
        }
        "x86_64-linux" | "x86_64-unknown-linux-gnu" | "x86_64-unknown-linux-musl" => &[
            "x86_64-linux",
            "x86_64-unknown-linux-gnu",
            "x86_64-unknown-linux-musl",
        ],
        "aarch64-linux" | "aarch64-unknown-linux-gnu" | "aarch64-unknown-linux-musl" => &[
            "aarch64-linux",
            "aarch64-unknown-linux-gnu",
            "aarch64-unknown-linux-musl",
        ],
        "x86_64-macos" | "x86_64-apple-darwin" => &["x86_64-macos", "x86_64-apple-darwin"],
        "aarch64-macos" | "aarch64-apple-darwin" => &["aarch64-macos", "aarch64-apple-darwin"],
        _ => &[],
    }
}

/// Resolves a target entry in `rinstaller-release.json`, accepting both `<arch>-<os>`
/// and full Rust target triples (such as `x86_64-pc-windows-msvc` or `x86_64-unknown-linux-gnu`).
pub fn resolve_release_target<'a>(
    targets: &'a BTreeMap<String, TargetRelease>,
    preferred: &str,
) -> Option<(&'a String, &'a TargetRelease)> {
    if let Some(found) = targets.get_key_value(preferred) {
        return Some(found);
    }
    for alias in target_aliases(preferred) {
        if let Some(found) = targets.get_key_value(*alias) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_short_and_triple_targets() {
        let mut targets = BTreeMap::new();
        let dummy = TargetRelease {
            bundle_asset: "app.rpkg".into(),
            bundle_sha256: "0".repeat(64),
            bundle_size: 100,
            total_uncompressed_bytes: 200,
            file_count: 0,
            setup_asset: None,
            setup_sha256: None,
            entrypoint: "app".into(),
            lib_dirs: Vec::new(),
            rinstaller_version: "0.1.0".into(),
            built_at: 0,
            files: Vec::new(),
        };
        targets.insert("x86_64-pc-windows-msvc".into(), dummy.clone());
        targets.insert("x86_64-unknown-linux-gnu".into(), dummy);

        assert_eq!(
            resolve_release_target(&targets, "x86_64-windows").map(|(k, _)| k.as_str()),
            Some("x86_64-pc-windows-msvc")
        );
        assert_eq!(
            resolve_release_target(&targets, "x86_64-linux").map(|(k, _)| k.as_str()),
            Some("x86_64-unknown-linux-gnu")
        );
        assert_eq!(
            resolve_release_target(&targets, "x86_64-unknown-linux-gnu").map(|(k, _)| k.as_str()),
            Some("x86_64-unknown-linux-gnu")
        );
    }
}
