//! The end of a match: victory, defeat or draw.

use super::{color_name, rival_name, Screen};
use crate::art::{self, Art};
use crate::history::{FinishedMatch, Rival};
use crate::net::{Net, OnlineMatch};
use crate::ui::{Align, Ui, Weight};
use crate::{nav, theme};
use chess_core::{Board, Color as Side, Outcome, PieceKind};
use macroquad::prelude::*;
use macroquad::rand::RandGenerator;
use protocol::{ClientMessage, EndReason, MatchOver};
use std::cmp::Ordering;
use std::f32::consts::TAU;

/// Top of the big picture; its SVG coordinates start here.
const HERO_TOP: f32 = 108.0;

/// Your rim colour, and your rival's.
const ICE_RIM: &str = "#6FD8FF";
const RED_RIM: &str = "#FF3B57";

#[derive(Clone, Copy, PartialEq)]
enum Ending {
    Victory,
    Defeat,
    Draw,
}

impl Ending {
    fn of(done: &FinishedMatch) -> Ending {
        match done.game.outcome().and_then(Outcome::winner) {
            Some(winner) if winner == done.record.player => Ending::Victory,
            Some(_) => Ending::Defeat,
            None => Ending::Draw,
        }
    }

    fn hero_height(self) -> f32 {
        if self == Ending::Defeat {
            396.0
        } else {
            356.0
        }
    }
}

/// A triangle that bursts out of the slash.
struct Chip {
    start: Vec2,
    home: Vec2,
    radius: f32,
    angle: f32,
    /// How far it turns on its way, in radians.
    spin: f32,
    color: Color,
}

impl Chip {
    fn draw(&self, ui: &Ui, time: f32) {
        let flight = ease_out(time / 0.9);
        let sway = vec2((time * 0.7 + self.angle).sin(), (time * 0.9 + self.home.x).cos());
        let center = self.start.lerp(self.home, flight) + sway * 3.0 * flight;
        let angle = self.angle + self.spin * (1.0 - flight) + 0.12 * sway.x * flight;
        let corner =
            |turn: f32, k: f32| center + Vec2::from_angle(angle + turn) * self.radius * k * flight;
        ui.polygon(&[corner(0.0, 1.5), corner(2.2, 0.6), corner(3.9, 0.8)], self.color);
    }
}

/// The pictures of one ending, made on its first frame.
struct Scene {
    ending: Ending,
    backdrop: Texture2D,
    /// Moving kings: the fallen one, or both of a draw.
    kings: Vec<Texture2D>,
    chips: Vec<Chip>,
    sentences: [String; 2],
    facts: Vec<Fact>,
}

struct Fact {
    number: String,
    label: String,
    /// A crown in front of the number.
    crown: bool,
}

impl Fact {
    /// Space for the crown.
    const CROWN: f32 = 44.0;

    fn new(number: impl ToString, label: impl Into<String>) -> Fact {
        Fact { number: number.to_string(), label: label.into(), crown: false }
    }

    fn crowns(count: u32, label: impl Into<String>) -> Fact {
        Fact { crown: true, ..Fact::new(format!("+{count}"), label) }
    }

    fn width(&self, ui: &Ui) -> f32 {
        let number = ui.text_width(&self.number, 52.0, Weight::BlackItalic);
        let crown = if self.crown { Fact::CROWN } else { 0.0 };
        (crown + number).max(ui.text_width(&self.label, 19.0, Weight::SemiBold))
    }
}

pub struct ResultScreen {
    scene: Option<Scene>,
    /// Seconds since the screen opened.
    time: f32,
    /// What the server said about the end, for a match against a person.
    over: Option<MatchOver>,
    /// You asked for a rematch.
    asked: bool,
}

impl ResultScreen {
    /// The result of a match against the computer.
    pub fn new() -> ResultScreen {
        ResultScreen { scene: None, time: 0.0, over: None, asked: false }
    }

