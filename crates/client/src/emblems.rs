//! Avatars, frames, banners and rank emblems. All of it is vector art in code.

use crate::art;
use crate::theme;
use chess_core::PieceKind;
use macroquad::prelude::*;
use ranking::{Avatar, Banner, Frame, Identity, Rank, Tier, Tint};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::fmt::Write;

const INK: u32 = 0x0D0B1A;
const WHITE: u32 = 0xF4F2FF;
const GOLD: u32 = 0xFFC94A;
const RED: u32 = 0xFF3B57;
const ICE: u32 = 0x6FD8FF;

fn tint_rgb(tint: Tint) -> (u32, u32) {
    match tint {
        Tint::Ice => (0x123A6B, 0x6FD8FF),
        Tint::Crimson => (0x5E1030, 0xFF3B57),
        Tint::Gold => (0x4A3310, 0xFFC94A),
        Tint::Violet => (0x2E1457, 0xA45CFF),
        Tint::Emerald => (0x0F3B2A, 0x5FE3A1),
        Tint::Copper => (0x4A1F14, 0xF5A67A),
        Tint::Rose => (0x4F1440, 0xFF8AD0),
        Tint::Bone => (0x2A2545, 0xF4F2FF),
    }
}

/// The dark and the bright colour of an avatar.
pub fn tint_colors(tint: Tint) -> (Color, Color) {
    let (dark, bright) = tint_rgb(tint);
    (theme::hex(dark), theme::hex(bright))
}

fn tier_rgb(tier: Tier) -> u32 {
    match tier {
        Tier::Squire => 0x9A93B8,
        Tier::Duelist => 0xD98A5A,
        Tier::Vanguard => 0x6FD8FF,
        Tier::Warden => 0x5FE3A1,
        Tier::Champion => 0xFFC94A,
        Tier::Warlord => 0xFF3B57,
        Tier::Sovereign => 0xF4F2FF,
    }
}

/// The main colour of a tier.
pub fn tier_color(tier: Tier) -> Color {
    theme::hex(tier_rgb(tier))
}

/// A picture and the size it was made for.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Avatar(Avatar, Tint, u32),
    Frame(Frame, u32),
    Rank(Option<Rank>, u32),
    Banner(Banner, u32, u32),
}

/// Draws the pictures. Each is made when first needed and kept.
#[derive(Default)]
pub struct Emblems {
    textures: RefCell<HashMap<Key, Texture2D>>,
}

impl Emblems {
    /// The avatar with its frame. `area` is the square of the avatar; the frame
    /// lies around it and may stick out by up to an eighth of its size.
    pub fn portrait(&self, identity: &Identity, area: Rect) {
        self.avatar(identity.avatar, identity.tint, area);
        self.frame(identity.frame, area);
    }

    pub fn avatar(&self, avatar: Avatar, tint: Tint, area: Rect) {
        let size = texture_size(area.w);
        self.draw(Key::Avatar(avatar, tint, size), area, || {
            square(0.0, 100.0, size, &avatar_svg(avatar, tint))
        });
    }

    /// Only the frame, around the avatar square `area`.
    pub fn frame(&self, frame: Frame, area: Rect) {
        let out = area.w / 8.0;
        let area = Rect::new(area.x - out, area.y - out, area.w + 2.0 * out, area.h + 2.0 * out);
        let size = texture_size(area.w);
        self.draw(Key::Frame(frame, size), area, || square(-12.5, 125.0, size, &frame_svg(frame)));
    }

    /// The emblem of a rank in the square `area`; an empty shield without one.
    pub fn rank(&self, rank: Option<Rank>, area: Rect) {
        let size = texture_size(area.w);
        self.draw(Key::Rank(rank, size), area, || square(0.0, 100.0, size, &rank_svg(rank)));
    }

    /// A banner filling `area`, whatever its shape.
    pub fn banner(&self, banner: Banner, area: Rect) {
        let (w, h) = (area.w.round().max(1.0), area.h.round().max(1.0));
        self.draw(Key::Banner(banner, w as u32, h as u32), area, || {
            let scale = h / BANNER_H;
            let svg = banner_svg(banner, w / scale);
            art::render(
                Rect::new(0.0, 0.0, w, h),
                &format!(r#"<g transform="scale({scale})">{svg}</g>"#),
            )
        });
    }

    fn draw(&self, key: Key, area: Rect, make: impl FnOnce() -> Texture2D) {
        let mut textures = self.textures.borrow_mut();
        art::draw(textures.entry(key).or_insert_with(make), area, WHITE_TINT);
    }
}

const WHITE_TINT: Color = Color::new(1.0, 1.0, 1.0, 1.0);

/// Textures are made close to the size they are drawn at, because shrinking one
/// a lot looks rough. The steps keep an animated size from making very many.
fn texture_size(size: f32) -> u32 {
    let step = if size < 80.0 { 2.0 } else { 8.0 };
    ((size / step).round() * step).max(8.0) as u32
}

/// A square picture whose content spans `from` to `from + span` both ways.
fn square(from: f32, span: f32, size: u32, svg: &str) -> Texture2D {
    let size = size as f32;
    let k = size / span;
    let move_by = -from * k;
    art::render(
        Rect::new(0.0, 0.0, size, size),
        &format!(r#"<g transform="translate({move_by} {move_by}) scale({k})">{svg}</g>"#),
    )
}

fn css(rgb: u32) -> String {
    format!("#{rgb:06X}")
}

/// `a` with `t` of `b` mixed in.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |out, shift| {
        let part = |c: u32| ((c >> shift) & 0xFF) as f32;
        out | (((part(a) + (part(b) - part(a)) * t).round() as u32) << shift)
    })
}

