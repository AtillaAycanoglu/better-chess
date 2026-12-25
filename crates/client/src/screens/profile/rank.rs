//! A ladder, online or against the computer: place, the season and the rules.

use super::{
    fit, grown, heading, matches, note, score_color, slanted, thousands, Ladder, LINE, PAGE,
};
use crate::art::Art;
use crate::emblems::tier_color;
use crate::player::{Player, TrailPoint};
use crate::screens::Screen;
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use ranking::{
    Rank, Rules, Score, SeasonResult, Standing, Tally, Tier, DIVISION_WIDTH, GRACE,
    PLACEMENT_MATCHES,
};

/// Left edges and widths of the three columns.
const PLACE: (f32, f32) = (PAGE.x, 350.0);
const MIDDLE: (f32, f32) = (434.0, 468.0);
const LADDER: (f32, f32) = (946.0, 294.0);

/// Where the lines of the chart run. The names of the ranks are to its right.
const CHART: Rect = Rect::new(MIDDLE.0, 346.0, 372.0, 194.0);

/// `time` is the seconds since the page or the ladder was opened.
pub fn draw(ui: &mut Ui, art: &Art, player: &Player, ladder: Ladder, time: f32) -> Option<Screen> {
    let online = player.online.as_ref().filter(|_| ladder == Ladder::Online);
    let standing = online.unwrap_or(&player.standing);
    let season = standing.season;
    let scores: Vec<Score> = if online.is_some() {
        let mine =
            player.online_scores.iter().filter(|(s, _)| *s == season).map(|(_, score)| *score);
        let scores: Vec<Score> = mine.collect();
        draw_online_matches(ui, &scores);
        scores
    } else {
        let trail: Vec<TrailPoint> =
            player.trail.iter().copied().filter(|p| p.season == season).collect();
        draw_chart(ui, &trail, time);
        trail.iter().map(|p| p.score).collect()
    };
    // The server does not tell about earlier seasons.
    let seasons = if online.is_some() { &[][..] } else { &player.seasons };
    let best = player.best_tier.filter(|_| online.is_none());
    draw_rules(ui, online.is_some());
    draw_ladder(ui, art, standing, !seasons.is_empty());
    draw_seasons(ui, seasons);
    draw_season(ui, standing, player.days_left_of(season), best);
    match standing.rank {
        Some(rank) => {
            draw_rank(ui, art, standing, rank, time);
            None
        }
        None => draw_placement(ui, art, standing, &scores, online.is_some()),
    }
}

/// The online matches played on this computer: the latest as boxes, and all of
/// the season counted. The server keeps the points of each to itself.
fn draw_online_matches(ui: &Ui, scores: &[Score]) {
    const COLUMNS: usize = 8;
    heading(ui, "LATEST ONLINE MATCHES", MIDDLE.0, 324.0);
    let area = Rect::new(MIDDLE.0, CHART.y, MIDDLE.1, CHART.h);
    ui.fill(area, theme::PANEL);
    if scores.is_empty() {
        let c = area.center();
        let title = Weight::BlackItalic;
        let text = "NO ONLINE MATCHES HERE YET";
        ui.text_mid(text, c.x, c.y - 14.0, 30.0, title, theme::MUTED, Align::Center);
        let text = "Matches this season on this computer will appear here.";
        note(ui, text, c.x, c.y + 20.0, Align::Center);
        return;
    }
    let mut tally = Tally::default();
    for score in scores {
        tally.add(*score);
    }
    let inner = Rect::new(area.x + 16.0, area.y + 16.0, area.w - 32.0, area.h - 32.0);
    let gap = 8.0;
    let step = (inner.w + gap) / COLUMNS as f32;
    // The newest first.
    for (i, score) in scores.iter().rev().take(2 * COLUMNS).enumerate() {
        let (column, row) = ((i % COLUMNS) as f32, (i / COLUMNS) as f32);
        let tile = Rect::new(inner.x + column * step, inner.y + row * 56.0, step - gap, 48.0);
        ui.fill(tile, score_color(*score));
        let label = match score {
            Score::Win => "W",
            Score::Draw => "D",
            Score::Loss => "L",
        };
        let c = tile.center();
        let color = theme::BACKGROUND;
        ui.text_mid(label, c.x, c.y, 28.0, Weight::BlackItalic, color, Align::Center);
    }
    let text = format!("{} won, {} drawn, {} lost", tally.wins, tally.draws, tally.losses);
    let cy = area.bottom() - 26.0;
    ui.text_mid(&text, inner.x, cy, 21.0, Weight::Bold, theme::TEXT, Align::Left);
    note(ui, "Newest first", inner.right(), cy, Align::Right);
}