    pub fn online(current: &OnlineMatch) -> ResultScreen {
        ResultScreen { over: current.over.clone(), ..ResultScreen::new() }
    }

    /// `Screen::Match` means "play again" with the same setup.
    pub fn frame(
        &mut self,
        ui: &mut Ui,
        _art: &Art,
        net: &mut Net,
        done: &FinishedMatch,
    ) -> Option<Screen> {
        let over = self.over.as_ref();
        let scene = self.scene.get_or_insert_with(|| Scene::new(done, over));
        // Building the scene makes one slow frame; do not skip the motion.
        self.time += get_frame_time().min(1.0 / 30.0);
        scene.draw(ui, self.time);

        let picked = nav::nav_bar(ui, net, None);
        let button = |x: f32, w: f32| Rect::new(x, 628.0, w, 76.0);
        if self.over.is_some() {
            self.rematch_button(ui, net, button(40.0, 580.0));
            let stranger = matches!(done.record.rival, Rival::Online { .. });
            let (label, other) = if stranger {
                ("NEW OPPONENT", Screen::Online)
            } else {
                ("CHANGE TIME", Screen::Friend)
            };
            if ui.secondary_button(button(636.0, 294.0), label, 26.0) {
                return Some(other);
            }
            if ui.secondary_button(button(946.0, 294.0), "HOME", 26.0) {
                return Some(Screen::Home);
            }
            return picked;
        }
        if ui.primary_button(button(40.0, 580.0), "PLAY AGAIN", 40.0) {
            return Some(Screen::Match);
        }
        if ui.secondary_button(button(636.0, 294.0), "CHANGE RIVAL", 26.0) {
            return Some(Screen::Computer);
        }
        if ui.secondary_button(button(946.0, 294.0), "HOME", 26.0) {
            return Some(Screen::Home);
        }
        picked
    }
}

impl ResultScreen {
    /// Asks for another match, and tells what the rival thinks of it.
    fn rematch_button(&mut self, ui: &mut Ui, net: &mut Net, area: Rect) {
        let online = net.is_online();
        let Some(current) = net.current.as_ref().filter(|m| m.over.is_some()) else {
            ui.idle_button(area, "NO REMATCH", 34.0);
            return;
        };
        let label = match (online, current.rematch_off, current.rematch_offered, self.asked) {
            (false, ..) => Err("NO CONNECTION"),
            (_, true, ..) => Err("YOUR RIVAL LEFT"),
            (_, _, true, _) => Ok("ACCEPT REMATCH"),
            (_, _, _, true) => Err("WAITING FOR RIVAL"),
            _ => Ok("REMATCH"),
        };
        match label {
            Ok(label) => {
                let id = current.id;
                if ui.primary_button(area, label, 40.0) {
                    self.asked = true;
                    net.send(ClientMessage::Rematch { id });
                }
            }
            Err(label) => ui.idle_button(area, label, 34.0),
        }
    }
}

