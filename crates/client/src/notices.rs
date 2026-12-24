//! What the server reports while any screen is open: short messages, and a
//! panel on top for invites and a running search.

use crate::net::{Event, Net, Status};
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use protocol::{ClientMessage, InviteEnd, PlayerId, Problem, Refusal, SideWish};
use sounds::Sound;

/// Right of the page titles.
const AREA: Rect = Rect { x: 520.0, y: 120.0, w: 720.0, h: 92.0 };

/// The text for a problem the server reported.
pub fn problem_text(problem: Problem) -> &'static str {
    match problem {
        Problem::NoSuchCode => "Nobody has this friend code",
        Problem::OwnCode => "That is your own friend code",
        Problem::AlreadyFriends => "You are already friends",
        Problem::TooManyFriends => "Your friend list or theirs is full",
        Problem::FriendUnavailable => "Your friend cannot play right now",
        Problem::Busy => "Finish your match first",
        Problem::NotEnoughCrowns => "You do not have enough Crowns",
        Problem::AlreadyOwned => "You already own this",
        Problem::PaymentsClosed => "Crowns cannot be bought yet",
        Problem::PaymentFailed => "The payment did not go through",
        Problem::InvalidRequest => "The server could not do that",
    }
}

/// Why there is no online play right now: a title and a sentence. `None` when
/// everything works.
pub fn offline_text(net: &Net) -> Option<(&'static str, &'static str)> {
    Some(match net.status {
        Status::Online => return None,
        Status::NoServer => (
            "ONLINE PLAY IS NOT OPEN YET",
            "This version of the game has no server to play on. The computer is ready for you.",
        ),
        Status::Connecting if net.is_unreachable() => {
            ("NO CONNECTION", "The server does not answer. Still trying.")
        }
        Status::Connecting => ("CONNECTING", "Looking for the server."),
        Status::Refused(Refusal::Version) => (
            "UPDATE NEEDED",
            "The server runs another version of the game. Update yours to play online.",
        ),
        Status::Refused(Refusal::Replaced) => {
            ("CONNECTED SOMEWHERE ELSE", "Your account is in use in another window or computer.")
        }
        Status::Refused(Refusal::UnknownToken) => {
            ("ACCOUNT NOT FOUND", "The server does not know this account.")
        }
        Status::Refused(Refusal::Misbehaved) => {
            ("CONNECTION CLOSED", "The server ended the connection because something went wrong.")
        }
    })
}

fn friend_name(net: &Net, id: PlayerId) -> String {
    let friend = net.friends.iter().find(|f| f.card.id == id);
    friend.map_or_else(|| "Your friend".to_owned(), |f| f.card.name())
}

/// The message for something that happened, if it needs one.
pub fn event_text(net: &Net, event: &Event) -> Option<String> {
    Some(match event {
        Event::Problem(problem) => problem_text(*problem).to_owned(),
        Event::MatchLost => "The server no longer has your match. It does not count.".to_owned(),
        Event::InviteEnded { friend, why } => {
            let name = friend_name(net, *friend);
            match why {
                InviteEnd::Declined => format!("{name} declined your invite"),
                InviteEnd::Unavailable => format!("{name} cannot play right now"),
                InviteEnd::Cancelled => return None,
            }
        }
        Event::FriendRequested { name } => format!("Friend request sent to {name}"),
        Event::MatchStarted | Event::Bought { .. } | Event::PackBought { .. } => return None,
    })
}

/// `10 minutes each, you play White`, for the side the inviting friend wants.
fn invite_text(minutes: u32, wish: SideWish) -> String {
    let side = match wish {
        SideWish::White => "you play Black",
        SideWish::Black => "you play White",
        SideWish::Random => "random sides",
    };
    format!("{minutes} minutes each, {side}")
}

/// `0:07`, for time that counts up.
pub fn elapsed_text(seconds: f32) -> String {
    let whole = seconds as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// The panel with the first invite, or with the search when its own screen
/// is not open.
#[derive(Default)]
pub struct Notices {
    /// The invite that was announced with a sound.
    heard: Option<PlayerId>,
}

impl Notices {
    fn is_open(net: &Net, show_search: bool) -> bool {
        net.is_online() && (!net.invites.is_empty() || (show_search && net.searching.is_some()))
    }

    /// Call before the screen reacts to the mouse.
    pub fn cover(&self, ui: &mut Ui, net: &Net, show_search: bool) {
        if Notices::is_open(net, show_search) {
            ui.cover(AREA);
        }
    }

    /// Call after the screen has been drawn.
    pub fn draw(&mut self, ui: &mut Ui, net: &mut Net, show_search: bool) {
        ui.uncover();
        let first = net.invites.first().cloned();
        let from = first.as_ref().map(|i| i.from.id);
        if from.is_some() && self.heard != from {
            ui.play(Sound::Check, 0.0);
        }
        self.heard = from;
        if !Notices::is_open(net, show_search) {
            return;
        }
        let right = Rect::new(AREA.right() - 160.0, AREA.y + 18.0, 140.0, 56.0);
        let left = Rect { x: right.x - 152.0, ..right };
        let Some(invite) = first else {
            let title = format!("SEARCHING  {}", elapsed_text(net.searched_for()));
            let minutes = net.searching.unwrap_or_default();
            panel(ui, &title, &format!("{minutes} minutes each"), right.x);
            if ui.secondary_button(right, "CANCEL", 24.0) {
                net.send(ClientMessage::StopSearch);
            }
            return;
        };
        let title = format!("{} INVITES YOU", invite.from.name().to_uppercase());
        let mut text = invite_text(invite.minutes, invite.side);
        if net.invites.len() > 1 {
            text += &format!("  (+{} more)", net.invites.len() - 1);
        }
        panel(ui, &title, &text, left.x);
        let accept = ui.primary_button(left, "ACCEPT", 28.0);
        if accept || ui.secondary_button(right, "DECLINE", 24.0) {
            net.send(ClientMessage::AnswerInvite { from: invite.from.id, accept });
            // Answered, whatever comes of it.
            net.invites.remove(0);
        }
    }
}

fn panel(ui: &Ui, title: &str, text: &str, end: f32) {
    ui.fill(AREA, theme::SELECTED);
    ui.border(AREA, 3.0, theme::ICE);
    let x = AREA.x + 24.0;
    let (title, size) = ui.fit(title, 32.0, Weight::BlackItalic, end - x - 24.0);
    ui.text_mid(&title, x, AREA.y + 34.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
    let color = theme::MUTED;
    ui.text_mid(text, x, AREA.y + 65.0, 20.0, Weight::SemiBold, color, Align::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invite_names_your_own_side() {
        assert_eq!(invite_text(5, SideWish::White), "5 minutes each, you play Black");
        assert_eq!(invite_text(30, SideWish::Random), "30 minutes each, random sides");
    }

    #[test]
    fn elapsed_time_counts_up() {
        assert_eq!(elapsed_text(0.9), "0:00");
        assert_eq!(elapsed_text(75.0), "1:15");
    }
}
