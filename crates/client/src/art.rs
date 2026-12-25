//! Pictures. Everything is vector art, turned into textures when the client
//! starts, so shapes and colours stay editable in code.

use crate::emblems::Emblems;
use crate::theme::{self, Skin};
use chess_core::{Color as Side, Piece, PieceKind};
use macroquad::prelude::*;
use resvg::{tiny_skia, usvg};
use std::fmt::Write;

/// Textures are drawn this much larger than the design, to stay sharp when
/// the window is scaled up.
const DETAIL: f32 = 2.0;

/// The shapes of a piece in a 100x100 box, without colours. `eye` is the
/// colour of the knight's eye and the bishop's cut.
pub fn piece_shapes(kind: PieceKind, eye: &str) -> String {
    let shapes = match kind {
        PieceKind::Pawn => r#"<circle cx="50" cy="35" r="14"/><path d="M42 48h16l7 28H35z"/>"#.into(),
        PieceKind::Knight => format!(
            r#"<path d="M34 76c0-17 14-20 15-31l-14 8-10-9 14-21 3-10 9 8c20 4 25 27 19 55z"/><circle cx="46" cy="32" r="3" fill="{eye}" stroke="none"/>"#
        ),
        PieceKind::Bishop => format!(
            r#"<path d="M50 13c17 15 19 31 9 43l6 20H35l6-20c-10-12-8-28 9-43z"/><path d="M52 40l9-13" stroke="{eye}" stroke-width="4" fill="none"/>"#
        ),
        PieceKind::Rook => {
            r#"<path d="M29 20h11v9h5v-9h10v9h5v-9h11v20l-7 7v29H36V47l-7-7z"/>"#.into()
        }
        PieceKind::Queen => r#"<path d="M22 28l15 18 13-28 13 28 15-18-11 48H33z"/><circle cx="22" cy="25" r="5"/><circle cx="50" cy="16" r="5"/><circle cx="78" cy="25" r="5"/>"#.into(),
        PieceKind::King => r#"<path d="M46 9h8v8h8v8h-8v8c10 0 18 5 18 14 0 10-6 16-8 29H36c-2-13-8-19-8-29 0-9 8-14 18-14v-8h-8v-8h8z"/>"#.into(),
    };
    shapes + r#"<rect x="26" y="76" width="48" height="11" rx="2"/>"#
}

/// A big silhouette with a coloured rim on its left, as SVG.
pub fn silhouette(
    kind: PieceKind,
    x: f32,
    y: f32,
    scale: f32,
    fill: &str,
    rim: &str,
    eye: &str,
) -> String {
    let shapes = piece_shapes(kind, eye);
    format!(
        r#"<g transform="translate({x} {y}) scale({scale})"><g fill="{rim}" transform="translate(-1.8 -1)">{shapes}</g><g fill="{fill}">{shapes}</g></g>"#
    )
}

/// `count` faint rays spreading from a point, as SVG.
pub fn rays(cx: f32, cy: f32, length: f32, count: usize, width: f32) -> String {
    let mut out = String::new();
    for i in 0..count {
        let a = i as f32 * std::f32::consts::TAU / count as f32;
        let p = |a: f32| (cx + length * a.cos(), cy + length * a.sin());
        let ((x1, y1), (x2, y2)) = (p(a), p(a + width));
        let _ = write!(
            out,
            r##"<path d="M{cx} {cy}L{x1:.1} {y1:.1}L{x2:.1} {y2:.1}z" fill="#F4F2FF" fill-opacity=".07"/>"##
        );
    }
    out
}

/// Small triangles strewn around the line from `from` to `to`, as SVG. The
/// same `seed` always gives the same picture.
pub fn chips(seed: u64, count: usize, from: Vec2, to: Vec2, spread: f32) -> String {
    let rng = macroquad::rand::RandGenerator::new();
    rng.srand(seed);
    let mut out = String::new();
    for _ in 0..count {
        // Near enough to a normal distribution, so most stay near the line.
        let away: f32 = (0..4).map(|_| rng.gen_range(-0.5, 0.5)).sum::<f32>() * spread;
        let center = from.lerp(to, rng.gen_range(0.0, 1.0)) + vec2(away, 0.0);
        let (angle, radius) = (rng.gen_range(0.0, std::f32::consts::TAU), rng.gen_range(4.0, 17.0));
        let corner = |turn: f32, k: f32| center + Vec2::from_angle(angle + turn) * radius * k;
        let [a, b, c] = [corner(0.0, 1.5), corner(2.2, 0.6), corner(3.9, 0.8)];
        let fill = ["#F4F2FF", "#F4F2FF", "#6FD8FF", "#FF3B57"][rng.gen_range(0, 4)];
        let _ = write!(
            out,
            r#"<path d="M{:.0} {:.0}L{:.0} {:.0}L{:.0} {:.0}z" fill="{fill}"/>"#,
            a.x, a.y, b.x, b.y, c.x, c.y
        );
    }
    out
}