fn path(d: &str, fill: u32) -> String {
    format!(r#"<path d="{d}" fill="{}"/>"#, css(fill))
}

/// `svg` and its mirror image around x = 50.
fn mirrored(svg: &str) -> String {
    format!(r#"{svg}<g transform="translate(100 0) scale(-1 1)">{svg}</g>"#)
}

/// `svg` with a dark line around all of it. The line also keeps the edge clean
/// when the texture is scaled, because empty pixels are black.
fn outlined(svg: &str, width: f32) -> String {
    let ink = css(INK);
    // The colours sit in fill attributes, so the lower copy only needs a stroke.
    format!(
        r#"<g stroke="{ink}" stroke-width="{}" stroke-linejoin="miter" stroke-miterlimit="3">{svg}</g>{svg}"#,
        width * 2.0
    )
}

// ---------------------------------------------------------------- avatars

/// The shapes of an emblem in a 100x100 box without a colour, and its details.
fn avatar_shapes(avatar: Avatar, dark: u32) -> (String, String) {
    let hole = css(dark);
    let piece = |kind| (art::piece_shapes(kind, &hole), String::new());
    let own = |shapes: &str, details: String| (shapes.to_owned(), details);
    match avatar {
        Avatar::Pawn => piece(PieceKind::Pawn),
        Avatar::Knight => piece(PieceKind::Knight),
        Avatar::Bishop => piece(PieceKind::Bishop),
        Avatar::Rook => piece(PieceKind::Rook),
        Avatar::Queen => piece(PieceKind::Queen),
        Avatar::King => piece(PieceKind::King),
        Avatar::Blade => own(
            r#"<g transform="rotate(42 50 50)"><path d="M50-9l9 21v49H41V12z"/><path d="M26 58l6 5h36l6-5v13H26z"/><path d="M45 73h10v14H45z"/><path d="M50 84l8 8-8 8-8-8z"/></g>"#,
            format!(
                r#"<g transform="rotate(42 50 50)" fill="{hole}"><path d="M48.6 15h2.8v39h-2.8z"/><path d="M41 61h18v2.6H41z"/></g>"#
            ),
        ),
        Avatar::Tower => own(
            r#"<path d="M25 24h12v9h6v-9h9l-4 12 9 5-7 9 15 7v19H35V51l-10-8z"/><path d="M63 13l13 3-4 21-8 5-9-6 5-9-6-5z"/><path d="M80 44l7 5-9 5z"/><path d="M70 52l5 2-3 6-5-3z"/><rect x="26" y="78" width="48" height="11"/>"#,
            format!(r#"<path d="M42 57h5v11h-5z" fill="{hole}"/>"#),
        ),
        Avatar::Bolt => own(r#"<path d="M53 7h23L62 38h19L34 95l10-38H22z"/>"#, String::new()),
        Avatar::Phoenix => {
            let wing = r#"<path d="M47 45L32 38 7 9l2 21 7 7-10-2 8 14 9 3-9 2 12 11 18-1z"/><path d="M46 62l-3 13-16 12 5-18z"/>"#;
            (
                mirrored(wing)
                    + r#"<path d="M42 48l2-18-4-6-11-6 10 0-5-10 11 6 7-2 8 5 11 9-13 2-1 20 5 10-7 14-5 25-5-25-7-14z"/>"#,
                format!(r#"<path d="M50 18.500l6 3.500-6 1.500z" fill="{hole}"/>"#),
            )
        }
        Avatar::Skull => own(
            r#"<path d="M36 10h28l17 14v25l-9 14-3 5v16l-6 5H37l-6-5V68l-3-5-9-14V24z"/>"#,
            format!(
                r#"<g fill="{hole}"><path d="M26 39l19 7-3 12-12 1z"/><path d="M74 39l-19 7 3 12 12 1z"/><path d="M50 56l5 10H45z"/><path d="M39 75h3.500v14H39zM48.200 75h3.600v14h-3.600zM57.500 75H61v14h-3.500z"/><path d="M58 10l-5 9 6 4-5 9 11-11-6-4 5-7z"/></g>"#
            ),
        ),
        Avatar::Crown => own(
            r#"<g transform="rotate(-19 50 50)"><path d="M14 27l19 18 9-15 6 11-5 9 9 6 5-10-4-9 14 8 21-18-7 41H21z"/><path d="M20 73h60v11H20z"/></g><path d="M44 10l11 8-6 13-9-6z"/><path d="M63 13l6 2-4 6z"/>"#,
            format!(
                r#"<g transform="rotate(-19 50 50)" fill="{hole}"><path d="M20 69h60v3H20z"/><path d="M50 75l4 4-4 4-4-4zM32 76l3 3-3 3-3-3zM68 76l3 3-3 3-3-3z"/></g>"#
            ),
        ),
    }
}

fn avatar_svg(avatar: Avatar, tint: Tint) -> String {
    let (dark, bright) = tint_rgb(tint);
    let ground = css(dark);
    let slab = css(mix(dark, bright, 0.16));
    let shade = css(mix(bright, dark, 0.28));
    let rim = css(if tint == Tint::Bone { 0x8E86B8 } else { WHITE });
    let deep = css(mix(dark, INK, 0.55));
    let (shapes, details) = avatar_shapes(avatar, mix(dark, INK, 0.4));
    let fill = css(bright);
    // Rim on the left, shadow on the right, and a darker right side.
    format!(
        r#"<clipPath id="lit"><path d="M53-20h80v140H45z"/></clipPath>
        <rect width="100" height="100" fill="{ground}"/>
        <path d="M66 0h34v78L78 100H30z" fill="{slab}"/>
        <g transform="translate(2.800 2.500)" fill="{deep}">{shapes}</g>
        <g transform="translate(-2.200 -1.300)" fill="{rim}">{shapes}</g>
        <g fill="{fill}">{shapes}</g>
        <g clip-path="url(#lit)"><g fill="{shade}">{shapes}</g></g>{details}"#
    )
}

// ----------------------------------------------------------------- frames

/// A square border from `outer` to `inner` units outside the avatar's edge,
/// lit from the top left.
fn border(outer: f32, inner: f32, light: u32, shade: u32) -> String {
    let (a, b) = (-outer, 100.0 + outer);
    let (c, d) = (-inner, 100.0 + inner);
    path(&format!("M{a} {a}H{b}L{d} {c}H{c}V{d}L{a} {b}z"), light)
        + &path(&format!("M{b} {b}H{a}L{c} {d}H{d}V{c}L{b} {a}z"), shade)
}

/// `svg`, drawn for the top left corner, in all four.
fn corners(svg: &str) -> String {
    (0..4).map(|i| format!(r#"<g transform="rotate({} 50 50)">{svg}</g>"#, i * 90)).collect()
}

fn diamond(x: f32, y: f32, rx: f32, ry: f32, light: u32, shade: u32) -> String {
    path(&format!("M{x} {}l{rx} {ry}-{rx} {ry}-{rx}-{ry}z", y - ry), shade)
        + &path(&format!("M{x} {}v{}l-{rx}-{ry}z", y - ry, 2.0 * ry), light)
}

fn frame_svg(frame: Frame) -> String {
    let tier = |tier: Tier| {
        let main = tier_rgb(tier);
        (mix(main, 0xFFFFFF, 0.45), main, mix(main, INK, 0.42))
    };
    let svg = match frame {
        Frame::Plain => border(1.5, -2.5, 0x6B648F, 0x4A4470),
        Frame::Squire => {
            let (light, main, shade) = tier(Tier::Squire);
            border(2.5, -2.0, main, shade)
                + &corners(
                    &(path("M-5-5h23v7H2v16h-7z", main)
                        + &path("M-5-5h23l-3 3H-2v17l-3 3z", light)),
                )
        }
        Frame::Duelist => {
            let (light, main, shade) = tier(Tier::Duelist);
            border(3.0, -2.5, main, shade)
                + &corners(
                    &(path("M-9-9L22-5l5 5-7 4H4v16l-4 7-5-5z", shade)
                        + &path("M-9-9L22-5l3 3H1z", light)
                        + &path("M-9-9L-5 22l3 3V1z", main)),
                )
        }
        Frame::Vanguard => {
            let (light, main, shade) = tier(Tier::Vanguard);
            let arrow =
                path("M50-10L66 3H56l-6-5-6 5H34z", main) + &path("M50-10v8l-6 5H34z", light);
            border(3.5, -2.5, main, shade)
                + &corners(
                    &(path("M-8-8h30l7 7-6 5H4v19l-5 6-7-7z", shade)
                        + &path("M-8-8h30l5 5H-3z", light)
                        + &path("M-8-8v30l5 5V-3z", main)),
                )
                + &arrow
                + &format!(r#"<g transform="rotate(180 50 50)">{arrow}</g>"#)
        }
        Frame::Warden => {
            let (light, main, shade) = tier(Tier::Warden);
            let mut merlons = String::new();
            for i in 0..4 {
                let x = 20.5 + 16.0 * i as f32;
                merlons += &path(&format!("M{x}-10h11V0h-11z"), main);
                merlons += &path(&format!("M{x}-10h11l-3 3H{}V0h-3z", x + 3.0), light);
            }
            merlons
                + &border(4.0, -3.0, main, shade)
                + &corners(
                    &(path("M-10-10H15V6H6v9h-16z", shade)
                        + &path("M-10-10H15l-4 4H-6v17l-4 4z", light)
                        + &path("M-5-5h8v8h-8z", main)),
                )
                + &path("M36 98h28v5l-14 9-14-9z", shade)
                + &path("M36 98h14v14l-14-9z", main)
        }
        Frame::Champion => {
            let (light, main, shade) = tier(Tier::Champion);
            let side = path("M-3 34l-8 16 8 16z", main) + &path("M-3 50h-8l8 16z", shade);
            border(4.0, -3.0, main, shade)
                + &corners(
                    &(path("M-11-11L24-5l6 5-8 5H7L5 7v15l-5 8-5-6z", shade)
                        + &path("M-11-11L24-5l4 4H0z", light)
                        + &path("M-11-11L-5 24l4 4V0z", main)),
                )
                + &mirrored(&side)
                + &path("M26-3l4-5 8 2 5-5h14l5 5 8-2 4 5-10 6H36z", shade)
                + &path("M26-3l4-5 8 2 5-5h7V3H36z", main)
                + &diamond(50.0, -3.0, 6.0, 7.5, 0xFFFFFF, light)
                + &path("M38 98h24l-12 13z", shade)
                + &path("M38 98h12v13z", main)
        }
        Frame::Warlord => {
            let (light, main, shade) = tier(Tier::Warlord);
            let horn = path("M34 3H2L-4-3l-7-9 14 5 17-1z", main)
                + &path("M34 3L20-8 3-7l-14-5 12 9z", light);
            let spikes = path("M-3 24l-9 7 9 7zM-3 43l-9 7 9 7zM-3 62l-9 7 9 7z", main)
                + &path("M-3 31h-9l9 7zM-3 50h-9l9 7zM-3 69h-9l9 7z", shade);
            let foot = path("M-4 78l-8 34 34-8-6-7H4z", shade) + &path("M-4 78l-8 34L4 96z", main);
            border(4.5, -3.5, main, shade)
                + &mirrored(&(horn + &spikes + &foot))
                + &path("M36 4L50-11 64 4l-14 5z", shade)
                + &path("M36 4L50-11V9z", light)
                + &path("M32 98h10l4 5 4-5 4 5 4-5h10l-9 8-5-3-4 9-4-9-5 3z", main)
        }
        Frame::Sovereign => {
            let gold = mix(GOLD, INK, 0.38);
            let silver = 0xA79FCB;
            let wing = path("M-2 28l-10-7 2 14-2 13 4-2-2 10 10 20z", WHITE)
                + &path("M-10 35l-2 13 4-2-2 10 10 20V44z", silver);
            let corner = path("M-12-12L26-7l5 7-8 6H9L6 9v14l-6 8-7-5z", silver)
                + &path("M-12-12L26-7l3 4H-3z", 0xFFFFFF)
                + &path("M-12-12L-7 26l4 3V-3z", WHITE)
                + &diamond(1.0, 1.0, 5.0, 5.0, 0xFFE7A8, GOLD);
            let crown = path("M29 7L23-9l11 5 5-7 6 5 5-6 5 6 6-5 5 7 11-5-6 16z", GOLD)
                + &path("M50 7v-19l5 6 6-5 5 7 11-5-6 16z", gold)
                + &path("M28 3h44v5H28z", 0xFFE7A8);
            let foot = path("M32 97h36l-6 7-7 1-5 7-5-7-7-1z", gold)
                + &path("M32 97h18v15l-5-7-7-1z", GOLD);
            border(5.0, 0.0, WHITE, silver)
                + &border(0.0, -3.5, GOLD, gold)
                + &corners(&corner)
                + &mirrored(&wing)
                + &outlined(&(crown + &diamond(50.0, 0.0, 5.0, 6.5, 0xFF8A9B, RED)), 1.2)
                + &outlined(&(foot + &diamond(50.0, 101.0, 3.5, 5.0, 0xFF8A9B, RED)), 1.2)
        }
        Frame::Thorns => {
            let (light, main, shade) = (0xD6B0FF, 0xA45CFF, 0x5A2A9C);
            // One side of the bramble; the other three are the same, turned.
            let side =
                path("M10-2L6-12l12 9zM35-3l12-8-3 9zM62-2l-2-10 12 10zM84-2l10-9-1 10z", light)
                    + &path("M22 2l5 8 4-8zM74 2l-2 7 9-7z", main)
                    + &path(
                        "M-5-5l20 3 18-4 20 5 18-5 16 4 18-3-3 7-15 1-16-3-18 5-20-5-18 4L1 1z",
                        shade,
                    )
                    + &path("M-5-5l20 3 18-4 20 5 18-5 16 4 18-3-18 5-16-3-18 5-20-5-18 4z", main);
            corners(&side)
        }
        Frame::Laurel => {
            let (light, main, shade) = (0xD9F7C8, 0x9BD98A, 0x4E8A55);
            let mut leaves = String::new();
            for i in 0..7 {
                let y = 92.0 - 14.5 * i as f32;
                let turn = -24.0 + 7.0 * i as f32;
                let _ = write!(
                    leaves,
                    r#"<g transform="translate(-1 {y}) rotate({turn})">{}{}{}{}</g>"#,
                    path("M0 0L-9-6-8-18 0-10z", main),
                    path("M0 0L-8-18 0-10z", light),
                    path("M1 0L9-7 8-17 1-10z", shade),
                    path("M1 0L8-17 1-10z", main),
                );
            }
            border(1.5, -2.5, shade, mix(shade, INK, 0.35))
                + &mirrored(&leaves)
                + &path("M50 100L30 94v15zM50 100l20-6v15z", 0xD9962B)
                + &path("M50 100L30 94l3 7zM50 100l20-6-3 7z", GOLD)
                + &diamond(50.0, 101.0, 6.0, 8.0, 0xFFE7A8, GOLD)
        }
    };
    outlined(&svg, 1.4)
}

// ------------------------------------------------------------------ ranks

fn rank_svg(rank: Option<Rank>) -> String {
    let Some(rank) = rank else {
        let shape = "M16 12h68v40L50 90 16 52z";
        let inner = "M23 19h54v30L50 80 23 49z";
        return outlined(&path(shape, 0x4A4470), 2.5)
            + &path(inner, 0x1D1935)
            + &path("M37 43h26v8H37z", 0x6B648F);
    };
    let tier = rank.tier();
    let main = tier_rgb(tier);
    let light = mix(main, 0xFFFFFF, 0.5);
    let shade = mix(main, INK, 0.4);
    let field = mix(main, INK, 0.8);
    let field_light = mix(main, INK, 0.68);
    // A shield split down the middle: lit left half, darker right half.
    let shield = |half: &str, inner: &str| {
        let edge = mirrored(&path(half, shade));
        (edge + &path(half, main), mirrored(&path(inner, field)) + &path(inner, field_light))
    };
    // A chess piece with its box scaled to `size` around (50, y).
    let piece = |kind, y: f32, size: f32| {
        let k = size / 100.0;
        let (x, y) = (50.0 - size / 2.0, y - size / 2.0);
        format!(
            r#"<g transform="translate({x} {y}) scale({k})"><g transform="translate(-4 -2)" fill="{}">{s}</g><g fill="{}">{s}</g></g>"#,
            css(shade),
            css(light),
            s = art::piece_shapes(kind, &css(field)),
        )
    };
    let (back, inside) = match tier {
        Tier::Squire => {
            let (edge, inner) = shield("M50 6H22v38l28 32z", "M50 12.500H28.500v29L50 66z");
            (edge, inner + &piece(PieceKind::Pawn, 34.0, 60.0))
        }
        Tier::Duelist => {
            let (edge, inner) = shield(
                "M50 9L38 4 18 10v34l14 20 18 14z",
                "M50 16L38 11l-13.500 4v27L36 59l14 10z",
            );
            let half = |blade: u32, hilt: u32| {
                path("M50 8l5 8v32H45V16z", blade)
                    + &path("M39 47h22v5H39z", hilt)
                    + &path("M47.500 52h5v9l-2.500 3-2.500-3z", hilt)
            };
            let turned = |angle: i32, svg: String| {
                format!(r#"<g transform="rotate({angle} 50 38)">{svg}</g>"#)
            };
            let swords = turned(-36, half(main, shade))
                + &turned(36, outlined(&half(light, main), 1.5).replace(&css(INK), &css(field)));
            (edge, inner + &swords)
        }
        Tier::Vanguard => {
            let (edge, inner) = shield(
                "M50 2L34 12 12 8l6 36 14 18 18 16z",
                "M50 10L36 19l-16-3 4 25 12 16 14 12z",
            );
            (edge, inner + &piece(PieceKind::Knight, 39.0, 62.0))
        }
        Tier::Warden => {
            let (edge, inner) =
                shield("M50 3h-7v7h-9V3H22v7h-12v36l12 18 28 14z", "M50 17H17v27l10 15 23 11z");
            (edge, inner + &piece(PieceKind::Rook, 42.0, 62.0))
        }
        Tier::Champion => {
            let (edge, inner) =
                shield("M50 1L40 9 22 5l2 8v32l10 18 16 15z", "M50 10l-9 6-10-2v29l8 15 11 11z");
            let wing = path("M26 24L2 10l3 15 5 3-6 1 5 13 6 2-5 2 8 11 12 2z", main)
                + &path("M26 40L5 25l5 3-6 1 5 13 6 2-5 2 8 11 12 2z", shade);
            (mirrored(&wing) + &edge, inner + &piece(PieceKind::Queen, 40.0, 50.0))
        }
        Tier::Warlord => {
            let (edge, inner) = shield(
                "M50 6L36 12l-16-2 3 16-6 7 7 6-3 9 9 5 3 12 8-2 9 15z",
                "M50 14l-13 5-9-1 3 30 10 13 9 8z",
            );
            let horn = path("M30 34L10 30 2 14 5 1l7 12 16 4z", light)
                + &path("M30 34L10 30 2 14l10 9 18 1z", main);
            let axe = path("M47 15h6v50l-3 4-3-4z", main)
                + &mirrored(&path("M47 25l-5-1-9-9-3 9v14l3 9 9-9 5-1z", light));
            (mirrored(&horn) + &edge, inner + &axe)
        }
        Tier::Sovereign => {
            let gold = mix(GOLD, INK, 0.38);
            let wing = path("M30 34L2 14l2 17 6 4-7 1 5 15 7 3-6 2 8 13 9 3-4 3 14 9z", WHITE)
                + &path("M30 56L4 31l6 4-7 1 5 15 7 3-6 2 8 13 9 3-4 3 14 9z", 0xA79FCB);
            let shield = mirrored(&path("M50 20H24v36l10 24 16 17z", gold))
                + &path("M50 20H24v36l10 24 16 17z", GOLD);
            let crown = path("M26 22L20 4l14 8 7-10 9 9 9-9 7 10 14-8-6 18z", GOLD)
                + &path("M50 22V11l9-9 7 10 14-8-6 18z", gold)
                + &path("M25 20h50v6H25z", WHITE);
            let inner = "M50 28H31v27l8 20 11 12z";
            (
                mirrored(&wing) + &shield + &crown,
                mirrored(&path(inner, 0x3A0A22))
                    + &path(inner, 0x5E1030)
                    + &format!(
                        r#"<g transform="translate(26 31) scale(.48)"><g transform="translate(-5 -2)" fill="{}">{s}</g><g fill="{}">{s}</g></g>"#,
                        css(RED),
                        css(WHITE),
                        s = art::piece_shapes(PieceKind::King, "#000"),
                    ),
            )
        }
    };
    let mut svg = outlined(&back, 2.2) + &inside;
    if let Some(division) = rank.division() {
        // Three places, one more filled for each step up.
        let mut pips = String::new();
        for (i, x) in [29.0, 50.0, 71.0].into_iter().enumerate() {
            pips += &if i < usize::from(4 - division) {
                diamond(x, 89.5, 9.5, 8.7, light, main)
            } else {
                diamond(x, 89.5, 6.0, 6.0, field_light, field_light)
            };
        }
        svg += &outlined(&pips, 1.8);
    }
    svg
}

// ---------------------------------------------------------------- banners

/// Banners are drawn this tall and as wide as needed, then scaled.
const BANNER_H: f32 = 148.0;

/// Numbers from 0 to 1 that are the same every time.
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    fn range(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.next()
    }
}

/// A small triangle around a point.
fn chip(dice: &mut Dice, x: f32, y: f32, size: f32, color: u32) -> String {
    let turn = dice.range(0.0, TAU);
    let mut d = String::new();
    for (i, reach) in [1.0, 0.75, 0.55].into_iter().enumerate() {
        let a = turn + i as f32 * TAU / 3.0 + dice.range(-0.5, 0.5);
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if i == 0 { "M" } else { "L" },
            x + size * reach * a.cos(),
            y + size * reach * a.sin()
        );
    }
    path(&(d + "z"), color)
}

/// Solid rays from a point, wide enough for any banner.
fn solid_rays(cx: f32, cy: f32, count: usize, share: f32, color: u32) -> String {
    let mut d = String::new();
    let step = TAU / count as f32;
    for i in 0..count {
        let a = i as f32 * step + 0.06;
        let b = a + step * share;
        let p = |a: f32| (cx + 3000.0 * a.cos(), cy + 3000.0 * a.sin());
        let ((x1, y1), (x2, y2)) = (p(a), p(b));
        let _ = write!(d, "M{cx:.1} {cy:.1}L{x1:.0} {y1:.0}L{x2:.0} {y2:.0}z");
    }
    path(&d, color)
}

/// `w` is the width in the units of `BANNER_H`. The name of the player goes over
/// the left half, so that stays dark and calm.
fn banner_svg(banner: Banner, w: f32) -> String {
    let h = BANNER_H;
    let fill = |color: u32| path(&format!("M0 0H{w:.1}V{h}H0z"), color);
    let mut dice = Dice(7);
    match banner {
        Banner::Clash => {
            let x = w * 0.64;
            let blue = format!(
                r#"<clipPath id="b"><path d="M{} 0H{w}V{h}H{}z"/></clipPath>"#,
                x + 22.0,
                x - 22.0
            );
            let mut svg = blue
                + &fill(0x5E1030)
                + &solid_rays(x, 84.0, 22, 0.3, 0x6B1D3C)
                + &art::silhouette(
                    PieceKind::King,
                    x - 210.0,
                    -18.0,
                    2.3,
                    "#3A0A22",
                    "#8C1A40",
                    "#5E1030",
                )
                + r#"<g clip-path="url(#b)">"#
                + &fill(0x123A6B)
                + &solid_rays(x, 84.0, 22, 0.3, 0x204775)
                + &art::silhouette(
                    PieceKind::Knight,
                    x + 6.0,
                    -14.0,
                    2.2,
                    "#0C2A52",
                    "#22609E",
                    "#123A6B",
                )
                + "</g>"
                + &path(&format!("M{} 0h13L{} {h}h-22z", x + 20.0, x - 18.0), WHITE);
            for i in 0..22 {
                let y = dice.range(4.0, h - 4.0);
                let off = dice.range(-1.0, 1.0);
                let cx = x + 22.0 - y * 0.29 + off * off * off * 90.0;
                let size = dice.range(3.0, 10.0);
                svg += &chip(&mut dice, cx, y, size, [WHITE, ICE, RED][i % 3]);
            }
            svg
        }
        Banner::Rays => {
            let (x, y) = (w * 0.74, 92.0);
            let mut svg = fill(0x231046) + &solid_rays(x, y, 18, 0.5, 0x32195E);
            // The burst: long and short points in turn.
            for (reach, color) in [(150.0, 0x4A2787), (92.0, 0x7A41C9)] {
                let mut d = String::new();
                for i in 0..36 {
                    let a = i as f32 * TAU / 36.0 + 0.06;
                    let r = match i % 4 {
                        0 => reach,
                        2 => reach * 0.62,
                        _ => reach * 0.34,
                    };
                    let _ = write!(
                        d,
                        "{}{:.1} {:.1}",
                        if i == 0 { "M" } else { "L" },
                        x + r * a.cos(),
                        y + r * a.sin()
                    );
                }
                svg += &path(&(d + "z"), color);
            }
            svg
        }
        Banner::Checker => {
            let size = 37.0;
            let mut svg = fill(0x161C3A);
            let columns = (w / size) as i32 + 3;
            for row in 0..4 {
                for column in -1..columns {
                    if (row + column) % 2 != 0 {
                        continue;
                    }
                    let (x, y) =
                        (column as f32 * size + 12.0 * (3 - row) as f32, row as f32 * size);
                    // Stronger towards the right, in flat steps.
                    let t = ((x / w - 0.42) * 6.0).floor().clamp(0.0, 3.0) / 3.0;
                    let color = mix(0x1E2549, 0x3A4A8C, t);
                    svg += &path(&format!("M{x:.1} {y}h{size}l-12 {size}h-{size}z"), color);
                }
            }
            for (kind, x, y, scale) in [
                (PieceKind::Queen, 6.0, 6.0, 1.75),
                (PieceKind::Rook, -150.0, 32.0, 1.45),
                (PieceKind::Bishop, -100.0, -2.0, 2.0),
            ] {
                svg +=
                    &art::silhouette(kind, w * 0.68 + x, y, scale, "#0C1026", "#7C8CC4", "#7C8CC4");
            }
            svg
        }
        Banner::Shards => {
            let x = w * 0.74;
            let mut svg = fill(0x0C2A52);
            for i in 0..26 {
                let a = i as f32 * TAU / 26.0 + dice.range(-0.08, 0.08);
                let near = dice.range(8.0, 34.0);
                let far = near + dice.range(60.0, 330.0);
                let wide = dice.range(0.05, 0.12);
                let p = |r: f32, a: f32| (x + r * a.cos(), 74.0 + r * a.sin());
                let (tip, left, right, end) = (
                    p(near, a),
                    p(near + (far - near) * 0.35, a - wide),
                    p(near + (far - near) * 0.35, a + wide),
                    p(far, a),
                );
                let color = [0x123A6B, 0x184A84, 0x22609E][i % 3];
                svg += &path(
                    &format!(
                        "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}z",
                        tip.0, tip.1, left.0, left.1, end.0, end.1, right.0, right.1
                    ),
                    color,
                );
                svg += &path(
                    &format!(
                        "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}z",
                        tip.0, tip.1, left.0, left.1, end.0, end.1
                    ),
                    mix(color, ICE, 0.22),
                );
            }
            for (size, color) in [(24.0, 0xBFEFFF), (13.0, WHITE)] {
                svg += &chip(&mut dice, x, 74.0, size, color);
            }
            for i in 0..16 {
                let cx = x + dice.range(-0.28, 0.2) * w;
                let (y, size) = (dice.range(6.0, h - 6.0), dice.range(3.0, 9.0));
                svg += &chip(&mut dice, cx, y, size, [ICE, WHITE, 0xBFEFFF][i % 3]);
            }
            svg
        }
        Banner::Embers => {
            let mut svg = fill(0x2A0716);
            // Rows of flames, the front ones lower and brighter to the right.
            for (tall, step, color) in [
                (112.0, 74.0, 0x45091F),
                (74.0, 52.0, 0x6B1230),
                (40.0, 38.0, 0xB3243A),
                (20.0, 26.0, 0xFF7A3D),
            ] {
                let mut d = format!("M0 {h}");
                let mut x = 0.0;
                while x < w + step {
                    let wide = step * dice.range(0.7, 1.25);
                    let rise = tall * (0.2 + 0.95 * (x / w)).min(1.1) * dice.range(0.6, 1.15);
                    let (low, top) = (h - rise * 0.15, h - rise);
                    let at = |t: f32| x + wide * t;
                    let _ = write!(
                        d,
                        "L{:.1} {low:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {top:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {low:.1}",
                        at(0.0), at(0.02), h - rise * 0.5, at(0.62), h - rise * 0.55, at(0.42),
                        at(0.98), h - rise * 0.75, at(1.02), h - rise * 0.4, at(1.0)
                    );
                    x += wide;
                }
                svg += &path(&format!("{d}V{h}z"), color);
            }
            for i in 0..34 {
                let across = 1.0 - dice.next() * dice.next() * 1.0;
                let (x, y, s) = (across * w, dice.range(4.0, 116.0), dice.range(1.5, 4.5));
                let color = [0xFF7A3D, GOLD, RED][i % 3];
                let color = if across < 0.5 { mix(color, 0x2A0716, 0.6) } else { color };
                svg += &path(
                    &format!(
                        "M{x:.1} {:.1}l{s:.1} {:.1}-{s:.1} {:.1}-{s:.1}-{:.1}z",
                        y - s * 1.6,
                        s * 1.6,
                        s * 1.6,
                        s * 1.6
                    ),
                    color,
                );
            }
            svg
        }
        Banner::Throne => {
            let x = w * 0.66;
            let mut svg = fill(0x1D1509);
            // Pillars with hanging cloth between them.
            let gap = 118.0;
            let first = (x + gap / 2.0) % gap - gap;
            let mut px = first;
            while px < w + gap {
                svg += &path(&format!("M{:.1} 0h34v{h}h-34z", px - 17.0), 0x2C200E);
                svg += &path(&format!("M{:.1} 0h8v{h}h-8z", px - 17.0), 0x3D2D13);
                svg += &path(
                    &format!("M{:.1} 0h50v10h-50zM{:.1} 128h50v20h-50z", px - 25.0, px - 25.0),
                    0x3D2D13,
                );
                svg += &path(&format!("M{:.1} 0h44v74l-22 16-22-16z", px + 37.0), 0x3D0B1C);
                px += gap;
            }
            svg + &path(&format!("M{:.1} {h}l14-14h216l14 14z", x - 122.0), 0x5C431A)
                + &path(&format!("M{:.1} 134l12-12h156l12 12z", x - 90.0), 0x7A5A22)
                + &format!(
                    r#"<g transform="translate({:.1} 0)"><g transform="translate(-4 -2)" fill="{}">{s}</g><g fill="{}">{s}</g>{}</g>"#,
                    x,
                    css(GOLD),
                    css(0x14060F),
                    path("M-34 32l-8-24 16 9 9-13L0 13 17 4l9 13 16-9-8 24z", GOLD)
                        + &path("M0 32V13L17 4l9 13 16-9-8 24z", 0xD9962B)
                        + &path("M-20 46L0 38l20 8v40h-40z", 0x8C1A40)
                        + &path("M-26 88h52v8h-52z", RED),
                    s = r#"<path d="M-32 122V30h64v92z"/><path d="M-48 78h12v44h-12zM36 78h12v44H36z"/>"#,
                )
        }
    }
}