impl Scene {
    fn new(done: &FinishedMatch, over: Option<&MatchOver>) -> Scene {
        let ending = Ending::of(done);
        let fill = |side| if side == Side::White { "#F4F2FF" } else { "#14060F" };
        let (mine, theirs) = (fill(done.record.player), fill(done.record.player.other()));
        let mut kings = Vec::new();
        let picture = match ending {
            Ending::Victory => {
                // A fallen white king is dimmed: the white title lies over it.
                let fallen = if done.record.player == Side::Black { "#5B5480" } else { theirs };
                split_sides(930.0, 190.0)
                    + &art::silhouette(
                        PieceKind::Queen,
                        1010.0,
                        30.0,
                        4.2,
                        "#0C2A52",
                        "#22609E",
                        "#123A6B",
                    )
                    + r#"<g transform="translate(430 150) rotate(-68)">"#
                    + &art::silhouette(
                        PieceKind::King,
                        -225.0,
                        -215.0,
                        4.5,
                        fallen,
                        RED_RIM,
                        RED_RIM,
                    )
                    + "</g>"
                    + &art::silhouette(
                        final_piece(done),
                        690.0,
                        -40.0,
                        4.9,
                        mine,
                        ICE_RIM,
                        "#123A6B",
                    )
                    + r##"<path d="M782 0H756L656 372H708z" fill="#F4F2FF"/>"##
            }
            Ending::Defeat => {
                kings.push(king(2.0, mine, ICE_RIM));
                r##"<rect width="1280" height="396" fill="#5E1030"/><path d="M0 0H560L440 396H0z" fill="#3A0A22"/><path d="M560 0h40L480 396h-60z" fill="#FF3B57"/>"##.to_owned()
                    + &art::silhouette(
                        PieceKind::Queen,
                        980.0,
                        40.0,
                        4.4,
                        "#3A0A22",
                        "#8C1A40",
                        "#5E1030",
                    )
                    + &art::silhouette(PieceKind::King, 700.0, -20.0, 4.8, theirs, RED_RIM, RED_RIM)
            }
            Ending::Draw => {
                kings.push(king(4.4, theirs, RED_RIM));
                kings.push(king(4.4, mine, ICE_RIM));
                split_sides(736.0, 178.0)
            }
        };
        Scene {
            ending,
            backdrop: art::render(Rect::new(0.0, 0.0, 1280.0, ending.hero_height()), &picture),
            kings,
            chips: if ending == Ending::Victory { chips() } else { Vec::new() },
            sentences: sentences(done, over.map(|o| o.reason)),
            facts: over.map_or_else(|| facts(done), |over| online_facts(done, over)),
        }
    }

    fn draw(&self, ui: &Ui, time: f32) {
        let height = self.ending.hero_height();
        art::draw(&self.backdrop, Rect::new(0.0, HERO_TOP, 1280.0, height), WHITE);
        // The title is centred on `cy`; the sentences follow on one line or two.
        let (title, size, cy) = match self.ending {
            Ending::Victory => {
                for chip in &self.chips {
                    chip.draw(ui, time);
                }
                ("VICTORY", 168.0, 365.0)
            }
            Ending::Defeat => {
                self.draw_fallen_king(ui, time);
                ("DEFEAT", 150.0, 358.0)
            }
            Ending::Draw => {
                self.draw_facing_kings(ui, time);
                ("DRAW", 150.0, 371.0)
            }
        };
        // Cover what hangs out of the picture.
        let floor = HERO_TOP + height;
        ui.fill(Rect::new(0.0, floor, 1280.0, 720.0 - floor), theme::BACKGROUND);

        let slide = ease_out(time / 0.3);
        let (x, color) = (40.0 - 90.0 * (1.0 - slide), theme::fade(theme::TEXT, slide));
        ui.text_mid(title, x, cy, size, Weight::BlackItalic, color, Align::Left);

        let line = |text: &str, cy: f32| {
            ui.text_mid(text, 40.0, cy, 24.0, Weight::SemiBold, theme::TEXT, Align::Left);
        };
        let [how, who] = &self.sentences;
        if self.ending == Ending::Defeat {
            line(how, 446.0);
            line(who, 476.0);
        } else {
            line(&format!("{how} {who}"), 496.0);
        }
        self.draw_facts(ui);
    }

    /// Your king tips over its right foot and bounces once.
    fn draw_fallen_king(&self, ui: &Ui, time: f32) {
        let t = ((time - 0.35) / 0.5).max(0.0);
        let angle = if t < 1.0 {
            78.0 * t * t
        } else {
            let bounce = ((t - 1.0) / 0.5).min(1.0);
            78.0 - 7.0 * 4.0 * bounce * (1.0 - bounce)
        };
        let foot = vec3(560.6, HERO_TOP + 396.0, 0.0);
        let turn = Mat4::from_translation(foot)
            * Mat4::from_rotation_z(angle.to_radians())
            // The foot in the king's own picture, with scale 2.
            * Mat4::from_translation(vec3(-148.0, -174.0, 0.0));
        ui.with_matrix(turn, || draw_king(&self.kings[0], 0.0, 0.0, 2.0, false));
    }

