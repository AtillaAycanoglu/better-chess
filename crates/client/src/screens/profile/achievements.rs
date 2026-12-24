//! All achievements and what each one unlocks.

use super::{grown, LINE, PAGE};
use crate::art::Art;
use crate::player::Player;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use chess_core::PieceKind;
use macroquad::prelude::*;
use ranking::{Achievement, Avatar, Banner, Frame, Tint, Unlock};

const GAP: f32 = 12.0;
const PICTURE: f32 = 50.0;
const GOAL_SIZE: f32 = 16.5;

/// What an achievement gives besides the title of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prize {
    Avatar(Avatar),
    Frame(Frame),
    Banner(Banner),
}

impl Prize {
    fn of(achievement: Achievement) -> Option<Prize> {
        let given = |unlock| unlock == Unlock::Achievement(achievement);
        let avatar = Avatar::ALL.iter().find(|a| given(a.unlock())).map(|a| Prize::Avatar(*a));
        let frame = Frame::ALL.iter().find(|f| given(f.unlock())).map(|f| Prize::Frame(*f));
        let banner = Banner::ALL.iter().find(|b| given(b.unlock())).map(|b| Prize::Banner(*b));
        avatar.or(frame).or(banner)
    }
}

/// `time` is the seconds since the page was opened.
pub fn draw(ui: &Ui, art: &Art, player: &Player, time: f32) {
    // At the right end of the page tabs.
    let right = PAGE.right();
    let count = player.stats.earned_count().to_string();
    let rest = format!(" of {} earned", Achievement::ALL.len());
    ui.text_mid(&rest, right, 278.0, 21.0, Weight::Bold, theme::MUTED, Align::Right);
    let x = right - ui.text_width(&rest, 21.0, Weight::Bold);
    ui.text_mid(&count, x, 278.0, 21.0, Weight::Bold, theme::GOLD, Align::Right);

    let size = vec2((PAGE.w - 3.0 * GAP) / 4.0, (PAGE.h - 3.0 * GAP) / 4.0);
    for (i, achievement) in Achievement::ALL.into_iter().enumerate() {
        let at = vec2((i % 4) as f32, (i / 4) as f32);
        let corner = PAGE.point() + at * (size + GAP);
        let area = Rect::new(corner.x, corner.y, size.x, size.y);
        draw_card(ui, art, player, achievement, area, grown(time, i as f32 * 0.02));
    }
}

fn draw_card(ui: &Ui, art: &Art, player: &Player, a: Achievement, area: Rect, part: f32) {
    let earned = player.stats.earned(a);
    ui.fill(area, theme::PANEL);
    let side = if earned { theme::GOLD } else { LINE };
    ui.fill(Rect::new(area.x, area.y, 5.0, area.h), side);

    let prize = Prize::of(a);
    let picture = Rect::new(area.x + 16.0, area.center().y - PICTURE / 2.0, PICTURE, PICTURE);
    draw_picture(ui, art, player, a, prize, picture);
    if !earned {
        ui.fill(
            Rect::new(picture.x - 8.0, picture.y - 8.0, PICTURE + 16.0, PICTURE + 16.0),
            theme::fade(theme::PANEL, 0.72),
        );
    }

    let x = picture.right() + 12.0;
    let width = area.right() - 8.0 - x;
    let (name, goal) =
        if earned { (theme::TEXT, theme::MUTED) } else { (theme::FAINT, theme::FAINT) };
    // A long goal takes two lines and moves everything a little closer.
    let lines = in_two(a.goal(), |text| ui.text_width(text, GOAL_SIZE, Weight::Medium) <= width);
    let two = !lines.1.is_empty();
    let (name_y, goal_y, cy) = if two { (16.0, 37.0, 72.0) } else { (21.0, 44.0, 66.0) };
    let (name_y, goal_y, cy) = (area.y + name_y, area.y + goal_y, area.y + cy);
    ui.text_mid(a.name(), x, name_y, 23.0, Weight::ExtraBold, name, Align::Left);
    ui.text_mid(lines.0, x, goal_y, GOAL_SIZE, Weight::Medium, goal, Align::Left);
    ui.text_mid(lines.1, x, goal_y + 17.0, GOAL_SIZE, Weight::Medium, goal, Align::Left);

    let gives = match prize {
        None => "Title",
        Some(Prize::Avatar(_)) => "Title and avatar",
        Some(Prize::Frame(_)) => "Title and frame",
        Some(Prize::Banner(_)) => "Title and banner",
    };
    let color = if earned { theme::GOLD } else { theme::FAINT };
    ui.text_mid(gives, x, cy, 16.0, Weight::Bold, color, Align::Left);
    if !earned && a.target() > 1 {
        let done = player.stats.progress(a);
        let label = format!("{done}/{}", a.target());
        let right = area.right() - 14.0;
        ui.text_mid(&label, right, cy, 17.0, Weight::Bold, theme::TEXT, Align::Right);
        let bar = Rect::new(area.x + 5.0, area.bottom() - 4.0, area.w - 5.0, 4.0);
        ui.fill(bar, LINE);
        let share = part * done as f32 / a.target() as f32;
        ui.fill(Rect { w: bar.w * share, ..bar }, theme::ICE);
    }
}