/// The big emblem with a name and a line below it.
fn draw_place(ui: &Ui, art: &Art, rank: Option<Rank>, name: &str, below: &str) {
    let (x, width) = PLACE;
    art.emblems.rank(rank, Rect::new(x, 318.0, 136.0, 136.0));
    let (x, width) = (x + 154.0, width - 154.0);
    let size = fit(ui, name, 48.0, Weight::BlackItalic, width - 8.0);
    ui.text_mid(name, x, 368.0, size, Weight::BlackItalic, theme::TEXT, Align::Left);
    let color = if rank.is_some() { theme::GOLD } else { theme::MUTED };
    ui.text_mid(below, x, 411.0, 25.0, Weight::Bold, color, Align::Left);
}

fn draw_rank(ui: &Ui, art: &Art, standing: &Standing, rank: Rank, time: f32) {
    let points = standing.rating.points();
    let (x, width) = PLACE;
    draw_place(ui, art, Some(rank), &rank.to_string(), &format!("{} points", thousands(points)));

    let bar = Rect::new(x, 476.0, width, 18.0);
    ui.fill(bar, LINE);
    let part = rank.progress(points) * grown(time, 0.0);
    ui.fill(Rect { w: bar.w * part, ..bar }, tier_color(rank.tier()));
    let ahead = match rank.next() {
        Some(next) => format!("{} more points to {next}", thousands(next.floor() - points)),
        None => "You are at the top of the ladder".to_owned(),
    };
    ui.text_mid(&ahead, x, 514.0, 21.0, Weight::Bold, theme::TEXT, Align::Left);
    let safe = match rank {
        Rank::LOWEST => "You cannot fall below this rank".to_owned(),
        _ => format!("You keep {rank} down to {} points", thousands(rank.floor() - GRACE)),
    };
    note(ui, &safe, x, 541.0, Align::Left);
}

/// Before the rank is given: a box for each placement match.
fn draw_placement(
    ui: &mut Ui,
    art: &Art,
    standing: &Standing,
    scores: &[Score],
    online: bool,
) -> Option<Screen> {
    let left = standing.placement_left();
    let (x, width) = PLACE;
    let below = format!("{left} {} to go", if left == 1 { "match" } else { "matches" });
    draw_place(ui, art, None, "Unranked", &below);

    let count = PLACEMENT_MATCHES as usize;
    let gap = 8.0;
    let step = (width + gap) / count as f32;
    for i in 0..count {
        let area = Rect::new(x + i as f32 * step, 470.0, step - gap, 26.0);
        let c = area.center();
        let (back, label, color) = match scores.get(i) {
            Some(score) => {
                let label = match score {
                    Score::Win => "WIN",
                    Score::Draw => "DRAW",
                    Score::Loss => "LOSS",
                };
                (score_color(*score), label.to_owned(), theme::BACKGROUND)
            }
            // Played on another computer, so the result is not known here.
            None if i < standing.matches as usize => {
                (theme::GOLD, "PLAYED".to_owned(), theme::BACKGROUND)
            }
            None => (LINE, (i + 1).to_string(), theme::FAINT),
        };
        ui.fill(area, back);
        ui.text_mid(&label, c.x, c.y, 17.0, Weight::ExtraBold, color, Align::Center);
    }
    if online {
        note(ui, "Find an opponent from the home screen.", x, 530.0, Align::Left);
        return None;
    }
    let button = Rect::new(x, 508.0, width, 48.0);
    ui.primary_button(button, "PLAY THE COMPUTER", 26.0).then_some(Screen::Computer)
}

