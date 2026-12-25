use super::online::wrap;
use super::profile::{fit, thousands};
use super::{presence_text, Screen};
use crate::art::{self, Art};
use crate::nav;
use crate::net::{Net, Status};
use crate::notices::offline_text;
use crate::player::Player;
use crate::theme::{self, fade, hex};
use crate::ui::{Align, Ui, Weight, BOTTOM, WIDTH};
use chess_core::PieceKind;
use macroquad::prelude::*;
use protocol::Presence;
use ranking::PLACEMENT_MATCHES;
use std::f32::consts::TAU;

/// Top of the big picture, right under the navigation bar.
pub(super) const HERO_TOP: f32 = 108.0;
const HERO_BOTTOM: f32 = 558.0;
const SIDEBAR_X: f32 = 1040.0;

/// Triangles thrown up by the clash: x, y of the three corners inside the
/// picture, then the colour (0 white, 1 ice, 2 red).
#[rustfmt::skip]
const CHIPS: [i16; 46 * 7] = [
    659, 146, 646, 144, 648, 137, 2, 600, 329, 585, 334, 582, 325, 0, 565, 139, 553, 134, 556,
    128, 0, 472, 561, 479, 566, 476, 569, 1, 526, 459, 536, 484, 522, 489, 1, 665, 34, 683, 53,
    672, 63, 0, 604, 85, 588, 118, 570, 108, 1, 639, -8, 648, 6, 640, 11, 1, 422, 517, 442,
    501, 451, 512, 0, 603, 128, 602, 144, 593, 143, 0, 580, 31, 602, 21, 607, 33, 1, 602, 96,
    574, 91, 577, 76, 0, 487, 372, 508, 379, 504, 390, 0, 515, 546, 504, 544, 505, 538, 0, 499,
    163, 490, 170, 487, 165, 1, 504, 269, 509, 276, 505, 279, 1, 545, 438, 530, 446, 526, 437,
    2, 486, 493, 508, 519, 493, 530, 0, 609, 182, 615, 172, 621, 176, 0, 653, 201, 645, 200,
    645, 196, 0, 631, 226, 652, 211, 659, 223, 0, 388, 258, 374, 257, 375, 249, 0, 369, 436,
    396, 437, 395, 452, 0, 501, 187, 499, 195, 494, 194, 1, 366, 482, 359, 460, 371, 457, 2,
    646, 299, 657, 291, 662, 298, 2, 491, 511, 486, 496, 494, 494, 0, 514, 479, 510, 459, 521,
    458, 1, 677, 48, 702, 19, 717, 33, 0, 528, 305, 523, 295, 528, 293, 0, 535, 182, 530, 209,
    516, 206, 0, 442, 415, 438, 387, 453, 385, 2, 613, 548, 639, 575, 624, 589, 0, 650, 216,
    654, 242, 640, 244, 1, 546, 391, 573, 396, 570, 411, 2, 514, 557, 500, 560, 499, 552, 0,
    664, -17, 666, 15, 648, 16, 0, 538, 356, 520, 327, 536, 317, 1, 384, 501, 413, 480, 424,
    497, 0, 574, 22, 599, 14, 603, 27, 1, 554, 361, 585, 358, 586, 375, 0, 648, 185, 630, 181,
    633, 171, 2, 579, 230, 593, 225, 595, 233, 2, 568, 51, 578, 56, 574, 62, 1, 471, 318, 440,
    312, 444, 295, 0, 557, 386, 590, 372, 597, 391, 0,
];

pub struct Home {
    king: Giant,
    knight: Giant,
    queen: Giant,
    rook: Giant,
    opened: f64,
}

impl Home {
    pub fn new() -> Home {
        Home {
            king: Giant::new(PieceKind::King),
            knight: Giant::new(PieceKind::Knight),
            queen: Giant::new(PieceKind::Queen),
            rook: Giant::new(PieceKind::Rook),
            opened: get_time(),
        }
    }

