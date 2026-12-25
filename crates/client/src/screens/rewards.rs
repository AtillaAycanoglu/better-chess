//! What a match brought, on the result screen: the move on the ladder and new
//! achievements.

use super::profile::{achievement_picture, fit, grown, slanted, thousands, LINE};
use crate::art::Art;
use crate::emblems::tier_color;
use crate::player::News;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use ranking::{Change, Identity, Rank, PLACEMENT_MATCHES};

/// Where the ladder is drawn, at the right end of the row of numbers.
const LADDER: Rect = Rect::new(800.0, 516.0, 440.0, 100.0);
/// When the points start to count and how long that takes.
const START: f32 = 0.7;
const COUNTING: f32 = 0.9;
/// How many achievement cards fit over the picture.
const MAX_CARDS: usize = 3;

/// The width left for the row of numbers from x 40.
pub fn facts_width(news: &News) -> f32 {
    if news.change.is_some() {
        LADDER.x - 40.0 - 28.0
    } else {
        1200.0
    }
}

/// Draws everything `news` holds. Returns whether the player clicked on it.
pub fn draw(ui: &mut Ui, art: &Art, news: &News, identity: &Identity, time: f32) -> bool {
    let mut clicked = false;
    if let Some(change) = &news.change {
        draw_ladder(ui, art, change, news.new_tier.is_some(), time);
        clicked |= ui.click(LADDER);
    }
    clicked | draw_cards(ui, art, news, identity, time)
}

fn draw_ladder(ui: &Ui, art: &Art, change: &Change, new_frame: bool, time: f32) {
    let hover = ui.hover(LADDER);
    ui.fill(LADDER, if hover { theme::OPTION } else { theme::PANEL });
    let (before, after) = (&change.before, &change.after);
    let x = LADDER.x + 116.0;
    let right = LADDER.right() - 16.0;
    let emblem = Rect::new(LADDER.x + 14.0, LADDER.y + 6.0, 88.0, 88.0);

    let Some(rank) = after.rank else {
        art.emblems.rank(None, emblem);
        let label = |text: &str, y, size, weight, color| {
            ui.text_mid(text, x, LADDER.y + y, size, weight, color, Align::Left);
        };
        label("PLACEMENT", 24.0, 30.0, Weight::BlackItalic, theme::TEXT);
        let left = after.placement_left();
        let more = if left == 1 { "1 more match".into() } else { format!("{left} more matches") };
        label(&format!("{more} to get your rank"), 50.0, 18.0, Weight::Medium, theme::MUTED);
        for i in 0..PLACEMENT_MATCHES {
            let area = Rect::new(x + i as f32 * 62.0, LADDER.y + 70.0, 56.0, 12.0);
            ui.fill(area, LINE);
            let part = match (i + 1).cmp(&after.matches) {
                std::cmp::Ordering::Less => 1.0,
                std::cmp::Ordering::Equal => grown(time, START),
                std::cmp::Ordering::Greater => 0.0,
            };
            ui.fill(Rect { w: area.w * part, ..area }, theme::GOLD);
        }
        return;
    };

    // The points count from the old to the new number; the rank changes when
    // they arrive.
    let t = ((time - START) / COUNTING).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let (old, new) = (before.rating.points(), after.rating.points());
    let points = old + ((new - old) as f32 * t).round() as i32;
    let arrived = t >= 1.0;
    let shown = if arrived { Some(rank) } else { before.rank };

    let since = time - START - COUNTING;
    let grow = if arrived && before.rank != after.rank {
        1.0 + 0.25 * (1.0 - (since / 0.3).min(1.0)).powi(2)
    } else {
        1.0
    };
    let size = emblem.w * grow;
    let corner = emblem.center() - Vec2::splat(size / 2.0);
    art.emblems.rank(shown, Rect::new(corner.x, corner.y, size, size));

    let top = LADDER.y + 24.0;
    let news = headline(change, new_frame).filter(|_| arrived);
    let name = match (shown, news) {
        (Some(rank), _) => rank.to_string(),
        (None, _) => "Placement".to_owned(),
    };
    let score = signed(change.points());
    let score_width = ui.text_width(&score, 34.0, Weight::BlackItalic) + 12.0;
    let size = fit(ui, &name, 32.0, Weight::BlackItalic, right - x - score_width);
    ui.text_mid(&name, x, top, size, Weight::BlackItalic, theme::TEXT, Align::Left);
    // The placement jumps around on purpose; its numbers would only confuse.
    if !change.placed() {
        let color = match change.points() {
            1.. => theme::ICE,
            0 => theme::MUTED,
            _ => theme::RED,
        };
        let shown = theme::fade(color, grown(time, START));
        ui.text_mid(&score, right, top, 34.0, Weight::BlackItalic, shown, Align::Right);
    }

    let bar = Rect::new(x, LADDER.y + 44.0, right - x, 12.0);
    ui.fill(bar, LINE);
    if let Some(rank) = shown {
        let part = rank.progress(points);
        ui.fill(Rect { w: bar.w * part, ..bar }, tier_color(rank.tier()));
    }

    let cy = LADDER.y + 76.0;
    match news {
        Some((text, good)) => {
            let color = if good { theme::GOLD } else { theme::RED };
            let width = ui.text_width(text, 19.0, Weight::Black) + 28.0;
            slanted(ui, Rect::new(x, cy - 13.0, width, 26.0), 0.0, 7.0, color);
            ui.text_mid(text, x + 10.0, cy, 19.0, Weight::Black, theme::ON_RED, Align::Left);
        }
        None if shown.is_some() => {
            let text = format!("{} points", thousands(points));
            ui.text_mid(&text, x, cy, 19.0, Weight::Bold, theme::GOLD, Align::Left);
            let next = to_next(rank, new);
            ui.text_mid(&next, right, cy, 18.0, Weight::Medium, theme::MUTED, Align::Right);
        }
        None => {}
    }
}

