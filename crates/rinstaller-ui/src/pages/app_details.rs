use iced::widget::{Space, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use crate::components::cards::{bento_card, metric_card, page_header, sub_panel};
use crate::components::controls::pill_badge;
use crate::gui::{GuiAppContext, Message};
use crate::icons::Icon;
use crate::theme::{
    ACCENT_MINT, ACCENT_PERIWINKLE, ACCENT_YELLOW, BG_BASE, BG_SURFACE, FONT_DISPLAY, FONT_MONO,
    TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
};

pub fn view<'a>(ctx: &'a GuiAppContext, compact: bool) -> Element<'a, Message> {
    let header = page_header(
        "INSTALLATION APP DETAILS",
        format!(
            "Packaged components and SHA-256 inventory for {} v{}.",
            ctx.app_name, ctx.version
        ),
        Some(pill_badge(
            Some((Icon::Package, TEXT_ON_LIGHT)),
            format!("{} files", ctx.files.len()),
            ACCENT_MINT,
            TEXT_ON_LIGHT,
        )),
    );

    let bin_count = ctx
        .files
        .iter()
        .filter(|f| f.kind_label == "BINARY")
        .count();
    let lib_count = ctx
        .files
        .iter()
        .filter(|f| f.kind_label == "LIBRARY")
        .count();
    let res_count = ctx
        .files
        .iter()
        .filter(|f| f.kind_label == "RESOURCE")
        .count();

    let c1 = metric_card(
        "BINARIES",
        Icon::Terminal,
        ACCENT_YELLOW,
        bin_count.to_string(),
        "executables",
        BG_BASE,
        TEXT_PRIMARY,
        TEXT_SECONDARY,
    );
    let c2 = metric_card(
        "SHARED LIBRARIES",
        Icon::Layers,
        ACCENT_PERIWINKLE,
        lib_count.to_string(),
        "dynamic libs",
        BG_BASE,
        TEXT_PRIMARY,
        TEXT_SECONDARY,
    );
    let c3 = metric_card(
        "RESOURCES",
        Icon::Folder,
        ACCENT_MINT,
        res_count.to_string(),
        "assets & certs",
        BG_BASE,
        TEXT_PRIMARY,
        TEXT_SECONDARY,
    );

    let summary_row: Element<'a, Message> = if compact {
        column![c1, c2, c3].spacing(16).into()
    } else {
        row![
            container(c1).width(Length::FillPortion(4)),
            container(c2).width(Length::FillPortion(4)),
            container(c3).width(Length::FillPortion(4)),
        ]
        .spacing(16)
        .into()
    };

    let mut list = column![].spacing(8);
    for f in &ctx.files {
        let badge_bg = match f.kind_label.as_str() {
            "BINARY" => ACCENT_YELLOW,
            "LIBRARY" => ACCENT_PERIWINKLE,
            _ => ACCENT_MINT,
        };
        list = list.push(sub_panel(
            BG_SURFACE,
            12,
            row![
                pill_badge(None, &f.kind_label, badge_bg, TEXT_ON_LIGHT),
                text(&f.path).font(FONT_MONO).size(13).color(TEXT_PRIMARY),
                Space::with_width(Length::Fill),
                text(&f.sha256_short)
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_MUTED),
                text(&f.size_label)
                    .font(FONT_MONO)
                    .size(12)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ));
    }

    let files_card = bento_card(
        BG_BASE,
        22,
        column![
            text("ARTIFACT MANIFEST")
                .font(FONT_DISPLAY)
                .size(20)
                .color(TEXT_PRIMARY),
            scrollable(list).height(Length::Fixed(320.0)),
        ]
        .spacing(12),
    );

    column![header, summary_row, files_card].spacing(16).into()
}
