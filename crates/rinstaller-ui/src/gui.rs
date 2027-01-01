use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use iced::widget::{column, container, row, scrollable, stack};
use iced::{Alignment, Element, Length, Subscription, Task, Theme, window};
use rinstaller_core::manifest::{HighlightCard, InstallScope, LegalSection, ReleaseNoteItem};

use crate::components::modals::{
    ErrorDialogData, view_error_modal, view_loading_modal, view_mismatch_modal,
    view_refreshing_banner, view_rollback_modal, view_stop_installing_modal, view_toast,
    view_uninstall_modal, view_update_available_modal,
};
use crate::components::sidebar::{view_compact_topbar, view_setup_topbar, view_sidebar};
use crate::pages;
use crate::theme::{
    BG_CANVAS, DEFAULT_UI_SCALE, FONT_BARLOW_MEDIUM_BYTES, FONT_BARLOW_SEMIBOLD_BYTES, FONT_BODY,
    FONT_INTER_BYTES, FONT_JETBRAINS_MONO_BYTES, card_style,
};
use crate::{FileTransferState, UiProgressDetail, UiStage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Installer,
    ControlUtility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenTab {
    // Guided Setup Wizard flow
    Welcome,
    Terms,
    Privacy,
    Install,
    InstallProgress,
    InstallSuccess,
    AppDetails,
    // Post-install Control Utility shell
    CurrentInstallation,
    Updates,
    UpdateProgress,
    Integrity,
    Verification,
    UninstallProgress,
    About,
}

impl ScreenTab {
    fn is_setup_flow(self) -> bool {
        matches!(
            self,
            Self::Welcome
                | Self::Terms
                | Self::Privacy
                | Self::Install
                | Self::InstallProgress
                | Self::InstallSuccess
                | Self::AppDetails
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyFilter {
    All,
    Active,
    Verified,
    Flagged,
}

#[derive(Debug, Clone)]
pub struct FilePreviewItem {
    pub path: String,
    pub sha256_short: String,
    pub size_label: String,
    pub kind_label: String,
    pub state: FileTransferState,
}

#[derive(Debug, Clone)]
pub struct GuiAppContext {
    pub app_name: String,
    pub app_id: String,
    pub app_icon_bytes: Option<Vec<u8>>,
    pub version: String,
    pub latest_version: Option<String>,
    pub publisher: String,
    pub license: String,
    pub repo_url: String,
    pub channel: String,
    pub available_channels: Vec<String>,
    pub is_installed: bool,
    pub install_dir: String,
    pub entrypoint: String,
    pub desktop_shortcut: bool,
    pub menu_shortcut: bool,
    pub add_to_path: bool,
    pub bundle_size_label: String,
    pub extract_size_label: String,
    pub delta_size_label: String,
    pub delta_savings_pct: u8,
    pub file_count: usize,
    pub unchanged_count: usize,
    pub queued_count: usize,
    pub key_fingerprint: Option<String>,
    pub last_verified_label: String,
    pub rollback_version: Option<String>,
    pub rollback_summary: Option<String>,
    pub mismatch_info: Option<(String, String, String)>,
    pub terms_effective_date: Option<String>,
    pub terms_sections: Vec<LegalSection>,
    pub privacy_updated_date: Option<String>,
    pub privacy_contact: Option<String>,
    pub privacy_sections: Vec<LegalSection>,
    pub require_legal_acceptance: bool,
    pub release_notes: Vec<ReleaseNoteItem>,
    pub highlights: Vec<HighlightCard>,
    pub files: Vec<FilePreviewItem>,
    pub feedback_enabled: bool,
    pub feedback_reasons: Vec<String>,
    pub initial_tab: Option<ScreenTab>,
    pub open_uninstall_on_start: bool,
}

#[derive(Debug, Clone)]
pub enum GuiEvent {
    Stage(UiStage, String),
    Progress(u64, u64, String),
    ProgressDetail(UiProgressDetail),
    FileState(String, FileTransferState),
    Mismatch {
        path: String,
        expected: String,
        actual: String,
    },
    UpdateCheckReady {
        channel: String,
        latest_version: Option<String>,
        delta_size_label: String,
        delta_savings_pct: u8,
        queued_count: usize,
        unchanged_count: usize,
        release_notes: Vec<ReleaseNoteItem>,
        highlights: Vec<HighlightCard>,
        files: Vec<FilePreviewItem>,
    },
    Log(String),
    InstallDirSelected(Option<String>),
    Cancelled(String),
    ElevationActive(bool),
    ElevationDenied(String),
    Complete(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub enum GuiAction {
    Install {
        scope: InstallScope,
        install_dir: String,
        desktop_shortcut: bool,
        menu_shortcut: bool,
        add_to_path: bool,
    },
    CheckUpdates {
        channel: String,
    },
    Update,
    Verify,
    Repair,
    Rollback,
    Uninstall {
        feedback_reason: Option<String>,
        feedback_note: String,
    },
    BrowseInstallDir {
        current_dir: String,
        scope: InstallScope,
    },
    ResolveDefaultDir {
        scope: InstallScope,
    },
    CancelInstall,
    LaunchApp,
}

#[derive(Debug, Clone)]
enum ModalKind {
    UninstallConfirm,
    StopInstallingConfirm,
    UpdateAvailable,
    RollbackConfirm,
    MismatchAlert,
    LoadingOverlay {
        title: String,
        subtitle: String,
        endpoint: String,
    },
    ErrorDialog(ErrorDialogData),
}

#[derive(Debug, Clone)]
struct RefreshBannerState {
    title: String,
    subtitle: String,
    progress: f32,
}

#[derive(Debug, Clone)]
struct ToastState {
    title: String,
    subtitle: String,
    is_success: bool,
    action_label: String,
    expires_at: Instant,
}

#[derive(Debug, Clone)]
pub enum Message {
    SelectTab(ScreenTab),
    WindowResized(f32),
    SetScope(InstallScope),
    InstallDirChanged(String),
    BrowseInstallDir,
    ToggleDesktopShortcut(bool),
    ToggleMenuShortcut(bool),
    ToggleAddToPath(bool),
    ToggleLaunchNow(bool),
    TogglePinTaskbar(bool),
    ToggleOpenGuide(bool),
    SetChannel(String),
    CycleChannel,
    CycleUiScale,
    NextHighlight,
    PrevHighlight,
    SetVerifyFilter(VerifyFilter),
    AcceptTerms,
    DeclineTerms,
    StartInstall,
    CheckForUpdates,
    StartUpdate,
    StartVerify,
    StartRepair,
    OpenUninstallModal,
    OpenStopModal,
    OpenUpdateDialog,
    OpenRollbackDialog,
    OpenMismatchDialog,
    DismissToast,
    AbortInstall,
    ToggleFeedbackReason(String),
    FeedbackNoteChanged(String),
    ConfirmUninstall,
    ConfirmRollback,
    ToggleErrorDetails,
    CopyErrorDetails,
    RetryErrorAction,
    LaunchApp,
    CloseModal,
    CloseWindow,
    PollEvents,
}

/// Bold Modular `iced` responsive desktop shell with separate Installer & Control Utility modes.
pub struct InstallerWizard {
    mode: AppMode,
    ctx: GuiAppContext,
    active_tab: ScreenTab,
    window_width: f32,
    ui_scale: f32,
    scope: InstallScope,
    install_dir: String,
    desktop_shortcut: bool,
    menu_shortcut: bool,
    add_to_path: bool,
    launch_now: bool,
    pin_taskbar: bool,
    open_guide: bool,
    terms_accepted: bool,
    privacy_accepted: bool,
    highlight_idx: usize,
    verify_filter: VerifyFilter,
    modal: Option<ModalKind>,
    refresh_banner: Option<RefreshBannerState>,
    toast: Option<ToastState>,
    feedback_reason: Option<String>,
    feedback_note: String,
    stage_label: String,
    detail: String,
    progress: f32,
    speed_label: String,
    eta_label: String,
    logs: Vec<String>,
    busy: bool,
    elevation_active: bool,
    browsing_dir: bool,
    finished: bool,
    failed: bool,
    last_action: Option<GuiAction>,
    rx: Receiver<GuiEvent>,
    tx: Sender<GuiEvent>,
    on_action: Box<dyn Fn(GuiAction, Sender<GuiEvent>) + Send>,
}

impl InstallerWizard {
    pub fn run(
        mode: AppMode,
        ctx: GuiAppContext,
        on_action: impl Fn(GuiAction, Sender<GuiEvent>) + Send + 'static,
    ) -> iced::Result {
        let win_icon = crate::icons::window_icon(ctx.app_icon_bytes.as_deref());
        iced::application(Self::title, Self::update, Self::view)
            .theme(|_| Theme::Dark)
            .scale_factor(|state| state.ui_scale as f64)
            .subscription(Self::subscription)
            .font(FONT_BARLOW_MEDIUM_BYTES)
            .font(FONT_BARLOW_SEMIBOLD_BYTES)
            .font(FONT_INTER_BYTES)
            .font(FONT_JETBRAINS_MONO_BYTES)
            .default_font(FONT_BODY)
            .window(window::Settings {
                size: iced::Size::new(1280.0, 800.0),
                icon: win_icon,
                ..Default::default()
            })
            .run_with(move || {
                let (tx, rx) = mpsc::channel();
                let install_dir = ctx.install_dir.clone();
                let terms_accepted = !ctx.require_legal_acceptance;
                let privacy_accepted = !ctx.require_legal_acceptance;
                let active_tab = match mode {
                    AppMode::Installer => ScreenTab::Welcome,
                    AppMode::ControlUtility => {
                        if ctx.open_uninstall_on_start {
                            ScreenTab::Integrity
                        } else if let Some(tab) = ctx.initial_tab {
                            if !tab.is_setup_flow() {
                                tab
                            } else {
                                ScreenTab::CurrentInstallation
                            }
                        } else {
                            ScreenTab::CurrentInstallation
                        }
                    }
                };
                let initial_modal =
                    if mode == AppMode::ControlUtility && ctx.open_uninstall_on_start {
                        Some(ModalKind::UninstallConfirm)
                    } else {
                        None
                    };
                let desktop_shortcut = ctx.desktop_shortcut;
                let menu_shortcut = ctx.menu_shortcut;
                let add_to_path = ctx.add_to_path;
                (
                    Self {
                        mode,
                        ctx,
                        active_tab,
                        window_width: 1280.0,
                        ui_scale: DEFAULT_UI_SCALE,
                        scope: InstallScope::User,
                        install_dir,
                        desktop_shortcut,
                        menu_shortcut,
                        add_to_path,
                        launch_now: true,
                        pin_taskbar: true,
                        open_guide: false,
                        terms_accepted,
                        privacy_accepted,
                        highlight_idx: 0,
                        verify_filter: VerifyFilter::All,
                        modal: initial_modal,
                        refresh_banner: None,
                        toast: None,
                        feedback_reason: None,
                        feedback_note: String::new(),
                        stage_label: "Ready".into(),
                        detail: "All artifacts verified and staged.".into(),
                        progress: 0.0,
                        speed_label: "0.0 MB/s".into(),
                        eta_label: "—".into(),
                        logs: vec![
                            "[init] rInstaller Bold Modular runtime ready".into(),
                            "[crypto] SHA-256 + Ed25519 verification engine loaded".into(),
                        ],
                        busy: false,
                        elevation_active: false,
                        browsing_dir: false,
                        finished: false,
                        failed: false,
                        last_action: None,
                        rx,
                        tx,
                        on_action: Box::new(on_action),
                    },
                    Task::none(),
                )
            })
    }

    fn title(&self) -> String {
        format!("rInstaller — {} v{}", self.ctx.app_name, self.ctx.version)
    }

    fn subscription(&self) -> Subscription<Message> {
        let resize = window::resize_events().map(|(_, size)| Message::WindowResized(size.width));
        if self.busy
            || self.browsing_dir
            || matches!(self.modal, Some(ModalKind::LoadingOverlay { .. }))
            || self.refresh_banner.is_some()
            || self.toast.is_some()
        {
            let tick = iced::time::every(Duration::from_millis(80)).map(|_| Message::PollEvents);
            Subscription::batch([tick, resize])
        } else {
            resize
        }
    }

    fn is_compact(&self) -> bool {
        self.window_width < 920.0
    }

    fn drain_events(&mut self) {
        if let Some(t) = &self.toast
            && Instant::now() >= t.expires_at
        {
            self.toast = None;
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                GuiEvent::Stage(stage, detail) => {
                    self.stage_label = stage.label().into();
                    if !detail.is_empty() {
                        self.detail = detail.clone();
                        self.logs.push(format!("[{}] {}", stage.label(), detail));
                    }
                }
                GuiEvent::Progress(cur, total, item) => {
                    self.progress = if total > 0 {
                        (cur as f32 / total as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    self.detail = item;
                }
                GuiEvent::ProgressDetail(d) => {
                    if d.total_bytes > 0 {
                        self.progress =
                            (d.current_bytes as f32 / d.total_bytes as f32).clamp(0.0, 1.0);
                    }
                    self.speed_label =
                        format!("{:.1} MB/s", d.speed_bytes_per_sec / (1024.0 * 1024.0));
                    self.eta_label = match d.eta_seconds {
                        Some(s) if s > 0 => format!("{s}s"),
                        _ => "0s".into(),
                    };
                }
                GuiEvent::FileState(path, state) => {
                    if let Some(f) = self.ctx.files.iter_mut().find(|f| f.path == path) {
                        f.state = state;
                    }
                }
                GuiEvent::Mismatch {
                    path,
                    expected,
                    actual,
                } => {
                    self.ctx.mismatch_info = Some((path, expected, actual));
                }
                GuiEvent::UpdateCheckReady {
                    channel,
                    latest_version,
                    delta_size_label,
                    delta_savings_pct,
                    queued_count,
                    unchanged_count,
                    release_notes,
                    highlights,
                    files,
                } => {
                    self.ctx.channel = channel.clone();
                    self.ctx.latest_version = latest_version;
                    self.ctx.delta_size_label = delta_size_label;
                    self.ctx.delta_savings_pct = delta_savings_pct;
                    self.ctx.queued_count = queued_count;
                    self.ctx.unchanged_count = unchanged_count;
                    self.ctx.release_notes = release_notes;
                    self.ctx.highlights = highlights;
                    if !files.is_empty() {
                        self.ctx.files = files;
                    }
                    self.modal = None;
                    self.refresh_banner = None;
                    self.busy = false;
                    self.progress = 0.0;
                    self.toast = Some(ToastState {
                        title: format!("Switched to {channel} Channel"),
                        subtitle: format!(
                            "Fetched signed release manifest from {} ({channel})",
                            self.ctx.repo_url
                        ),
                        is_success: false,
                        action_label: "DISMISS".into(),
                        expires_at: Instant::now() + Duration::from_secs(5),
                    });
                }
                GuiEvent::Log(line) => {
                    self.logs.push(line);
                    if self.logs.len() > 200 {
                        let excess = self.logs.len() - 200;
                        self.logs.drain(0..excess);
                    }
                }
                GuiEvent::InstallDirSelected(maybe_dir) => {
                    self.browsing_dir = false;
                    if let Some(dir) = maybe_dir {
                        self.install_dir = dir;
                    }
                }
                GuiEvent::Cancelled(msg) => {
                    self.modal = None;
                    self.busy = false;
                    self.elevation_active = false;
                    self.finished = false;
                    self.failed = false;
                    self.progress = 0.0;
                    self.active_tab = ScreenTab::Install;
                    self.logs.push(format!("[abort] {msg}"));
                }
                GuiEvent::ElevationActive(active) => {
                    self.elevation_active = active;
                }
                GuiEvent::ElevationDenied(err) => {
                    let prev_stage = self.stage_label.clone();
                    self.stage_label = "Elevation Denied".into();
                    self.detail = err.clone();
                    self.busy = false;
                    self.elevation_active = false;
                    self.finished = true;
                    self.failed = true;
                    self.logs.push(format!("[error] {err}"));
                    let mut data = ErrorDialogData::from_error(prev_stage, err, &self.logs);
                    data.close_on_dismiss = self.mode == AppMode::Installer;
                    self.modal = Some(ModalKind::ErrorDialog(data));
                }
                GuiEvent::Complete(msg) => {
                    self.stage_label = "Complete".into();
                    self.detail = msg.clone();
                    self.progress = 1.0;
                    self.busy = false;
                    self.elevation_active = false;
                    self.finished = true;
                    self.logs.push(format!("[done] {msg}"));
                    if self.active_tab == ScreenTab::InstallProgress {
                        self.active_tab = ScreenTab::InstallSuccess;
                    }
                }
                GuiEvent::Error(err) => {
                    let prev_stage = self.stage_label.clone();
                    self.stage_label = "Failed".into();
                    self.detail = err.clone();
                    self.busy = false;
                    self.elevation_active = false;
                    self.finished = true;
                    self.failed = true;
                    self.logs.push(format!("[error] {err}"));
                    let mut data = ErrorDialogData::from_error(prev_stage, err, &self.logs);
                    data.close_on_dismiss = false;
                    self.modal = Some(ModalKind::ErrorDialog(data));
                }
            }
        }
    }

    fn dispatch_action(&mut self, action: GuiAction) {
        if self.busy {
            return;
        }
        self.last_action = Some(action.clone());
        self.busy = true;
        self.finished = false;
        self.failed = false;
        self.progress = 0.0;
        let tx = self.tx.clone();
        (self.on_action)(action, tx);
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PollEvents => self.drain_events(),
            Message::WindowResized(w) => self.window_width = w,
            Message::SelectTab(tab) => {
                match self.mode {
                    AppMode::Installer if !tab.is_setup_flow() => return Task::none(),
                    AppMode::ControlUtility if tab.is_setup_flow() => return Task::none(),
                    _ => {}
                }
                // Guided Setup Wizard routes Welcome -> Terms -> Privacy -> Install when acceptance is required
                if tab == ScreenTab::Install && !self.terms_accepted {
                    self.active_tab = ScreenTab::Terms;
                } else if tab == ScreenTab::Install && !self.privacy_accepted {
                    self.active_tab = ScreenTab::Privacy;
                } else {
                    self.active_tab = tab;
                }
            }
            Message::SetScope(s) => {
                self.scope = s;
                (self.on_action)(GuiAction::ResolveDefaultDir { scope: s }, self.tx.clone());
            }
            Message::InstallDirChanged(d) => self.install_dir = d,
            Message::BrowseInstallDir => {
                if !self.browsing_dir {
                    self.browsing_dir = true;
                    (self.on_action)(
                        GuiAction::BrowseInstallDir {
                            current_dir: self.install_dir.clone(),
                            scope: self.scope,
                        },
                        self.tx.clone(),
                    );
                }
            }
            Message::ToggleDesktopShortcut(v) => self.desktop_shortcut = v,
            Message::ToggleMenuShortcut(v) => self.menu_shortcut = v,
            Message::ToggleAddToPath(v) => self.add_to_path = v,
            Message::ToggleLaunchNow(v) => self.launch_now = v,
            Message::TogglePinTaskbar(v) => self.pin_taskbar = v,
            Message::ToggleOpenGuide(v) => self.open_guide = v,
            Message::SetChannel(ch) => {
                let channel = ch.to_ascii_lowercase();
                if !self
                    .ctx
                    .available_channels
                    .iter()
                    .any(|c| c.eq_ignore_ascii_case(&channel))
                {
                    return Task::none();
                }
                self.ctx.channel = channel.clone();
                self.progress = 0.25;
                self.modal = Some(ModalKind::LoadingOverlay {
                    title: "LOADING RELEASE MANIFEST".into(),
                    subtitle: format!(
                        "Fetching signed {} channel index and verifying Ed25519 signature...",
                        channel
                    ),
                    endpoint: format!("{} ({})", self.ctx.repo_url, channel),
                });
                self.logs.push(format!(
                    "[channel] Syncing {} channel manifest from GitHub Releases",
                    channel
                ));
                self.dispatch_action(GuiAction::CheckUpdates { channel });
            }
            Message::CycleUiScale => {
                self.ui_scale = if (self.ui_scale - 0.75).abs() < 0.01 {
                    0.85
                } else if (self.ui_scale - 0.85).abs() < 0.01 {
                    0.95
                } else if (self.ui_scale - 0.95).abs() < 0.01 {
                    1.0
                } else {
                    0.75
                };
            }
            Message::CycleChannel => {
                if self.ctx.available_channels.len() <= 1 {
                    return Task::none();
                }
                let idx = self
                    .ctx
                    .available_channels
                    .iter()
                    .position(|c| c.eq_ignore_ascii_case(&self.ctx.channel))
                    .unwrap_or(0);
                let next = self.ctx.available_channels
                    [(idx + 1) % self.ctx.available_channels.len()]
                .clone();
                self.ctx.channel = next;
                self.refresh_banner = Some(RefreshBannerState {
                    title: format!("Refreshing {} Channel", self.ctx.channel),
                    subtitle: format!(
                        "Syncing release manifest & re-validating {} artifacts",
                        self.ctx.file_count
                    ),
                    progress: 0.25,
                });
                self.logs.push(format!(
                    "[channel] Switched to {} channel",
                    self.ctx.channel
                ));
                self.dispatch_action(GuiAction::CheckUpdates {
                    channel: self.ctx.channel.clone(),
                });
            }
            Message::NextHighlight => {
                if !self.ctx.highlights.is_empty() {
                    self.highlight_idx = (self.highlight_idx + 1) % self.ctx.highlights.len();
                }
            }
            Message::PrevHighlight => {
                if !self.ctx.highlights.is_empty() {
                    self.highlight_idx = (self.highlight_idx + self.ctx.highlights.len() - 1)
                        % self.ctx.highlights.len();
                }
            }
            Message::SetVerifyFilter(f) => self.verify_filter = f,
            Message::AcceptTerms => {
                if self.active_tab == ScreenTab::Terms {
                    self.terms_accepted = true;
                    if !self.privacy_accepted {
                        self.active_tab = ScreenTab::Privacy;
                    } else {
                        self.active_tab = ScreenTab::Install;
                    }
                } else {
                    self.privacy_accepted = true;
                    self.active_tab = ScreenTab::Install;
                }
            }
            Message::DeclineTerms => return iced::exit(),
            Message::StartInstall => {
                if !self.terms_accepted {
                    self.active_tab = ScreenTab::Terms;
                } else if !self.privacy_accepted {
                    self.active_tab = ScreenTab::Privacy;
                } else {
                    self.active_tab = ScreenTab::InstallProgress;
                    self.dispatch_action(GuiAction::Install {
                        scope: self.scope,
                        install_dir: self.install_dir.clone(),
                        desktop_shortcut: self.desktop_shortcut,
                        menu_shortcut: self.menu_shortcut,
                        add_to_path: self.add_to_path,
                    });
                }
            }
            Message::CheckForUpdates => {
                let channel = self.ctx.channel.clone();
                self.progress = 0.25;
                self.modal = Some(ModalKind::LoadingOverlay {
                    title: "CHECKING FOR UPDATES".into(),
                    subtitle: format!(
                        "Fetching signed {} channel index from GitHub Releases...",
                        channel
                    ),
                    endpoint: format!("{} ({})", self.ctx.repo_url, channel),
                });
                self.logs
                    .push(format!("[update] Checking {} channel for updates", channel));
                self.dispatch_action(GuiAction::CheckUpdates { channel });
            }
            Message::StartUpdate => {
                self.active_tab = ScreenTab::UpdateProgress;
                self.dispatch_action(GuiAction::Update);
            }
            Message::StartVerify => {
                self.active_tab = ScreenTab::Verification;
                self.dispatch_action(GuiAction::Verify);
            }
            Message::StartRepair => {
                self.active_tab = ScreenTab::Verification;
                self.dispatch_action(GuiAction::Repair);
            }
            Message::OpenUninstallModal => self.modal = Some(ModalKind::UninstallConfirm),
            Message::OpenStopModal => {
                if self.elevation_active {
                    self.toast = Some(ToastState {
                        title: "Elevated Install Active".into(),
                        subtitle:
                            "System-wide elevated installs cannot be cancelled from the non-admin UI."
                                .into(),
                        is_success: false,
                        action_label: "DISMISS".into(),
                        expires_at: Instant::now() + Duration::from_secs(5),
                    });
                } else {
                    self.modal = Some(ModalKind::StopInstallingConfirm);
                }
            }
            Message::OpenUpdateDialog => self.modal = Some(ModalKind::UpdateAvailable),
            Message::OpenRollbackDialog => self.modal = Some(ModalKind::RollbackConfirm),
            Message::OpenMismatchDialog => self.modal = Some(ModalKind::MismatchAlert),
            Message::DismissToast => {
                self.toast = None;
                self.refresh_banner = None;
            }
            Message::AbortInstall => {
                self.modal = None;
                if self.elevation_active {
                    return Task::none();
                }
                self.logs
                    .push("[abort] Cancelling installation and cleaning up...".into());
                (self.on_action)(GuiAction::CancelInstall, self.tx.clone());
            }
            Message::ToggleFeedbackReason(r) => {
                if self.feedback_reason.as_deref() == Some(r.as_str()) {
                    self.feedback_reason = None;
                } else {
                    self.feedback_reason = Some(r);
                }
            }
            Message::FeedbackNoteChanged(n) => self.feedback_note = n,
            Message::ConfirmUninstall => {
                self.modal = None;
                self.active_tab = ScreenTab::UninstallProgress;
                self.dispatch_action(GuiAction::Uninstall {
                    feedback_reason: self.feedback_reason.clone(),
                    feedback_note: self.feedback_note.clone(),
                });
            }
            Message::ConfirmRollback => {
                self.modal = None;
                self.active_tab = ScreenTab::UpdateProgress;
                self.dispatch_action(GuiAction::Rollback);
            }
            Message::ToggleErrorDetails => {
                if let Some(ModalKind::ErrorDialog(ref mut data)) = self.modal {
                    data.show_details = !data.show_details;
                }
            }
            Message::CopyErrorDetails => {
                if let Some(ModalKind::ErrorDialog(ref mut data)) = self.modal {
                    data.copied = true;
                    return iced::clipboard::write(data.clipboard_payload());
                }
            }
            Message::RetryErrorAction => {
                self.modal = None;
                if let Some(action) = self.last_action.clone() {
                    self.dispatch_action(action);
                }
            }
            Message::LaunchApp => {
                (self.on_action)(GuiAction::LaunchApp, self.tx.clone());
                return iced::exit();
            }
            Message::CloseModal => {
                let should_exit = matches!(
                    &self.modal,
                    Some(ModalKind::ErrorDialog(d)) if d.close_on_dismiss
                );
                self.modal = None;
                if should_exit {
                    return iced::exit();
                }
            }
            Message::CloseWindow => {
                if self.mode == AppMode::Installer
                    && self.active_tab == ScreenTab::InstallSuccess
                    && self.launch_now
                {
                    (self.on_action)(GuiAction::LaunchApp, self.tx.clone());
                }
                return iced::exit();
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let compact = self.is_compact();
        let page: Element<'_, Message> = match self.active_tab {
            ScreenTab::Welcome => pages::welcome::view(&self.ctx, self.highlight_idx, compact),
            ScreenTab::Terms => pages::legal::view_terms(&self.ctx),
            ScreenTab::Privacy => pages::legal::view_privacy(&self.ctx),
            ScreenTab::Install => pages::install_setup::view(
                &self.ctx,
                self.scope,
                &self.install_dir,
                self.desktop_shortcut,
                self.menu_shortcut,
                self.add_to_path,
                self.progress,
                self.busy,
                compact,
            ),
            ScreenTab::InstallProgress => pages::install_progress::view(
                &self.ctx,
                &self.install_dir,
                &self.stage_label,
                &self.detail,
                self.progress,
                &self.speed_label,
                &self.eta_label,
                &self.logs,
                self.highlight_idx,
                self.busy,
                self.finished,
                self.failed,
                compact,
            ),
            ScreenTab::InstallSuccess => pages::install_success::view(
                &self.ctx,
                self.scope,
                &self.install_dir,
                self.launch_now,
                self.pin_taskbar,
                self.open_guide,
                compact,
            ),
            ScreenTab::AppDetails => pages::app_details::view(&self.ctx, compact),
            ScreenTab::CurrentInstallation => pages::current_installation::view(
                &self.ctx,
                self.scope,
                &self.install_dir,
                self.desktop_shortcut,
                self.menu_shortcut,
                self.add_to_path,
                compact,
            ),
            ScreenTab::Updates => pages::updates::view(&self.ctx, compact),
            ScreenTab::UpdateProgress => pages::update_progress::view(
                &self.ctx,
                &self.stage_label,
                &self.detail,
                self.progress,
                &self.speed_label,
                &self.eta_label,
                &self.logs,
                self.highlight_idx,
                self.finished,
                compact,
            ),
            ScreenTab::Integrity => {
                pages::integrity::view(&self.ctx, self.scope, &self.install_dir, compact)
            }
            ScreenTab::Verification => pages::file_verify::view(
                &self.ctx,
                self.verify_filter,
                self.progress,
                &self.speed_label,
                compact,
            ),
            ScreenTab::UninstallProgress => pages::uninstall_progress::view(
                &self.ctx,
                &self.install_dir,
                &self.detail,
                self.progress,
                &self.eta_label,
                &self.logs,
                self.finished,
                compact,
            ),
            ScreenTab::About => pages::about::view(&self.ctx, compact),
        };

        let main_content: Element<'_, Message> = if matches!(
            self.active_tab,
            ScreenTab::Welcome
                | ScreenTab::Terms
                | ScreenTab::Privacy
                | ScreenTab::Install
                | ScreenTab::InstallSuccess
        ) && !compact
        {
            container(page)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .into()
        } else {
            scrollable(
                container(page)
                    .width(Length::Fill)
                    .padding(if compact { 8 } else { 12 }),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        let shell: Element<'_, Message> = if matches!(
            self.active_tab,
            ScreenTab::Terms
                | ScreenTab::Privacy
                | ScreenTab::Install
                | ScreenTab::InstallProgress
                | ScreenTab::InstallSuccess
                | ScreenTab::UpdateProgress
                | ScreenTab::UninstallProgress
        ) {
            container(main_content)
                .padding(if compact { 12 } else { 20 })
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else if self.mode == AppMode::Installer {
            column![
                container(view_setup_topbar(
                    &self.ctx,
                    self.active_tab,
                    self.ui_scale,
                    Message::SelectTab,
                    Message::CycleUiScale,
                    Message::CloseWindow,
                ))
                .width(Length::Fill)
                .center_x(Length::Fill),
                main_content,
            ]
            .spacing(16)
            .padding(if compact { 12 } else { 24 })
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else if compact {
            column![
                view_compact_topbar(&self.ctx, self.active_tab, Message::SelectTab,),
                main_content,
            ]
            .spacing(12)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            row![
                view_sidebar(
                    &self.ctx,
                    self.active_tab,
                    self.ui_scale,
                    Message::SelectTab,
                    Message::CycleChannel,
                    Message::CycleUiScale,
                ),
                main_content,
            ]
            .spacing(16)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };

        let base = container(shell)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| card_style(BG_CANVAS, 0.0));

        let floating_overlay: Option<Element<'_, Message>> = if let Some(rb) = &self.refresh_banner
        {
            Some(view_refreshing_banner(
                &rb.title,
                &rb.subtitle,
                rb.progress,
                Message::DismissToast,
            ))
        } else {
            self.toast.as_ref().map(|t| {
                view_toast(
                    &t.title,
                    &t.subtitle,
                    t.is_success,
                    &t.action_label,
                    Message::DismissToast,
                )
            })
        };

        let with_floating: Element<'_, Message> = if let Some(card) = floating_overlay {
            let corner = container(container(card).width(Length::Fixed(430.0)))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::End)
                .align_y(Alignment::End)
                .padding(20);
            stack![base, corner]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            base.into()
        };

        if let Some(modal) = &self.modal {
            let overlay = match modal {
                ModalKind::UninstallConfirm => view_uninstall_modal(
                    &self.ctx,
                    &self.install_dir,
                    self.feedback_reason.as_deref(),
                    &self.feedback_note,
                    Message::ToggleFeedbackReason,
                    Message::FeedbackNoteChanged,
                    Message::CloseModal,
                    Message::ConfirmUninstall,
                ),
                ModalKind::StopInstallingConfirm => view_stop_installing_modal(
                    &self.ctx.app_name,
                    self.progress,
                    Message::CloseModal,
                    Message::AbortInstall,
                ),
                ModalKind::UpdateAvailable => view_update_available_modal(
                    &self.ctx,
                    Message::CloseModal,
                    Message::StartUpdate,
                ),
                ModalKind::RollbackConfirm => view_rollback_modal(
                    &self.ctx.version,
                    self.ctx.rollback_version.as_deref().unwrap_or("—"),
                    Message::CloseModal,
                    Message::ConfirmRollback,
                ),
                ModalKind::MismatchAlert => {
                    let (m_file, m_exp, m_act) = self
                        .ctx
                        .mismatch_info
                        .as_ref()
                        .map(|(p, e, a)| (p.as_str(), e.as_str(), a.as_str()))
                        .unwrap_or(("Unknown file", "—", "—"));
                    view_mismatch_modal(
                        m_file,
                        m_exp,
                        m_act,
                        Message::CloseModal,
                        Message::StartRepair,
                    )
                }
                ModalKind::LoadingOverlay {
                    title,
                    subtitle,
                    endpoint,
                } => view_loading_modal(
                    title,
                    "SYNCING",
                    subtitle,
                    endpoint,
                    "Fetching...",
                    self.progress,
                    Message::CloseModal,
                ),
                ModalKind::ErrorDialog(data) => view_error_modal(
                    data,
                    Message::ToggleErrorDetails,
                    Message::CopyErrorDetails,
                    Message::CloseModal,
                    self.last_action.as_ref().map(|_| Message::RetryErrorAction),
                ),
            };
            stack![with_floating, overlay]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            with_floating
        }
    }
}
