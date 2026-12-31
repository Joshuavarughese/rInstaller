use iced::widget::{Space, button, checkbox, column, container, row, text};
use iced::{Alignment, Color, Element, Length};
use rinstaller_core::manifest::InstallScope;

use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message, ScreenTab};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_ELEVATED, BG_SURFACE,
    FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD, RADIUS_XL, SZ_BODY, SZ_CARD_HEADING,
    SZ_DISPLAY, SZ_HERO, SZ_LABEL, SZ_MONO, SZ_SECTION, TEXT_ON_LIGHT, TEXT_PRIMARY,
    TEXT_SECONDARY, card_style,
};

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    ctx: &'a GuiAppContext,
    scope: InstallScope,
    install_dir: &'a str,
    launch_now: bool,
    pin_taskbar: bool,
    open_guide: bool,
    compact: bool,
) -> Element<'a, Message> {
    let header = row![
        row![
            container(Icon::Check.render(24.0, TEXT_ON_LIGHT))
                .width(48)
                .height(48)
                .center_x(48)
                .center_y(48)
                .style(|_| card_style(ACCENT_MINT, RADIUS_XL)),
            column![
                text(format!("{} INSTALLED", ctx.app_name.to_uppercase()))
                    .font(FONT_DISPLAY)
                    .size(SZ_DISPLAY)
                    .color(TEXT_PRIMARY),
                text(format!("v{} ready at {install_dir}", ctx.version))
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
            pill_badge(
                Some((Icon::ShieldCheck, ACCENT_MINT)),
                "SHA-256 + Ed25519",
                BG_BASE,
                ACCENT_MINT,
            ),
            pill_badge(None, "COMPLETE", ACCENT_MINT, TEXT_ON_LIGHT),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Row 1: Success Hero (7) + Next Steps (5)
    let row1_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(242.0)
    };
    let subtle_tint = Color::from_rgba(0.09, 0.09, 0.09, 0.12);

    let success_hero = container(
        column![
            row![
                text("INSTALLATION COMPLETE")
                    .font(FONT_LABEL)
                    .size(SZ_LABEL)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                pill_badge(None, "3.8s elapsed", BG_BASE, TEXT_PRIMARY),
            ]
            .align_y(Alignment::Center),
            Space::with_height(Length::Fill),
            column![
                text(format!("{} / {}", ctx.file_count, ctx.file_count))
                    .font(FONT_DISPLAY)
                    .size(SZ_HERO)
                    .color(TEXT_ON_LIGHT),
                text("All package artifacts extracted, verified, and registered cleanly.")
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_ON_LIGHT),
            ]
            .spacing(4),
            Space::with_height(Length::Fill),
            row![
                container(
                    column![
                        text("Disk Footprint")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_ON_LIGHT),
                        text(&ctx.extract_size_label)
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_ON_LIGHT),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([8, 12])
                .style(move |_| card_style(subtle_tint, RADIUS_MD)),
                container(
                    column![
                        text("Shortcuts")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_ON_LIGHT),
                        text("Desktop + Start")
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_ON_LIGHT),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([8, 12])
                .style(move |_| card_style(subtle_tint, RADIUS_MD)),
                container(
                    column![
                        text("Receipt")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_ON_LIGHT),
                        text("Ed25519 Signed")
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_ON_LIGHT),
                    ]
                    .spacing(2),
                )
                .width(Length::FillPortion(1))
                .padding([8, 12])
                .style(move |_| card_style(subtle_tint, RADIUS_MD)),
            ]
            .spacing(10),
        ]
        .spacing(8)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(22)
    .style(|_| card_style(ACCENT_MINT, RADIUS_XL));

    let next_steps = container(
        column![
            text("NEXT STEPS")
                .font(FONT_DISPLAY)
                .size(SZ_SECTION)
                .color(TEXT_PRIMARY),
            column![
                sub_panel(
                    BG_SURFACE,
                    10,
                    checkbox(
                        format!("Launch {} v{} now", ctx.app_name, ctx.version),
                        launch_now
                    )
                    .on_toggle(Message::ToggleLaunchNow)
                    .text_size(SZ_BODY),
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    checkbox(format!("Pin {} to Taskbar", ctx.app_name), pin_taskbar)
                        .on_toggle(Message::TogglePinTaskbar)
                        .text_size(SZ_BODY),
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    checkbox("Open Getting Started Guide", open_guide)
                        .on_toggle(Message::ToggleOpenGuide)
                        .text_size(SZ_BODY),
                ),
            ]
            .spacing(8),
            Space::with_height(Length::Fill),
            row![
                container(pill_button(
                    Some((Icon::ArrowRight, TEXT_PRIMARY)),
                    "LAUNCH APP",
                    ACCENT_BLUE,
                    TEXT_PRIMARY,
                    ACCENT_PERIWINKLE,
                    Some(Message::CloseWindow),
                ))
                .width(Length::FillPortion(1)),
                pill_button(
                    Some((Icon::Folder, ACCENT_YELLOW)),
                    "OPEN FOLDER",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    None,
                ),
            ]
            .spacing(10),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row1_h)
    .padding(22)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let row1: Element<'a, Message> = if compact {
        column![success_hero, next_steps].spacing(16).into()
    } else {
        row![
            container(success_hero).width(Length::FillPortion(7)),
            container(next_steps).width(Length::FillPortion(5)),
        ]
        .spacing(16)
        .into()
    };

    // Row 2: Installation Summary (5) + rInstaller Credits (7)
    let row2_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(236.0)
    };
    let scope_label = match scope {
        InstallScope::User => "Per-User (No Admin)",
        InstallScope::Machine => "System-Wide",
    };

    let summary_card = container(
        column![
            row![
                text("INSTALLATION SUMMARY")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                button(
                    text("App Details")
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(ACCENT_PERIWINKLE)
                )
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(Message::SelectTab(ScreenTab::AppDetails)),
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
                            .size(SZ_BODY)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text(scope_label)
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_PRIMARY),
                    ],
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Install Receipt")
                            .font(FONT_BODY)
                            .size(SZ_BODY)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text("install-receipt.json")
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(ACCENT_MINT),
                    ],
                ),
                sub_panel(
                    BG_SURFACE,
                    10,
                    row![
                        text("Release Channel")
                            .font(FONT_BODY)
                            .size(SZ_BODY)
                            .color(TEXT_SECONDARY),
                        Space::with_width(Length::Fill),
                        text(format!("{} • Auto-Check", ctx.channel))
                            .font(FONT_MONO)
                            .size(SZ_MONO)
                            .color(TEXT_PRIMARY),
                    ],
                ),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row2_h)
    .padding(22)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let credit_box =
        |label: &'static str, title: &'static str, sub: &'static str| -> Element<'a, Message> {
            container(
                column![
                    text(label)
                        .font(FONT_LABEL)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                    text(title)
                        .font(FONT_LABEL)
                        .size(SZ_CARD_HEADING)
                        .color(TEXT_PRIMARY),
                    text(sub)
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(3),
            )
            .width(Length::FillPortion(1))
            .padding(12)
            .style(|_| card_style(BG_BASE, RADIUS_MD))
            .into()
        };

    let link_btn = |label: &'static str, tab: ScreenTab| -> Element<'a, Message> {
        button(
            text(label)
                .font(FONT_LABEL)
                .size(SZ_LABEL)
                .color(TEXT_ON_LIGHT),
        )
        .padding(0)
        .style(|_, _| button::Style {
            background: None,
            ..Default::default()
        })
        .on_press(Message::SelectTab(tab))
        .into()
    };

    let credits_card = container(
        column![
            row![
                row![
                    container(Icon::Box.render(20.0, ACCENT_YELLOW))
                        .width(42)
                        .height(42)
                        .center_x(42)
                        .center_y(42)
                        .style(|_| card_style(BG_BASE, RADIUS_MD)),
                    column![
                        text("RINSTALLER CREDITS")
                            .font(FONT_DISPLAY)
                            .size(SZ_SECTION)
                            .color(TEXT_ON_LIGHT),
                        text("Powered by the cross-platform rInstaller deployment engine")
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_ON_LIGHT),
                    ]
                    .spacing(2),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                Space::with_width(Length::Fill),
                pill_badge(
                    None,
                    format!("v{} • MIT", env!("CARGO_PKG_VERSION")),
                    BG_BASE,
                    TEXT_PRIMARY,
                ),
            ]
            .align_y(Alignment::Center),
            row![
                credit_box("CORE ENGINE", "rInstaller Team", "Atomic staging & deltas"),
                credit_box("VERIFICATION", "Ed25519 + SHA-256", "Signed manifest audit"),
                credit_box("OPEN SOURCE", "MIT Contributors", "Cross-language runtimes"),
            ]
            .spacing(10),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(Color::from_rgba(0.09, 0.09, 0.09, 0.15), 0.0)),
            row![
                text(&ctx.repo_url)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                link_btn("PACKAGE DETAILS", ScreenTab::AppDetails),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(row2_h)
    .padding(22)
    .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL));

    let row2: Element<'a, Message> = if compact {
        column![summary_card, credits_card].spacing(16).into()
    } else {
        row![
            container(summary_card).width(Length::FillPortion(5)),
            container(credits_card).width(Length::FillPortion(7)),
        ]
        .spacing(16)
        .into()
    };

    let footer_bar = container(
        row![
            text(format!(
                "{} v{} • Installed via rInstaller v{}",
                ctx.app_name,
                ctx.version,
                env!("CARGO_PKG_VERSION")
            ))
            .font(FONT_MONO)
            .size(SZ_MONO)
            .color(TEXT_SECONDARY),
            Space::with_width(Length::Fill),
            row![
                pill_button(
                    None,
                    "FINISH",
                    BG_SURFACE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(Message::SelectTab(ScreenTab::Welcome)),
                ),
                pill_button(
                    Some((Icon::Sparkles, TEXT_PRIMARY)),
                    "LAUNCH & CLOSE",
                    ACCENT_BLUE,
                    TEXT_PRIMARY,
                    ACCENT_PERIWINKLE,
                    Some(Message::CloseWindow),
                ),
            ]
            .spacing(12),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([14, 22])
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    if compact {
        column![header, row1, row2, footer_bar]
            .spacing(16)
            .width(Length::Fill)
            .into()
    } else {
        column![
            header,
            row1,
            row2,
            Space::with_height(Length::Fill),
            footer_bar
        ]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
