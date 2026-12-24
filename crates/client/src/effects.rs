//! Move and capture effects on the board.
//!
//! Everything random is chosen when a move starts. After that a picture
//! depends only on the age of the move, so there is no simulation to step and
//! moves can overlap freely. Sizes are in board squares, times in seconds.

use crate::art;
use crate::settings::{EffectLevel, Settings};
use crate::theme::{self, fade, hex, EffectStyle};
use crate::ui::Ui;
use chess_core::{Color as Side, Piece, PieceKind};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// How long a piece takes to reach its target. The burst starts then.
pub const MOVE_TIME: f32 = 0.16;
/// From impact until the burst is gone.
const BURST_TIME: f32 = 0.36;
/// From impact until the start of the trail has caught up with its end.
const TRAIL_TIME: f32 = 0.2;
/// From impact until the fragments and chips are gone.
const DEBRIS_TIME: f32 = 0.58;
const SHAKE_TIME: f32 = 0.15;
/// The most the board is shaken, in design units.
const SHAKE: f32 = 4.0;
/// Size of the burst and the trail of a move that captures nothing.
const QUIET_BURST: f32 = 0.62;
const QUIET_TRAIL: f32 = 0.68;
/// How fast flying debris slows down (1/s) and falls (squares/s²).
const DRAG: f32 = 3.6;
const GRAVITY: f32 = 11.0;

const INK_DARK: Color = hex(0x7A2FE0);

/// Cracks through the 100x100 box of a piece. Neighbours share their edges.
const CELLS: [&[(f32, f32)]; 5] = [
    &[(0., 0.), (52., 0.), (46., 18.), (52., 31.), (46., 44.), (34., 50.), (22., 45.), (0., 52.)],
    &[
        (0., 52.),
        (22., 45.),
        (34., 50.),
        (46., 44.),
        (47., 62.),
        (40., 74.),
        (40., 100.),
        (0., 100.),
    ],
    &[
        (52., 0.),
        (100., 0.),
        (100., 46.),
        (72., 49.),
        (60., 41.),
        (46., 44.),
        (52., 31.),
        (46., 18.),
    ],
    &[
        (46., 44.),
        (60., 41.),
        (72., 49.),
        (100., 46.),
        (100., 100.),
        (70., 100.),
        (56., 74.),
        (58., 60.),
    ],
    &[(46., 44.), (58., 60.), (56., 74.), (70., 100.), (40., 100.), (40., 74.), (47., 62.)],
];
/// The part of the 100x100 box that the pieces and their outlines fill.
const PIECE_AREA: Rect = Rect { x: 14.0, y: 6.0, w: 72.0, h: 84.0 };

/// A move to show. Positions are square centres in design coordinates.
#[derive(Clone, Copy, Debug)]
pub struct MoveEvent {
    pub from: Vec2,
    pub to: Vec2,
    /// The captured piece and the centre of its square. The caller draws the
    /// piece until `MOVE_TIME`; then its fragments take over.
    pub captured: Option<(Piece, Vec2)>,
}