/// The season's name, how long it lasts and how it went so far.
fn draw_season(ui: &Ui, standing: &Standing, days_left: u64, best: Option<Tier>) {
    let (x, width) = PLACE;
    let area = Rect::new(x, 572.0, width, 124.0);
    ui.fill(area, theme::PANEL);
    let (left, right) = (x + 16.0, area.right() - 16.0);
    let name = standing.season.to_string().to_uppercase();
    ui.text_mid(&name, left, 594.0, 27.0, Weight::BlackItalic, theme::TEXT, Align::Left);
    let days = match days_left {
        1 => "1 day left".to_owned(),
        n => format!("{n} days left"),
    };
    ui.text_mid(&days, right, 594.0, 20.0, Weight::Bold, theme::ICE, Align::Right);
    let peak = standing.peak.map_or("None yet".to_owned(), |r| r.to_string());
    let count = standing.matches.to_string();
    let points = format!("{} points", thousands(standing.rating.points()));
    // The best tier ever is only known for the computer's ladder.
    let last = match (best, standing.rank) {
        (Some(tier), _) => ("Best tier ever", tier.name()),
        (None, Some(_)) => ("Rating", points.as_str()),
        (None, None) => ("Rank", "After placement"),
    };
    for (i, (label, value)) in
        [("Season peak", peak.as_str()), ("Matches this season", &count), last]
            .into_iter()
            .enumerate()
    {
        let cy = 624.0 + i as f32 * 25.0;
        note(ui, label, left, cy, Align::Left);
        ui.text_mid(value, right, cy, 20.0, Weight::Bold, theme::TEXT, Align::Right);
    }
}

/// The lowest and highest points a chart of `points` has to show.
fn chart_range(points: impl Iterator<Item = i32> + Clone) -> (i32, i32) {
    let low = points.clone().min().unwrap_or(0);
    let high = points.max().unwrap_or(0);
    // At least two divisions, so a quiet season does not look wild.
    let spare = (2 * DIVISION_WIDTH - (high - low)).max(0) / 2;
    let margin = 16 + (high - low) / 16;
    (low - spare - margin, high + spare + margin)
}

/// The ranks whose floors get a line: all in the range, or only the lowest of
/// each tier when they would be too close to read.
fn floors(low: i32, high: i32) -> Vec<Rank> {
    let inside: Vec<Rank> =
        Rank::all().skip(1).filter(|r| (low..=high).contains(&r.floor())).collect();
    if inside.len() <= 7 {
        return inside;
    }
    inside.into_iter().filter(|r| r.tier().entry() == *r).collect()
}