    pub fn frame(&mut self, ui: &mut Ui, art: &Art, net: &Net, player: &Player) -> Option<Screen> {
        self.draw_hero(ui);
        ui.text_mid("YOUR MOVE", 32.0, 500.0, 84.0, Weight::BlackItalic, theme::TEXT, Align::Left);
        let invite = draw_sidebar(ui, art, net);
        let profile = player_card(ui, art, net, player);

        let mut next = nav::nav_bar(ui, net, Some(nav::Tab::Home)).or(invite);
        if profile {
            next = Some(Screen::Profile);
        }
        // PLAY opens the card that is lit up.
        let first = if net.is_online() { Screen::Online } else { Screen::Computer };
        let open = net.status != Status::NoServer;
        let note = |text| if open { text } else { "Not open yet" };
        for (x, icon, name, note, screen) in [
            (32.0, PieceKind::Rook, "COMPUTER", "Pick a level", Screen::Computer),
            (284.0, PieceKind::Bishop, "FRIEND", note("Invite a friend"), Screen::Friend),
            (536.0, PieceKind::Knight, "ONLINE", note("Find an opponent"), Screen::Online),
        ] {
            let state = if screen == first {
                CardState::Lit
            } else if screen == Screen::Computer || open {
                CardState::Ready
            } else {
                CardState::Closed
            };
            if mode_card(ui, art, x, icon, name, note, state) {
                next = Some(screen);
            }
        }
        if ui.primary_button(Rect::new(788.0, 576.0, 220.0, 104.0), "PLAY", 52.0) {
            next = Some(first);
        }
        next
    }

    fn draw_hero(&self, ui: &Ui) {
        let hero = Rect::new(0.0, HERO_TOP, SIDEBAR_X, HERO_BOTTOM - HERO_TOP);
        let at = |x: f32, y: f32| vec2(x, HERO_TOP + y);
        ui.fill(hero, theme::RED_SIDE);
        let blue = [at(640.0, 0.0), at(1040.0, 0.0), at(1040.0, 612.0), at(475.0, 612.0)];
        ui.polygon(&blue, theme::BLUE_SIDE);
        draw_rays(at(560.0, 250.0));

        // The two sides rush at each other, the ones behind a little less.
        let slide = slide_in(self.opened);
        let near = vec2(slide, 0.0);
        let far = near * 0.4;
        self.queen.draw(at(-60.0, 40.0) - far, 4.6, &RED_FAR, EVERYWHERE);
        self.rook.draw(at(700.0, 60.0) + far, 4.4, &BLUE_FAR, EVERYWHERE);
        self.king.draw(at(120.0, -10.0) - near, 5.6, &RED_NEAR, EVERYWHERE);
        self.knight.draw(at(500.0, 20.0) + near, 5.4, &BLUE_NEAR, EVERYWHERE);
        let slash = [at(652.0, 0.0), at(632.0, 0.0), at(455.0, 612.0), at(500.0, 612.0)];
        ui.polygon(&slash, theme::TEXT);
        draw_chips(ui, at(0.0, 0.0));

        // Whatever sticks out of the picture is covered here and by the bars.
        ui.fill(Rect::new(0.0, HERO_BOTTOM, SIDEBAR_X, BOTTOM - HERO_BOTTOM), theme::BACKGROUND);
    }
}

/// The triangles of the clash, for a picture whose corner is at `origin`.
pub(super) fn draw_chips(ui: &Ui, origin: Vec2) {
    let time = get_time() as f32;
    for (i, chip) in CHIPS.chunks_exact(7).enumerate() {
        // Every chip floats on its own small, slow ellipse.
        let phase = i as f32 * 2.4;
        let speed = 0.35 + (i % 5) as f32 * 0.07;
        let drift = vec2(3.0 * (time * speed + phase).sin(), 5.0 * (time * speed + phase).cos());
        let corner =
            |n: usize| origin + vec2(f32::from(chip[2 * n]), f32::from(chip[2 * n + 1])) + drift;
        let color = [theme::TEXT, theme::ICE, theme::RED][chip[6] as usize];
        ui.polygon(&[corner(0), corner(1), corner(2)], color);
    }
}

