//! Avatars, frames, banners and rank emblems. All of it is vector art in code.

use crate::theme;
use macroquad::prelude::*;
use ranking::{Avatar, Banner, Frame, Identity, Rank, Tier, Tint};

/// The dark and the bright colour of an avatar.
pub fn tint_colors(tint: Tint) -> (Color, Color) {
    let (dark, bright) = match tint {
        Tint::Ice => (0x123A6B, 0x6FD8FF),
        Tint::Crimson => (0x5E1030, 0xFF3B57),
        Tint::Gold => (0x4A3310, 0xFFC94A),
        Tint::Violet => (0x2E1457, 0xA45CFF),
        Tint::Emerald => (0x0F3B2A, 0x5FE3A1),
        Tint::Copper => (0x4A1F14, 0xF5A67A),
        Tint::Rose => (0x4F1440, 0xFF8AD0),
        Tint::Bone => (0x2A2545, 0xF4F2FF),
    };
    (theme::hex(dark), theme::hex(bright))
}

/// The main colour of a tier.
pub fn tier_color(tier: Tier) -> Color {
    theme::hex(match tier {
        Tier::Squire => 0x9A93B8,
        Tier::Duelist => 0xD98A5A,
        Tier::Vanguard => 0x6FD8FF,
        Tier::Warden => 0x5FE3A1,
        Tier::Champion => 0xFFC94A,
        Tier::Warlord => 0xFF3B57,
        Tier::Sovereign => 0xF4F2FF,
    })
}

/// Draws the pictures. Each is made when first needed and kept.
#[derive(Default)]
pub struct Emblems {}

impl Emblems {
    /// The avatar with its frame. `area` is the square of the avatar; the frame
    /// lies around it and may stick out by up to an eighth of its size.
    pub fn portrait(&self, identity: &Identity, area: Rect) {
        self.avatar(identity.avatar, identity.tint, area);
        self.frame(identity.frame, area);
    }

    pub fn avatar(&self, _avatar: Avatar, tint: Tint, area: Rect) {
        let (dark, bright) = tint_colors(tint);
        draw_rectangle(area.x, area.y, area.w, area.h, dark);
        draw_circle(area.center().x, area.center().y, area.w * 0.25, bright);
    }

    /// Only the frame, around the avatar square `area`.
    pub fn frame(&self, _frame: Frame, area: Rect) {
        draw_rectangle_lines(area.x, area.y, area.w, area.h, 4.0, theme::BUTTON_BORDER);
    }

    /// The emblem of a rank in the square `area`; an empty shield without one.
    pub fn rank(&self, rank: Option<Rank>, area: Rect) {
        let color = rank.map_or(theme::BUTTON_BORDER, |r| tier_color(r.tier()));
        draw_poly(area.center().x, area.center().y, 6, area.w / 2.0, 0.0, color);
    }

    /// A banner filling `area`, whatever its shape.
    pub fn banner(&self, _banner: Banner, area: Rect) {
        draw_rectangle(area.x, area.y, area.w, area.h, theme::BLUE_SIDE);
    }
}
