//! Colours and looks from the "dark arena" design. Change them only here.

use macroquad::color::Color;

pub const fn hex(rgb: u32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        1.0,
    )
}

/// `color` with its opacity multiplied by `a`.
pub fn fade(color: Color, a: f32) -> Color {
    Color { a: color.a * a.clamp(0.0, 1.0), ..color }
}

pub const BACKGROUND: Color = hex(0x0D0B1A);
pub const WINDOW_BAR: Color = hex(0x080612);
pub const SIDEBAR: Color = hex(0x110E20);
pub const PANEL: Color = hex(0x17142B);
pub const PANEL_BORDER: Color = hex(0x3A3558);
pub const BUTTON_BORDER: Color = hex(0x4A4470);
pub const LINE: Color = hex(0x2A2545);
pub const OPTION: Color = hex(0x1D1935);
pub const TEXT: Color = hex(0xF4F2FF);
pub const MUTED: Color = hex(0xC9C4E0);
pub const FAINT: Color = hex(0xB4AECF);
/// Buttons that do nothing right now.
pub const DISABLED: Color = hex(0x5B5480);
pub const RED: Color = hex(0xFF3B57);
pub const ON_RED: Color = hex(0x1A0209);
pub const RED_SIDE: Color = hex(0x5E1030);
pub const ICE: Color = hex(0x6FD8FF);
pub const SELECTED: Color = hex(0x16325A);
pub const BLUE_SIDE: Color = hex(0x123A6B);
pub const BLUE_DARK: Color = hex(0x0C2A52);
/// Friends who are online.
pub const GREEN: Color = hex(0x8EE6A8);
/// Friends who are away.
pub const AWAY: Color = hex(0x9A94B8);
pub const GOLD: Color = hex(0xFFC94A);
pub const GOLD_SHADE: Color = hex(0xD9962B);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectStyle {
    Spark,
    IceShatter,
    InkSplash,
}

impl EffectStyle {
    pub const ALL: [EffectStyle; 3] =
        [EffectStyle::Spark, EffectStyle::IceShatter, EffectStyle::InkSplash];

    pub const fn name(self) -> &'static str {
        match self {
            EffectStyle::Spark => "Spark",
            EffectStyle::IceShatter => "Ice Shatter",
            EffectStyle::InkSplash => "Ink Splash",
        }
    }

    /// Main colour, also used for the last-move squares.
    pub const fn color(self) -> Color {
        match self {
            EffectStyle::Spark => GOLD,
            EffectStyle::IceShatter => hex(0xBFEFFF),
            EffectStyle::InkSplash => hex(0xA45CFF),
        }
    }
}

/// A piece set or board: a name and its light and dark colour as 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub name: &'static str,
    pub light: u32,
    pub dark: u32,
}

pub const PIECE_SETS: [Skin; 3] = [
    Skin { name: "Classic", light: 0xF4F2FF, dark: 0x14060F },
    Skin { name: "Copper", light: 0xF5A67A, dark: 0x4A1F14 },
    Skin { name: "Jade", light: 0xB9EBB0, dark: 0x0F3B2A },
];
pub const BOARDS: [Skin; 3] = [
    Skin { name: "Midnight", light: 0x7C8CC4, dark: 0x2B3768 },
    Skin { name: "Walnut", light: 0xD0A878, dark: 0x7A4B2C },
    Skin { name: "Crimson", light: 0xD98A9A, dark: 0x6B1A34 },
];
/// Outline of light and dark pieces, as 0xRRGGBB.
pub const PIECE_OUTLINE: [u32; 2] = [0x10132B, 0xD9DDF5];

/// The looks the player has equipped. Indexes into the lists above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub effect: EffectStyle,
    pub pieces: usize,
    pub board: usize,
}

impl Default for Loadout {
    fn default() -> Self {
        Loadout { effect: EffectStyle::Spark, pieces: 0, board: 0 }
    }
}
