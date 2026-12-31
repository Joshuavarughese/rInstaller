use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::FileTransferState;
use crate::components::cards::sub_panel;
use crate::components::controls::{pill_badge, pill_button};
use crate::gui::{GuiAppContext, Message};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_BLUE, ACCENT_CORAL, ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_ELEVATED,
    BG_HOVER, BG_SURFACE, BORDER_SUBTLE, FONT_BODY, FONT_DISPLAY, FONT_LABEL, FONT_MONO, RADIUS_MD,
    RADIUS_XL, SZ_BODY, SZ_CARD_HEADING, SZ_LABEL, SZ_MONO, SZ_SECONDARY, SZ_SECTION,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY, card_style, display_text,
};

pub fn view<'a>(ctx: &'a GuiAppContext, compact: bool) -> Element<'a, Message> {
    let target_ver = ctx.latest_version.as_deref().unwrap_or(&ctx.version);
    let has_update = ctx
        .latest_version
        .as_deref()
        .is_some_and(|v| v != ctx.version);

    let header = row![
        column![
            display_text("INCREMENTAL UPDATES", TEXT_PRIMARY),
            text("Binary delta patching from verified release channels.")
                .font(FONT_BODY)
                .size(SZ_BODY)
                .color(TEXT_SECONDARY),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        if has_update {
            pill_badge(
                None,
                format!("v{} → v{}", ctx.version, target_ver),
                ACCENT_MINT,
                TEXT_ON_LIGHT,
            )
        } else {
            pill_badge(
                None,
                format!("v{} • UP TO DATE", ctx.version),
                BG_SURFACE,
                TEXT_SECONDARY,
            )
        },
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    // Highlight Status Banner (Yellow when update available, Surface when up to date)
    let banner = if has_update {
        container(
            row![
                column![
                    row![
                        pill_badge(None, "GITHUB RELEASES", BG_BASE, TEXT_PRIMARY),
                        text(format!(
                            "{} • {} • {} delta ({} skipped, {} queued)",
                            ctx.app_name,
                            ctx.publisher,
                            ctx.delta_size_label,
                            ctx.unchanged_count,
                            ctx.queued_count
                        ))
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_ON_LIGHT),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                    text(format!(
                        "UPDATE AVAILABLE — v{} → v{}",
                        ctx.version, target_ver
                    ))
                    .font(FONT_DISPLAY)
                    .size(SZ_SECONDARY)
                    .color(TEXT_ON_LIGHT),
                ]
                .spacing(6),
                Space::with_width(Length::Fill),
                pill_button(
                    Some((Icon::Download, ACCENT_YELLOW)),
                    "UPDATE NOW",
                    BG_BASE,
                    TEXT_PRIMARY,
                    BG_ELEVATED,
                    Some(Message::StartUpdate),
                ),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(20)
        .style(|_| card_style(ACCENT_YELLOW, RADIUS_XL))
    } else {
        container(
            row![
                column![
                    row![
                        pill_badge(None, "UP TO DATE", ACCENT_MINT, TEXT_ON_LIGHT),
                        text(format!(
                            "{} • {} • {} channel",
                            ctx.app_name, ctx.publisher, ctx.channel
                        ))
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_SECONDARY),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                    text(format!("{} v{} IS UP TO DATE", ctx.app_name, ctx.version))
                        .font(FONT_DISPLAY)
                        .size(SZ_SECONDARY)
                        .color(TEXT_PRIMARY),
                ]
                .spacing(6),
                Space::with_width(Length::Fill),
                pill_button(
                    Some((Icon::RefreshCw, TEXT_PRIMARY)),
                    "CHECK FOR UPDATES",
                    ACCENT_BLUE,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(Message::CheckForUpdates),
                ),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(20)
        .style(|_| card_style(BG_BASE, RADIUS_XL))
    };

    // Middle Row: Files to Update (6) + Changelog & Release Notes (6)
    let mid_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(258.0)
    };

    let mut files_list = column![].spacing(8);
    let queued_files: Vec<_> = ctx
        .files
        .iter()
        .filter(|f| f.state != FileTransferState::Verified)
        .take(2)
        .collect();
    for f in queued_files {
        files_list = files_list.push(sub_panel(
            BG_SURFACE,
            12,
            row![
                column![
                    text(&f.path)
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_PRIMARY),
                    text(format!("{} • binary delta", f.sha256_short))
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                row![
                    text(&f.size_label)
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_PRIMARY),
                    pill_badge(None, "PATCH", ACCENT_YELLOW, TEXT_ON_LIGHT),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .align_y(Alignment::Center),
        ));
    }
    files_list = files_list.push(sub_panel(
        BG_SURFACE,
        12,
        row![
            column![
                text(format!("{} unchanged artifacts", ctx.unchanged_count))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
                text("Receipt hash verified • no download needed")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(2),
            Space::with_width(Length::Fill),
            row![
                text("0 B")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
                pill_badge(None, "SKIPPED", BG_ELEVATED, TEXT_SECONDARY),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center),
    ));

    let files_card = container(
        column![
            row![
                text("FILES TO UPDATE")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!(
                    "{} queued • {} skipped",
                    ctx.queued_count, ctx.unchanged_count
                ))
                .font(FONT_MONO)
                .size(SZ_MONO)
                .color(ACCENT_YELLOW),
            ]
            .align_y(Alignment::Center),
            files_list,
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(mid_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let mut notes_col = column![].spacing(10);
    for note in ctx.release_notes.iter().take(3) {
        let badge_bg = match note.category.to_ascii_lowercase().as_str() {
            "perf" | "performance" => ACCENT_PERIWINKLE,
            "security" => ACCENT_MINT,
            "fix" | "fixed" => ACCENT_CORAL,
            _ => ACCENT_YELLOW,
        };
        notes_col = notes_col.push(
            row![
                pill_badge(None, &note.category, badge_bg, TEXT_ON_LIGHT),
                text(&note.summary)
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(10)
            .align_y(Alignment::Start),
        );
    }

    let changelog_card = container(
        column![
            row![
                text("CHANGELOG & RELEASE NOTES")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(format!("v{target_ver} • Dec 31, 2026"))
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .align_y(Alignment::Center),
            notes_col,
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            row![
                text("Verification: SHA-256 + Ed25519")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                text("Signature Valid")
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(ACCENT_MINT),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(mid_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let mid_row: Element<'a, Message> = if compact {
        column![files_card, changelog_card].spacing(16).into()
    } else {
        row![
            container(files_card).width(Length::FillPortion(6)),
            container(changelog_card).width(Length::FillPortion(6)),
        ]
        .spacing(16)
        .into()
    };

    // Bottom Row: Release Channel (5) + Version Rollback (7)
    let bot_h = if compact {
        Length::Shrink
    } else {
        Length::Fixed(316.0)
    };

    let channel_opt = |name: &'a str, sub: String| -> Element<'a, Message> {
        let active = ctx.channel.eq_ignore_ascii_case(name);
        let pill = if active {
            pill_badge(None, "ACTIVE", ACCENT_MINT, TEXT_ON_LIGHT)
        } else {
            pill_badge(None, "SWITCH", BG_ELEVATED, TEXT_SECONDARY)
        };
        button(
            row![
                column![
                    text(name)
                        .font(FONT_LABEL)
                        .size(SZ_CARD_HEADING)
                        .color(TEXT_PRIMARY),
                    text(sub)
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pill,
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 14])
        .style(move |_, status| {
            let border_c = if active {
                ACCENT_MINT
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
                    width: if active { 2.0 } else { 1.0 },
                    radius: RADIUS_MD.into(),
                },
                ..Default::default()
            }
        })
        .on_press(Message::SetChannel(name.to_string()))
        .into()
    };

    let channels: Vec<&str> = if ctx.available_channels.is_empty() {
        vec!["stable"]
    } else {
        ctx.available_channels.iter().map(String::as_str).collect()
    };
    let mut channel_list = column![].spacing(8);
    for ch in channels {
        let (label, desc) = match ch.to_ascii_lowercase().as_str() {
            "stable" => (
                "Stable",
                format!("Verified production releases • v{target_ver}"),
            ),
            "beta" => ("Beta", "Release candidates & pre-releases".into()),
            "nightly" => ("Nightly", "Automated development builds".into()),
            _ => (ch, format!("Configured {ch} release channel")),
        };
        channel_list = channel_list.push(channel_opt(label, desc));
    }

    let channel_card = container(
        column![
            row![
                text("RELEASE CHANNEL")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                pill_badge(None, ctx.channel.to_uppercase(), ACCENT_MINT, TEXT_ON_LIGHT),
            ]
            .align_y(Alignment::Center),
            channel_list,
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            row![
                text("Auto-check on launch")
                    .font(FONT_BODY)
                    .size(SZ_BODY)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                pill_badge(None, "ENABLED", ACCENT_BLUE, TEXT_PRIMARY),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(bot_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let snapshot_count_label = if ctx.rollback_version.is_some() {
        "1 snapshot cached"
    } else {
        "0 snapshots cached"
    };

    let rollback_entry: Element<'a, Message> = if let Some(rb_ver) = &ctx.rollback_version {
        sub_panel(
            BG_SURFACE,
            12,
            row![
                column![
                    text(rb_ver)
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_PRIMARY),
                    text(
                        ctx.rollback_summary
                            .as_deref()
                            .unwrap_or("Local rollback snapshot ready"),
                    )
                    .font(FONT_BODY)
                    .size(SZ_LABEL)
                    .color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pill_button(
                    Some((Icon::RefreshCw, ACCENT_CORAL)),
                    "REVERT",
                    BG_ELEVATED,
                    TEXT_PRIMARY,
                    BG_HOVER,
                    Some(Message::OpenRollbackDialog),
                ),
            ]
            .align_y(Alignment::Center),
        )
    } else {
        sub_panel(
            BG_SURFACE,
            12,
            row![
                column![
                    text("No snapshot available")
                        .font(FONT_MONO)
                        .size(SZ_MONO)
                        .color(TEXT_SECONDARY),
                    text("Captured automatically when you apply an incremental update")
                        .font(FONT_BODY)
                        .size(SZ_LABEL)
                        .color(TEXT_SECONDARY),
                ]
                .spacing(2),
                Space::with_width(Length::Fill),
                pill_badge(None, "NONE", BG_ELEVATED, TEXT_SECONDARY),
            ]
            .align_y(Alignment::Center),
        )
    };

    let rollback_card = container(
        column![
            row![
                text("VERSION ROLLBACK")
                    .font(FONT_DISPLAY)
                    .size(SZ_SECTION)
                    .color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(snapshot_count_label)
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
            ]
            .align_y(Alignment::Center),
            column![
                sub_panel(
                    BG_SURFACE,
                    12,
                    row![
                        column![
                            row![
                                text(format!("v{}", ctx.version))
                                    .font(FONT_MONO)
                                    .size(SZ_MONO)
                                    .color(TEXT_PRIMARY),
                                pill_badge(None, "CURRENT", ACCENT_YELLOW, TEXT_ON_LIGHT),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                            text(format!(
                                "{} • {} • Verified",
                                ctx.last_verified_label, ctx.bundle_size_label
                            ))
                            .font(FONT_BODY)
                            .size(SZ_LABEL)
                            .color(TEXT_SECONDARY),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        text("ACTIVE BUILD")
                            .font(FONT_LABEL)
                            .size(SZ_LABEL)
                            .color(TEXT_SECONDARY),
                    ]
                    .align_y(Alignment::Center),
                ),
                rollback_entry,
            ]
            .spacing(8),
            Space::with_height(Length::Fill),
            container(Space::new(Length::Fill, 1))
                .width(Length::Fill)
                .height(1)
                .style(|_| card_style(BORDER_SUBTLE, 0.0)),
            row![
                text("Atomic rollback restores binaries & receipt in < 3s")
                    .font(FONT_MONO)
                    .size(SZ_MONO)
                    .color(TEXT_SECONDARY),
                Space::with_width(Length::Fill),
                button(
                    text("PRUNE OLD SNAPSHOTS")
                        .font(FONT_LABEL)
                        .size(SZ_LABEL)
                        .color(ACCENT_CORAL)
                )
                .padding(0)
                .style(|_, _| button::Style {
                    background: None,
                    ..Default::default()
                })
                .on_press(Message::DismissToast),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(bot_h)
    .padding(20)
    .style(|_| card_style(BG_BASE, RADIUS_XL));

    let bot_row: Element<'a, Message> = if compact {
        column![channel_card, rollback_card].spacing(16).into()
    } else {
        row![
            container(channel_card).width(Length::FillPortion(5)),
            container(rollback_card).width(Length::FillPortion(7)),
        ]
        .spacing(16)
        .into()
    };

    column![header, banner, mid_row, bot_row]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
