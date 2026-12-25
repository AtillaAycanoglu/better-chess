//! Playing a friend: your friend code, the friend list and invites.

use super::online::{card, no_connection, time_card};
use super::{presence_text, OnlineSetup, Screen};
use crate::art::{self, Art};
use crate::nav;
use crate::net::{Net, SentInvite, Status};
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use chess_core::PieceKind;
use macroquad::prelude::*;
use protocol::{ClientMessage, Friend as Person, PlayerCard, PlayerId, Presence, SideWish, TIMES};

const LEFT: f32 = 40.0;
const LIST: f32 = 440.0;
const LIST_TOP: f32 = 267.0;
/// From one row to the next.
const PITCH: f32 = 85.25;
const ROW: f32 = 76.0;
const ROWS: usize = 5;
/// The column with the choices.
const RIGHT: f32 = 520.0;
const COLUMN: f32 = 720.0;

const WHITE_FILL: &str = "#F4F2FF";
const BLACK_FILL: &str = "#14060F";
const ICE_RIM: &str = "#6FD8FF";
const RED_RIM: &str = "#FF3B57";

const SIDES: [(SideWish, &str); 3] =
    [(SideWish::White, "WHITE"), (SideWish::Black, "BLACK"), (SideWish::Random, "RANDOM")];

/// A friend code while it is typed. Holds only its letters and digits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CodeField(String);

impl CodeField {
    const LENGTH: usize = 8;

    fn type_char(&mut self, c: char) {
        if c.is_ascii_alphanumeric() && self.0.len() < Self::LENGTH {
            self.0.push(c.to_ascii_uppercase());
        }
    }

    /// Replaces everything, so a code can be pasted over a wrong one.
    fn paste(&mut self, text: &str) {
        self.0.clear();
        text.chars().for_each(|c| self.type_char(c));
    }

    fn is_complete(&self) -> bool {
        self.0.len() == Self::LENGTH
    }

    /// With the dash in the middle, such as `K7QF-2MXA`.
    fn text(&self) -> String {
        match self.0.split_at_checked(4) {
            Some((start, end)) => format!("{start}-{end}"),
            None => self.0.clone(),
        }
    }

