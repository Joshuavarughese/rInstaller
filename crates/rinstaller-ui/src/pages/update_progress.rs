use iced::widget::{Space, button, column, container, progress_bar, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::components::cards::sub_panel;
use crate::components::controls::{icon_pill_button, pill_badge, pill_button};
use crate::components::terminal::view_terminal_panel;
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_CANVAS, BG_ELEVATED,
    BG_HOVER, BG_SURFACE, BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD,
    RADIUS_PILL, RADIUS_XL, SZ_BODY, SZ_CARD_HEADING, SZ_HERO, SZ_LABEL, SZ_MONO, SZ_SECTION,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_bordered_style, card_style, display_text,
    progress_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    stage_label: &'a str,
    detail: &'a str,
    progress: f32,
    speed_label: &'a str,
    eta_label: &'a str,
    logs: &'a [String],
    highlight_idx: usize,
    finished: bool,
    compact: bool,
) -> Element<'a, Message> {
    let target_ver = ctx.latest_version.as_deref().unwrap_or(&ctx.version);

    let right: Element<'a, Message> = if finished {
        row![
            pill_badge(
                Some((Icon::Lock, ACCENT_MINT)),
                "SHA-256 + Ed25519",
                BG_BASE,
                ACCENT_MINT,
            ),
            pill_button(
                Some((Icon::Check, TEXT_ON_LIGHT)),
                "BACK TO UPDATES",
                ACCENT_MINT,
                TEXT_ON_LIGHT,
                TEXT_PRIMARY,
                Some(Message::SelectTab(ScreenTab::Updates)),
            ),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
    } else {
        row![
            pill_badge(
                Some((Icon::Lock, ACCENT_MINT)),
                "SHA-256 + Ed25519",
                BG_BASE,
                ACCENT_MINT,
            ),
            pill_badge(None, "DOWNLOADING", ACCENT_PERIWINKLE, TEXT_ON_LIGHT),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
    };

    let header = row![
        row![
            container(Icon::Box.render(24.0, TEXT_PRIMARY))
                .width(48)
                .height(48)
                .center_x(48)
                .center_y(48)
                .style(|_| card_style(ACCENT_BLUE, RADIUS_XL)),
            column![
                display_text(format!("UPDATING {}", ctx.app_name), TEXT_PRIMARY),
                text(format!(
                    "Applying incremental delta v{} → v{} • GitHub Releases",
                    ctx.version, target_ver
                ))
                .font(FONT_MONO)
                .size(SZ_MONO)
                .color(TEXT_SECONDARY),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        Space::with_width(Length::Fill),
        right,
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Top Bento Row: Global Update Progress (7) + Speed & Connections (5)
    let top_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(138.0)
    };

    let global_card = container(
        column![
            row![
                text("GLOBAL UPDATE PROGRESS")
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
                text(format!(
                    "{stage_label} • {detail} • {} active",
                    ctx.queued_count
                ))
                .font(FONT_MONO)
                .size(SZ_MONO)
                .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("ETA {eta_label}"))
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
    .style(|_| card_style(ACCENT_BLUE, RADIUS_XL));

    let speed_card = container(
        column![
            row![
                text("SPEED")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::Download.render(16.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(speed_label)
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text("Peak 6.1 MB/s")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(2),
        ]
        .height(Length::Fill),
    )
    .width(Length::FillPortion(1))
    .height(top_h)
    .padding(18)
    .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL));

    let conn_card = container(
        column![
            row![
                text("CONNECTIONS")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::RefreshCw.render(16.0, ACCENT_MINT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text("4 / 4")
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(ACCENT_MINT),
                text("HTTPS/2 • TLS 1.3")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(2),
        ]
        .height(Length::Fill),
    )
    .width(Length::FillPortion(1))
    .height(top_h)
    .padding(18)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let top_row: Element<'a, Message> = if compact {
        column![global_card, row![speed_card, conn_card].spacing(16)]
            .spacing(16)
            .into()
    } else {
        row![
            container(global_card).width(Length::FillPortion(7)),
            container(row![speed_card, conn_card].spacing(16)).width(Length::FillPortion(5)),
        ]
        .spacing(16)
        .into()
    };

    // Component Downloads Card
    let comp_row = |path: &'static str,
                    speed_info: &'static str,
                    pct_info: String,
                    pct: f32,
                    accent: iced::Color|
     -> Element<'a, Message> {
        sub_panel(
            BG_SURFACE,
            12,
            column![
                row![
                    row![
                        text(path).font(FONT_MONO).size(SZ_MONO).color(TEXT_PRIMARY),
                        text(speed_info)
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_SECONDARY),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    Space::with_width(Length::Fill),
                    row![
                        text(pct_info)
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_PRIMARY),
                        pill_badge(None, "DOWNLOADING", accent, TEXT_ON_LIGHT),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                ]
                .align_y(Alignment::Center),
                progress_bar(0.0..=1.0, pct)
                    .height(8)
                    .style(progress_style(accent)),
            ]
            .spacing(8),
        )
    };

    let p1 = if finished {
        1.0
    } else {
        (progress * 1.1).clamp(0.15, 1.0)
    };
    let p2 = if finished {
        1.0
    } else {
        (progress * 0.85).clamp(0.1, 1.0)
    };

    let downloads_card = container(
        column![
            row![
                text("COMPONENT DOWNLOADS")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!(
                    "{} active • {} unchanged skipped (0 B)",
                    ctx.queued_count, ctx.unchanged_count
                ))
                .font(FONT_MONO)
                .size(SZ_MONO)
                .color(TEXT_SECONDARY),
            ]
            .align_y(Alignment::Center),
            column![
                comp_row(
                    "bin/myapp-worker.exe",
                    "2.9 MB/s • 2 conns",
                    format!("{:.0} / 298 KB ({:.0}%)", 298.0 * p1, p1 * 100.0),
                    p1,
                    ACCENT_YELLOW,
                ),
                comp_row(
                    "resources/ca-bundle.crt",
                    "1.9 MB/s • 2 conns",
                    format!("{:.0} / 122 KB ({:.0}%)", 122.0 * p2, p2 * 100.0),
                    p2,
                    ACCENT_PERIWINKLE,
                ),
                sub_panel(
                    BG_SURFACE,
                    12,
                    row![
                        row![
                            text(format!("{} unchanged components", ctx.unchanged_count))
                                .font(FONT_MONO)
                                .size(SZ_MONO)
                                .color(TEXT_SECONDARY),
                            text("Receipt hash match")
                                .font(FONT_BODY)
                                .size(SZ_LABEL)
                                .color(TEXT_SECONDARY),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                        Space::with_width(Length::Fill),
                        row![
                            text("0 B")
                                .font(FONT_MONO)
                                .size(SZ_MONO)
                                .color(TEXT_SECONDARY),
                            pill_badge(None, "SKIPPED", ACCENT_MINT, TEXT_ON_LIGHT),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    ]
                    .align_y(Alignment::Center),
                ),
            ]
            .spacing(8),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let terminal = view_terminal_panel("UPDATER TERMINAL", "rinstaller-update.log", logs);

    // What's New Carousel
    let slides = if ctx.highlights.is_empty() {
        vec![
            (
                "Unified Workspace",
                "Core",
                "18% lower cold-start memory in background worker with faster project indexing.",
            ),
            (
                "Live Telemetry",
                "Analytics",
                "Real-time CPU, memory, and build pipeline telemetry with zero overhead.",
            ),
            (
                "Plugin Ecosystem",
                "Add-ons",
                "Updated TLS certificate store and signed plugin marketplace with hot reload.",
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
        .height(Length::Fixed(76.0))
        .center_x(Length::Fill)
        .center_y(76.0)
        .style(|_| card_style(BG_CANVAS, RADIUS_MD));

        let card_btn = button(
            column![
                preview_box,
                row![
                    text(*title)
                        .font(FONT_LABEL)
                        .size(SZ_CARD_HEADING)
                        .color(TEXT_PRIMARY),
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
                    text(format!("WHAT'S NEW IN V{target_ver}"))
                        .font(FONT_DISPLAY)
                        .size(SZ_SECTION)
                        .color(TEXT_PRIMARY),
                    pill_badge(
                        None,
                        format!("{} Preview", ctx.app_name),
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

    column![header, top_row, downloads_card, terminal, carousel_card]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