fn draw_chart(ui: &Ui, trail: &[TrailPoint], time: f32) {
    heading(ui, "POINTS THIS SEASON", MIDDLE.0, 324.0);
    if trail.is_empty() {
        ui.fill(Rect::new(MIDDLE.0, CHART.y, MIDDLE.1, CHART.h), theme::PANEL);
        let c = vec2(MIDDLE.0 + MIDDLE.1 / 2.0, CHART.center().y);
        let title = Weight::BlackItalic;
        ui.text_mid(
            "NO MATCHES THIS SEASON",
            c.x,
            c.y - 14.0,
            30.0,
            title,
            theme::MUTED,
            Align::Center,
        );
        note(
            ui,
            "Each match against the computer moves your points.",
            c.x,
            c.y + 20.0,
            Align::Center,
        );
        return;
    }
    ui.fill(CHART, theme::PANEL);
    let (low, high) = chart_range(trail.iter().map(|p| p.points));
    let y_of = |points: i32| CHART.bottom() - CHART.h * (points - low) as f32 / (high - low) as f32;
    for rank in floors(low, high) {
        let y = y_of(rank.floor());
        ui.fill(Rect::new(CHART.x, y - 1.0, CHART.w, 2.0), theme::PANEL_BORDER);
        // A name at the very edge stays next to the chart.
        let cy = y.clamp(CHART.y + 6.0, CHART.bottom() - 6.0);
        let color = tier_color(rank.tier());
        let name = rank.to_string();
        ui.text_mid(&name, CHART.right() + 10.0, cy, 17.0, Weight::Bold, color, Align::Left);
    }

    let inner = Rect::new(CHART.x + 12.0, CHART.y, CHART.w - 24.0, CHART.h);
    let step = inner.w / (trail.len() - 1).max(1) as f32;
    let at = |i: usize| vec2(inner.x + step * i as f32, y_of(trail[i].points));
    // The line is drawn from left to right.
    let reach = inner.x + inner.w * (time / 0.6).min(1.0);
    for i in 1..trail.len() {
        let (a, mut b) = (at(i - 1), at(i));
        if a.x >= reach {
            break;
        }
        if b.x > reach {
            b = a.lerp(b, (reach - a.x) / (b.x - a.x));
        }
        draw_line(a.x, a.y, b.x, b.y, 3.0, theme::TEXT);
    }
    // Every match gets a dot while they fit; the last one always.
    let shown = |i: usize| step >= 7.0 || i + 1 == trail.len();
    for (i, point) in trail.iter().enumerate().filter(|(i, _)| shown(*i)) {
        let p = at(i);
        if p.x <= reach {
            draw_poly(p.x, p.y, 20, 4.5, 0.0, score_color(point.score));
        }
    }

    // Under the mouse: which match it was. Otherwise what the colours mean.
    if ui.hover(CHART) {
        let i = ((ui.mouse.x - inner.x) / step).round().clamp(0.0, (trail.len() - 1) as f32);
        let i = i as usize;
        let p = at(i);
        draw_poly(p.x, p.y, 24, 8.0, 0.0, theme::TEXT);
        draw_poly(p.x, p.y, 24, 5.0, 0.0, score_color(trail[i].score));
        let label = format!("Match {}: {} points", i + 1, thousands(trail[i].points));
        let right = CHART.right();
        ui.text_mid(&label, right, 324.0, 18.0, Weight::Bold, theme::TEXT, Align::Right);
        return;
    }
    let mut x = CHART.right();
    for (score, label) in [(Score::Loss, "Loss"), (Score::Draw, "Draw"), (Score::Win, "Win")] {
        note(ui, label, x, 324.0, Align::Right);
        x -= ui.text_width(label, 18.0, Weight::Medium) + 12.0;
        draw_poly(x, 324.0, 20, 4.5, 0.0, score_color(score));
        x -= 18.0;
    }
}

fn draw_rules(ui: &Ui, online: bool) {
    heading(ui, "HOW IT WORKS", MIDDLE.0, 570.0);
    let rules = [
        format!("Play {PLACEMENT_MATCHES} placement matches to get a rank."),
        format!("You drop a rank only {GRACE} points below where it starts."),
        if online {
            "Portrait frames are earned on the computer ladder.".to_owned()
        } else {
            "Reaching a tier unlocks its frame for your portrait.".to_owned()
        },
        format!("A new season pulls your points {}% back towards", Rules::SEASON_PULL_PERCENT),
    ];
    for (i, rule) in rules.iter().enumerate() {
        let cy = 598.0 + i as f32 * 23.0;
        ui.fill(Rect::new(MIDDLE.0, cy - 3.0, 6.0, 6.0), theme::RED);
        note(ui, rule, MIDDLE.0 + 16.0, cy, Align::Left);
    }
    let start = thousands(ranking::Rating::START as i32);
    let last = format!("{start} and starts with placement matches again.");
    note(ui, &last, MIDDLE.0 + 16.0, 690.0, Align::Left);
}

