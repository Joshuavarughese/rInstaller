use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};

use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_CORAL, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_ELEVATED, BG_SURFACE,
    FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_XL, SZ_BODY, SZ_LABEL, SZ_MONO,
    SZ_SECONDARY, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style,
    display_text, hero_text,
};

pub fn view<'a>(
    ctx: &'a GuiAppContext,
    _highlight_idx: usize,
    compact: bool,
) -> Element<'a, Message> {
    // Top Bento: Hero (8 cols) + Right Metric Stack (4 cols)
    let hero_height = if compact {
        Length::Shrink
    } else {
        Length::Fixed(264.0)
    };

    let hero = container(
        column![
            row![
                pill_badge(
                    Some((Icon::PackageCheck, ACCENT_YELLOW)),
                    format!("{} v{} • Ready to Install", ctx.app_name, ctx.version),
                    BG_BASE,
                    TEXT_PRIMARY,
                ),
                Space::with_width(Length::Fill),
                text(&ctx.publisher).font(FONT_MONO).size(SZ_MONO).color(TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                display_text(format!("WELCOME TO {} SETUP", ctx.app_name), TEXT_ON_LIGHT),
                text(format!(
                    "Configure your installation scope, destination path, and desktop integration for {}. Every artifact is cryptographically verified before deployment.",
                    ctx.app_name
                ))
                .font(FONT_BODY)
                .size(SZ_BODY)
                .color(TEXT_ON_LIGHT),
            ]
            .spacing(10),
            Space::with_height(Length::Fill),
            row![
                pill_button(
                    Some((Icon::ArrowRight, TEXT_PRIMARY)),
                    "Continue to Setup",
                    BG_BASE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(Message::SelectTab(ScreenTab::Install)),
                ),
                pill_button(
                    Some((Icon::Package, ACCENT_YELLOW)),
                    "View Package Details",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(Message::SelectTab(ScreenTab::AppDetails)),
                ),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(hero_height)
    .padding(26)
    .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL));

    let metric_top = container(
        column![
            row![
                text("BUNDLE PAYLOAD")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::HardDrive.render(18.0, ACCENT_PERIWINKLE),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            row![
                hero_text(&ctx.bundle_size_label, TEXT_PRIMARY),
                text(format!("{} files", ctx.file_count))
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(8)
            .align_y(Alignment::End),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(if compact {
        Length::Shrink
    } else {
        Length::FillPortion(1)
    })
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let metric_bottom = container(
        column![
            row![
                text("TRUST & UPDATES")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::ShieldCheck.render(18.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text("SIGNED & DELTA-READY")
                    .font(crate::theme::FONT_DISPLAY)
                    .size(SZ_SECONDARY)
                    .color(TEXT_ON_LIGHT),
                text("GitHub Releases binary delta channel")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(4),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(if compact {
        Length::Shrink
    } else {
        Length::FillPortion(1)
    })
    .padding(20)
    .style(|_| card_style(ACCENT_MINT, RADIUS_XL));

    let right_stack = container(
        column![metric_top, metric_bottom]
            .spacing(16)
            .height(Length::Fill),
    )
    .height(hero_height);

    let top_row: Element<'a, Message> = if compact {
        column![hero, right_stack].spacing(16).into()
    } else {
        row![
            container(hero).width(Length::FillPortion(8)),
            container(right_stack).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    // Bottom Bento: 3 equal-height columns (4 + 4 + 4)
    let bottom_height = if compact {
        Length::Shrink
    } else {
        Length::Fixed(206.0)
    };

    let setup_options = container(
        column![
            row![
                text("SETUP OPTIONS")
                    .font(FONT_LABEL)
                    .size(12)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::Sliders.render(16.0, ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Install Scope")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_PRIMARY),
                        Space::with_width(Length::Fill),
                        text("Per-User / System")
                            .font(FONT_MONO)
                            .size(12)
                            .color(ACCENT_MINT),
                    ]
                    .align_y(Alignment::Center),
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Shell Integration")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_PRIMARY),
                        Space::with_width(Length::Fill),
                        text("Shortcuts & PATH")
                            .font(FONT_MONO)
                            .size(12)
                            .color(TEXT_SECONDARY),
                    ]
                    .align_y(Alignment::Center),
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Install Receipt")
                            .font(FONT_BODY)
                            .size(14)
                            .color(TEXT_PRIMARY),
                        Space::with_width(Length::Fill),
                        text("install-receipt.json")
                            .font(FONT_MONO)
                            .size(12)
                            .color(TEXT_SECONDARY),
                    ]
                    .align_y(Alignment::Center),
                ),
            ]
            .spacing(8),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(bottom_height)
    .padding(24)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let verified_publisher = container(
        column![
            row![
                text("VERIFIED PUBLISHER").font(FONT_LABEL).size(12).color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                Icon::Lock.render(16.0, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text("SHA-256 + ED25519").font(FONT_DISPLAY).size(24).color(TEXT_ON_LIGHT),
                text(format!(
                    "Every staged binary and manifest is checked against {}'s signing key before extraction.",
                    ctx.publisher
                ))
                .font(FONT_BODY)
                .size(14)
                .color(TEXT_ON_LIGHT),
            ]
            .spacing(6),
            Space::with_height(Length::Fill),
            pill_badge(
                None,
                ctx.key_fingerprint.as_deref().unwrap_or("ed25519:unsigned"),
                BG_BASE,
                TEXT_PRIMARY,
            ),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(bottom_height)
    .padding(24)
    .style(|_| card_style(ACCENT_PERIWINKLE, RADIUS_XL));

    let bullet = |label: String| -> Element<'a, Message> {
        row![
            Icon::Check.render(16.0, ACCENT_MINT),
            text(label).font(FONT_BODY).size(14).color(TEXT_SECONDARY),
        ]
        .spacing(8)
        .align_y(Alignment::Start)
        .into()
    };

    let whats_included = container(
        column![
            row![
                text("WHAT'S INCLUDED")
                    .font(FONT_LABEL)
                    .size(12)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                Icon::Sparkles.render(16.0, ACCENT_CORAL),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                bullet("Zero-admin installation in user space by default".into()),
                bullet(format!(
                    "{}% smaller incremental binary delta updates",
                    ctx.delta_savings_pct
                )),
                bullet("One-click integrity verification & clean uninstall".into()),
            ]
            .spacing(12),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(bottom_height)
    .padding(24)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let bottom_row: Element<'a, Message> = if compact {
        column![setup_options, verified_publisher, whats_included]
            .spacing(16)
            .into()
    } else {
        row![
            container(setup_options).width(Length::FillPortion(4)),
            container(verified_publisher).width(Length::FillPortion(4)),
            container(whats_included).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    let main_bento = container(column![top_row, bottom_row].spacing(16).width(Length::Fill))
        .max_width(1152.0)
        .width(Length::Fill);

    let footer_bar = container(
        row![
            text(format!(
                "Powered by rInstaller v{}",
                env!("CARGO_PKG_VERSION")
            ))
            .font(FONT_MONO)
            .size(13)
            .color(TEXT_MUTED),
            Space::with_width(Length::Fill),
            text(format!("{} • {}", ctx.app_id, ctx.license))
                .font(FONT_BODY)
                .size(12)
                .color(TEXT_MUTED),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .max_width(1152.0)
    .width(Length::Fill);

    if compact {
        column![main_bento, footer_bar]
            .spacing(20)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .into()
    } else {
        column![
            Space::with_height(Length::Fill),
            main_bento,
            Space::with_height(Length::Fill),
            footer_bar,
        ]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .into()
    }
}
