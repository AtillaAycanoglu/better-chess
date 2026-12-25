//! One match: its moves, clocks and draw offers. Who hears about it is the
//! hub's business.

use chess_core::{Color, Game, Move, Outcome};
use protocol::{
    EndReason, MatchId, MatchOver, MatchState, PlayerCard, PlayerId, FIRST_MOVE_SECONDS,
    RECONNECT_SECONDS,
};
use ranking::Standing;

const FIRST_MOVE_MS: u64 = FIRST_MOVE_SECONDS as u64 * 1000;
const RECONNECT_MS: u64 = RECONNECT_SECONDS as u64 * 1000;

/// Connections lost this close together have most likely the same cause, such as
/// a restarted proxy.
const TOGETHER_MS: u64 = 2_000;

pub const COLORS: [Color; 2] = [Color::White, Color::Black];

/// How a match ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub winner: Option<Color>,
    pub reason: EndReason,
}

impl Ending {
    const ABORTED: Ending = Ending { winner: None, reason: EndReason::Aborted };
}

impl From<Outcome> for Ending {
    fn from(outcome: Outcome) -> Ending {
        let reason = match outcome {
            Outcome::Checkmate { .. } => EndReason::Checkmate,
            Outcome::Resignation { .. } => EndReason::Resignation,
            Outcome::TimeOut { .. } => EndReason::TimeOut,
            Outcome::Agreement => EndReason::Agreement,
            Outcome::Stalemate => EndReason::Stalemate,
            Outcome::InsufficientMaterial => EndReason::InsufficientMaterial,
            Outcome::ThreefoldRepetition => EndReason::ThreefoldRepetition,
            Outcome::FiftyMoves => EndReason::FiftyMoves,
        };
        Ending { winner: outcome.winner(), reason }
    }
}

/// What is left of a match after its end. Arrays hold white first.
#[derive(Clone, Debug)]
pub struct Over {
    pub at: u64,
    /// What each player was or will be told.
    pub told: [MatchOver; 2],
    /// Whether the player's client has the result.
    pub seen: [bool; 2],
    pub wants_rematch: [bool; 2],
    /// Somebody has left, so there will be no rematch.
    pub rematch_off: bool,
}

/// A running match, or a finished one that somebody still looks at. All
/// times are in milliseconds of the hub's clock.
#[derive(Clone, Debug)]
pub struct Room {
    pub id: MatchId,
    pub players: [PlayerId; 2],
    pub minutes: u32,
    pub rated: bool,
    /// How the players stood before the match.
    pub standings: [Standing; 2],
    /// Unix seconds, for the log.
    pub started: u64,
    pub game: Game,
    /// What each side had left when the current turn began.
    clocks: [u64; 2],
    turn_since: u64,
    pub draw_offer: Option<Color>,
    /// Each side can offer a draw once between two moves of its own.
    may_offer: [bool; 2],
    /// Since when each player's connection has been gone.
    pub away: [Option<u64>; 2],
    pub over: Option<Over>,
}

impl Room {
    pub fn new(
        id: MatchId,
        [white, black]: [&PlayerCard; 2],
        minutes: u32,
        rated: bool,
        now: u64,
        started: u64,
    ) -> Room {
        Room {
            id,
            players: [white.id, black.id],
            standings: [white.standing, black.standing],
            minutes,
            rated,
            started,
            game: Game::new(),
            clocks: [u64::from(minutes) * 60_000; 2],
            turn_since: now,
            draw_offer: None,
            may_offer: [true; 2],
            away: [None; 2],
            over: None,
        }
    }

    pub fn color_of(&self, player: PlayerId) -> Color {
        if self.players[0] == player {
            Color::White
        } else {
            Color::Black
        }
    }

    pub fn rival_of(&self, player: PlayerId) -> PlayerId {
        self.players[self.color_of(player).other().index()]
    }

    fn turn(&self) -> Color {
        self.game.board().side_to_move()
    }

    pub fn both_moved(&self) -> bool {
        self.game.moves().len() >= 2
    }

