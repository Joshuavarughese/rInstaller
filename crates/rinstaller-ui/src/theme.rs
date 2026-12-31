use iced::font::{Family, Weight};
use iced::widget::{button, container, progress_bar, scrollable, text_input};
use iced::{Background, Border, Color, Font, Shadow};

/// Embedded Bold Modular font bytes.
pub const FONT_BARLOW_MEDIUM_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/BarlowCondensed-Medium.ttf");
pub const FONT_BARLOW_SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/BarlowCondensed-SemiBold.ttf");
pub const FONT_INTER_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Inter-Variable.ttf");
pub const FONT_JETBRAINS_MONO_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Variable.ttf");

pub const FONT_DISPLAY: Font = Font {
    family: Family::Name("Barlow Condensed"),
    weight: Weight::Semibold,
    ..Font::DEFAULT
};

pub const FONT_BODY: Font = Font {
    family: Family::Name("Inter"),
    weight: Weight::Normal,
    ..Font::DEFAULT
};

pub const FONT_LABEL: Font = Font {
    family: Family::Name("Inter"),
    weight: Weight::Normal,
    ..Font::DEFAULT
};

pub const FONT_MONO: Font = Font {
    family: Family::Name("JetBrains Mono"),
    weight: Weight::Normal,
    ..Font::DEFAULT
};

// Global renderer scale factor (adjustable live via .scale_factor in gui.rs)
pub const DEFAULT_UI_SCALE: f32 = 0.85;

// Crisp native desktop type scale (~0.88x of 1536px web canvas tokens)
pub const SZ_DISPLAY: f32 = 28.0;
pub const SZ_HERO: f32 = 31.0;
pub const SZ_SECONDARY: f32 = 21.0;
pub const SZ_SECTION: f32 = 19.0;
pub const SZ_CARD_HEADING: f32 = 15.5;
pub const SZ_BODY: f32 = 13.5;
pub const SZ_MONO: f32 = 11.5;
pub const SZ_LABEL: f32 = 11.0;

pub fn display_text<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
    color: Color,
) -> iced::widget::Text<'a> {
    iced::widget::text(content)
        .font(FONT_DISPLAY)
        .size(SZ_DISPLAY)
        .line_height(1.1)
        .color(color)
}

pub fn hero_text<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
    color: Color,
) -> iced::widget::Text<'a> {
    iced::widget::text(content)
        .font(FONT_DISPLAY)
        .size(SZ_HERO)
        .line_height(1.05)
        .color(color)
}

pub fn section_text<'a>(
    content: impl iced::widget::text::IntoFragment<'a>,
    color: Color,
) -> iced::widget::Text<'a> {
    iced::widget::text(content)
        .font(FONT_DISPLAY)
        .size(SZ_SECTION)
        .line_height(1.15)
        .color(color)
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const BG_CANVAS: Color = rgb(0x07, 0x07, 0x08);
pub const BG_BASE: Color = rgb(0x17, 0x17, 0x18);
pub const BG_SURFACE: Color = rgb(0x24, 0x24, 0x25);
pub const BG_ELEVATED: Color = rgb(0x30, 0x30, 0x31);
pub const BG_HOVER: Color = rgb(0x3B, 0x3B, 0x3D);
pub const BORDER_SUBTLE: Color = rgb(0x41, 0x41, 0x43);

pub const TEXT_PRIMARY: Color = rgb(0xFA, 0xFA, 0xF9);
pub const TEXT_SECONDARY: Color = rgb(0xB7, 0xB7, 0xB9);
pub const TEXT_MUTED: Color = rgb(0x85, 0x85, 0x88);
pub const TEXT_ON_LIGHT: Color = rgb(0x17, 0x17, 0x18);

pub const ACCENT_RED: Color = rgb(0xED, 0x34, 0x26);
pub const ACCENT_CORAL: Color = rgb(0xF5, 0x68, 0x5B);
pub const ACCENT_AMBER: Color = rgb(0xED, 0xA2, 0x31);
pub const ACCENT_YELLOW: Color = rgb(0xF7, 0xCA, 0x65);
pub const ACCENT_BLUE: Color = rgb(0x2F, 0x32, 0xFE);
pub const ACCENT_PERIWINKLE: Color = rgb(0x77, 0x7A, 0xFF);
pub const ACCENT_SAGE: Color = rgb(0x8D, 0xA6, 0x97);
pub const ACCENT_MINT: Color = rgb(0xBB, 0xD2, 0xC5);
pub const ACCENT_TEAL: Color = rgb(0x71, 0xA8, 0xA0);

pub const RADIUS_MD: f32 = 14.0;
pub const RADIUS_XL: f32 = 24.0;
pub const RADIUS_PILL: f32 = 999.0;

pub fn card_style(bg: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn card_bordered_style(
    bg: Color,
    border_color: Color,
    width: f32,
    radius: f32,
) -> container::Style {
    container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_color,
            width,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn pill_button_style(
    bg: Color,
    fg: Color,
    hover_bg: Color,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let active_bg = match status {
            button::Status::Hovered | button::Status::Pressed => hover_bg,
            button::Status::Disabled => BG_SURFACE,
            button::Status::Active => bg,
        };
        let active_fg = match status {
            button::Status::Disabled => TEXT_MUTED,
            _ => fg,
        };
        button::Style {
            background: Some(Background::Color(active_bg)),
            text_color: active_fg,
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn nav_item_style(selected: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg) = if selected {
            (TEXT_PRIMARY, TEXT_ON_LIGHT)
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => (BG_SURFACE, TEXT_PRIMARY),
                _ => (Color::TRANSPARENT, TEXT_SECONDARY),
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn checkbox_pill_style(
    checked: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg, border_c) = if checked {
            (BG_ELEVATED, TEXT_PRIMARY, ACCENT_BLUE)
        } else {
            match status {
                button::Status::Hovered => (BG_HOVER, TEXT_PRIMARY, BORDER_SUBTLE),
                _ => (BG_SURFACE, TEXT_SECONDARY, BORDER_SUBTLE),
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: border_c,
                width: if checked { 1.5 } else { 1.0 },
                radius: RADIUS_MD.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn text_input_style() -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    |_, status| {
        let border_color = match status {
            text_input::Status::Focused => ACCENT_BLUE,
            text_input::Status::Hovered => BORDER_SUBTLE,
            _ => Color::TRANSPARENT,
        };
        text_input::Style {
            background: Background::Color(BG_SURFACE),
            border: Border {
                color: border_color,
                width: 1.5,
                radius: RADIUS_MD.into(),
            },
            icon: TEXT_MUTED,
            placeholder: TEXT_MUTED,
            value: TEXT_PRIMARY,
            selection: ACCENT_BLUE,
        }
    }
}

pub fn scrollable_style() -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style {
    |_, status| {
        let scroller_color = match status {
            scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. } => TEXT_MUTED,
            _ => BORDER_SUBTLE,
        };
        let rail = scrollable::Rail {
            background: Some(Background::Color(BG_BASE)),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Default::default()
            },
            scroller: scrollable::Scroller {
                color: scroller_color,
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Default::default()
                },
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
        }
    }
}

pub fn progress_style(fill: Color) -> impl Fn(&iced::Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(BG_SURFACE),
        bar: Background::Color(fill),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Default::default()
        },
    }
}
