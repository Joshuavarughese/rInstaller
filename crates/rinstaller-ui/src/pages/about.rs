use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};

use crate::components::cards::{bento_card, page_header, sub_panel};
use crate::components::controls::pill_badge;
use crate::gui::{GuiAppContext, Message};
use crate::icons::{Icon, app_logo, rinstaller_logo};
use crate::theme::{
    ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_TEAL, ACCENT_YELLOW, BG_BASE, BG_SURFACE, FONT_BODY,
    FONT_DISPLAY, FONT_LABEL, FONT_MONO, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
};

pub fn view<'a>(ctx: &'a GuiAppContext, compact: bool) -> Element<'a, Message> {
    let header = page_header(
        "ABOUT rInstaller",
        "Cross-platform installation, incremental update, and integrity framework.",
        Some(pill_badge(
            Some((Icon::Info, TEXT_ON_LIGHT)),
            format!("v{} • MIT", env!("CARGO_PKG_VERSION")),
            ACCENT_MINT,
            TEXT_ON_LIGHT,
        )),
    );

    let framework_card = bento_card(
        ACCENT_YELLOW,
        24,
        column![
            row![
                text("rInstaller FRAMEWORK").font(FONT_DISPLAY).size(26).color(TEXT_ON_LIGHT),
                Space::with_width(Length::Fill),
                rinstaller_logo(44.0),
            ]
            .align_y(Alignment::Center),
            text(format!("v{}", env!("CARGO_PKG_VERSION"))).font(FONT_MONO).size(13).color(TEXT_ON_LIGHT),
            text("Cross-language deployment engine for atomic installs, binary delta patching, and Ed25519-signed receipt verification.")
                .font(FONT_BODY)
                .size(14)
                .color(TEXT_ON_LIGHT),
        ]
        .spacing(8),
    );

    let app_card = bento_card(
        BG_BASE,
        24,
        column![
            row![
                column![
                    text("USED BY THIS APP").font(FONT_LABEL).size(12).color(TEXT_SECONDARY),
                    text(format!("{} v{}", ctx.app_name, ctx.version))
                        .font(FONT_DISPLAY)
                        .size(26)
                        .color(TEXT_PRIMARY),
                ]
                .spacing(4),
                Space::with_width(Length::Fill),
                app_logo(ctx.app_icon_bytes.as_deref(), 40.0),
            ]
            .align_y(Alignment::Center),
            text("Uses rInstaller for initial installation, GitHub Releases delta updates, and receipt-backed repair.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(8),
    );

    let top_row: Element<'a, Message> = if compact {
        column![framework_card, app_card].spacing(16).into()
    } else {
        row![
            container(framework_card).width(Length::FillPortion(6)),
            container(app_card).width(Length::FillPortion(6)),
        ]
        .spacing(16)
        .into()
    };

    let f1 = sub_panel(
        BG_SURFACE,
        16,
        column![
            row![
                Icon::RefreshCw.render(16.0, ACCENT_YELLOW),
                text("Delta Patching")
                    .font(FONT_LABEL)
                    .size(14)
                    .color(TEXT_PRIMARY)
            ]
            .spacing(8),
            text("Skips unchanged files; downloads modified byte ranges only.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6),
    );

    let f2 = sub_panel(
        BG_SURFACE,
        16,
        column![
            row![
                Icon::ShieldCheck.render(16.0, ACCENT_MINT),
                text("Signed Receipts")
                    .font(FONT_LABEL)
                    .size(14)
                    .color(TEXT_PRIMARY)
            ]
            .spacing(8),
            text("Audits every file against install-receipt.json.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6),
    );

    let f3 = sub_panel(
        BG_SURFACE,
        16,
        column![
            row![
                Icon::Package.render(16.0, ACCENT_PERIWINKLE),
                text("Cross-Language")
                    .font(FONT_LABEL)
                    .size(14)
                    .color(TEXT_PRIMARY)
            ]
            .spacing(8),
            text("Supports Rust, Go, Python, Node.js, C/C++, and Qt apps.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6),
    );

    let f4 = sub_panel(
        BG_SURFACE,
        16,
        column![
            row![
                Icon::Lock.render(16.0, ACCENT_TEAL),
                text("Atomic Rollback")
                    .font(FONT_LABEL)
                    .size(14)
                    .color(TEXT_PRIMARY)
            ]
            .spacing(8),
            text("Safe staging with one-click repair & clean uninstall.")
                .font(FONT_BODY)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6),
    );

    let features_grid: Element<'a, Message> = if compact {
        column![f1, f2, f3, f4].spacing(12).into()
    } else {
        column![
            row![
                container(f1).width(Length::FillPortion(1)),
                container(f2).width(Length::FillPortion(1))
            ]
            .spacing(12),
            row![
                container(f3).width(Length::FillPortion(1)),
                container(f4).width(Length::FillPortion(1))
            ]
            .spacing(12),
        ]
        .spacing(12)
        .into()
    };

    let features_card = bento_card(
        BG_BASE,
        22,
        column![
            text("FRAMEWORK FEATURES").font(FONT_DISPLAY).size(20).color(TEXT_PRIMARY),
            features_grid,
            text(format!("Engine: rInstaller v{} • Cryptography: SHA-256 + Ed25519 • Channel: GitHub Releases", env!("CARGO_PKG_VERSION")))
                .font(FONT_MONO)
                .size(12)
                .color(TEXT_SECONDARY),
        ]
        .spacing(14),
    );

    column![header, top_row, features_card].spacing(16).into()
}