/// How far along its way a moving piece is at `age` seconds, from 0 to 1. The
/// trail follows this curve, so the piece should too.
pub fn progress(age: f32) -> f32 {
    ease_out(age / MOVE_TIME)
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

fn ease_in(x: f32) -> f32 {
    x.clamp(0.0, 1.0).powi(2)
}

/// Like `ease_out`, but shoots past 1 and settles back.
fn ease_over(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.9 * x.powi(3) + 1.9 * x.powi(2)
}

fn heading(angle: f32) -> Vec2 {
    Vec2::from_angle(angle)
}

fn chance(p: f32) -> bool {
    gen_range(0.0, 1.0) < p
}

/// A piece of a captured piece, ready to draw.
struct Shape {
    texture: Texture2D,
    /// Centre relative to the centre of the square, and size.
    offset: Vec2,
    size: Vec2,
}

impl Shape {
    fn new(piece: Piece, pieces: usize, cell: &[(f32, f32)], square: f32) -> Shape {
        let skin = &theme::PIECE_SETS[pieces];
        let fill = if piece.color == Side::White { skin.light } else { skin.dark };
        let shapes = art::piece_shapes(piece.kind, "#FF3B57");
        let points: Vec<String> = cell.iter().map(|(x, y)| format!("{x},{y}")).collect();
        let points = points.join(" ");
        // Same scale as `PieceSet::draw`, so a piece cracks where it stands.
        let scale = square * 1.03 / 100.0;
        let area = cell_bounds(cell);
        let view = Rect::new(area.x * scale, area.y * scale, area.w * scale, area.h * scale);
        let texture = art::render(
            view,
            &format!(
                r##"<clipPath id="c"><polygon points="{points}"/></clipPath><clipPath id="p">{shapes}</clipPath><g transform="scale({scale})" stroke="#FF3B57" stroke-width="3.2" stroke-linejoin="round"><g clip-path="url(#c)"><g fill="#{fill:06X}">{shapes}</g><g clip-path="url(#p)"><polygon points="{points}" fill="none"/></g></g></g>"##
            ),
        );
        let offset = (area.center() - vec2(50.0, 50.0)) * scale;
        Shape { texture, offset, size: view.size() }
    }
}

/// The part of the piece box that a cell can show.
fn cell_bounds(cell: &[(f32, f32)]) -> Rect {
    let min = cell.iter().fold(Vec2::MAX, |m, &(x, y)| m.min(vec2(x, y)));
    let max = cell.iter().fold(Vec2::MIN, |m, &(x, y)| m.max(vec2(x, y)));
    let area = Rect::new(min.x, min.y, max.x - min.x, max.y - min.y);
    area.intersect(PIECE_AREA).expect("every cell covers a part of the piece")
}

/// Something thrown through the air at impact.
struct Flyer {
    start: Vec2,
    /// In squares per second.
    velocity: Vec2,
    angle: f32,
    spin: f32,
}

impl Flyer {
    fn position(&self, t: f32, square: f32) -> Vec2 {
        let thrown = self.velocity * (1.0 - (-DRAG * t).exp()) / DRAG;
        self.start + (thrown + vec2(0.0, GRAVITY * t * t / 2.0)) * square
    }

    fn rotation(&self, t: f32) -> f32 {
        // Slows down in the air like the flight itself.
        self.angle + self.spin * (1.0 - (-DRAG * t).exp()) / DRAG
    }
}

struct Chip {
    flyer: Flyer,
    size: f32,
    color: Color,
    life: f32,
}

/// A ray, shard or splash thrown out of the target square.
struct Spike {
    angle: f32,
    /// Distance of its tip from the centre.
    reach: f32,
    size: f32,
    spin: f32,
    delay: f32,
}

/// Something small left beside the path.
struct PathMark {
    /// Where on the way, from 0 to 1.
    at: f32,
    /// Distance to the side of the path.
    side: f32,
    size: f32,
    angle: f32,
}

/// A move whose effect is running.
struct Live {
    event: MoveEvent,
    age: f32,
    direction: Vec2,
    spikes: Vec<Spike>,
    marks: Vec<PathMark>,
    chips: Vec<Chip>,
    /// In the order of `CELLS`; empty when nothing was captured.
    fragments: Vec<Flyer>,
}

impl Live {
    fn new(style: EffectStyle, square: f32, event: MoveEvent) -> Live {
        let direction = (event.to - event.from).normalize_or_zero();
        let capture = event.captured.is_some();
        Live {
            event,
            age: 0.0,
            direction,
            spikes: spikes(style),
            marks: path_marks(style, event.from.distance(event.to) / square),
            chips: chips(style, event, direction, capture),
            fragments: match event.captured {
                Some((_, centre)) => CELLS.map(|cell| fragment(cell, centre, direction)).into(),
                None => Vec::new(),
            },
        }
    }

    /// Time since the piece arrived; negative before that.
    fn since_impact(&self) -> f32 {
        self.age - MOVE_TIME
    }

    fn power(&self) -> f32 {
        if self.event.captured.is_some() {
            1.0
        } else {
            QUIET_BURST
        }
    }

    fn done(&self) -> bool {
        self.since_impact() >= DEBRIS_TIME.max(BURST_TIME)
    }

    /// The visible part of the trail as fractions of the way.
    fn trail(&self) -> Option<(f32, f32)> {
        let tail = ease_in(self.since_impact() / TRAIL_TIME);
        let head = progress(self.age);
        (tail < head).then_some((tail, head))
    }
}

fn spikes(style: EffectStyle) -> Vec<Spike> {
    let turn = gen_range(0.0, TAU);
    let count = match style {
        EffectStyle::Spark => 20,
        EffectStyle::IceShatter => 9,
        EffectStyle::InkSplash => 11,
    };
    let spike = |i: usize| {
        let (jitter, reach, size) = match style {
            EffectStyle::Spark => {
                let reach = [1.9, 0.95, 1.4, 0.95][i % 4] * gen_range(0.9, 1.08);
                (0.12, reach, gen_range(0.85, 1.15))
            }
            EffectStyle::IceShatter => {
                let reach = [1.45, 1.1, 1.25][i % 3] * gen_range(0.94, 1.08);
                (0.3, reach, [1.15, 0.75, 0.95][i % 3] * gen_range(0.9, 1.1))
            }
            EffectStyle::InkSplash => {
                let reach = [1.35, 0.95, 1.15, 0.85][i % 4] * gen_range(0.92, 1.1);
                (0.45, reach, gen_range(0.6, 1.25))
            }
        };
        Spike {
            angle: turn + (i as f32 + gen_range(-jitter, jitter)) * TAU / count as f32,
            reach,
            size,
            spin: gen_range(0.5, 1.6) * if chance(0.5) { 1.0 } else { -1.0 },
            delay: gen_range(0.0, 0.035),
        }
    };
    (0..count).map(spike).collect()
}

fn path_marks(style: EffectStyle, squares: f32) -> Vec<PathMark> {
    if style == EffectStyle::Spark {
        return Vec::new();
    }
    let count = (squares * 1.7 + 1.0).clamp(2.0, 9.0) as usize;
    let mark = |i: usize| {
        let at = (i as f32 + gen_range(0.2, 0.8)) / count as f32 * 0.9;
        PathMark {
            at,
            side: gen_range(0.1, 0.3) * [1.0, -1.0][i % 2],
            // Larger towards the target.
            size: (0.45 + 0.55 * at) * gen_range(0.8, 1.2),
            angle: gen_range(-0.5, 0.5),
        }
    };
    (0..count).map(mark).collect()
}

fn chips(style: EffectStyle, event: MoveEvent, direction: Vec2, capture: bool) -> Vec<Chip> {
    let count = if capture { 24 } else { 7 };
    let start = event.captured.map_or(event.to, |(_, centre)| centre);
    let turn = gen_range(0.0, TAU);
    let chip = |i: usize| {
        let out = heading(turn + (i as f32 + gen_range(-0.4, 0.4)) * TAU / count as f32);
        let speed = if capture { gen_range(3.0, 7.5) } else { gen_range(2.5, 4.2) };
        let push = if capture { gen_range(0.5, 3.0) } else { 0.0 };
        Chip {
            flyer: Flyer {
                start: start + out * 20.0,
                velocity: out * speed + direction * push - vec2(0.0, 1.4),
                angle: gen_range(0.0, TAU),
                spin: gen_range(-16.0, 16.0),
            },
            size: if capture { gen_range(0.04, 0.095) } else { gen_range(0.045, 0.075) },
            color: match i % 4 {
                0 | 2 => theme::TEXT,
                3 if capture => theme::RED,
                _ => style.color(),
            },
            life: DEBRIS_TIME * if capture { gen_range(0.65, 1.0) } else { gen_range(0.5, 0.75) },
        }
    };
    (0..count).map(chip).collect()
}

fn fragment(cell: &[(f32, f32)], centre: Vec2, direction: Vec2) -> Flyer {
    let out = (cell_bounds(cell).center() - vec2(50.0, 46.0)).normalize_or_zero();
    let out = heading(out.to_angle() + gen_range(-0.35, 0.35));
    let velocity = out * gen_range(3.6, 5.2) + direction * gen_range(1.6, 3.4) - vec2(0.0, 1.6);
    // Turn the way they fly, as if they rolled off the blow.
    let spin = gen_range(3.0, 8.0) * if velocity.x < 0.0 { -1.0 } else { 1.0 };
    Flyer { start: centre, velocity, angle: 0.0, spin }
}

pub struct Effects {
    style: EffectStyle,
    level: EffectLevel,
    shake: bool,
    square: f32,
    /// By colour, kind and cell.
    shapes: Vec<Shape>,
    live: Vec<Live>,
}

impl Effects {
    /// `square` is the size of a board square and `pieces` an index into
    /// `theme::PIECE_SETS`.
    pub fn new(style: EffectStyle, settings: &Settings, square: f32, pieces: usize) -> Effects {
        let mut shapes = Vec::with_capacity(2 * PieceKind::ALL.len() * CELLS.len());
        for color in [Side::White, Side::Black] {
            for kind in PieceKind::ALL {
                let piece = Piece { color, kind };
                shapes.extend(CELLS.iter().map(|cell| Shape::new(piece, pieces, cell, square)));
            }
        }
        Effects {
            style,
            level: settings.effects,
            shake: settings.screen_shake,
            square,
            shapes,
            live: Vec::new(),
        }
    }

    /// Starts the effect of a move. Call it when the piece starts to move.
    pub fn play(&mut self, event: MoveEvent) {
        self.live.push(Live::new(self.style, self.square, event));
    }

    pub fn update(&mut self, dt: f32) {
        for live in &mut self.live {
            live.age += dt;
        }
        self.live.retain(|live| !live.done());
    }

    /// Stops all effects at once.
    pub fn clear(&mut self) {
        self.live.clear();
    }

    /// Draws what belongs under the pieces.
    pub fn draw_below(&self, ui: &Ui) {
        for live in &self.live {
            match self.level {
                EffectLevel::Full => {}
                EffectLevel::Reduced => {
                    self.draw_band(ui, live, 0.03, 0.22, fade(self.style.color(), 0.7));
                    continue;
                }
                EffectLevel::Off => continue,
            }
            match self.style {
                EffectStyle::Spark => self.draw_spark(ui, live),
                EffectStyle::IceShatter => self.draw_ice(ui, live),
                EffectStyle::InkSplash => self.draw_ink(ui, live),
            }
        }
    }

    /// Draws what belongs over the pieces.
    pub fn draw_above(&self, _ui: &Ui) {
        if self.level != EffectLevel::Full {
            return;
        }
        for live in &self.live {
            let t = live.since_impact();
            if t < 0.0 {
                continue;
            }
            if let Some((piece, _)) = live.event.captured {
                self.draw_fragments(piece, &live.fragments, t);
            }
            for chip in &live.chips {
                self.draw_chip(chip, t);
            }
        }
    }

    /// How far the board is shaken right now.
    pub fn shake(&self) -> Vec2 {
        if !self.shake {
            return Vec2::ZERO;
        }
        let shake = |live: &Live| {
            let x = live.since_impact() / SHAKE_TIME;
            if live.event.captured.is_none() || !(0.0..1.0).contains(&x) {
                return Vec2::ZERO;
            }
            // The blow pushes the board along the move, then it rings out.
            let swing = live.direction * (x * 3.0 * PI).cos();
            let sway = live.direction.perp() * (x * 4.0 * PI).sin() * 0.5;
            (swing + sway) * SHAKE * (1.0 - x).powi(2)
        };
        self.live.iter().map(shake).sum::<Vec2>().clamp_length_max(SHAKE)
    }

    /// Fills a band along the path that widens from `narrow` to `wide`.
    fn draw_band(&self, ui: &Ui, live: &Live, narrow: f32, wide: f32, color: Color) {
        let Some((tail, head)) = live.trail() else { return };
        let width = if live.event.captured.is_some() { 1.0 } else { QUIET_TRAIL } * self.square;
        let MoveEvent { from, to, .. } = live.event;
        let (a, b) = (from.lerp(to, tail), from.lerp(to, head));
        let side = live.direction.perp() * width;
        // A narrow front leaves the piece in front of the band free.
        let front = b + live.direction * wide * width * 0.5;
        let points = [
            a - side * narrow,
            b - side * wide,
            front - side * wide * 0.4,
            front + side * wide * 0.4,
            b + side * wide,
            a + side * narrow,
        ];
        ui.polygon(&points, color);
    }

    fn draw_spark(&self, ui: &Ui, live: &Live) {
        let gold = self.style.color();
        self.draw_band(ui, live, 0.05, 0.38, fade(gold, 0.8));
        self.draw_band(ui, live, 0.012, 0.14, theme::TEXT);
        self.draw_rays(ui, live, 1.0, BURST_TIME, gold);
        self.draw_rays(ui, live, 0.62, BURST_TIME * 0.55, theme::TEXT);
    }

    /// Pointed rays that shoot out and then leave the centre behind.
    fn draw_rays(&self, ui: &Ui, live: &Live, length: f32, time: f32, color: Color) {
        let size = live.power() * self.square;
        for ray in &live.spikes {
            let t = live.since_impact() - ray.delay;
            let time = time - ray.delay;
            if t <= 0.0 || t >= time {
                continue;
            }
            let gone = ease_in((t / time - 0.3) / 0.7);
            let tip = ray.reach * length * (0.35 + 0.65 * ease_out(t / 0.11)) * size;
            let base = f32::lerp(0.4 * size, tip, gone);
            let out = heading(ray.angle);
            let side = out.perp()
                * 0.062
                * ray.size
                * (1.0 - gone * 0.8)
                * live.power().sqrt()
                * self.square;
            let centre = live.event.to;
            // Closed at the back too, so that a flying ray stays pointed.
            let back = centre + out * f32::max(base - 0.3 * size, 0.0);
            let base = centre + out * base;
            ui.polygon(&[back, base - side, centre + out * tip, base + side], color);
        }
    }

    fn draw_ice(&self, ui: &Ui, live: &Live) {
        let ice = self.style.color();
        self.draw_band(ui, live, 0.02, 0.2, fade(ice, 0.55));
        self.draw_band(ui, live, 0.004, 0.06, theme::TEXT);
        for (mark, place, grown) in self.marks(live) {
            let angle = live.direction.to_angle() + mark.angle + 0.6 * mark.side.signum();
            self.draw_shard(ui, place, angle, 0.24 * mark.size * grown);
        }
        let size = live.power();
        for shard in &live.spikes {
            let t = live.since_impact() - shard.delay;
            let time = BURST_TIME - shard.delay;
            if t <= 0.0 || t >= time {
                continue;
            }
            let gone = ease_in((t / time - 0.45) / 0.55);
            let flown = 0.25 + 0.75 * ease_out(t / 0.2) + 0.12 * gone;
            let place =
                live.event.to + heading(shard.angle) * shard.reach * flown * size * self.square;
            let angle = shard.angle + shard.spin * (t / BURST_TIME);
            // Full size at once: ice breaks, it does not grow.
            let length = 0.4 * shard.size * size.sqrt() * (0.5 + 0.5 * ease_out(t / 0.06));
            self.draw_shard(ui, place, angle, length * (1.0 - gone));
        }
    }

    /// A diamond of two flat facets, `half` squares from its centre to its tip.
    fn draw_shard(&self, ui: &Ui, centre: Vec2, angle: f32, half: f32) {
        let along = heading(angle) * half * self.square;
        let across = along.perp() * 0.42;
        let (tip, end) = (centre + along, centre - along);
        ui.polygon(&[tip, centre + across, end, centre - across], self.style.color());
        ui.polygon(&[tip, centre + across, end, centre + across * 0.1], theme::ICE);
        ui.polygon(&[tip, centre - across, centre - across * 0.35], theme::TEXT);
    }

    fn draw_ink(&self, ui: &Ui, live: &Live) {
        let ink = self.style.color();
        self.draw_band(ui, live, 0.03, 0.24, ink);
        for (mark, place, grown) in self.marks(live) {
            self.draw_drop(place, 0.17 * mark.size * grown, ink);
        }
        let t = live.since_impact();
        if t <= 0.0 || t >= BURST_TIME {
            return;
        }
        let gone = ease_in((t / BURST_TIME - 0.5) / 0.5);
        let size = live.power() * (1.0 - gone);
        let spread = ease_over(t / 0.13);
        self.draw_blot(live, 0.72 * size * spread, ink);
        self.draw_blot(live, 0.5 * size * spread, INK_DARK);
        for drop in &live.spikes {
            let flown = ease_out((t - drop.delay) / 0.17);
            let place = live.event.to
                + heading(drop.angle) * drop.reach * live.power() * flown * self.square;
            self.draw_drop(place, 0.17 * drop.size * size * flown, ink);
        }
    }

    /// A round blot with an arm towards every drop.
    fn draw_blot(&self, live: &Live, radius: f32, color: Color) {
        const STEPS: usize = 96;
        let edge = |i: usize| {
            let angle = i as f32 * TAU / STEPS as f32;
            let arms: f32 = live
                .spikes
                .iter()
                .map(|s| {
                    let off = (angle - s.angle + PI).rem_euclid(TAU) - PI;
                    (s.reach - 0.7) * (-(off / (0.1 * s.size + 0.05)).powi(4)).exp()
                })
                .sum();
            live.event.to + heading(angle) * radius * (0.92 + arms) * self.square
        };
        for i in 0..STEPS {
            draw_triangle(live.event.to, edge(i), edge(i + 1), color);
        }
    }

    fn draw_drop(&self, centre: Vec2, radius: f32, color: Color) {
        if radius > 0.0 {
            draw_poly(centre.x, centre.y, 24, radius * self.square, 0.0, color);
        }
    }

    /// The marks beside the path that show now, with their place and how much
    /// of their size they have.
    fn marks<'a>(&self, live: &'a Live) -> impl Iterator<Item = (&'a PathMark, Vec2, f32)> {
        let square = self.square;
        let MoveEvent { from, to, .. } = live.event;
        live.marks.iter().filter_map(move |mark| {
            if progress(live.age) < mark.at {
                return None;
            }
            // `progress` solved for the time.
            let passed = MOVE_TIME * (1.0 - (1.0 - mark.at).cbrt());
            let t = live.age - passed;
            let gone = ease_in((t - 0.12) / 0.26);
            let side = mark.side * (0.4 + 0.6 * ease_out(t / 0.15));
            let place = from.lerp(to, mark.at) + live.direction.perp() * side * square;
            (gone < 1.0).then(|| (mark, place, ease_out(t / 0.07) * (1.0 - gone)))
        })
    }

    fn draw_fragments(&self, piece: Piece, fragments: &[Flyer], t: f32) {
        let side = if piece.color == Side::White { 0 } else { 1 };
        let first = (side * PieceKind::ALL.len() + piece.kind.index()) * CELLS.len();
        let alpha = 1.0 - ease_in((t / DEBRIS_TIME - 0.45) / 0.55);
        // They jump towards the player.
        let grown = 1.0 + 0.25 * ease_out(t / 0.12);
        for (shape, flyer) in self.shapes[first..].iter().zip(fragments) {
            let size = shape.size * grown;
            let corner = flyer.position(t, self.square) + shape.offset - size / 2.0;
            let params = DrawTextureParams {
                dest_size: Some(size),
                rotation: flyer.rotation(t),
                ..Default::default()
            };
            draw_texture_ex(&shape.texture, corner.x, corner.y, fade(WHITE, alpha), params);
        }
    }

    fn draw_chip(&self, chip: &Chip, t: f32) {
        let size = chip.size * self.square * (1.0 - ease_in(t / chip.life));
        if size <= 0.0 {
            return;
        }
        let centre = chip.flyer.position(t, self.square);
        let angle = chip.flyer.rotation(t);
        // A long tip and a short back.
        let corner = |turn: f32, length: f32| centre + heading(angle + turn) * length * size;
        draw_triangle(corner(0.0, 2.0), corner(2.2, 0.8), corner(3.9, 0.9), chip.color);
    }
}