    /// Milliseconds left right now. No clock runs before White's first move.
    fn left(&self, now: u64) -> [u64; 2] {
        let mut left = self.clocks;
        if self.over.is_none() && !self.game.moves().is_empty() {
            let running = &mut left[self.turn().index()];
            *running = running.saturating_sub(now.saturating_sub(self.turn_since));
        }
        left
    }

    pub fn clocks(&self, now: u64) -> [u32; 2] {
        self.left(now).map(|ms| ms as u32)
    }

    pub fn uci_moves(&self) -> Vec<String> {
        self.game.moves().iter().map(|played| played.mv.to_string()).collect()
    }

    pub fn state(&self, you: Color, rival: PlayerCard, now: u64) -> MatchState {
        let rival = PlayerCard { standing: self.standings[you.other().index()], ..rival };
        MatchState {
            id: self.id,
            you: you.into(),
            rival,
            minutes: self.minutes,
            rated: self.rated,
            moves: self.uci_moves(),
            clocks: self.clocks(now),
            draw_offer: self.draw_offer.map(Into::into),
            rival_connected: self.away[you.other().index()].is_none(),
        }
    }

    /// Plays a move if it is legal and it is that side's turn.
    pub fn play(&mut self, color: Color, ply: u32, uci: &str, now: u64) -> bool {
        let left = self.left(now);
        let in_order = ply as usize == self.game.moves().len() && color == self.turn();
        if !in_order || !Move::parse_uci(uci).is_some_and(|mv| self.game.play(mv)) {
            return false;
        }
        self.clocks = left;
        self.turn_since = now;
        // An offer stands until the other side answers or moves. If it ended with
        // the move of the side that made it, an acceptance already on its way
        // would turn into a new offer.
        if self.draw_offer == Some(color.other()) {
            self.draw_offer = None;
        }
        self.may_offer[color.index()] = true;
        true
    }

    /// Records an offer. `false` if this side has to make a move first. Before
    /// both have moved there is no result to agree on.
    pub fn offer_draw(&mut self, color: Color) -> bool {
        let may = &mut self.may_offer[color.index()];
        if !*may || self.game.moves().len() < 2 {
            return false;
        }
        *may = false;
        self.draw_offer = Some(color);
        true
    }

    /// The ending that time has brought by now, if any.
    pub fn due(&mut self, now: u64) -> Option<Ending> {
        if self.over.is_some() {
            return None;
        }
        if !self.both_moved() && now.saturating_sub(self.turn_since) >= FIRST_MOVE_MS {
            return Some(Ending::ABORTED);
        }
        if self.left(now)[self.turn().index()] == 0 {
            if self.vanished_together() {
                return Some(Ending::ABORTED);
            }
            self.game.time_out(self.turn());
            return self.game.outcome().map(Ending::from);
        }
        let first_gone = COLORS
            .into_iter()
            .filter(|c| self.away[c.index()].is_some())
            .min_by_key(|c| self.away[c.index()])?;
        let since = self.away[first_gone.index()]?;
        (now.saturating_sub(since) >= RECONNECT_MS).then(|| {
            if self.vanished_together() {
                Ending::ABORTED
            } else {
                self.lost_by(first_gone, EndReason::Abandoned)
            }
        })
    }

    /// Whether both players are gone and neither can be said to have left first.
    fn vanished_together(&self) -> bool {
        matches!(self.away, [Some(white), Some(black)] if white.abs_diff(black) <= TOGETHER_MS)
    }

    /// `loser` gives up in some way. Before both have moved nobody loses.
    pub fn lost_by(&self, loser: Color, reason: EndReason) -> Ending {
        if self.both_moved() {
            Ending { winner: Some(loser.other()), reason }
        } else {
            Ending::ABORTED
        }
    }

    /// Stops the clocks for good.
    pub fn close(&mut self, now: u64, told: [MatchOver; 2]) {
        self.clocks = self.left(now);
        self.draw_offer = None;
        let rematch_off = self.away.iter().any(Option::is_some);
        self.over =
            Some(Over { at: now, told, seen: [false; 2], wants_rematch: [false; 2], rematch_off });
    }
}