/// The seven tiers with the points that open them, the highest on top.
fn draw_ladder(ui: &Ui, art: &Art, standing: &Standing, past: bool) {
    let (x, width) = LADDER;
    heading(ui, "THE LADDER", x, 324.0);
    ui.text_mid(
        "STARTS AT",
        x + width - 12.0,
        324.0,
        17.0,
        Weight::Bold,
        theme::FAINT,
        Align::Right,
    );
    // Room for past seasons below.
    let row = if past { 34.0 } else { 50.0 };
    let mine = standing.rank.map(Rank::tier);
    for (i, tier) in Tier::ALL.into_iter().rev().enumerate() {
        let area = Rect::new(x, 346.0 + i as f32 * row, width, row - 4.0);
        let cy = area.center().y;
        let here = mine == Some(tier);
        ui.fill(area, if here { theme::SELECTED } else { theme::PANEL });
        if here {
            ui.fill(Rect { w: 5.0, ..area }, theme::ICE);
        }
        let size = area.h - 4.0;
        art.emblems.rank(Some(tier.entry()), Rect::new(x + 14.0, cy - size / 2.0, size, size));
        let color = if here { theme::TEXT } else { theme::MUTED };
        ui.text_mid(tier.name(), x + 72.0, cy, 22.0, Weight::Bold, color, Align::Left);
        let from = match tier.entry() {
            Rank::LOWEST => "0".to_owned(),
            rank => thousands(rank.floor()),
        };
        let right = area.right() - 12.0;
        ui.text_mid(&from, right, cy, 21.0, Weight::Bold, color, Align::Right);
        if here {
            let tag = Rect::new(right - 106.0, cy - 11.0, 48.0, 22.0);
            slanted(ui, tag, 5.0, 5.0, theme::ICE);
            let c = tag.center();
            ui.text_mid("YOU", c.x, c.y, 16.0, Weight::ExtraBold, theme::BACKGROUND, Align::Center);
        }
    }
}

/// The last three finished seasons, the newest first.
fn draw_seasons(ui: &Ui, seasons: &[SeasonResult]) {
    if seasons.is_empty() {
        return;
    }
    let (x, width) = LADDER;
    heading(ui, "PAST SEASONS", x, 604.0);
    let right = x + width - 12.0;
    ui.text_mid("PEAK", right, 604.0, 17.0, Weight::Bold, theme::FAINT, Align::Right);
    for (i, season) in seasons.iter().rev().take(3).enumerate() {
        let cy = 631.0 + i as f32 * 26.0;
        note(ui, &season.season.to_string(), x, cy, Align::Left);
        note(ui, &matches(season.matches), x + 88.0, cy, Align::Left);
        let peak = season.peak.map_or("Unranked".to_owned(), |r| r.to_string());
        let color = season.peak.map_or(theme::FAINT, |r| tier_color(r.tier()));
        ui.text_mid(&peak, right, cy, 20.0, Weight::Bold, color, Align::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_shows_all_points_with_room() {
        for points in [vec![1200], vec![1200, 1210], vec![800, 1900, 1200]] {
            let (low, high) = chart_range(points.iter().copied());
            assert!(points.iter().all(|p| low < *p && *p < high));
            assert!(high - low >= 2 * DIVISION_WIDTH);
            assert!(!floors(low, high).is_empty());
        }
    }

    #[test]
    fn wide_charts_name_only_tiers() {
        assert_eq!(floors(890, 1070).len(), 3);
        let wide = floors(700, 2200);
        assert_eq!(wide.len(), 6);
        assert!(wide.iter().all(|r| r.tier().entry() == *r));
        assert_eq!(wide.last(), Some(&Rank::HIGHEST));
    }
}
