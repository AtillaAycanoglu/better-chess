//! Finding a stranger to play: pick a time, search, and see who was found.

use super::home::{self, Giant, HERO_TOP};
use super::{color_name, rating_text, OnlineSetup, Screen};
use crate::art::{self, Art};
use crate::nav;
use crate::net::{Net, OnlineMatch, Status};
use crate::notices::{elapsed_text, offline_text};
use crate::theme::{self, hex};
use crate::ui::{Align, Ui, Weight, BOTTOM, WIDTH};
use chess_core::{Color as Side, PieceKind};
use macroquad::prelude::*;
use protocol::{ClientMessage, PlayerCard, TIMES};
use sounds::Sound;

/// How long the opponent is shown before the match opens.
const FOUND_TIME: f64 = 2.5;
/// Height of the wide pictures.
const WIDE: f32 = 472.0;
const LEFT: f32 = 40.0;
/// The part of the first picture that the triangles cover.
const CHIPS: Rect = Rect { x: -80.0, y: 0.0, w: 400.0, h: 612.0 };

pub struct Online {
    king: Giant,
    rook: Giant,
    /// Lies over the slash next to the king.
    chips: Texture2D,
    opened: f64,
    searching: Option<Texture2D>,
    found: Option<Found>,
}

/// Both players, right before their match.
struct Found {
    picture: Texture2D,
    since: f64,
}

impl Online {
    pub fn new() -> Online {
        Online {
            king: Giant::new(PieceKind::King),
            rook: Giant::new(PieceKind::Rook),
            chips: art::render(
                CHIPS,
                &art::chips(8, 30, vec2(205.0, 0.0), vec2(20.0, 612.0), 220.0),
            ),
            opened: get_time(),
            searching: None,
            found: None,
        }
    }

    /// Shows the opponent of the match that has just begun.
    pub fn found(ui: &mut Ui, current: &OnlineMatch) -> Online {
        ui.play(Sound::Promote, 0.0);
        let found = Found { picture: versus(current.you), since: get_time() };
        Online { found: Some(found), ..Online::new() }
    }

    /// Returns `Screen::OnlineMatch` once the opponent has been shown.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &mut Net,
        setup: &mut OnlineSetup,
    ) -> Option<Screen> {
        if let (Some(found), Some(current)) = (&self.found, &net.current) {
            let start = draw_found(ui, found, current, net.account.as_ref().map(|a| &a.card));
            nav::nav_bar(ui, net, Some(nav::Tab::Home));
            let over = get_time() - found.since > FOUND_TIME;
            return (start || over).then_some(Screen::OnlineMatch);
        }
        self.found = None;
        let picked = if let Some(minutes) = net.searching {
            let picture = self.searching.get_or_insert_with(search_picture);
            draw_searching(ui, picture, net, minutes)
        } else {
            self.draw_pick(ui, art, net, setup)
        };
        nav::nav_bar(ui, net, Some(nav::Tab::Home)).or(picked)
    }

    fn draw_pick(
        &self,
        ui: &mut Ui,
        art: &Art,
        net: &mut Net,
        setup: &mut OnlineSetup,
    ) -> Option<Screen> {
        self.draw_hero(ui);
        let title = Weight::BlackItalic;
        ui.text_mid("PLAY ONLINE", LEFT, 167.0, 76.0, title, theme::TEXT, Align::Left);
        let button = Rect::new(LEFT, 604.0, 580.0, 80.0);
        if net.status != Status::Online {
            return no_connection(ui, art, net, Rect::new(LEFT, 288.0, 580.0, 276.0), button);
        }
        let label = "TIME FOR EACH PLAYER";
        ui.text_mid(label, LEFT, 258.5, 24.0, Weight::Bold, theme::MUTED, Align::Left);
        for (i, minutes) in TIMES.into_iter().enumerate() {
            let (col, row) = ((i % 2) as f32, (i / 2) as f32);
            let area = Rect::new(LEFT + 300.0 * col, 288.0 + 148.0 * row, 280.0, 128.0);
            if time_card(ui, area, minutes, 84.0, setup.minutes == minutes) {
                setup.minutes = minutes;
            }
        }
        if ui.primary_button(button, "FIND OPPONENT", 40.0) {
            net.send(ClientMessage::Search { minutes: setup.minutes });
        }
        None
    }

    fn draw_hero(&self, ui: &Ui) {
        let at = |x: f32, y: f32| vec2(680.0 + x, HERO_TOP + y);
        ui.polygon(
            &[at(190.0, 0.0), at(600.0, 0.0), at(600.0, 612.0), at(7.0, 612.0)],
            theme::RED_SIDE,
        );
        let slide = vec2(home::slide_in(self.opened), 0.0);
        self.rook.draw(at(290.0, 70.0) + slide * 0.4, 5.6, &home::RED_FAR, home::EVERYWHERE);
        self.king.draw(at(60.0, 28.0) + slide, 6.6, &home::RED_NEAR, home::EVERYWHERE);
        ui.polygon(
            &[at(206.0, 0.0), at(172.0, 0.0), at(-14.0, 612.0), at(52.0, 612.0)],
            theme::TEXT,
        );
        art::draw(&self.chips, CHIPS.offset(at(0.0, 0.0)), WHITE);
    }
}

