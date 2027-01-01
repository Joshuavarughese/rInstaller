use iced::widget::{Space, button, column, container, progress_bar, row, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::components::controls::{icon_pill_button, pill_badge, pill_button};
use crate::gui::GuiAppContext;
use crate::icons::Icon;
use crate::theme::{
    ACCENT_AMBER, ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_RED,
    ACCENT_YELLOW, BG_BASE, BG_CANVAS, BG_ELEVATED, BG_HOVER, BG_SURFACE, BORDER_SUBTLE, FONT_BODY,
    FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD, RADIUS_PILL, RADIUS_XL, SZ_BODY,
    SZ_CARD_HEADING, SZ_LABEL, SZ_MONO, SZ_SECTION, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
    card_bordered_style, card_style, progress_style, text_input_style,
};

fn modal_backdrop<'a, M: 'a>(dialog: Element<'a, M>) -> Element<'a, M> {
    container(dialog)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.02, 0.02, 0.03, 0.80))),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}

/// 1. New Version Available Dialog (`dialog-new-version` in DialogsAndPopups.html)
pub fn view_update_available_modal<'a, M: Clone + 'a>(
    ctx: &'a GuiAppContext,
    on_later: M,
    on_update: M,
) -> Element<'a, M> {
    let target_ver = ctx.latest_version.as_deref().unwrap_or(&ctx.version);

    let header_band = container(
        row![
            row![
                container(Icon::Sparkles.render(20.0, ACCENT_YELLOW))
                    .width(40)
                    .height(40)
                    .center_x(40)
                    .center_y(40)
                    .style(|_| card_style(BG_BASE, RADIUS_PILL)),
                column![
                    text("UPDATE READY")
                        .font(FONT_LABEL)
                        .size(11)
                        .color(TEXT_ON_LIGHT),
                    text(format!("{} v{} AVAILABLE", ctx.app_name, target_ver))
                        .font(FONT_DISPLAY)
                        .size(22)
                        .color(TEXT_ON_LIGHT),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            Space::with_width(Length::Fill),
            pill_badge(
                None,
                format!("{} delta", ctx.delta_size_label),
                BG_BASE,
                TEXT_PRIMARY,
            ),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(20)
    .style(|_| card_style(ACCENT_YELLOW, 0.0));

    let mut notes = column![].spacing(8);
    for note in ctx.release_notes.iter().take(3) {
        let badge_bg = match note.category.to_ascii_lowercase().as_str() {
            "security" => ACCENT_MINT,
            "fix" | "fixed" => ACCENT_CORAL,
            _ => ACCENT_PERIWINKLE,
        };
        notes = notes.push(
            row![
                pill_badge(None, &note.category, badge_bg, TEXT_ON_LIGHT),
                text(&note.summary)
                    .font(FONT_BODY)
                    .size(13)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    let body = container(
        column![
            container(
                row![
                    text(format!(
                        "Installed: v{} → Target: v{}",
                        ctx.version, target_ver
                    ))
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_SECONDARY),
                    Space::with_width(Length::Fill),
                    text("Ed25519 Signed")
                        .font(FONT_BODY)
                        .size(12)
                        .color(ACCENT_MINT),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
            notes,
            row![
                Space::with_width(Length::Fill),
                pill_button(
                    None,
                    "REMIND LATER",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(on_later)
                ),
                pill_button(
                    Some((Icon::Download, TEXT_ON_LIGHT)),
                    "UPDATE NOW",
                    ACCENT_YELLOW,
                    TEXT_ON_LIGHT,
                    ACCENT_AMBER,
                    Some(on_update),
                ),
            ]
            .spacing(12),
        ]
        .spacing(16),
    )
    .width(Length::Fill)
    .padding(20);

    let dialog = container(column![header_band, body])
        .width(Length::Fixed(540.0))
        .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// 2. Version Rollback Confirmation Dialog (`dialog-rollback-confirm` in DialogsAndPopups.html)
pub fn view_rollback_modal<'a, M: Clone + 'a>(
    current_ver: &'a str,
    prev_ver: &'a str,
    on_cancel: M,
    on_confirm: M,
) -> Element<'a, M> {
    let dialog = container(
        column![
            row![
                container(Icon::RefreshCw.render(20.0, TEXT_ON_LIGHT))
                    .width(40)
                    .height(40)
                    .center_x(40)
                    .center_y(40)
                    .style(|_| card_style(ACCENT_CORAL, RADIUS_PILL)),
                column![
                    text(format!("REVERT TO v{prev_ver}?")).font(FONT_DISPLAY).size(22).color(TEXT_PRIMARY),
                    text("Atomic snapshot rollback").font(FONT_BODY).size(12).color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                icon_pill_button(Icon::X, TEXT_SECONDARY, BG_SURFACE, BG_HOVER, on_cancel.clone()),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            text(format!(
                "Restoring verified local snapshot. Your current v{current_ver} binaries and receipt will be preserved before swapping."
            ))
            .font(FONT_BODY)
            .size(14)
            .color(TEXT_SECONDARY),
            container(
                row![
                    text(format!("v{current_ver} → v{prev_ver}")).font(FONT_MONO).size(13).color(TEXT_PRIMARY),
                    Space::with_width(Length::Fill),
                    pill_badge(None, "SNAPSHOT VERIFIED", ACCENT_MINT, TEXT_ON_LIGHT),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
            row![
                Space::with_width(Length::Fill),
                pill_button(None, "CANCEL", BG_SURFACE, TEXT_PRIMARY, BG_HOVER, Some(on_cancel)),
                pill_button(None, "CONFIRM REVERT", ACCENT_CORAL, TEXT_ON_LIGHT, ACCENT_RED, Some(on_confirm)),
            ]
            .spacing(12),
        ]
        .spacing(16),
    )
    .width(Length::Fixed(500.0))
    .padding(20)
    .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// 3. Integrity Mismatch Alert Dialog (`dialog-integrity-mismatch` in DialogsAndPopups.html)
pub fn view_mismatch_modal<'a, M: Clone + 'a>(
    file_path: &'a str,
    expected_sha: &'a str,
    actual_sha: &'a str,
    on_ignore: M,
    on_repair: M,
) -> Element<'a, M> {
    let dialog = container(
        column![
            row![
                container(Icon::AlertTriangle.render(20.0, TEXT_PRIMARY))
                    .width(40)
                    .height(40)
                    .center_x(40)
                    .center_y(40)
                    .style(|_| card_style(ACCENT_RED, RADIUS_PILL)),
                column![
                    text("CHECKSUM MISMATCH")
                        .font(FONT_DISPLAY)
                        .size(22)
                        .color(TEXT_PRIMARY),
                    text("1 file failed SHA-256 verification")
                        .font(FONT_BODY)
                        .size(12)
                        .color(ACCENT_CORAL),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pill_badge(None, "ACTION NEEDED", ACCENT_CORAL, TEXT_ON_LIGHT),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            container(
                column![
                    text(file_path).font(FONT_MONO).size(13).color(TEXT_PRIMARY),
                    text(format!("Expected: {expected_sha}"))
                        .font(FONT_MONO)
                        .size(12)
                        .color(TEXT_SECONDARY),
                    text(format!("Actual:   {actual_sha}"))
                        .font(FONT_MONO)
                        .size(12)
                        .color(ACCENT_CORAL),
                ]
                .spacing(4),
            )
            .width(Length::Fill)
            .padding(16)
            .style(|_| card_style(BG_SURFACE, RADIUS_MD)),
            row![
                Space::with_width(Length::Fill),
                pill_button(
                    None,
                    "IGNORE",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(on_ignore)
                ),
                pill_button(
                    Some((Icon::RefreshCw, TEXT_PRIMARY)),
                    "REPAIR FILE",
                    ACCENT_BLUE,
                    TEXT_PRIMARY,
                    ACCENT_PERIWINKLE,
                    Some(on_repair),
                ),
            ]
            .spacing(12),
        ]
        .spacing(16),
    )
    .width(Length::Fixed(500.0))
    .padding(20)
    .style(|_| card_bordered_style(BG_BASE, ACCENT_CORAL, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// 4. Cancel Install Confirmation (`dialog-cancel-install` in DialogsAndPopups.html)
pub fn view_stop_installing_modal<'a, M: Clone + 'a>(
    app_name: &'a str,
    progress: f32,
    on_resume: M,
    on_abort: M,
) -> Element<'a, M> {
    let dialog = container(
        column![
            row![
                text(format!("STOP INSTALLING {app_name}?"))
                    .font(FONT_DISPLAY)
                    .size(22)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("{:.0}% complete", progress * 100.0))
                    .font(FONT_MONO)
                    .size(13)
                    .color(ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            text("Aborting now will remove staged artifacts and restore the target directory.")
                .font(FONT_BODY)
                .size(14)
                .color(TEXT_SECONDARY),
            row![
                Space::with_width(Length::Fill),
                pill_button(
                    None,
                    "RESUME",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(on_resume)
                ),
                pill_button(
                    None,
                    "ABORT & CLEAN",
                    ACCENT_CORAL,
                    TEXT_ON_LIGHT,
                    ACCENT_RED,
                    Some(on_abort)
                ),
            ]
            .spacing(12),
        ]
        .spacing(14),
    )
    .width(Length::Fixed(460.0))
    .padding(20)
    .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// 5. Uninstall Feedback Popup (`dialog-uninstall-feedback` in UninstallFeedbackPopup.html)
#[allow(clippy::too_many_arguments)]
pub fn view_uninstall_modal<'a, M: Clone + 'a>(
    ctx: &'a GuiAppContext,
    _install_dir: &'a str,
    selected_reason: Option<&'a str>,
    note: &'a str,
    on_toggle_reason: impl Fn(String) -> M + 'a,
    on_note: impl Fn(String) -> M + 'a,
    on_skip: M,
    on_submit: M,
) -> Element<'a, M> {
    let reason_btn = |reason: &'a str| -> Element<'a, M> {
        let selected = selected_reason == Some(reason);
        let mut inner = row![
            text(reason).font(FONT_BODY).size(13).color(TEXT_PRIMARY),
            Space::with_width(Length::Fill),
        ]
        .align_y(Alignment::Center);

        if selected {
            inner = inner.push(Icon::Check.render(16.0, ACCENT_YELLOW));
        }

        button(inner)
            .width(Length::FillPortion(1))
            .padding([12, 16])
            .style(move |_, status| {
                let border_c = if selected {
                    ACCENT_YELLOW
                } else if matches!(status, button::Status::Hovered) {
                    TEXT_SECONDARY
                } else {
                    BORDER_SUBTLE
                };
                button::Style {
                    background: Some(Background::Color(BG_SURFACE)),
                    text_color: TEXT_PRIMARY,
                    border: Border {
                        color: border_c,
                        width: if selected { 2.0 } else { 1.0 },
                        radius: RADIUS_MD.into(),
                    },
                    ..Default::default()
                }
            })
            .on_press(on_toggle_reason(reason.to_string()))
            .into()
    };

    let mut reasons_grid = column![].spacing(8);
    for pair in ctx.feedback_reasons.chunks(2) {
        let mut r = row![].spacing(8);
        for item in pair {
            r = r.push(reason_btn(item));
        }
        reasons_grid = reasons_grid.push(r);
    }

    let mut content = column![].spacing(16);
    if ctx.feedback_enabled {
        content =
            content
                .push(
                    row![
                        container(Icon::Info.render(20.0, TEXT_ON_LIGHT))
                            .width(40)
                            .height(40)
                            .center_x(40)
                            .center_y(40)
                            .style(|_| card_style(ACCENT_YELLOW, RADIUS_PILL)),
                        column![
                        row![
                            text("WHY ARE YOU UNINSTALLING?")
                                .font(FONT_DISPLAY)
                                .size(22)
                                .color(TEXT_PRIMARY),
                            pill_badge(None, "OPTIONAL", BG_SURFACE, TEXT_SECONDARY),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                        text("Uninstallation continues in the background while you share feedback.")
                            .font(FONT_BODY)
                            .size(12)
                            .color(TEXT_SECONDARY),
                    ]
                        .spacing(4),
                        Space::with_width(Length::Fill),
                        icon_pill_button(
                            Icon::X,
                            TEXT_SECONDARY,
                            BG_SURFACE,
                            BG_HOVER,
                            on_skip.clone()
                        ),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Start),
                )
                .push(reasons_grid)
                .push(
                    column![
                        text("ADDITIONAL FEEDBACK (OPTIONAL)")
                            .font(FONT_LABEL)
                            .size(11)
                            .color(TEXT_SECONDARY),
                        text_input(
                            &format!(
                                "Tell us what didn't work or what we could improve in {}...",
                                ctx.app_name
                            ),
                            note
                        )
                        .on_input(on_note)
                        .font(FONT_BODY)
                        .size(13)
                        .padding([12, 14])
                        .style(text_input_style()),
                    ]
                    .spacing(8),
                )
                .push(
                    row![
                        Space::with_width(Length::Fill),
                        pill_button(
                            None,
                            "CANCEL",
                            BG_SURFACE,
                            TEXT_PRIMARY,
                            BG_HOVER,
                            Some(on_skip)
                        ),
                        pill_button(
                            Some((Icon::Trash2, TEXT_ON_LIGHT)),
                            "SUBMIT & UNINSTALL",
                            ACCENT_YELLOW,
                            TEXT_ON_LIGHT,
                            ACCENT_AMBER,
                            Some(on_submit),
                        ),
                    ]
                    .spacing(12),
                );
    } else {
        content = content
            .push(
                row![
                    container(Icon::Trash2.render(20.0, TEXT_ON_LIGHT))
                        .width(40)
                        .height(40)
                        .center_x(40)
                        .center_y(40)
                        .style(|_| card_style(ACCENT_CORAL, RADIUS_PILL)),
                    column![
                        text(format!("UNINSTALL {}?", ctx.app_name.to_uppercase()))
                            .font(FONT_DISPLAY)
                            .size(22)
                            .color(TEXT_PRIMARY),
                        text(format!(
                            "Removes {} v{}, shortcuts, and OS entries without deleting unrelated files.",
                            ctx.app_name, ctx.version
                        ))
                        .font(FONT_BODY)
                        .size(12)
                        .color(TEXT_SECONDARY),
                    ]
                    .spacing(4),
                    Space::with_width(Length::Fill),
                    icon_pill_button(
                        Icon::X,
                        TEXT_SECONDARY,
                        BG_SURFACE,
                        BG_HOVER,
                        on_skip.clone()
                    ),
                ]
                .spacing(12)
                .align_y(Alignment::Start),
            )
            .push(
                row![
                    Space::with_width(Length::Fill),
                    pill_button(
                        None,
                        "CANCEL",
                        BG_SURFACE,
                        TEXT_PRIMARY,
                        BG_HOVER,
                        Some(on_skip)
                    ),
                    pill_button(
                        Some((Icon::Trash2, TEXT_ON_LIGHT)),
                        "UNINSTALL",
                        ACCENT_CORAL,
                        TEXT_ON_LIGHT,
                        ACCENT_AMBER,
                        Some(on_submit),
                    ),
                ]
                .spacing(12),
            );
    }

    let dialog = container(content)
        .width(Length::Fixed(560.0))
        .padding(24)
        .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// Toast Banner (`toast-verified` / `toast-channel-switched` in DialogsAndPopups.html)
pub fn view_toast<'a, M: Clone + 'a>(
    title: &'a str,
    subtitle: &'a str,
    is_success: bool,
    action_label: &'a str,
    on_action: M,
) -> Element<'a, M> {
    if is_success {
        container(
            row![
                Icon::Check.render(20.0, TEXT_ON_LIGHT),
                column![
                    text(title).font(FONT_LABEL).size(15).color(TEXT_ON_LIGHT),
                    text(subtitle).font(FONT_MONO).size(12).color(TEXT_ON_LIGHT),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pill_button(
                    None,
                    action_label,
                    BG_BASE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(on_action)
                ),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([14, 20])
        .style(|_| card_style(ACCENT_MINT, RADIUS_XL))
        .into()
    } else {
        container(
            row![
                container(Icon::RefreshCw.render(16.0, TEXT_ON_LIGHT))
                    .width(32)
                    .height(32)
                    .center_x(32)
                    .center_y(32)
                    .style(|_| card_style(ACCENT_PERIWINKLE, RADIUS_PILL)),
                column![
                    text(title).font(FONT_LABEL).size(15).color(TEXT_PRIMARY),
                    text(subtitle)
                        .font(FONT_MONO)
                        .size(12)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                button(
                    text(action_label)
                        .font(FONT_LABEL)
                        .size(12)
                        .color(ACCENT_PERIWINKLE)
                )
                .padding([6, 12])
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(on_action),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([14, 20])
        .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL))
        .into()
    }
}

/// 6. Full Loading Modal Overlay (`overlay-loading` in LoadingRefreshingOverlay.html)
pub fn view_loading_modal<'a, M: Clone + 'a>(
    title: &'a str,
    badge: &'a str,
    subtitle: &'a str,
    endpoint_status: &'a str,
    eta_label: &'a str,
    progress: f32,
    on_cancel: M,
) -> Element<'a, M> {
    let dialog = container(
        column![
            row![
                row![
                    container(Icon::RefreshCw.render(22.0, TEXT_PRIMARY))
                        .width(48)
                        .height(48)
                        .center_x(48)
                        .center_y(48)
                        .style(|_| card_style(ACCENT_BLUE, RADIUS_XL)),
                    column![
                        row![
                            text(title)
                                .font(FONT_DISPLAY)
                                .size(SZ_SECTION)
                                .color(TEXT_PRIMARY),
                            pill_badge(None, badge, ACCENT_YELLOW, TEXT_ON_LIGHT),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                        text(subtitle)
                            .font(FONT_BODY)
                            .size(SZ_BODY)
                            .color(TEXT_SECONDARY),
                    ]
                    .spacing(4),
                ]
                .spacing(14)
                .align_y(Alignment::Center),
                Space::with_width(Length::Fill),
                pill_badge(None, "SHA-256", BG_SURFACE, ACCENT_MINT),
            ]
            .align_y(Alignment::Start),
            column![
                progress_bar(0.0..=1.0, progress)
                    .height(12)
                    .style(progress_style(ACCENT_YELLOW)),
                row![
                    text(endpoint_status)
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_SECONDARY),
                    Space::with_width(Length::Fill),
                    text(eta_label)
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_PRIMARY),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(8),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            row![
                text("Please wait while rInstaller prepares the package view.")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                pill_button(
                    None,
                    "CANCEL",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(on_cancel)
                ),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(16),
    )
    .width(Length::Fixed(560.0))
    .padding(24)
    .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}

/// 7. Compact Floating Refresh Overlay (`overlay-refreshing` in LoadingRefreshingOverlay.html)
pub fn view_refreshing_banner<'a, M: Clone + 'a>(
    title: &'a str,
    subtitle: &'a str,
    progress: f32,
    on_dismiss: M,
) -> Element<'a, M> {
    container(
        row![
            row![
                container(Icon::RefreshCw.render(18.0, TEXT_ON_LIGHT))
                    .width(40)
                    .height(40)
                    .center_x(40)
                    .center_y(40)
                    .style(|_| card_style(ACCENT_YELLOW, RADIUS_PILL)),
                column![
                    text(title)
                        .font(FONT_LABEL)
                        .size(SZ_CARD_HEADING)
                        .color(TEXT_PRIMARY),
                    text(subtitle)
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            Space::with_width(Length::Fill),
            row![
                pill_badge(
                    None,
                    format!("{:.0}%", progress * 100.0),
                    BG_SURFACE,
                    ACCENT_MINT,
                ),
                icon_pill_button(Icon::X, TEXT_SECONDARY, BG_SURFACE, BG_HOVER, on_dismiss),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([14, 20])
    .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL))
    .into()
}

/// Reusable structured error dialog state (`dialog-error` in ErrorDialog.html).
#[derive(Debug, Clone)]
pub struct ErrorDialogData {
    pub title: String,
    pub code: String,
    pub source: String,
    pub message: String,
    pub code_detail: String,
    pub context: String,
    pub timestamp: String,
    pub technical_details: String,
    pub show_details: bool,
    pub copied: bool,
    pub close_on_dismiss: bool,
}

impl ErrorDialogData {
    pub fn from_error(
        stage: impl Into<String>,
        error_message: impl Into<String>,
        logs: &[String],
    ) -> Self {
        let stage_str = stage.into();
        let err_str = error_message.into();
        let code = if err_str.to_lowercase().contains("checksum")
            || err_str.to_lowercase().contains("sha")
        {
            "ERR_CHECKSUM_MISMATCH"
        } else if err_str.to_lowercase().contains("network")
            || err_str.to_lowercase().contains("http")
            || err_str.to_lowercase().contains("github")
        {
            "ERR_NETWORK_FETCH"
        } else if err_str.to_lowercase().contains("permission")
            || err_str.to_lowercase().contains("access")
        {
            "ERR_PERMISSION_DENIED"
        } else {
            "ERR_OPERATION_FAILED"
        };

        let recent_logs = logs
            .iter()
            .rev()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");

        let technical_details = if recent_logs.is_empty() {
            format!("error: {err_str}\nstage: {stage_str}")
        } else {
            format!("error: {err_str}\n{recent_logs}")
        };

        Self {
            title: "Operation Failed".into(),
            code: code.into(),
            source: "rInstaller • Preflight & Execution Engine".into(),
            message: err_str,
            code_detail: format!("0xE042 • {code}"),
            context: format!("Stage: {stage_str}"),
            timestamp: "Session runtime".into(),
            technical_details,
            show_details: true,
            copied: false,
            close_on_dismiss: false,
        }
    }

    pub fn clipboard_payload(&self) -> String {
        format!(
            "{}\n{}\n\n{}",
            self.code, self.message, self.technical_details
        )
    }
}

/// Reusable Error Dialog (`dialog-error` in ErrorDialog.html)
pub fn view_error_modal<'a, M: Clone + 'a>(
    data: &'a ErrorDialogData,
    on_toggle_details: M,
    on_copy: M,
    on_dismiss: M,
    on_retry: Option<M>,
) -> Element<'a, M> {
    let header = row![
        row![
            container(Icon::AlertTriangle.render(20.0, TEXT_ON_LIGHT))
                .width(44)
                .height(44)
                .center_x(44)
                .center_y(44)
                .style(|_| card_style(ACCENT_CORAL, RADIUS_PILL)),
            column![
                row![
                    text(data.title.to_uppercase())
                        .font(FONT_DISPLAY)
                        .size(SZ_SECTION)
                        .color(TEXT_PRIMARY),
                    pill_badge(None, &data.code, ACCENT_CORAL, TEXT_ON_LIGHT),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                text(&data.source)
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        icon_pill_button(
            Icon::X,
            TEXT_SECONDARY,
            BG_SURFACE,
            BG_HOVER,
            on_dismiss.clone()
        ),
    ]
    .spacing(16)
    .align_y(Alignment::Start);

    let description = text(&data.message)
        .font(FONT_BODY)
        .size(SZ_BODY)
        .color(TEXT_SECONDARY);

    let metadata_box = container(
        column![
            row![
                text("ERROR CODE")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text(&data.code_detail)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(ACCENT_CORAL),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            row![
                text("CONTEXT")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text(&data.context)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_PRIMARY),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            row![
                text("TIMESTAMP")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text(&data.timestamp)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding(16)
    .style(|_| card_style(BG_SURFACE, RADIUS_MD));

    let toggle_label = if data.show_details {
        "Hide Details"
    } else {
        "Show Details"
    };
    let toggle_btn = button(
        text(toggle_label)
            .font(FONT_BODY)
            .size(SZ_LABEL)
            .color(ACCENT_PERIWINKLE),
    )
    .padding([2, 4])
    .style(|_, status| button::Style {
        background: None,
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => TEXT_PRIMARY,
            _ => ACCENT_PERIWINKLE,
        },
        ..Default::default()
    })
    .on_press(on_toggle_details);

    let mut tech_col = column![
        row![
            text("TECHNICAL DETAILS")
                .font(FONT_LABEL)
                .size(SZ_LABEL)
                .color(TEXT_SECONDARY),
            Space::with_width(Length::Fill),
            toggle_btn,
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    if data.show_details {
        tech_col = tech_col.push(
            container(
                text(&data.technical_details)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            )
            .width(Length::Fill)
            .padding(12)
            .style(|_| card_bordered_style(BG_CANVAS, BORDER_SUBTLE, 1.0, RADIUS_MD)),
        );
    }

    let copy_label = if data.copied {
        "COPIED"
    } else {
        "COPY DETAILS"
    };
    let copy_btn = button(
        row![
            Icon::Copy.render(15.0, ACCENT_YELLOW),
            text(copy_label)
                .font(FONT_LABEL)
                .size(SZ_LABEL)
                .color(TEXT_PRIMARY),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([10, 16])
    .style(|_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => BG_HOVER,
            _ => BG_SURFACE,
        })),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS_PILL.into(),
        },
        ..Default::default()
    })
    .on_press(on_copy);

    let mut right_actions = row![pill_button(
        None,
        "DISMISS",
        BG_SURFACE,
        TEXT_PRIMARY,
        BG_HOVER,
        Some(on_dismiss)
    ),]
    .spacing(12)
    .align_y(Alignment::Center);

    if let Some(retry_msg) = on_retry {
        right_actions = right_actions.push(pill_button(
            Some((Icon::RefreshCw, TEXT_PRIMARY)),
            "RETRY",
            ACCENT_BLUE,
            TEXT_PRIMARY,
            BG_HOVER,
            Some(retry_msg),
        ));
    }

    let divider = container(Space::new(Length::Fill, 1))
        .width(Length::Fill)
        .style(|_| card_style(BORDER_SUBTLE, 0.0));

    let footer = column![
        divider,
        row![copy_btn, Space::with_width(Length::Fill), right_actions,]
            .spacing(12)
            .align_y(Alignment::Center),
    ]
    .spacing(10);

    let dialog =
        container(column![header, description, metadata_box, tech_col, footer].spacing(16))
            .width(Length::Fixed(576.0))
            .padding(24)
            .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 1.0, RADIUS_XL));

    modal_backdrop(dialog.into())
}
