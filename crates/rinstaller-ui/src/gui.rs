use std::sync::mpsc::{self, Receiver, Sender};

use iced::widget::{button, column, container, progress_bar, row, text};
use iced::{Alignment, Element, Length, Task, Theme};

use crate::UiStage;

#[derive(Debug, Clone)]
pub enum GuiEvent {
    Stage(UiStage, String),
    Progress(u64, u64, String),
    Complete(String),
    Error(String),
}

#[derive(Debug, Clone)]
enum Message {
    StartClicked,
    CloseClicked,
    Tick,
}

/// Minimal `iced` (tiny-skia software rendered) installer wizard state.
pub struct InstallerWizard {
    app_name: String,
    version: String,
    stage_label: String,
    detail: String,
    progress: f32,
    finished: bool,
    failed: bool,
    started: bool,
    rx: Receiver<GuiEvent>,
    on_start: Option<Box<dyn FnOnce(Sender<GuiEvent>) + Send>>,
    tx: Sender<GuiEvent>,
}

impl InstallerWizard {
    pub fn run(
        app_name: String,
        version: String,
        on_start: impl FnOnce(Sender<GuiEvent>) + Send + 'static,
    ) -> iced::Result {
        iced::application(Self::title, Self::update, Self::view)
            .theme(|_| Theme::Dark)
            .window_size((480.0, 280.0))
            .run_with(move || {
                let (tx, rx) = mpsc::channel();
                (
                    Self {
                        app_name,
                        version,
                        stage_label: "Ready to install".into(),
                        detail: "Click Install to continue.".into(),
                        progress: 0.0,
                        finished: false,
                        failed: false,
                        started: false,
                        rx,
                        on_start: Some(Box::new(on_start)),
                        tx,
                    },
                    Task::none(),
                )
            })
    }

    fn title(&self) -> String {
        format!("{} Setup", self.app_name)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartClicked => {
                if !self.started {
                    self.started = true;
                    if let Some(start_fn) = self.on_start.take() {
                        let tx = self.tx.clone();
                        std::thread::spawn(move || start_fn(tx));
                    }
                }
            }
            Message::CloseClicked => return iced::exit(),
            Message::Tick => {
                while let Ok(ev) = self.rx.try_recv() {
                    match ev {
                        GuiEvent::Stage(stage, detail) => {
                            self.stage_label = stage.label().into();
                            self.detail = detail;
                        }
                        GuiEvent::Progress(cur, total, item) => {
                            self.progress = if total > 0 {
                                (cur as f32 / total as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            self.detail = item;
                        }
                        GuiEvent::Complete(msg) => {
                            self.stage_label = "Complete".into();
                            self.detail = msg;
                            self.progress = 1.0;
                            self.finished = true;
                        }
                        GuiEvent::Error(err) => {
                            self.stage_label = "Failed".into();
                            self.detail = err;
                            self.finished = true;
                            self.failed = true;
                        }
                    }
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let header = text(format!("{} v{}", self.app_name, self.version)).size(24);
        let status = text(&self.stage_label).size(16);
        let detail = text(&self.detail).size(13);
        let bar = progress_bar(0.0..=1.0, self.progress);

        let action_btn = if !self.started {
            button("Install").on_press(Message::StartClicked)
        } else if self.finished {
            button("Close").on_press(Message::CloseClicked)
        } else {
            button("Installing...")
        };

        let content = column![
            header,
            status,
            bar,
            detail,
            row![action_btn].align_y(Alignment::End),
        ]
        .spacing(14)
        .padding(24)
        .width(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
