use std::collections::{HashMap, HashSet};

use crate::manifest::FileEntry;
use crate::receipt::InstalledFile;

/// File-level incremental update plan computed from local receipt vs remote release.
#[derive(Debug, Clone, Default)]
pub struct UpdatePlan {
    /// Files present at the same path with identical SHA-256 (0 bytes downloaded).
    pub unchanged: Vec<FileEntry>,
    /// Files whose SHA-256 matches an existing local file at a different path (local copy/move).
    pub moved: Vec<(String, FileEntry)>,
    /// Files that are new or have a changed SHA-256 and must be downloaded.
    pub download: Vec<FileEntry>,
    /// Relative paths present locally that are no longer in the new release.
    pub remove: Vec<String>,
}

impl UpdatePlan {
    /// Computes an intelligent file-level diff between currently installed files and a target release.
    pub fn compute(installed: &[InstalledFile], target_files: &[FileEntry]) -> Self {
        let mut by_path: HashMap<&str, &InstalledFile> = HashMap::with_capacity(installed.len());
        let mut by_hash: HashMap<&str, Vec<&InstalledFile>> = HashMap::new();
        for f in installed {
            by_path.insert(f.path.as_str(), f);
            by_hash.entry(f.sha256.as_str()).or_default().push(f);
        }

        let mut target_paths: HashSet<&str> = HashSet::with_capacity(target_files.len());
        let mut plan = Self::default();

        for entry in target_files {
            target_paths.insert(entry.path.as_str());

            if let Some(existing) = by_path.get(entry.path.as_str())
                && existing.sha256 == entry.sha256
            {
                plan.unchanged.push(entry.clone());
                continue;
            }

            if let Some(candidates) = by_hash.get(entry.sha256.as_str())
                && let Some(source) = candidates.first()
            {
                plan.moved.push((source.path.clone(), entry.clone()));
                continue;
            }

            plan.download.push(entry.clone());
        }

        for old in installed {
            if !target_paths.contains(old.path.as_str()) {
                plan.remove.push(old.path.clone());
            }
        }

        plan
    }

    /// Total compressed bytes that need to be downloaded.
    pub fn download_compressed_bytes(&self) -> u64 {
        self.download.iter().map(|f| f.compressed_size).sum()
    }

    /// Total compressed bytes of the entire release.
    pub fn total_compressed_bytes(&self) -> u64 {
        self.unchanged
            .iter()
            .chain(self.moved.iter().map(|(_, f)| f))
            .chain(self.download.iter())
            .map(|f| f.compressed_size)
            .sum()
    }

    /// Coalesces nearby byte ranges `[start, end_inclusive]` for HTTP `Range` requests.
    ///
    /// Ranges separated by at most `max_gap` bytes are merged to reduce HTTP round-trips.
    pub fn coalesced_ranges(&self, max_gap: u64) -> Vec<(u64, u64)> {
        let mut ranges: Vec<(u64, u64)> = self
            .download
            .iter()
            .filter(|f| f.compressed_size > 0)
            .map(|f| (f.offset, f.offset + f.compressed_size - 1))
            .collect();

        if ranges.is_empty() {
            return ranges;
        }

        ranges.sort_by_key(|&(start, _)| start);
        let mut merged = Vec::with_capacity(ranges.len());
        let mut current = ranges[0];

        for &(start, end) in &ranges[1..] {
            if start <= current.1.saturating_add(max_gap).saturating_add(1) {
                current.1 = current.1.max(end);
            } else {
                merged.push(current);
                current = (start, end);
            }
        }
        merged.push(current);
        merged
    }
}