/// Breaks `text` at the last space before which it `fits`, if it does not fit whole.
fn in_two(text: &str, fits: impl Fn(&str) -> bool) -> (&str, &str) {
    if fits(text) {
        return (text, "");
    }
    text.rmatch_indices(' ')
        .map(|(i, _)| (&text[..i], &text[i + 1..]))
        .find(|(first, _)| fits(first))
        .unwrap_or((text, ""))
}

/// What it unlocks, or a piece that fits the name when that is only a title.
fn draw_picture(
    ui: &Ui,
    art: &Art,
    player: &Player,
    achievement: Achievement,
    prize: Option<Prize>,
    area: Rect,
) {
    match prize {
        Some(Prize::Avatar(avatar)) => art.emblems.avatar(avatar, Tint::Gold, area),
        Some(Prize::Frame(frame)) => {
            let me = &player.identity;
            let inner = Rect::new(area.x + 6.0, area.y + 6.0, area.w - 12.0, area.h - 12.0);
            art.emblems.avatar(me.avatar, me.tint, inner);
            art.emblems.frame(frame, inner);
        }
        Some(Prize::Banner(banner)) => art.emblems.banner(banner, area),
        None => {
            let kind = match achievement {
                Achievement::HorseTamer => PieceKind::Knight,
                Achievement::QueenHunter => PieceKind::Queen,
                Achievement::Stonewall => PieceKind::Rook,
                Achievement::TwoFaced => PieceKind::Bishop,
                _ => PieceKind::King,
            };
            ui.fill(area, theme::OPTION);
            art.icon(kind, area.x + 5.0, area.y + 5.0, area.w - 10.0, theme::GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let fits = |text: &str| text.len() <= 9;
        assert_eq!(in_two("Win twice", fits), ("Win twice", ""));
        assert_eq!(in_two("Win ten in a row", fits), ("Win ten", "in a row"));
        assert_eq!(in_two("Unstoppable", fits), ("Unstoppable", ""));
    }

    #[test]
    fn prizes() {
        assert_eq!(Prize::of(Achievement::Comeback), Some(Prize::Avatar(Avatar::Phoenix)));
        assert_eq!(Prize::of(Achievement::Veteran), Some(Prize::Frame(Frame::Laurel)));
        assert_eq!(Prize::of(Achievement::Clockwork), Some(Prize::Banner(Banner::Embers)));
        assert_eq!(Prize::of(Achievement::HorseTamer), None);
        // Nothing is left out because an achievement gives two things.
        let given = Achievement::ALL.into_iter().filter_map(Prize::of).count();
        let is_earned = |u: Unlock| matches!(u, Unlock::Achievement(_));
        let all = Avatar::ALL.iter().filter(|a| is_earned(a.unlock())).count()
            + Frame::ALL.iter().filter(|f| is_earned(f.unlock())).count()
            + Banner::ALL.iter().filter(|b| is_earned(b.unlock())).count();
        assert_eq!(given, all);
    }
}