/// You and your friends. Returns the screen to open, if one was picked.
fn draw_sidebar(ui: &mut Ui, art: &Art, net: &Net) -> Option<Screen> {
    const ROOM: f32 = 200.0;
    let area = Rect::new(SIDEBAR_X, HERO_TOP, WIDTH - SIDEBAR_X, BOTTOM - HERO_TOP);
    ui.fill(area, theme::SIDEBAR);
    let x = SIDEBAR_X + 20.0;
    let heading = |ui: &Ui, text: &str, y| {
        ui.text_mid(text, x, y, 17.0, Weight::Bold, theme::FAINT, Align::Left);
    };
    let lines = |ui: &Ui, text: &str, top: f32| {
        for (i, line) in wrap(ui, text, 16.0, ROOM).iter().enumerate() {
            let y = top + 22.0 * i as f32;
            ui.text_mid(line, x, y, 16.0, Weight::Medium, theme::FAINT, Align::Left);
        }
    };
    let Some(me) = net.account.as_ref().filter(|_| net.is_online()) else {
        heading(ui, "FRIENDS", 256.0);
        let text = match net.status {
            Status::NoServer => "Online play is not open yet. Friends will appear here once it is.",
            _ => offline_text(net).map_or("", |(_, text)| text),
        };
        lines(ui, text, 287.0);
        return None;
    };

    heading(ui, "FRIENDS", 256.0);

    let button = Rect::new(x, 646.0, ROOM, 52.0);
    if net.friends.is_empty() && net.requests.is_empty() {
        lines(ui, "No friends yet. Give them your friend code:", 287.0);
        let code = &me.friend_code;
        ui.text_mid(code, x, 342.0, 28.0, Weight::Black, theme::ICE, Align::Left);
        return ui.secondary_button(button, "ADD FRIEND", 18.0).then_some(Screen::Friend);
    }
    let mut picked = None;
    let (mut top, mut room) = (289.0, 5);
    if !net.requests.is_empty() {
        let count = net.requests.len();
        let text = if count == 1 {
            "1 friend request".to_owned()
        } else {
            format!("{count} friend requests")
        };
        let row = Rect::new(x, 276.0, ROOM, 34.0);
        ui.fill(row, if ui.hover(row) { theme::SELECTED } else { theme::OPTION });
        let cy = row.center().y;
        ui.text_mid(&text, x + 12.0, cy, 17.0, Weight::Bold, theme::GOLD, Align::Left);
        if ui.click(row) {
            picked = Some(Screen::Friend);
        }
        (top, room) = (330.0, 4);
    }
    // Those who are here come first.
    let mut friends: Vec<_> = net.friends.iter().collect();
    friends.sort_by_key(|f| f.presence == Presence::Offline);
    for (i, friend) in friends.iter().take(room).enumerate() {
        let y = top + 62.0 * i as f32;
        art.emblems.portrait(&friend.card.identity, Rect::new(x, y, 36.0, 36.0));
        let (name, size) = ui.fit(&friend.card.name(), 17.0, Weight::SemiBold, 152.0);
        let left = x + 48.0;
        ui.text_mid(&name, left, y + 8.0, size, Weight::SemiBold, theme::TEXT, Align::Left);
        let (status, tone) = presence_text(friend.presence);
        ui.text_mid(status, left, y + 28.0, 16.0, Weight::Medium, tone, Align::Left);
    }
    if friends.len() > room {
        lines(ui, &format!("and {} more", friends.len() - room), top + 62.0 * room as f32);
    }
    if ui.secondary_button(button, "INVITE FRIEND", 18.0) {
        picked = Some(Screen::Friend);
    }
    picked
}

