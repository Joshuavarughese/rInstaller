use iced::widget::{Space, column, container, progress_bar, row, text};
use iced::{Alignment, Element, Length};

use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::components::terminal::view_terminal_panel;
use crate::gui::{GuiAppContext, Message};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_CORAL, ACCENT_MINT, ACCENT_YELLOW, BG_BASE, BG_ELEVATED, BG_SURFACE, FONT_BODY,
    FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_XL, SZ_CARD_HEADING, SZ_HERO, SZ_LABEL, SZ_MONO,
    SZ_SECTION, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style, display_text,
    progress_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    install_dir: &'a str,
    detail: &'a str,
    progress: f32,
    eta_label: &'a str,
    logs: &'a [String],
    finished: bool,
    compact: bool,
) -> Element<'a, Message> {
    let status_pill: Element<'a, Message> = if finished {
        pill_button(
            Some((Icon::Check, TEXT_ON_LIGHT)),
            "CLOSE",
            ACCENT_MINT,
            TEXT_ON_LIGHT,
            TEXT_PRIMARY,
            Some(Message::CloseWindow),
        )
    } else {
        pill_badge(None, "REMOVING", ACCENT_CORAL, TEXT_ON_LIGHT)
    };

    let header = row![
        row![
            container(Icon::Trash2.render(24.0, TEXT_ON_LIGHT))
                .width(48)
                .height(48)
                .center_x(48)
                .center_y(48)
                .style(|_| card_style(ACCENT_CORAL, RADIUS_XL)),
            column![
                display_text(format!("UNINSTALLING {}", ctx.app_name), TEXT_PRIMARY),
                text(format!("Removing v{} from {install_dir}", ctx.version))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        row![
            pill_button(
                None,
                "GIVE FEEDBACK",
                BG_BASE,
                TEXT_PRIMARY,
                BG_SURFACE,
                Some(Message::OpenUninstallModal),
            ),
            status_pill,
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Top Bento Row: Overall Uninstallation Progress (8, Coral) + Current Task (4, Base)
    let top_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(138.0)
    };

    let overall_card = container(
        column![
            row![
                text("OVERALL UNINSTALLATION PROGRESS")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                text(format!("{:.0}%", progress * 100.0))
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=1.0, progress)
                .height(14)
                .style(progress_style(ACCENT_YELLOW)),
            row![
                text(format!("{} artifacts tracked • removing", ctx.file_count))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                text(format!("~{eta_label} remaining"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
            ],
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(top_h)
    .padding(18)
    .style(|_| card_style(ACCENT_CORAL, RADIUS_XL));

    let current_task_card = container(
        column![
            row![
                text("CURRENT TASK")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::HardDrive.render(16.0, ACCENT_CORAL),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(detail)
                    .font(FONT_BODY)
                    .size(SZ_CARD_HEADING)
                    .color(TEXT_PRIMARY),
                text(format!(
                    "{} reclaimed • Per-User Scope",
                    ctx.extract_size_label
                ))
                .font(FONT_MONO)
                .size(SZ_MONO)
                .color(ACCENT_MINT),
            ]
            .spacing(4),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(top_h)
    .padding(18)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let top_row: Element<'a, Message> = if compact {
        column![overall_card, current_task_card].spacing(16).into()
    } else {
        row![
            container(overall_card).width(Length::FillPortion(8)),
            container(current_task_card).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Removal Pipeline Stages (4-col grid)
    let stage_idx = if finished || progress >= 1.0 {
        4
    } else if progress >= 0.75 {
        3
    } else if progress >= 0.30 {
        2
    } else {
        1
    };

    let stage_defs = [
        (1, "STOP SERVICES", "Worker process halted"),
        (2, "REMOVE FILES", "Deleting binaries & libs"),
        (3, "CLEAN SHORTCUTS", "Start menu & desktop"),
        (4, "PURGE RECEIPT", "Registry & manifest"),
    ];

    let stage_cards: Vec<Element<'a, Message>> = stage_defs
        .into_iter()
        .map(|(num, title, sub)| {
            let (badge_txt, badge_bg, badge_fg, sub_color) = if stage_idx > num || finished {
                ("DONE", ACCENT_MINT, TEXT_ON_LIGHT, TEXT_SECONDARY)
            } else if stage_idx == num {
                ("ACTIVE", ACCENT_YELLOW, TEXT_ON_LIGHT, ACCENT_YELLOW)
            } else {
                ("QUEUED", BG_ELEVATED, TEXT_SECONDARY, TEXT_SECONDARY)
            };

            sub_panel(
                BG_SURFACE,
                16,
                column![
                    row![
                        text(title)
                            .font(FONT_LABEL)
                            .size(SZ_LABEL)
                            .color(TEXT_PRIMARY),
                        Space::with_width(Length::Fill),
                        pill_badge(None, badge_txt, badge_bg, badge_fg),
                    ]
                    .align_y(Alignment::Center),
                    text(sub).font(FONT_MONO).size(SZ_MONO).color(sub_color),
                ]
                .spacing(8),
            )
        })
        .collect();

    let stages_grid: Element<'a, Message> = if compact {
        let mut c = column![].spacing(10);
        for card in stage_cards {
            c = c.push(card);
        }
        c.into()
    } else {
        let mut r = row![].spacing(12);
        for card in stage_cards {
            r = r.push(container(card).width(Length::FillPortion(1)));
        }
        r.into()
    };

    let stages_card = container(
        column![
            row![
                text("UNINSTALLATION STAGES")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("Step {stage_idx} of 4"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .align_y(Alignment::Center),
            stages_grid,
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let terminal = view_terminal_panel("UNINSTALLER TERMINAL", "rinstaller-uninstall.log", logs);

    column![header, top_row, stages_card, terminal]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