/// What to announce, and whether it is good news.
fn headline(change: &Change, new_frame: bool) -> Option<(&'static str, bool)> {
    if change.placed() {
        Some(("YOUR RANK IS SET", true))
    } else if change.promoted() && new_frame {
        Some(("NEW TIER, NEW FRAME", true))
    } else if change.promoted() {
        Some(("PROMOTED", true))
    } else if change.demoted() {
        Some(("RANK LOST", false))
    } else {
        None
    }
}

/// `35 to Champion III`.
fn to_next(rank: Rank, points: i32) -> String {
    match rank.next() {
        Some(next) => format!("{} to {next}", next.floor() - points),
        None => "The highest rank".to_owned(),
    }
}

/// `+12`, `-9` or `+0`.
fn signed(n: i32) -> String {
    format!("{n:+}")
}

/// New achievements slide in over the picture. Returns whether one was clicked.
fn draw_cards(ui: &mut Ui, art: &Art, news: &News, identity: &Identity, time: f32) -> bool {
    let mut clicked = false;
    let size = vec2(330.0, 74.0);
    for (i, &achievement) in news.earned.iter().take(MAX_CARDS).enumerate() {
        let part = grown(time, 1.0 + i as f32 * 0.35);
        if part == 0.0 {
            continue;
        }
        let x = 1280.0 - (size.x + 20.0) * part;
        let area = Rect::new(x, 128.0 + i as f32 * (size.y + 10.0), size.x, size.y);
        ui.fill(area, if ui.hover(area) { theme::OPTION } else { theme::BACKGROUND });
        ui.fill(Rect::new(x, area.y, 5.0, area.h), theme::GOLD);
        let picture = Rect::new(x + 17.0, area.y + 12.0, 50.0, 50.0);
        achievement_picture(ui, art, identity, achievement, picture);
        let left = picture.right() + 13.0;
        let small = "ACHIEVEMENT EARNED";
        ui.text_mid(small, left, area.y + 15.0, 15.0, Weight::Bold, theme::GOLD, Align::Left);
        let name = achievement.name();
        ui.text_mid(name, left, area.y + 36.0, 24.0, Weight::ExtraBold, theme::TEXT, Align::Left);
        // More than fit are named on the last card.
        let hidden = news.earned.len().saturating_sub(MAX_CARDS);
        let goal = if i + 1 == MAX_CARDS && hidden > 0 {
            format!("and {hidden} more in your profile")
        } else {
            achievement.goal().to_owned()
        };
        let goal_size = fit(ui, &goal, 17.0, Weight::Medium, area.right() - left - 10.0);
        ui.text_mid(
            &goal,
            left,
            area.y + 58.0,
            goal_size,
            Weight::Medium,
            theme::MUTED,
            Align::Left,
        );
        clicked |= ui.click(area);
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use ranking::{Rating, Score, Season, Standing};

    fn standing(points: f64) -> Standing {
        let mut standing = Standing::new(Season(1));
        for _ in 0..PLACEMENT_MATCHES {
            standing.record(Rating::fixed(points), Score::Draw);
        }
        standing.rating = Rating { value: points, deviation: Rating::MIN_DEVIATION };
        standing.rank = Some(Rank::for_points(standing.rating.points()));
        standing.peak = standing.rank;
        standing
    }

    #[test]
    fn announcements() {
        let play = |points: f64, score| {
            let change = standing(points).record(Rating::fixed(points), score);
            headline(&change, false).map(|(text, _)| text)
        };
        assert_eq!(play(1138.0, Score::Win), Some("PROMOTED"));
        assert_eq!(play(1145.0, Score::Win), None);
        // Falling below the floor is forgiven at first.
        assert_eq!(play(1145.0, Score::Loss), None);
        let mut placing = Standing::new(Season(1));
        let last = (0..5).map(|_| placing.record(Rating::fixed(1000.0), Score::Win)).last();
        assert_eq!(headline(&last.unwrap(), true), Some(("YOUR RANK IS SET", true)));
    }

    #[test]
    fn distance_to_the_next_rank() {
        assert_eq!(to_next(Rank::for_points(1573), 1573), "47 to Champion III");
        assert_eq!(to_next(Rank::HIGHEST, 2200), "The highest rank");
        assert_eq!([signed(12), signed(-9), signed(0)], ["+12", "-9", "+0"]);
    }
}