    fn read_keys(&mut self) {
        let command =
            [KeyCode::LeftControl, KeyCode::RightControl, KeyCode::LeftSuper, KeyCode::RightSuper]
                .into_iter()
                .any(is_key_down);
        if command && is_key_pressed(KeyCode::V) {
            if let Some(text) = miniquad::window::clipboard_get() {
                self.paste(&text);
            }
        }
        while let Some(c) = get_char_pressed() {
            if !command {
                self.type_char(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            if command {
                self.0.clear();
            }
            self.0.pop();
        }
    }
}

/// One line of the list on the left.
enum Row<'a> {
    /// Somebody who wants to be your friend.
    Request(&'a PlayerCard),
    Friend(&'a Person),
}

pub struct Friend {
    code: CodeField,
    selected: Option<PlayerId>,
    /// The friend about to be removed.
    removing: Option<PlayerId>,
    /// Rows above the first visible one.
    scroll: usize,
    /// The scroll bar is being dragged.
    grabbed: bool,
    sides: [Texture2D; 3],
    waiting: Option<(SideWish, Texture2D)>,
}

impl Friend {
    pub fn new() -> Friend {
        // Letters typed on other screens are still waiting.
        clear_input_queue();
        Friend {
            code: CodeField::default(),
            selected: None,
            removing: None,
            scroll: 0,
            grabbed: false,
            sides: SIDES.map(|(side, _)| side_picture(side)),
            waiting: None,
        }
    }

    /// The code in the field was right and has done its work.
    pub fn code_accepted(&mut self) {
        self.code = CodeField::default();
    }

    pub fn frame(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        net: &mut Net,
        setup: &mut OnlineSetup,
    ) -> Option<Screen> {
        let picked = nav::nav_bar(ui, net, Some(nav::Tab::Home));
        let title = Weight::BlackItalic;
        ui.text_mid("PLAY A FRIEND", LEFT, 167.0, 76.0, title, theme::TEXT, Align::Left);
        if net.status != Status::Online {
            let area = Rect::new(LEFT, LIST_TOP, 1200.0, 304.0);
            let button = Rect::new(RIGHT, 604.0, COLUMN, 80.0);
            return picked.or(no_connection(ui, art, net, area, button));
        }
        self.draw_codes(ui, net);
        self.draw_list(ui, art, net);
        match net.sent_invite {
            Some(invite) => self.draw_waiting(ui, net, invite),
            None => self.draw_setup(ui, net, setup),
        }
        picked
    }

    /// Your code to give away, and the field for a friend's.
    fn draw_codes(&mut self, ui: &mut Ui, net: &mut Net) {
        let label = |ui: &Ui, text, x| {
            ui.text_mid(text, x, 135.0, 19.0, Weight::Bold, theme::MUTED, Align::Left);
        };
        label(ui, "YOUR FRIEND CODE", RIGHT);
        let area = Rect::new(RIGHT, 152.0, 340.0, 56.0);
        ui.fill(area, theme::PANEL);
        let code = net.account.as_ref().map_or("", |a| a.friend_code.as_str()).to_owned();
        let cy = area.center().y;
        ui.text_mid(&code, area.x + 18.0, cy, 34.0, Weight::Black, theme::ICE, Align::Left);
        let copy = Rect::new(area.right() - 104.0, area.y, 104.0, area.h);
        if ui.secondary_button(copy, "COPY", 22.0) {
            miniquad::window::clipboard_set(&code);
            ui.toast("Your friend code is copied");
        }

        self.code.read_keys();
        label(ui, "ADD A FRIEND BY CODE", 880.0);
        let field = Rect::new(880.0, 152.0, 252.0, 56.0);
        ui.fill(field, theme::WINDOW_BAR);
        ui.border(field, 2.0, theme::BUTTON_BORDER);
        let text = self.code.text();
        let x = field.x + 18.0;
        let caret = if text.is_empty() {
            let hint = "Type or paste it";
            ui.text_mid(hint, x + 8.0, cy, 22.0, Weight::SemiBold, theme::AWAY, Align::Left);
            x
        } else {
            ui.text_mid(&text, x, cy, 34.0, Weight::Black, theme::TEXT, Align::Left);
            x + ui.text_width(&text, 34.0, Weight::Black) + 3.0
        };
        if get_time().fract() < 0.55 && !self.code.is_complete() {
            ui.fill(Rect::new(caret, cy - 15.0, 2.0, 30.0), theme::ICE);
        }
        let add = Rect::new(1144.0, 152.0, 96.0, 56.0);
        let ready = self.code.is_complete();
        let clicked = if ready {
            ui.primary_button(add, "ADD", 28.0)
        } else {
            ui.idle_button(add, "ADD", 28.0);
            false
        };
        if ready && (clicked || is_key_pressed(KeyCode::Enter)) {
            net.send(ClientMessage::AddFriend { code: text });
        }
    }

    fn draw_list(&mut self, ui: &mut Ui, art: &Art, net: &mut Net) {
        let label = if net.friends.is_empty() {
            "FRIENDS".to_owned()
        } else {
            format!("FRIENDS  {}", net.friends.len())
        };
        ui.text_mid(&label, LEFT, 242.5, 24.0, Weight::Bold, theme::MUTED, Align::Left);
        // Those who are here come first.
        let mut friends: Vec<&Person> = net.friends.iter().collect();
        friends.sort_by_key(|f| f.presence == Presence::Offline);
        let requests = net.requests.iter().map(Row::Request);
        let rows: Vec<Row> = requests.chain(friends.into_iter().map(Row::Friend)).collect();
        if rows.is_empty() {
            draw_empty_list(ui, art);
            return;
        }
        self.selected = selection(self.selected, &net.friends);
        self.scroll_list(ui, rows.len());

        let mut message = None;
        for (i, row) in rows.iter().skip(self.scroll).take(ROWS).enumerate() {
            let area = Rect::new(LEFT, LIST_TOP + i as f32 * PITCH, LIST, ROW);
            let asked = match row {
                Row::Request(from) => draw_request(ui, art, area, from),
                Row::Friend(friend) => self.draw_friend(ui, art, area, friend, net.sent_invite),
            };
            message = message.or(asked);
        }
        if let Some(message) = message {
            net.send(message);
        }
    }

    fn scroll_list(&mut self, ui: &mut Ui, rows: usize) {
        let hidden = rows.saturating_sub(ROWS);
        let list = Rect::new(LEFT, LIST_TOP, LIST + 24.0, 720.0 - LIST_TOP);
        if ui.hover(list) {
            let wheel = mouse_wheel().1;
            if wheel < 0.0 {
                self.scroll += 1;
            } else if wheel > 0.0 {
                self.scroll = self.scroll.saturating_sub(1);
            }
        }
        if hidden > 0 {
            let track = Rect::new(LEFT + LIST + 10.0, LIST_TOP, 8.0, 684.0 - LIST_TOP);
            let height = track.h * ROWS as f32 / rows as f32;
            let grip = Rect { x: track.x - 6.0, w: track.w + 12.0, ..track };
            self.grabbed = ui.down && (self.grabbed || (ui.pressed && ui.hover(grip)));
            if self.grabbed {
                let at = (ui.mouse.y - track.y - height / 2.0) / (track.h - height);
                self.scroll = (at.clamp(0.0, 1.0) * hidden as f32).round() as usize;
            }
            self.scroll = self.scroll.min(hidden);
            let y = track.y + (track.h - height) * self.scroll as f32 / hidden as f32;
            let lit = self.grabbed || ui.hover(grip);
            ui.fill(track, theme::PANEL);
            let color = if lit { theme::ICE } else { theme::BUTTON_BORDER };
            ui.fill(Rect::new(track.x, y, track.w, height), color);
        }
        self.scroll = self.scroll.min(hidden);
    }

    fn draw_friend(
        &mut self,
        ui: &mut Ui,
        art: &Art,
        area: Rect,
        friend: &Person,
        invite: Option<SentInvite>,
    ) -> Option<ClientMessage> {
        let id = friend.card.id;
        let away = friend.presence == Presence::Offline;
        let cy = area.center().y;
        if self.removing == Some(id) {
            ui.fill(area, theme::PANEL);
            let x = area.x + 18.0;
            let (name, size) = ui.fit(&friend.card.name(), 25.0, Weight::Bold, 200.0);
            ui.text_mid(&name, x, cy - 13.0, size, Weight::Bold, theme::TEXT, Align::Left);
            let color = theme::MUTED;
            let text = "Remove this friend?";
            ui.text_mid(text, x, cy + 15.0, 17.0, Weight::SemiBold, color, Align::Left);
            if ui.secondary_button(Rect::new(area.x + 230.0, cy - 24.0, 84.0, 48.0), "KEEP", 20.0) {
                self.removing = None;
            }
            if ui.primary_button(Rect::new(area.x + 324.0, cy - 24.0, 104.0, 48.0), "REMOVE", 22.0)
            {
                self.removing = None;
                self.selected = self.selected.filter(|&s| s != id);
                return Some(ClientMessage::RemoveFriend { player: id });
            }
            return None;
        }
        let invited = invite.is_some_and(|i| i.friend == id);
        let selected = invited || (invite.is_none() && self.selected == Some(id));
        if away {
            ui.fill(area, theme::SIDEBAR);
        } else {
            card(ui, area, selected);
        }
        let color = if away { theme::AWAY } else { theme::TEXT };
        let (status, tone) =
            if invited { ("Invite sent", theme::TEXT) } else { presence_text(friend.presence) };
        let end = area.right() - 44.0;
        ui.text_mid(status, end, cy, 20.0, Weight::SemiBold, tone, Align::Right);
        let end = end - ui.text_width(status, 20.0, Weight::SemiBold) - 16.0;
        draw_person(ui, art, area, &friend.card, color, cy, end);

        let cross = Rect::new(area.right() - 36.0, cy - 16.0, 32.0, 32.0);
        let color = if ui.hover(cross) { theme::RED } else { theme::AWAY };
        let c = cross.center();
        for d in [vec2(5.0, 5.0), vec2(5.0, -5.0)] {
            draw_line(c.x - d.x, c.y - d.y, c.x + d.x, c.y + d.y, 2.0, color);
        }
        if ui.click(cross) {
            self.removing = Some(id);
        } else if !away && invite.is_none() && ui.click(area) {
            self.selected = Some(id);
        }
        None
    }

    fn draw_setup(&mut self, ui: &mut Ui, net: &mut Net, setup: &mut OnlineSetup) {
        heading(ui, "TIME FOR EACH PLAYER", 242.5);
        for (i, minutes) in TIMES.into_iter().enumerate() {
            let area = Rect::new(RIGHT + 185.0 * i as f32, LIST_TOP, 165.0, 84.0);
            if time_card(ui, area, minutes, 56.0, setup.minutes == minutes) {
                setup.minutes = minutes;
            }
        }
        heading(ui, "YOUR SIDE", 393.5);
        for (i, (side, label)) in SIDES.into_iter().enumerate() {
            let area = Rect::new(RIGHT + 247.0 * i as f32, 418.0, 226.0, 158.0);
            card(ui, area, setup.side == side);
            art::draw(&self.sides[i], Rect { h: 112.0, ..area }, WHITE);
            let x = area.center().x;
            ui.text_mid(label, x, 553.0, 25.0, Weight::ExtraBold, theme::TEXT, Align::Center);
            if ui.click(area) {
                setup.side = side;
            }
        }
        let button = Rect::new(RIGHT, 604.0, COLUMN, 80.0);
        let friend = net.friends.iter().find(|f| Some(f.card.id) == self.selected);
        match friend {
            Some(friend) if friend.presence == Presence::Online => {
                let friend = friend.card.id;
                if ui.primary_button(button, "SEND INVITE", 40.0) {
                    let (minutes, side) = (setup.minutes, setup.side);
                    net.send(ClientMessage::Invite { friend, minutes, side });
                }
            }
            Some(friend) => {
                let name = friend.card.name().to_uppercase();
                let what = presence_text(friend.presence).0.to_uppercase();
                ui.idle_button(button, &format!("{name} IS {what}"), 34.0);
            }
            None if net.friends.is_empty() => ui.idle_button(button, "ADD A FRIEND FIRST", 34.0),
            None => ui.idle_button(button, "NOBODY IS ONLINE", 34.0),
        }
    }

    fn draw_waiting(&mut self, ui: &mut Ui, net: &mut Net, invite: SentInvite) {
        if self.waiting.as_ref().is_none_or(|(side, _)| *side != invite.side) {
            self.waiting = Some((invite.side, waiting_picture(invite.side)));
        }
        if let Some((_, picture)) = &self.waiting {
            art::draw(picture, Rect::new(RIGHT, 228.0, COLUMN, 272.0), WHITE);
        }
        let friend = net.friends.iter().find(|f| f.card.id == invite.friend);
        let name =
            friend.map_or_else(|| "YOUR FRIEND".to_owned(), |f| f.card.name().to_uppercase());
        let title = format!("WAITING FOR {name}");
        let (title, size) = ui.fit(&title, 52.0, Weight::BlackItalic, COLUMN - 10.0);
        ui.text_mid(&title, RIGHT, 542.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
        let side = match invite.side {
            SideWish::White => "you play White",
            SideWish::Black => "you play Black",
            SideWish::Random => "random sides",
        };
        let text = format!("{} minutes each, {side}", invite.minutes);
        ui.text_mid(&text, RIGHT, 585.0, 22.0, Weight::SemiBold, theme::MUTED, Align::Left);
        if ui.secondary_button(Rect::new(RIGHT, 616.0, 300.0, 68.0), "CANCEL INVITE", 28.0) {
            net.send(ClientMessage::CancelInvite);
        }
    }
}

/// The friend that stays selected, or else the first one who can play. A
/// selected friend may have ended the friendship.
fn selection(selected: Option<PlayerId>, friends: &[Person]) -> Option<PlayerId> {
    let known = selected.filter(|&id| friends.iter().any(|f| f.card.id == id));
    let online = friends.iter().find(|f| f.presence == Presence::Online);
    known.or(online.map(|f| f.card.id))
}

fn heading(ui: &Ui, text: &str, cy: f32) {
    ui.text_mid(text, RIGHT, cy, 24.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// The picture and the name on the left of a row. The name ends before `end`.
fn draw_person(ui: &Ui, art: &Art, area: Rect, card: &PlayerCard, color: Color, cy: f32, end: f32) {
    let picture = Rect::new(area.x + 18.0, area.y + 14.0, 48.0, 48.0);
    art.emblems.portrait(&card.identity, picture);
    let x = area.x + 82.0;
    let (name, size) = ui.fit(&card.name(), 25.0, Weight::Bold, end - x);
    ui.text_mid(&name, x, cy, size, Weight::Bold, color, Align::Left);
}

fn draw_request(ui: &mut Ui, art: &Art, area: Rect, from: &PlayerCard) -> Option<ClientMessage> {
    ui.fill(area, theme::OPTION);
    ui.fill(Rect { w: 4.0, ..area }, theme::GOLD);
    let cy = area.center().y;
    let button = |x: f32, w: f32| Rect::new(area.x + x, cy - 24.0, w, 48.0);
    draw_person(ui, art, area, from, theme::TEXT, cy - 13.0, area.x + 232.0);
    let text = "Wants to be friends";
    ui.text_mid(text, area.x + 82.0, cy + 15.0, 17.0, Weight::SemiBold, theme::GOLD, Align::Left);
    let accept = ui.primary_button(button(240.0, 90.0), "ACCEPT", 22.0);
    if accept || ui.secondary_button(button(338.0, 90.0), "DECLINE", 19.0) {
        return Some(ClientMessage::AnswerFriend { player: from.id, accept });
    }
    None
}

fn draw_empty_list(ui: &Ui, art: &Art) {
    let area = Rect::new(LEFT, LIST_TOP, LIST, 684.0 - LIST_TOP);
    ui.fill(area, theme::SIDEBAR);
    let c = area.center();
    art.icon(PieceKind::Bishop, c.x - 48.0, 370.0, 96.0, theme::PANEL_BORDER);
    ui.text_mid("NO FRIENDS YET", c.x, 502.0, 32.0, Weight::ExtraBold, theme::TEXT, Align::Center);
    for (text, y) in
        [("Give your code to a friend,", 539.0), ("or type theirs on the right.", 565.0)]
    {
        ui.text_mid(text, c.x, y, 20.0, Weight::SemiBold, theme::MUTED, Align::Center);
    }
}

/// A king whose left and right half have their own colours, as SVG. The cut
/// is at `x` + 50 `scale`.
fn half_and_half_king(x: f32, y: f32, scale: f32) -> String {
    let cut = x + 50.0 * scale;
    let king = |fill, rim| art::silhouette(PieceKind::King, x, y, scale, fill, rim, rim);
    format!(
        r#"<clipPath id="l"><rect width="{cut}" height="400"/></clipPath><clipPath id="r"><rect x="{cut}" width="400" height="400"/></clipPath><g clip-path="url(#l)">{}</g><g clip-path="url(#r)">{}</g>"#,
        king(WHITE_FILL, ICE_RIM),
        king(BLACK_FILL, RED_RIM)
    )
}

fn side_picture(side: SideWish) -> Texture2D {
    let one = |back: &str, fill, rim| {
        format!(
            r##"<rect width="226" height="112" fill="{back}"/><path d="M150 0H226V112H116z" fill="#F4F2FF" opacity=".07"/>"##
        ) + &art::silhouette(PieceKind::King, 18.0, 4.0, 1.9, fill, rim, rim)
    };
    let picture = match side {
        SideWish::White => one("#123A6B", WHITE_FILL, ICE_RIM),
        SideWish::Black => one("#5E1030", BLACK_FILL, RED_RIM),
        SideWish::Random => {
            r##"<rect width="226" height="112" fill="#123A6B"/><path d="M113 0H226V112H113z" fill="#5E1030"/>"##
                .to_owned()
                + &half_and_half_king(18.0, 4.0, 1.9)
        }
    };
    art::render(Rect::new(0.0, 0.0, 226.0, 112.0), &picture)
}

/// Your king and the empty place of your friend's.
fn waiting_picture(side: SideWish) -> Texture2D {
    let blue = ("#123A6B", "#0C2A52", ICE_RIM);
    let red = ("#5E1030", "#3A0A22", RED_RIM);
    let (me, you) = if side == SideWish::Black { (red, blue) } else { (blue, red) };
    let king = match side {
        SideWish::White => art::silhouette(PieceKind::King, 10.0, 4.0, 3.6, WHITE_FILL, me.2, me.2),
        SideWish::Black => art::silhouette(PieceKind::King, 10.0, 4.0, 3.6, BLACK_FILL, me.2, me.2),
        SideWish::Random => half_and_half_king(10.0, 4.0, 3.6),
    };
    let picture = format!(
        r##"<rect width="720" height="272" fill="{}"/><path d="M400 0H720V272H318z" fill="{}"/>"##,
        me.0, you.0
    ) + &art::rays(359.0, 136.0, 1400.0, 18, 0.07)
        + &king
        + &art::missing_king(366.0, 4.0, 3.6, you.1, you.2)
        + r##"<path d="M412 0H384L300 272H338z" fill="#F4F2FF"/>"##
        + &art::chips(3, 22, vec2(398.0, 0.0), vec2(318.0, 272.0), 100.0);
    art::render(Rect::new(0.0, 0.0, 720.0, 272.0), &picture)
}

#[cfg(test)]
mod tests {
    use super::{selection, CodeField, Person, PlayerCard, Presence};
    use ranking::{Identity, Season, Standing};

    fn friend(id: u64, presence: Presence) -> Person {
        let standing = Standing::new(Season::at(0));
        Person { card: PlayerCard { id, identity: Identity::default(), standing }, presence }
    }

    #[test]
    fn a_lost_friend_does_not_stay_selected() {
        let friends = [friend(1, Presence::Offline), friend(2, Presence::Online)];
        assert_eq!(selection(None, &friends), Some(2));
        assert_eq!(selection(Some(1), &friends), Some(1));
        assert_eq!(selection(Some(3), &friends), Some(2));
        assert_eq!(selection(Some(3), &friends[..1]), None);
    }

    fn typed(text: &str) -> CodeField {
        let mut field = CodeField::default();
        text.chars().for_each(|c| field.type_char(c));
        field
    }

    #[test]
    fn typing_adds_the_dash() {
        assert_eq!(typed("").text(), "");
        assert_eq!(typed("k7q").text(), "K7Q");
        assert_eq!(typed("k7qf").text(), "K7QF-");
        assert_eq!(typed("k7qf-2mxa").text(), "K7QF-2MXA");
        assert_eq!(typed("k7qf 2mxa9\u{8}ü").text(), "K7QF-2MXA");
    }

    #[test]
    fn only_a_whole_code_is_complete() {
        assert!(!typed("K7QF-2MX").is_complete());
        assert!(typed("K7QF-2MXA").is_complete());
    }

    #[test]
    fn pasting_replaces_the_old_code() {
        let mut field = typed("ABC");
        field.paste(" k7qf-2mxa\n");
        assert_eq!(field.text(), "K7QF-2MXA");
    }
}
