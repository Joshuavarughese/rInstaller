use iced::widget::{Space, button, column, container, progress_bar, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::components::cards::sub_panel;
use crate::components::controls::{icon_pill_button, pill_badge, pill_button};
use crate::components::terminal::view_terminal_panel;
use crate::gui::{GuiAppContext, Message};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_YELLOW, BG_BASE, BG_CANVAS, BG_ELEVATED,
    BG_HOVER, BG_SURFACE, BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD,
    RADIUS_PILL, RADIUS_XL, SZ_BODY, SZ_CARD_HEADING, SZ_DISPLAY, SZ_HERO, SZ_LABEL, SZ_MONO,
    SZ_SECTION, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_bordered_style, card_style,
    progress_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    install_dir: &'a str,
    stage_label: &'a str,
    detail: &'a str,
    progress: f32,
    speed_label: &'a str,
    eta_label: &'a str,
    logs: &'a [String],
    highlight_idx: usize,
    busy: bool,
    finished: bool,
    failed: bool,
    compact: bool,
) -> Element<'a, Message> {
    // Header: 48x48 Blue Box icon + Installing <App> + Deploying v -> dir + Security pill + Status pill
    let status_pill = if finished {
        if failed {
            pill_badge(
                Some((Icon::AlertTriangle, TEXT_ON_LIGHT)),
                "FAILED",
                ACCENT_CORAL,
                TEXT_ON_LIGHT,
            )
        } else {
            pill_badge(
                Some((Icon::Check, TEXT_ON_LIGHT)),
                "COMPLETE",
                ACCENT_MINT,
                TEXT_ON_LIGHT,
            )
        }
    } else {
        pill_badge(None, "IN PROGRESS", ACCENT_YELLOW, TEXT_ON_LIGHT)
    };

    let mut right_actions = row![
        pill_badge(
            Some((Icon::Lock, ACCENT_MINT)),
            "SHA-256 + Ed25519",
            BG_BASE,
            ACCENT_MINT,
        ),
        status_pill,
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    if busy {
        right_actions = right_actions.push(pill_button(
            Some((Icon::X, TEXT_PRIMARY)),
            "CANCEL",
            BG_SURFACE,
            TEXT_PRIMARY,
            BG_ELEVATED,
            Some(Message::OpenStopModal),
        ));
    } else if finished {
        right_actions = right_actions.push(pill_button(
            Some((Icon::Check, TEXT_ON_LIGHT)),
            "DONE",
            ACCENT_MINT,
            TEXT_ON_LIGHT,
            TEXT_PRIMARY,
            Some(Message::CloseWindow),
        ));
    }

    let header = row![
        row![
            container(Icon::Box.render(24.0, TEXT_PRIMARY))
                .width(48)
                .height(48)
                .center_x(48)
                .center_y(48)
                .style(|_| card_style(ACCENT_BLUE, RADIUS_XL)),
            column![
                text(format!("INSTALLING {}", ctx.app_name))
                    .font(FONT_DISPLAY)
                    .size(SZ_DISPLAY)
                    .color(TEXT_PRIMARY),
                text(format!("Deploying v{} → {}", ctx.version, install_dir))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        right_actions,
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Top Bento Row: Overall Installation Progress (8 cols, Blue) + Current Task (4 cols, Base)
    let top_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(138.0)
    };

    let global_card = container(
        column![
            row![
                text("OVERALL INSTALLATION PROGRESS")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("{:.0}%", progress * 100.0))
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_PRIMARY),
            ]
            .align_y(Alignment::Center),
            progress_bar(0.0..=1.0, progress)
                .height(14)
                .style(progress_style(ACCENT_YELLOW)),
            row![
                text(format!("{stage_label} • {detail}"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("~{eta_label} remaining"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_PRIMARY),
            ],
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(top_h)
    .padding(18)
    .style(|_| card_style(BG_SURFACE, RADIUS_XL));

    let current_task_card = container(
        column![
            row![
                text("CURRENT TASK")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::Sliders.render(16.0, ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(detail)
                    .font(FONT_LABEL)
                    .size(SZ_CARD_HEADING)
                    .color(TEXT_PRIMARY),
                text(format!("{speed_label} • {} files", ctx.file_count))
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
        column![global_card, current_task_card].spacing(16).into()
    } else {
        row![
            container(global_card).width(Length::FillPortion(8)),
            container(current_task_card).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Installation Pipeline Stages (4-col grid)
    let step_num = if finished || progress >= 0.80 {
        4
    } else if progress >= 0.30 {
        3
    } else if progress > 0.0 {
        2
    } else {
        1
    };

    let stage_defs = [
        (1, "VERIFY", "Ed25519 manifest OK"),
        (2, "STAGE", "Files prepared"),
        (3, "EXTRACT", "Writing & hashing"),
        (4, "FINALIZE", "Shortcuts & receipt"),
    ];

    let stage_cards: Vec<Element<'a, Message>> = stage_defs
        .into_iter()
        .map(|(num, title, sub)| {
            let (badge_txt, badge_bg, badge_fg, sub_color) = if step_num > num || finished {
                ("DONE", ACCENT_MINT, TEXT_ON_LIGHT, TEXT_SECONDARY)
            } else if step_num == num {
                ("ACTIVE", ACCENT_YELLOW, TEXT_ON_LIGHT, ACCENT_YELLOW)
            } else {
                ("QUEUED", BG_ELEVATED, TEXT_SECONDARY, TEXT_SECONDARY)
            };

            sub_panel(
                BG_SURFACE,
                16,
                column![
                    row![
                        text(title).font(FONT_LABEL).size(12).color(TEXT_PRIMARY),
                        Space::with_width(Length::Fill),
                        pill_badge(None, badge_txt, badge_bg, badge_fg),
                    ]
                    .align_y(Alignment::Center),
                    text(sub).font(FONT_MONO).size(12).color(sub_color),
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
                text("INSTALLATION STAGES")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("Step {step_num} of 4"))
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

    // Terminal Log Window
    let terminal = view_terminal_panel("INSTALLER TERMINAL", "rinstaller-install.log", logs);

    // Application Preview Carousel (3-column cards matching InstallProgressBold.html)
    let slides = if ctx.highlights.is_empty() {
        vec![
            (
                "Unified Workspace",
                "Core",
                "Multi-pane workspace with instant project indexing and integrated terminal.",
            ),
            (
                "Live Telemetry",
                "Analytics",
                "Real-time CPU, memory, and build pipeline telemetry with zero overhead.",
            ),
            (
                "Plugin Ecosystem",
                "Add-ons",
                "Signed plugin marketplace with one-click sandboxing and hot reload.",
            ),
        ]
    } else {
        ctx.highlights
            .iter()
            .take(3)
            .map(|h| {
                (
                    h.title.as_str(),
                    h.meta_tag.as_deref().unwrap_or("Core"),
                    h.description.as_str(),
                )
            })
            .collect()
    };

    let active_idx = highlight_idx % slides.len().max(1);
    let mut slide_row = row![].spacing(16);
    for (idx, (title, tag, _)) in slides.iter().enumerate() {
        let is_active = idx == active_idx;
        let (badge_bg, badge_fg) = if is_active {
            (ACCENT_YELLOW, TEXT_ON_LIGHT)
        } else {
            (BG_ELEVATED, TEXT_SECONDARY)
        };
        let preview_box = container(
            row![
                Icon::Sparkles.render(
                    22.0,
                    if is_active {
                        ACCENT_YELLOW
                    } else {
                        TEXT_SECONDARY
                    }
                ),
                text(format!("0{}", idx + 1))
                    .font(FONT_DISPLAY)
                    .size(24)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(84.0))
        .center_x(Length::Fill)
        .center_y(84.0)
        .style(|_| card_style(BG_CANVAS, RADIUS_MD));

        let card_btn = button(
            column![
                preview_box,
                row![
                    text(*title).font(FONT_LABEL).size(16).color(TEXT_PRIMARY),
                    Space::with_width(Length::Fill),
                    pill_badge(None, *tag, badge_bg, badge_fg),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
        .width(Length::FillPortion(1))
        .padding(12)
        .style(move |_, _| button::Style {
            background: Some(Background::Color(BG_SURFACE)),
            text_color: TEXT_PRIMARY,
            border: Border {
                color: if is_active {
                    ACCENT_YELLOW
                } else {
                    BORDER_SUBTLE
                },
                width: if is_active { 2.0 } else { 1.0 },
                radius: RADIUS_MD.into(),
            },
            ..Default::default()
        })
        .on_press(Message::NextHighlight);

        slide_row = slide_row.push(card_btn);
    }

    let mut dots_row = row![].spacing(6).align_y(Alignment::Center);
    for idx in 0..slides.len() {
        let is_active = idx == active_idx;
        dots_row = dots_row.push(
            container(Space::new(if is_active { 24 } else { 8 }, 8))
                .width(if is_active { 24 } else { 8 })
                .height(8)
                .style(move |_| {
                    card_style(
                        if is_active {
                            ACCENT_YELLOW
                        } else {
                            BG_ELEVATED
                        },
                        RADIUS_PILL,
                    )
                }),
        );
    }

    let carousel_card = container(
        column![
            row![
                row![
                    text("APPLICATION PREVIEW")
                        .font(FONT_DISPLAY)
                        .size(SZ_SECTION)
                        .color(TEXT_PRIMARY),
                    pill_badge(
                        None,
                        format!("{} v{}", ctx.app_name, ctx.version),
                        BG_SURFACE,
                        TEXT_SECONDARY
                    ),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                Space::with_width(Length::Fill),
                row![
                    text(format!("{:02} / {:02}", active_idx + 1, slides.len()))
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_SECONDARY),
                    icon_pill_button(
                        Icon::ChevronLeft,
                        TEXT_PRIMARY,
                        BG_SURFACE,
                        BG_HOVER,
                        Message::PrevHighlight
                    ),
                    icon_pill_button(
                        Icon::ChevronRight,
                        TEXT_PRIMARY,
                        BG_SURFACE,
                        BG_HOVER,
                        Message::NextHighlight
                    ),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .align_y(Alignment::Center),
            slide_row,
            row![
                text(slides[active_idx].2)
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                dots_row,
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(14),
    )
    .width(Length::Fill)
    .padding(20)
    .style(|_| card_bordered_style(BG_BASE, BORDER_SUBTLE, 0.0, RADIUS_XL));

    column![header, top_row, stages_card, terminal, carousel_card]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
