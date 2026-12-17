//! Michi Carbonfox, dark, as the Michi Linux document defines it (section 4.2).

use iced::theme::Palette;
use iced::{Color, Font, Theme};

pub const BACKGROUND: Color = Color::from_rgb8(0x16, 0x16, 0x16);
pub const SURFACE: Color = Color::from_rgb8(0x28, 0x28, 0x28);
pub const ELEVATED: Color = Color::from_rgb8(0x48, 0x48, 0x48);
pub const TEXT: Color = Color::from_rgb8(0xF2, 0xF4, 0xF8);
pub const TEXT_SECONDARY: Color = Color::from_rgb8(0xDF, 0xDF, 0xE0);
/// Secondary text at 60 %, for labels next to the content they name.
pub const LABEL: Color = Color::from_rgba8(0xDF, 0xDF, 0xE0, 0.6);
pub const ORANGE: Color = Color::from_rgb8(0xFF, 0x9F, 0x43);
pub const ERROR: Color = Color::from_rgb8(0xF8, 0x71, 0x71);
pub const SUCCESS: Color = Color::from_rgb8(0x25, 0xBE, 0x6A);
pub const WARNING: Color = Color::from_rgb8(0xE5, 0xC0, 0x7B);

pub fn theme() -> Theme {
    Theme::custom(
        "Michi Carbonfox",
        Palette {
            background: BACKGROUND,
            text: TEXT,
            primary: ORANGE,
            success: SUCCESS,
            warning: WARNING,
            danger: ERROR,
        },
    )
}

/// Ubuntu for the interface. If it is not installed, the renderer falls back to another font.
pub const UI_FONT: Font = Font::with_name("Ubuntu");

/// Fira Code for technical data: sizes, dimensions, dates.
pub const DATA_FONT: Font = Font::with_name("Fira Code");