/// The player at the top of the sidebar. Returns whether it was clicked.
fn player_card(ui: &mut Ui, art: &Art, net: &Net, player: &Player) -> bool {
    let area = Rect::new(SIDEBAR_X, HERO_TOP, WIDTH - SIDEBAR_X, 128.0);
    ui.fill(area, if ui.hover(area) { theme::OPTION } else { theme::PANEL });
    art.emblems.portrait(&player.identity, Rect::new(area.x + 24.0, area.y + 18.0, 52.0, 52.0));
    let x = area.x + 92.0;
    let width = WIDTH - 12.0 - x;
    let line = |text: &str, y: f32, size: f32, weight, color| {
        let size = fit(ui, text, size, weight, width);
        ui.text_mid(text, x, area.y + y, size, weight, color, Align::Left);
    };
    let name = player.identity.name.to_string();
    line(&name, 33.0, 24.0, Weight::ExtraBold, theme::TEXT);
    line(player.identity.title.name(), 58.0, 17.0, Weight::SemiBold, theme::ICE);

    // The online ladder counts more, when there is a server to tell it.
    let account = net.account.as_ref().filter(|_| net.is_online());
    let (standing, ladder) = match account {
        Some(account) => (&account.card.standing, "online"),
        None => (&player.standing, "vs computer"),
    };
    art.emblems.rank(standing.rank, Rect::new(area.x + 32.0, area.y + 82.0, 36.0, 36.0));
    let (rank, note) = match standing.rank {
        Some(rank) => {
            (rank.to_string(), format!("{} {ladder}", thousands(standing.rating.points())))
        }
        None => (
            "Unranked".to_owned(),
            format!("{} of {PLACEMENT_MATCHES} placement matches", standing.matches),
        ),
    };
    line(&rank, 90.0, 19.0, Weight::Bold, theme::TEXT);
    line(&note, 110.0, 16.0, Weight::Medium, theme::MUTED);
    ui.click(area)
}

#[derive(Clone, Copy, PartialEq)]
enum CardState {
    /// The mode that PLAY opens.
    Lit,
    Ready,
    /// Drawn dimmed. Its screen explains why.
    Closed,
}

/// Returns whether it was clicked.
fn mode_card(
    ui: &mut Ui,
    art: &Art,
    x: f32,
    icon: PieceKind,
    name: &str,
    note: &str,
    state: CardState,
) -> bool {
    let area = Rect::new(x, 576.0, 240.0, 104.0);
    let hover = ui.hover(area);
    let (back, border, tint, alpha) = match (state, hover) {
        (CardState::Lit, false) => (theme::SELECTED, theme::ICE, theme::ICE, 1.0),
        (CardState::Lit, true) => (hex(0x193865), theme::ICE, theme::ICE, 1.0),
        (CardState::Ready, false) => (theme::PANEL, theme::PANEL_BORDER, theme::FAINT, 1.0),
        (CardState::Ready, true) => (theme::OPTION, theme::ICE, theme::ICE, 1.0),
        (CardState::Closed, false) => (theme::PANEL, theme::PANEL_BORDER, theme::FAINT, 0.6),
        (CardState::Closed, true) => (theme::OPTION, theme::BUTTON_BORDER, theme::FAINT, 0.6),
    };
    ui.fill(area, back);
    ui.border(area, 2.0, border);
    art.icon(icon, x + 20.0, 602.0, 52.0, fade(tint, alpha));
    let left = x + 86.0;
    let (text, muted) = (fade(theme::TEXT, alpha), fade(theme::MUTED, alpha));
    ui.text_mid(name, left, 615.4, 26.0, Weight::ExtraBold, text, Align::Left);
    ui.text_mid(note, left, 642.3, 16.0, Weight::Medium, muted, Align::Left);
    ui.click(area)
}

// ---------- Parts of the big pictures, also used by other screens.

/// How far a silhouette still is from its place, for one that started to
/// slide in at `since`.
pub(super) fn slide_in(since: f64) -> f32 {
    let left = 1.0 - ((get_time() - since) as f32 / 0.3).min(1.0);
    36.0 * left.powi(3)
}

/// Faint rays spreading from a point, well past the picture's edges.
pub(super) fn draw_rays(center: Vec2) {
    let end = |angle: f32| center + 1100.0 * Vec2::from_angle(angle);
    for i in 0..22 {
        let angle = i as f32 * TAU / 22.0;
        draw_triangle(center, end(angle), end(angle + 0.07), fade(theme::TEXT, 0.07));
    }
}