/// A panel that says why there is no online play, with what can be done about
/// it on the main button.
pub(super) fn no_connection(
    ui: &mut Ui,
    art: &Art,
    net: &mut Net,
    area: Rect,
    button: Rect,
) -> Option<Screen> {
    let (title, text) = offline_text(net)?;
    ui.fill(area, theme::PANEL);
    art.icon(PieceKind::Rook, area.x + 28.0, area.y + 32.0, 72.0, theme::BUTTON_BORDER);
    let x = area.x + 28.0;
    let (title, size) = ui.fit(title, 42.0, Weight::BlackItalic, area.w - 56.0);
    ui.text_mid(&title, x, area.y + 146.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
    for (i, line) in wrap(ui, text, 22.0, area.w - 56.0).iter().enumerate() {
        let y = area.y + 188.0 + i as f32 * 29.0;
        ui.text_mid(line, x, y, 22.0, Weight::SemiBold, theme::MUTED, Align::Left);
    }
    if net.can_retry() {
        if ui.primary_button(button, "CONNECT AGAIN", 40.0) {
            net.retry();
        }
    } else if ui.primary_button(button, "PLAY THE COMPUTER", 40.0) {
        return Some(Screen::Computer);
    }
    None
}

/// Breaks `text` into lines no wider than `room`.
pub(super) fn wrap(ui: &Ui, text: &str, size: f32, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("never empty");
        let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if line.is_empty() || ui.text_width(&longer, size, Weight::SemiBold) <= room {
            *line = longer;
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// A time to pick, such as `10 min`. Returns whether it was clicked.
pub(super) fn time_card(ui: &mut Ui, area: Rect, minutes: u32, size: f32, selected: bool) -> bool {
    card(ui, area, selected);
    let number = minutes.to_string();
    let x = area.x + 0.26 * size;
    let baseline = area.center().y + 0.35 * size;
    let small = 14.0 + size / 9.0;
    ui.text(&number, x, baseline, size, Weight::BlackItalic, theme::TEXT, Align::Left);
    let x = x + ui.text_width(&number, size, Weight::BlackItalic) + 10.0;
    ui.text("min", x, baseline, small, Weight::SemiBold, theme::MUTED, Align::Left);
    ui.click(area)
}

/// The background of something to pick.
pub(super) fn card(ui: &Ui, area: Rect, selected: bool) {
    let back = if selected {
        theme::SELECTED
    } else if ui.hover(area) {
        hex(0x201C3A)
    } else {
        theme::PANEL
    };
    ui.fill(area, back);
    if selected {
        let outline = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
        ui.border(outline, 3.0, theme::ICE);
    }
}

fn draw_wide(ui: &Ui, picture: &Texture2D) {
    art::draw(picture, Rect::new(0.0, HERO_TOP, WIDTH, WIDE), WHITE);
    let floor = HERO_TOP + WIDE;
    ui.fill(Rect::new(0.0, floor, WIDTH, BOTTOM - floor), theme::BACKGROUND);
}

fn draw_searching(ui: &mut Ui, picture: &Texture2D, net: &mut Net, minutes: u32) -> Option<Screen> {
    draw_wide(ui, picture);
    let title = Weight::BlackItalic;
    ui.text_mid("?", 992.0, 361.0, 190.0, title, theme::RED, Align::Center);
    ui.text_mid("SEARCHING", LEFT, 638.0, 56.0, title, theme::TEXT, Align::Left);
    let text = format!("{minutes} minutes each");
    ui.text_mid(&text, LEFT, 677.0, 22.0, Weight::SemiBold, theme::MUTED, Align::Left);
    let time = elapsed_text(net.searched_for());
    ui.text_mid(&time, 960.0, 650.0, 64.0, title, theme::TEXT, Align::Right);
    if ui.secondary_button(Rect::new(1000.0, 612.0, 240.0, 76.0), "CANCEL", 28.0) {
        net.send(ClientMessage::StopSearch);
    }
    None
}

/// Returns whether START MATCH was clicked.
fn draw_found(ui: &mut Ui, found: &Found, current: &OnlineMatch, me: Option<&PlayerCard>) -> bool {
    draw_wide(ui, &found.picture);
    let versus = |x: f32, y: f32, color| {
        ui.text("VS", 652.0 + x, 420.0 + y, 230.0, Weight::BlackItalic, color, Align::Center);
    };
    // The outline is the word itself, moved around in a square.
    for i in -4..=4 {
        let (a, b) = (i as f32 * 4.0, 16.0);
        for (x, y) in [(a, b), (a, -b), (b, a), (-b, a)] {
            versus(x, y, theme::BACKGROUND);
        }
    }
    versus(0.0, 0.0, theme::TEXT);

    if let Some(me) = me {
        name_box(ui, Rect::new(LEFT, 462.0, 330.0, 92.0), me, current.you, true);
    }
    let area = Rect::new(910.0, 462.0, 330.0, 92.0);
    name_box(ui, area, &current.rival, current.you.other(), false);

    let title = Weight::BlackItalic;
    ui.text_mid("OPPONENT FOUND", LEFT, 650.0, 56.0, title, theme::TEXT, Align::Left);
    let label = "minutes each";
    ui.text(label, 864.0, 669.0, 24.0, Weight::SemiBold, theme::MUTED, Align::Right);
    let x = 852.0 - ui.text_width(label, 24.0, Weight::SemiBold);
    let minutes = current.minutes.to_string();
    ui.text(&minutes, x, 669.0, 64.0, title, theme::TEXT, Align::Right);
    ui.primary_button(Rect::new(900.0, 610.0, 340.0, 80.0), "START MATCH", 40.0)
}

fn name_box(ui: &Ui, area: Rect, card: &PlayerCard, side: Side, me: bool) {
    ui.fill(area, theme::BACKGROUND);
    let (x, align) =
        if me { (area.x + 20.0, Align::Left) } else { (area.right() - 24.0, Align::Right) };
    let (name, size) = ui.fit(&card.name(), 38.0, Weight::BlackItalic, area.w - 48.0);
    ui.text_mid(&name, x, area.y + 33.0, size, Weight::BlackItalic, theme::TEXT, align);
    let text = format!("{}, plays {}", rating_text(&card.standing), color_name(side));
    let color = if me { theme::ICE } else { hex(0xFF8093) };
    ui.text_mid(&text, x, area.y + 68.0, 22.0, Weight::Bold, color, align);
}

/// The blue and the red side with pieces in the back, as SVG.
fn wide_backdrop() -> String {
    let far =
        |kind, x, y, scale| art::silhouette(kind, x, y, scale, "#3A0A22", "#8C1A40", "#5E1030");
    r##"<rect width="1280" height="472" fill="#123A6B"/><path d="M735 0H1280V472H593z" fill="#5E1030"/>"##
        .to_owned()
        + &art::rays(664.0, 236.0, 1400.0, 22, 0.07)
        + &far(PieceKind::Queen, 560.0, 30.0, 4.5)
        + &far(PieceKind::Bishop, 1010.0, 20.0, 4.6)
}

/// Your knight, looking right.
fn wide_knight(right: f32, fill: &str) -> String {
    format!(r#"<g transform="translate({right} -6) scale(-1 1)">"#)
        + &art::silhouette(PieceKind::Knight, 0.0, 0.0, 5.6, fill, "#6FD8FF", "#123A6B")
        + "</g>"
}

fn wide_picture(content: &str, chips: usize, spread: f32) -> Texture2D {
    let slash = r##"<path d="M752 0H716L560 472H624z" fill="#F4F2FF"/>"##;
    let chips = art::chips(5, chips, vec2(735.0, 0.0), vec2(590.0, WIDE), spread);
    art::render(Rect::new(0.0, 0.0, WIDTH, WIDE), &(wide_backdrop() + content + slash + &chips))
}

fn search_picture() -> Texture2D {
    let content =
        art::missing_king(705.0, -8.0, 5.6, "#2A0718", "#FF3B57") + &wide_knight(610.0, "#F4F2FF");
    wide_picture(&content, 36, 200.0)
}

/// Your knight against the rival's king, in the colours they play.
fn versus(you: Side) -> Texture2D {
    let fill = |side| if side == Side::White { "#F4F2FF" } else { "#14060F" };
    let rim = "#FF3B57";
    let king = art::silhouette(PieceKind::King, 735.0, -8.0, 5.6, fill(you.other()), rim, rim);
    wide_picture(&(king + &wide_knight(545.0, fill(you))), 80, 400.0)
}
