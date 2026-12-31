#[cfg(feature = "gui")]
pub mod components;
#[cfg(feature = "gui")]
pub mod gui;
#[cfg(feature = "gui")]
pub mod icons;
#[cfg(feature = "gui")]
pub mod pages;
#[cfg(feature = "gui")]
pub mod theme;

use std::io::{self, Write};

/// High-level lifecycle stage reported to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiStage {
    Preflight,
    Extracting,
    CheckingUpdate,
    Downloading,
    Verifying,
    Installing,
    Registering,
    Uninstalling,
    RollingBack,
    Complete,
}

impl UiStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preflight => "Preparing",
            Self::Extracting => "Extracting files",
            Self::CheckingUpdate => "Checking for updates",
            Self::Downloading => "Downloading update",
            Self::Verifying => "Verifying checksums",
            Self::Installing => "Installing files",
            Self::Registering => "Registering shortcuts & PATH",
            Self::Uninstalling => "Uninstalling application",
            Self::RollingBack => "Rolling back changes",
            Self::Complete => "Complete",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTransferState {
    Queued,
    Downloading,
    Hashing,
    Verified,
    Skipped,
    Mismatch,
}

#[derive(Debug, Clone)]
pub struct FileTransferStatus {
    pub path: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub state: FileTransferState,
}

#[derive(Debug, Clone)]
pub struct UiProgressDetail {
    pub current_bytes: u64,
    pub total_bytes: u64,
    pub files_done: usize,
    pub total_files: usize,
    pub speed_bytes_per_sec: f64,
    pub eta_seconds: Option<u64>,
    pub active_items: Vec<FileTransferStatus>,
}

#[derive(Debug, Clone)]
pub struct UiLogLine {
    pub stage: UiStage,
    pub message: String,
}

/// UI abstraction implemented by CLI/silent mode and the `iced` GUI backend.
pub trait UiBackend: Send + Sync {
    fn on_stage(&self, stage: UiStage, detail: &str);
    fn on_progress(&self, current: u64, total: u64, item: &str);
    fn on_progress_detail(&self, _detail: &UiProgressDetail) {}
    fn on_log(&self, line: &UiLogLine);
    fn confirm(&self, prompt: &str) -> bool;
    fn on_complete(&self, summary: &str);
    fn on_error(&self, error: &str);
}

/// CLI and `--silent` UI implementation.
pub struct CliUi {
    pub silent: bool,
}

impl CliUi {
    pub fn new(silent: bool) -> Self {
        Self { silent }
    }
}

impl UiBackend for CliUi {
    fn on_stage(&self, stage: UiStage, detail: &str) {
        if !self.silent {
            if detail.is_empty() {
                println!("[{}]", stage.label());
            } else {
                println!("[{}] {detail}", stage.label());
            }
        }
    }

    fn on_progress(&self, current: u64, total: u64, item: &str) {
        if !self.silent && total > 0 {
            let pct = (current.saturating_mul(100)) / total;
            println!("  [{pct:>3}%] ({current}/{total}) {item}");
        }
    }

    fn on_log(&self, line: &UiLogLine) {
        if !self.silent {
            println!("  [{}] {}", line.stage.label(), line.message);
        }
    }

    fn confirm(&self, prompt: &str) -> bool {
        if self.silent {
            return true;
        }
        print!("{prompt} [Y/n]: ");
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            return false;
        }
        let trimmed = input.trim().to_ascii_lowercase();
        trimmed.is_empty() || trimmed == "y" || trimmed == "yes"
    }

    fn on_complete(&self, summary: &str) {
        if !self.silent {
            println!("Done: {summary}");
        }
    }

    fn on_error(&self, error: &str) {
        eprintln!("Error: {error}");
    }
}