/// Colours of a giant piece.
pub(super) struct Look {
    fill: Color,
    /// The edge that shows on the left and top.
    rim: Color,
    /// The knight's eye.
    eye: Color,
}

pub(super) const RED_FAR: Look =
    Look { fill: hex(0x3A0A22), rim: hex(0x8C1A40), eye: theme::RED_SIDE };
pub(super) const RED_NEAR: Look = Look { fill: hex(0x14060F), rim: theme::RED, eye: theme::RED };
pub(super) const BLUE_FAR: Look =
    Look { fill: theme::BLUE_DARK, rim: hex(0x22609E), eye: theme::BLUE_SIDE };
pub(super) const BLUE_NEAR: Look =
    Look { fill: theme::TEXT, rim: theme::ICE, eye: theme::BLUE_SIDE };

/// The part of the plane where `x * a + y * b + c >= 0`, as (a, b, c).
pub(super) type HalfPlane = Vec3;
pub(super) const EVERYWHERE: HalfPlane = Vec3::Z;

/// A giant piece. One white texture serves every size and colour.
pub(super) struct Giant {
    texture: Texture2D,
    knight: bool,
}

impl Giant {
    /// The part of the 100x100 piece box that the texture covers.
    const CROP: Rect = Rect { x: 14.0, y: 6.0, w: 72.0, h: 84.0 };
    /// Design units per piece unit in the texture. `art::render` doubles the
    /// pixels, so this stays sharp at the largest size in use, 5.6.
    const SCALE: f32 = 4.0;

    pub fn new(kind: PieceKind) -> Giant {
        let (crop, scale) = (Self::CROP, Self::SCALE);
        let view = Rect::new(crop.x * scale, crop.y * scale, crop.w * scale, crop.h * scale);
        let shapes = art::piece_shapes(kind, "#fff");
        // The almost invisible backdrop keeps empty pixels white instead of
        // black, which would show as a dark line around the piece.
        let svg = format!(
            r##"<g transform="scale({scale})" fill="#fff"><rect width="100" height="100" opacity=".004"/>{shapes}</g>"##
        );
        Giant { texture: art::render(view, &svg), knight: kind == PieceKind::Knight }
    }

    /// Draws the piece with its 100x100 box at `at`, only inside `clip`.
    pub fn draw(&self, at: Vec2, scale: f32, look: &Look, clip: HalfPlane) {
        self.layer(at - vec2(1.8, 1.0) * scale, scale, look.rim, clip);
        self.layer(at, scale, look.fill, clip);
        let eye = at + vec2(46.0, 32.0) * scale;
        if self.knight && clip.dot(eye.extend(1.0)) >= 0.0 {
            draw_poly(eye.x, eye.y, 48, 3.0 * scale, 0.0, look.eye);
        }
    }

    fn layer(&self, at: Vec2, scale: f32, color: Color, clip: HalfPlane) {
        let crop = Self::CROP;
        let size = crop.size() * scale;
        let origin = at + crop.point() * scale;
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(u, v)| origin + vec2(u, v) * size);
        let vertices: Vec<Vertex> = clip_polygon(&corners, clip)
            .into_iter()
            .map(|p| {
                let uv = (p - origin) / size;
                Vertex::new(p.x, p.y, 0.0, uv.x, uv.y, color)
            })
            .collect();
        let indices = (2..vertices.len() as u16).flat_map(|i| [0, i - 1, i]).collect();
        draw_mesh(&Mesh { vertices, indices, texture: Some(self.texture.clone()) });
    }
}

/// The part of a convex polygon that lies in `clip`.
fn clip_polygon(points: &[Vec2], clip: HalfPlane) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(points.len() + 1);
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (da, db) = (clip.dot(a.extend(1.0)), clip.dot(b.extend(1.0)));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            out.push(a.lerp(b, da / (da - db)));
        }
    }
    out
}
