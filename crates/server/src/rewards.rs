//! What a rated match pays. The amounts are in `protocol`'s catalogue.

use protocol::{
    Reward, CROWNS_FINISH, CROWNS_FIRST_WIN, CROWNS_WIN, MIN_PAID_PLIES, PAID_MATCHES_PER_DAY,
};

/// Matches of the same two players that pay and change ratings on one day. They
/// could otherwise trade wins by rematches all day.
pub const COUNTED_MATCHES_PER_PAIR: u32 = 3;

/// Everything that decides the reward of one player.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub plies: usize,
    pub won: bool,
    /// Lost by not coming back.
    pub abandoned: bool,
    /// Matches that have paid this player today.
    pub paid_today: u32,
    /// Rated matches these two have finished today, without this one.
    pub pair_today: u32,
    pub won_today: bool,
}

pub fn reward(case: Case) -> Reward {
    if case.plies < MIN_PAID_PLIES
        || case.abandoned
        || case.paid_today >= PAID_MATCHES_PER_DAY
        || case.pair_today >= COUNTED_MATCHES_PER_PAIR
    {
        return Reward::default();
    }
    let when = |yes: bool, crowns| if yes { crowns } else { 0 };
    Reward {
        finish: CROWNS_FINISH,
        win: when(case.won, CROWNS_WIN),
        first_win: when(case.won && !case.won_today, CROWNS_FIRST_WIN),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_limit_counts() {
        let win = Case {
            plies: MIN_PAID_PLIES,
            won: true,
            abandoned: false,
            paid_today: PAID_MATCHES_PER_DAY - 1,
            pair_today: COUNTED_MATCHES_PER_PAIR - 1,
            won_today: false,
        };
        assert_eq!(reward(win).total(), CROWNS_FINISH + CROWNS_WIN + CROWNS_FIRST_WIN);
        assert_eq!(reward(Case { won_today: true, ..win }).total(), CROWNS_FINISH + CROWNS_WIN);
        assert_eq!(reward(Case { won: false, ..win }).total(), CROWNS_FINISH);
        for nothing in [
            Case { plies: MIN_PAID_PLIES - 1, ..win },
            Case { won: false, abandoned: true, ..win },
            Case { paid_today: PAID_MATCHES_PER_DAY, ..win },
            Case { pair_today: COUNTED_MATCHES_PER_PAIR, ..win },
        ] {
            assert_eq!(reward(nothing).total(), 0, "{nothing:?}");
        }
    }
}