    /// The kings close in on the slash from both sides.
    fn draw_facing_kings(&self, ui: &Ui, time: f32) {
        let away = 60.0 * (1.0 - ease_out(time / 0.45));
        let top = HERO_TOP - 22.0;
        draw_king(&self.kings[0], 336.0 - away, top, 4.4, false);
        draw_king(&self.kings[1], 724.0 + away, top, 4.4, true);
        let slash = [(782.0, 0.0), (756.0, 0.0), (656.0, 372.0), (708.0, 372.0)];
        ui.polygon(&slash.map(|(x, y)| vec2(x, HERO_TOP + y)), theme::TEXT);
    }

    /// The row of numbers, spread over the content width, with a line before
    /// the last one.
    fn draw_facts(&self, ui: &Ui) {
        let used: f32 = self.facts.iter().map(|fact| fact.width(ui)).sum::<f32>() + 2.0;
        let gap = (1200.0 - used) / self.facts.len() as f32;
        let mut x = 40.0;
        for (i, fact) in self.facts.iter().enumerate() {
            let last = i + 1 == self.facts.len();
            if last {
                ui.fill(Rect::new(x, 530.0, 2.0, 64.0), theme::BUTTON_BORDER);
                x += 2.0 + gap;
            }
            let color = if last { theme::TEXT } else { theme::GOLD };
            let mut left = x;
            if fact.crown {
                draw_crown(ui, vec2(x, 528.0), 34.0);
                left += Fact::CROWN;
            }
            ui.text_mid(&fact.number, left, 546.0, 52.0, Weight::BlackItalic, color, Align::Left);
            ui.text_mid(&fact.label, x, 589.0, 19.0, Weight::SemiBold, theme::MUTED, Align::Left);
            x += fact.width(ui) + gap;
        }
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// The red and the blue side with rays from `cx`, `cy`, as SVG.
fn split_sides(cx: f32, cy: f32) -> String {
    r##"<rect width="1280" height="372" fill="#5E1030"/><path d="M770 0H1280V372H670z" fill="#123A6B"/>"##.to_owned()
        + &art::rays(cx, cy, 1300.0, 22, 0.07)
}

/// A king on a transparent ground, for [`draw_king`].
fn king(scale: f32, fill: &str, rim: &str) -> Texture2D {
    let view = Rect::new(-2.0 * scale, -2.0 * scale, 104.0 * scale, 92.0 * scale);
    art::render(view, &art::silhouette(PieceKind::King, 0.0, 0.0, scale, fill, rim, rim))
}

/// Draws a [`king`] where `art::silhouette` would put it at `x`, `y`, or its
/// mirror image in the same 100x100 box.
fn draw_king(texture: &Texture2D, x: f32, y: f32, scale: f32, mirrored: bool) {
    let params = DrawTextureParams {
        dest_size: Some(vec2(104.0, 92.0) * scale),
        flip_x: mirrored,
        ..Default::default()
    };
    draw_texture_ex(texture, x - 2.0 * scale, y - 2.0 * scale, WHITE, params);
}

/// Triangles along the slash. The seed is fixed, so they always look alike.
/// None lands on the title, where a white one would spoil a letter.
fn chips() -> Vec<Chip> {
    let rng = RandGenerator::new();
    rng.srand(21);
    let colors = [theme::TEXT, theme::TEXT, theme::ICE, theme::GOLD];
    (0..80)
        .map(|_| {
            // Near enough to a normal distribution with a deviation of 70.
            let spread: f32 = (0..6).map(|_| rng.gen_range(-99.0, 99.0)).sum();
            let y = rng.gen_range(0.0, 400.0);
            Chip {
                start: vec2(719.0, HERO_TOP + 178.0),
                home: vec2(770.0 - y * 0.27 + spread, HERO_TOP + y),
                radius: rng.gen_range(4.0, 20.0),
                angle: rng.gen_range(0.0, TAU),
                spin: rng.gen_range(-5.0, 5.0),
                color: colors[rng.gen_range(0, colors.len())],
            }
        })
        .filter(|chip| chip.home.x > 610.0 || chip.home.y < 280.0)
        .collect()
}

/// The piece that gave mate, or a rook when the match ended another way.
fn final_piece(done: &FinishedMatch) -> PieceKind {
    let mate = matches!(done.game.outcome(), Some(Outcome::Checkmate { .. }));
    done.game
        .moves()
        .last()
        .filter(|_| mate)
        .and_then(|m| done.game.board().piece_at(m.mv.to))
        .map_or(PieceKind::Rook, |p| p.kind)
}

/// The sign of the Crowns, in a box of `size`.
fn draw_crown(ui: &Ui, at: Vec2, size: f32) {
    let p = |x: f32, y: f32| at + vec2(x, y) * size / 24.0;
    let gold = theme::GOLD;
    ui.polygon(&[p(2.0, 6.0), p(7.0, 11.0), p(4.0, 20.0)], gold);
    ui.polygon(&[p(7.0, 11.0), p(12.0, 3.0), p(17.0, 11.0), p(20.0, 20.0), p(4.0, 20.0)], gold);
    ui.polygon(&[p(22.0, 6.0), p(17.0, 11.0), p(20.0, 20.0)], gold);
    let base = p(4.0, 20.0);
    ui.fill(Rect::new(base.x, base.y, size * 16.0 / 24.0, size / 8.0), theme::hex(0xD9962B));
}

/// What a match on the server changed: the Crowns it paid and the new rating.
fn online_facts(done: &FinishedMatch, over: &MatchOver) -> Vec<Fact> {
    let reward = over.reward;
    let mut list = Vec::new();
    for (count, label) in [
        (reward.finish, "Finish a match"),
        (reward.win, "Win a match"),
        (reward.first_win, "First win of the day"),
    ] {
        if count > 0 {
            list.push(Fact::crowns(count, label));
        }
    }
    if list.len() > 1 {
        list.push(Fact::crowns(reward.total(), "Earned this match"));
    }
    // The usual numbers fill the rest of the row.
    let wanted = if over.rating.is_some() { 3 } else { 4 };
    let missing = wanted - list.len().min(wanted);
    list.extend(facts(done).into_iter().take(missing));
    if let Some(rating) = over.rating {
        let label = match rating.after.cmp(&rating.before) {
            Ordering::Greater => format!("Your rating, up from {}", rating.before),
            Ordering::Less => format!("Your rating, down from {}", rating.before),
            Ordering::Equal => "Your rating, unchanged".to_owned(),
        };
        list.push(Fact::new(rating.after, label));
    }
    list
}

/// How the match ended, and who played whom.
fn sentences(done: &FinishedMatch, reason: Option<EndReason>) -> [String; 2] {
    let game = &done.game;
    let rival = rival_name(&done.record.rival);
    // The last move's number, and the number of the move being thought about.
    let last = game.moves().len().div_ceil(2);
    let now = game.moves().len() / 2 + 1;
    let san = game.moves().last().map_or("", |m| m.san.as_str());

    let how = match game.outcome().unwrap_or(Outcome::Agreement) {
        Outcome::Resignation { winner } if reason == Some(EndReason::Abandoned) => {
            if winner == done.record.player {
                format!("Your rival left the match on move {now}.")
            } else {
                format!("You were disconnected for too long on move {now}.")
            }
        }
        Outcome::Checkmate { .. } => format!("Checkmate on move {last} with {san}."),
        Outcome::Resignation { winner } if winner == done.record.player => {
            format!("Your rival resigned on move {now}.")
        }
        Outcome::Resignation { .. } => format!("You resigned on move {now}."),
        Outcome::TimeOut { winner } if winner == done.record.player => {
            format!("Your rival's time ran out on move {now}.")
        }
        Outcome::TimeOut { .. } => format!("Your time ran out on move {now}."),
        Outcome::Agreement => format!("Draw by agreement on move {now}."),
        Outcome::Stalemate => format!("Stalemate on move {last} with {san}."),
        Outcome::InsufficientMaterial if game.board().insufficient_material() => {
            format!("Draw on move {last}: not enough pieces left to give checkmate.")
        }
        // Time ran out against a side that could never have won.
        Outcome::InsufficientMaterial => {
            format!("Draw on move {now}: time ran out, but a lone king cannot win.")
        }
        Outcome::ThreefoldRepetition => format!("Draw by threefold repetition on move {last}."),
        Outcome::FiftyMoves => format!("Draw by the fifty-move rule on move {last}."),
    };
    let result = match Ending::of(done) {
        Ending::Victory => "beat",
        Ending::Defeat => "lost to",
        Ending::Draw => "drew with",
    };
    [how, format!("You {result} {rival} as {}.", color_name(done.record.player))]
}

/// Your side of the match in numbers.
fn facts(done: &FinishedMatch) -> Vec<Fact> {
    let game = &done.game;
    let mine = || {
        let turns = game.positions().iter().map(Board::side_to_move);
        game.moves()
            .iter()
            .zip(turns)
            .filter(|(_, side)| *side == done.record.player)
            .map(|(m, _)| m)
    };
    let counted = |n: usize, one: &str, many: &str| Fact::new(n, if n == 1 { one } else { many });
    let balance: i32 = game
        .board()
        .pieces()
        .map(|(_, p)| if p.color == done.record.player { value(p.kind) } else { -value(p.kind) })
        .sum();
    vec![
        counted(mine().count(), "Move played", "Moves played"),
        counted(
            mine().filter(|m| m.captured.is_some()).count(),
            "Piece captured",
            "Pieces captured",
        ),
        counted(
            mine().filter(|m| m.san.ends_with(['+', '#'])).count(),
            "Check given",
            "Checks given",
        ),
        Fact::new(
            if balance == 0 { "0".to_owned() } else { format!("{balance:+}") },
            "Material at the end",
        ),
    ]
}

/// The usual worth of a piece in pawns.
fn value(kind: PieceKind) -> i32 {
    match kind {
        PieceKind::Pawn => 1,
        PieceKind::Knight | PieceKind::Bishop => 3,
        PieceKind::Rook => 5,
        PieceKind::Queen => 9,
        PieceKind::King => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::MatchRecord;
    use chess_ai::Level;
    use chess_core::{Game, Move};
    use protocol::{RatingChange, Reward};

    fn done(mut game: Game, moves: &str, player: Side) -> FinishedMatch {
        for m in moves.split_whitespace() {
            assert!(game.play(Move::parse_uci(m).unwrap()), "{m}");
        }
        // Some tests end the game afterwards, so the record is filled in here.
        let record = MatchRecord {
            ended: 0,
            rival: Rival::Computer(Level::Knight),
            player,
            minutes: None,
            seconds: 0,
            outcome: game.outcome().unwrap_or(Outcome::Agreement),
            moves: Vec::new(),
        };
        FinishedMatch { game, record }
    }

    fn from_fen(fen: &str, moves: &str) -> String {
        let game = Game::from_board(Board::from_fen(fen).unwrap());
        sentences(&done(game, moves, Side::White), None).join(" ")
    }

    const MATE: &str = "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7";

    #[test]
    fn checkmate_for_both_sides() {
        let text = |player| sentences(&done(Game::new(), MATE, player), None).join(" ");
        assert_eq!(text(Side::White), "Checkmate on move 4 with Qxf7#. You beat Knight as White.");
        assert_eq!(
            text(Side::Black),
            "Checkmate on move 4 with Qxf7#. You lost to Knight as Black."
        );
    }

    #[test]
    fn matches_ended_by_a_player_or_the_clock() {
        let how = |end: fn(&mut Game, Side), loser, player| {
            let mut done = done(Game::new(), "e2e4 e7e5 g1f3", player);
            end(&mut done.game, loser);
            sentences(&done, None)[0].clone()
        };
        use Side::{Black, White};
        assert_eq!(how(Game::resign, White, White), "You resigned on move 2.");
        assert_eq!(how(Game::resign, Black, White), "Your rival resigned on move 2.");
        assert_eq!(how(Game::time_out, Black, Black), "Your time ran out on move 2.");
        assert_eq!(how(Game::time_out, White, Black), "Your rival's time ran out on move 2.");
        assert_eq!(how(|g, _| g.agree_draw(), White, White), "Draw by agreement on move 2.");
    }

    #[test]
    fn draws_by_rule() {
        let shuffle = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        assert_eq!(
            sentences(&done(Game::new(), shuffle, Side::Black), None).join(" "),
            "Draw by threefold repetition on move 4. You drew with Knight as Black."
        );
        assert!(from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 0 1", "g6f7")
            .starts_with("Stalemate on move 1 with Qf7."));
        assert!(from_fen("7k/8/8/8/8/8/6p1/6K1 w - - 0 1", "g1g2").contains("not enough pieces"));
        assert!(from_fen("7k/8/8/8/8/8/8/R5K1 w - - 99 80", "a1a2").contains("fifty-move rule"));

        let bare = Game::from_board(Board::from_fen("7k/8/8/8/8/8/8/R5K1 w - - 0 1").unwrap());
        let mut bare = done(bare, "", Side::White);
        bare.game.time_out(Side::White);
        assert!(sentences(&bare, None)[0].contains("a lone king cannot win"));
    }

    #[test]
    fn facts_count_only_your_moves() {
        let numbers = |player| {
            let facts = facts(&done(Game::new(), MATE, player)).into_iter();
            facts.map(|f| f.number).collect::<Vec<_>>()
        };
        assert_eq!(numbers(Side::White), ["4", "1", "1", "+1"]);
        assert_eq!(numbers(Side::Black), ["3", "0", "0", "-1"]);
    }

    #[test]
    fn a_rival_who_left_is_named_as_such() {
        let mut done = done(Game::new(), "e2e4 e7e5", Side::White);
        done.game.resign(Side::Black);
        let how = |player| {
            let done = FinishedMatch {
                record: MatchRecord { player, ..done.record.clone() },
                game: done.game.clone(),
            };
            sentences(&done, Some(EndReason::Abandoned))[0].clone()
        };
        assert_eq!(how(Side::White), "Your rival left the match on move 2.");
        assert_eq!(how(Side::Black), "You were disconnected for too long on move 2.");
    }

    #[test]
    fn online_facts_show_crowns_only_when_paid() {
        let done = done(Game::new(), MATE, Side::White);
        let labels = |reward, rating| {
            let reason = EndReason::Checkmate;
            let over = MatchOver { id: 1, winner: None, reason, reward, rating };
            let facts = online_facts(&done, &over).into_iter();
            facts.map(|f| format!("{} {}", f.number, f.label)).collect::<Vec<_>>()
        };
        let rating = Some(RatingChange { before: 1200, after: 1216 });
        assert_eq!(
            labels(Reward { finish: 10, win: 25, first_win: 0 }, rating),
            [
                "+10 Finish a match",
                "+25 Win a match",
                "+35 Earned this match",
                "1216 Your rating, up from 1200"
            ]
        );
        let unpaid = labels(Reward::default(), rating);
        assert_eq!((unpaid.len(), &*unpaid[3]), (4, "1216 Your rating, up from 1200"));
        assert_eq!(labels(Reward::default(), None)[3], "+1 Material at the end");
    }
}