/// The dashed outline of a king who has not arrived yet, as SVG.
pub fn missing_king(x: f32, y: f32, scale: f32, fill: &str, rim: &str) -> String {
    let shapes = piece_shapes(PieceKind::King, fill);
    format!(
        r#"<g transform="translate({x} {y}) scale({scale})" fill="{fill}"><g stroke="{rim}" stroke-width="2.2" stroke-dasharray="4.5 2.6">{shapes}</g>{shapes}</g>"#
    )
}

/// Turns SVG content into a texture. `view` is the viewBox; the texture covers
/// `view.w` x `view.h` design units.
pub fn render(view: Rect, content: &str) -> Texture2D {
    render_scaled(view, content, DETAIL)
}

fn render_scaled(view: Rect, content: &str, scale: f32) -> Texture2D {
    let (w, h) = ((view.w * scale).round().max(1.0), (view.h * scale).round().max(1.0));
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{} {} {} {}" preserveAspectRatio="none">{content}</svg>"#,
        view.x, view.y, view.w, view.h
    );
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .expect("the client's own SVG is valid");
    let mut pixmap = tiny_skia::Pixmap::new(w as u32, h as u32).expect("texture size is not zero");
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let texture = Texture2D::from_rgba8(w as u16, h as u16, &pixmap.take_demultiplied());
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Draws a whole texture into `area`.
pub fn draw(texture: &Texture2D, area: Rect, tint: Color) {
    draw_texture_ex(
        texture,
        area.x,
        area.y,
        tint,
        DrawTextureParams { dest_size: Some(area.size()), ..Default::default() },
    );
}

fn css(rgb: u32) -> String {
    format!("#{rgb:06X}")
}

/// The pieces of one colour set, each in its 100x100 box.
pub struct PieceSet {
    textures: [[Texture2D; 6]; 2],
}

impl PieceSet {
    pub fn new(skin: &Skin) -> PieceSet {
        let make = |side: usize, kind: PieceKind| {
            let fill = css([skin.light, skin.dark][side]);
            let line = css(theme::PIECE_OUTLINE[side]);
            render_scaled(
                Rect::new(0.0, 0.0, 100.0, 100.0),
                &format!(
                    r#"<g fill="{fill}" stroke="{line}" stroke-width="2.6" stroke-linejoin="round">{}</g>"#,
                    piece_shapes(kind, &line)
                ),
                // Board squares are 78 units, so this is over twice their size.
                1.92,
            )
        };
        PieceSet { textures: [0, 1].map(|side| PieceKind::ALL.map(|kind| make(side, kind))) }
    }

    pub fn texture(&self, piece: Piece) -> &Texture2D {
        let side = if piece.color == Side::White { 0 } else { 1 };
        &self.textures[side][piece.kind.index()]
    }

    /// Draws a piece for a board square of `size` with its top left at `x`, `y`.
    pub fn draw(&self, piece: Piece, x: f32, y: f32, size: f32, alpha: f32) {
        let box_size = size * 1.03;
        let area = Rect::new(x - size * 0.015, y - size * 0.015, box_size, box_size);
        draw(self.texture(piece), area, Color::new(1.0, 1.0, 1.0, alpha));
    }
}

/// Pictures shared by several screens.
pub struct Art {
    /// One entry for each of `theme::PIECE_SETS` once the Loading screen is
    /// done, empty before that.
    pub piece_sets: Vec<PieceSet>,
    /// White silhouettes cropped like the design's icons, for tinting.
    icons: [Texture2D; 6],
    pub emblems: Emblems,
}

impl Art {
    /// Makes only the icons, which are quick and which the window bar needs from
    /// the first frame on. `add_piece_set` makes the rest.
    pub fn new() -> Art {
        let icon = |kind: PieceKind| {
            // Cut the eye out instead of painting it, so any background works.
            let shapes = piece_shapes(kind, "#000");
            render_scaled(
                Rect::new(14.0, 6.0, 72.0, 84.0),
                &format!(
                    r##"<mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="100" height="100"><g fill="#fff">{shapes}</g></mask><rect width="100" height="100" fill="#fff" mask="url(#m)"/>"##
                ),
                1.5,
            )
        };
        Art { piece_sets: Vec::new(), icons: PieceKind::ALL.map(icon), emblems: Emblems::default() }
    }

    /// Makes the next missing piece set. Returns false when there is none.
    pub fn add_piece_set(&mut self) -> bool {
        let Some(skin) = theme::PIECE_SETS.get(self.piece_sets.len()) else { return false };
        self.piece_sets.push(PieceSet::new(skin));
        true
    }

    /// Draws a one-colour piece icon that fits a `size` square at `x`, `y`.
    pub fn icon(&self, kind: PieceKind, x: f32, y: f32, size: f32, tint: Color) {
        let w = size * 72.0 / 84.0;
        let area = Rect::new(x + (size - w) / 2.0, y, w, size);
        draw(&self.icons[kind.index()], area, tint);
    }
}
