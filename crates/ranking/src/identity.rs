//! How a player looks to others: name, avatar, frame, title and banner.
//!
//! Every choice has a short text id for files, the server and the network.

use crate::{Achievement, Stats, Tier};
use std::fmt;

/// What it takes to use something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlock {
    Free,
    /// Reach this tier in any season.
    Rank(Tier),
    Achievement(Achievement),
}

impl Unlock {
    /// `peak` is the highest tier ever reached.
    pub fn is_open(self, stats: &Stats, peak: Option<Tier>) -> bool {
        match self {
            Unlock::Free => true,
            Unlock::Rank(tier) => peak >= Some(tier),
            Unlock::Achievement(a) => stats.earned(a),
        }
    }

    /// What the player has to do, or an empty text when free.
    pub fn goal(self) -> String {
        match self {
            Unlock::Free => String::new(),
            Unlock::Rank(tier) => format!("Reach {} against the computer", tier.name()),
            Unlock::Achievement(a) => a.goal().to_owned(),
        }
    }
}

/// An enum of choices with an id, a name and an unlock condition each. The
/// first one is the default.
macro_rules! choices {
    ($(#[$doc:meta])* $type:ident { $($item:ident $id:literal $name:literal $unlock:expr;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $type { $($item),* }

        impl $type {
            pub const ALL: &'static [$type] = &[$($type::$item),*];

            pub const fn id(self) -> &'static str {
                match self { $($type::$item => $id),* }
            }

            /// The name to show.
            pub const fn name(self) -> &'static str {
                match self { $($type::$item => $name),* }
            }

            pub fn from_id(id: &str) -> Option<$type> {
                $type::ALL.iter().copied().find(|c| c.id() == id)
            }

            pub const fn unlock(self) -> Unlock {
                match self { $($type::$item => $unlock),* }
            }
        }

        impl Default for $type {
            fn default() -> Self { $type::ALL[0] }
        }
    };
}

use Achievement as A;
use Unlock::{Achievement as Earn, Free, Rank as Reach};

choices! {
    /// The emblem on the avatar.
    Avatar {
        Pawn "pawn" "Pawn" Free;
        Knight "knight" "Knight" Free;
        Bishop "bishop" "Bishop" Free;
        Rook "rook" "Rook" Free;
        Queen "queen" "Queen" Free;
        King "king" "King" Free;
        Blade "blade" "Blade" Earn(A::FirstBlood);
        Tower "tower" "Broken Tower" Earn(A::TowerBreaker);
        Bolt "bolt" "Bolt" Earn(A::Lightning);
        Phoenix "phoenix" "Phoenix" Earn(A::Comeback);
        Skull "skull" "Skull" Earn(A::Executioner);
        Crown "crown" "Fallen Crown" Earn(A::Kingslayer);
    }
}

choices! {
    /// The colours of the avatar.
    Tint {
        Ice "ice" "Ice" Free;
        Crimson "crimson" "Crimson" Free;
        Gold "gold" "Gold" Free;
        Violet "violet" "Violet" Free;
        Emerald "emerald" "Emerald" Free;
        Copper "copper" "Copper" Free;
        Rose "rose" "Rose" Free;
        Bone "bone" "Bone" Free;
    }
}

choices! {
    /// The border around the avatar.
    Frame {
        Plain "plain" "Plain" Free;
        Squire "squire" "Squire" Reach(Tier::Squire);
        Duelist "duelist" "Duelist" Reach(Tier::Duelist);
        Vanguard "vanguard" "Vanguard" Reach(Tier::Vanguard);
        Warden "warden" "Warden" Reach(Tier::Warden);
        Champion "champion" "Champion" Reach(Tier::Champion);
        Warlord "warlord" "Warlord" Reach(Tier::Warlord);
        Sovereign "sovereign" "Sovereign" Reach(Tier::Sovereign);
        Thorns "thorns" "Thorns" Earn(A::Unstoppable);
        Laurel "laurel" "Laurel" Earn(A::Veteran);
    }
}

choices! {
    /// The picture behind the profile.
    Banner {
        Clash "clash" "Clash" Free;
        Rays "rays" "Rays" Free;
        Checker "checker" "Checker" Free;
        Shards "shards" "Shards" Earn(A::Marathoner);
        Embers "embers" "Embers" Earn(A::Clockwork);
        Throne "throne" "Throne" Reach(Tier::Champion);
    }
}

choices! {
    /// The words under the name.
    Title {
        Newcomer "newcomer" "Newcomer" Free;
        FirstBlood "first-blood" "First Blood" Earn(A::FirstBlood);
        HorseTamer "horse-tamer" "Horse Tamer" Earn(A::HorseTamer);
        TowerBreaker "tower-breaker" "Tower Breaker" Earn(A::TowerBreaker);
        QueenHunter "queen-hunter" "Queen Hunter" Earn(A::QueenHunter);
        Kingslayer "kingslayer" "Kingslayer" Earn(A::Kingslayer);
        Lightning "lightning" "Lightning" Earn(A::Lightning);
        Comeback "comeback" "Comeback" Earn(A::Comeback);
        HumbleKing "humble-king" "Humble King" Earn(A::HumbleKing);
        Clockwork "clockwork" "Clockwork" Earn(A::Clockwork);
        Marathoner "marathoner" "Marathoner" Earn(A::Marathoner);
        Stonewall "stonewall" "Stonewall" Earn(A::Stonewall);
        Unstoppable "unstoppable" "Unstoppable" Earn(A::Unstoppable);
        TwoFaced "two-faced" "Two-Faced" Earn(A::TwoFaced);
        Executioner "executioner" "Executioner" Earn(A::Executioner);
        Veteran "veteran" "Veteran" Earn(A::Veteran);
        Immortal "immortal" "Immortal" Earn(A::Immortal);
    }
}

/// Shortest and longest name, in characters.
pub const NAME_MIN: usize = 3;
pub const NAME_MAX: usize = 16;

/// A checked player name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Name {
    chars: [char; NAME_MAX],
    len: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    TooShort,
    TooLong,
    /// Has something other than letters, digits, spaces, `_`, `-` and `.`.
    BadCharacter,
    NoLetter,
}

impl NameError {
    /// What to tell the player.
    pub fn message(self) -> String {
        match self {
            NameError::TooShort => format!("Use at least {NAME_MIN} characters"),
            NameError::TooLong => format!("Use at most {NAME_MAX} characters"),
            NameError::BadCharacter => "Use letters, digits, space, _ - .".to_owned(),
            NameError::NoLetter => "Use at least one letter".to_owned(),
        }
    }
}

impl Name {
    /// Whether a name may contain `c`: Latin letters with or without accents
    /// (Turkish ones too), digits and a few signs. Other alphabets have letters
    /// that look like Latin ones and would let a player pose as another.
    pub fn allows(c: char) -> bool {
        c.is_ascii_alphanumeric()
            || matches!(c, ' ' | '_' | '-' | '.')
            || (matches!(c, '\u{C0}'..='\u{17F}') && c.is_alphabetic())
    }

    /// Checks a name. Spaces around it are dropped and those inside made single.
    pub fn new(text: &str) -> Result<Name, NameError> {
        let text = text.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
        if !text.chars().all(Name::allows) {
            return Err(NameError::BadCharacter);
        }
        let len = text.chars().count();
        if len < NAME_MIN {
            return Err(NameError::TooShort);
        }
        if len > NAME_MAX {
            return Err(NameError::TooLong);
        }
        if !text.chars().any(char::is_alphabetic) {
            return Err(NameError::NoLetter);
        }
        let mut chars = ['\0'; NAME_MAX];
        for (to, from) in chars.iter_mut().zip(text.chars()) {
            *to = from;
        }
        Ok(Name { chars, len: len as u8 })
    }
}

impl Default for Name {
    fn default() -> Self {
        Name::new("Player").expect("the default name is valid")
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.chars[..usize::from(self.len)].iter().try_for_each(|c| write!(f, "{c}"))
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self.to_string())
    }
}

/// Everything others see of a player besides the rank.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub name: Name,
    pub avatar: Avatar,
    pub tint: Tint,
    pub frame: Frame,
    pub title: Title,
    pub banner: Banner,
}

impl Identity {
    /// One line of text for the network, with tabs between the parts.
    pub fn encode(&self) -> String {
        [
            self.name.to_string().as_str(),
            self.avatar.id(),
            self.tint.id(),
            self.frame.id(),
            self.title.id(),
            self.banner.id(),
        ]
        .join("\t")
    }

    /// Reads [`Identity::encode`]. An id this version does not know becomes the
    /// default, but a bad name is an error: a server should turn it away.
    pub fn decode(text: &str) -> Result<Identity, NameError> {
        let mut parts = text.split('\t');
        let name = Name::new(parts.next().unwrap_or_default())?;
        let mut id = || parts.next().unwrap_or_default();
        Ok(Identity {
            name,
            avatar: Avatar::from_id(id()).unwrap_or_default(),
            tint: Tint::from_id(id()).unwrap_or_default(),
            frame: Frame::from_id(id()).unwrap_or_default(),
            title: Title::from_id(id()).unwrap_or_default(),
            banner: Banner::from_id(id()).unwrap_or_default(),
        })
    }

    /// This identity with everything the player has not earned set back to the
    /// default.
    #[must_use]
    pub fn earned_only(self, stats: &Stats, peak: Option<Tier>) -> Identity {
        fn keep<T: Default>(choice: T, open: bool) -> T {
            if open {
                choice
            } else {
                T::default()
            }
        }
        let open = |unlock: Unlock| unlock.is_open(stats, peak);
        Identity {
            name: self.name,
            avatar: keep(self.avatar, open(self.avatar.unlock())),
            tint: keep(self.tint, open(self.tint.unlock())),
            frame: keep(self.frame, open(self.frame.unlock())),
            title: keep(self.title, open(self.title.unlock())),
            banner: keep(self.banner, open(self.banner.unlock())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let ok = |text: &str| Name::new(text).unwrap().to_string();
        assert_eq!(ok("  Atı   Çağrı "), "Atı Çağrı");
        assert_eq!(ok("x_X.9-abcdefghij"), "x_X.9-abcdefghij");
        assert_eq!(Name::new(" ab "), Err(NameError::TooShort));
        assert_eq!(Name::new("abcdefghijklmnopq"), Err(NameError::TooLong));
        assert_eq!(Name::new("1234"), Err(NameError::NoLetter));
        // A Cyrillic letter, a tab, a zero-width space and a multiplication sign.
        for bad in ["Аnna", "a\tbc", "ab\u{200B}c", "a×bc"] {
            assert_eq!(Name::new(bad), Err(NameError::BadCharacter), "{bad:?}");
        }
    }

    #[test]
    fn ids_are_unique_and_read_back() {
        macro_rules! check {
            ($($type:ident)*) => {$(
                for &c in $type::ALL {
                    assert_eq!($type::from_id(c.id()), Some(c));
                }
                assert_eq!($type::default().unlock(), Unlock::Free);
            )*};
        }
        check!(Avatar Tint Frame Title Banner);
    }

    #[test]
    fn titles_carry_the_names_of_their_achievements() {
        for &title in &Title::ALL[1..] {
            let Unlock::Achievement(a) = title.unlock() else { panic!("{title:?}") };
            assert_eq!(title.name(), a.name());
        }
        assert_eq!(Title::ALL.len(), Achievement::ALL.len() + 1);
    }

    #[test]
    fn text_round_trip() {
        let identity = Identity {
            name: Name::new("Şah Mat").unwrap(),
            avatar: Avatar::Skull,
            tint: Tint::Rose,
            frame: Frame::Thorns,
            title: Title::Kingslayer,
            banner: Banner::Embers,
        };
        assert_eq!(Identity::decode(&identity.encode()), Ok(identity));
        let old = Identity::decode("Anna\tunicorn").unwrap();
        assert_eq!(old, Identity { name: Name::new("Anna").unwrap(), ..Identity::default() });
        assert!(Identity::decode("").is_err());
        assert_eq!(
            identity.earned_only(&Stats::default(), None),
            Identity { name: identity.name, tint: Tint::Rose, ..Identity::default() }
        );
    }

    #[test]
    fn rank_unlocks() {
        let open = |peak| Frame::Warden.unlock().is_open(&Stats::default(), peak);
        assert!(!open(None) && !open(Some(Tier::Vanguard)));
        assert!(open(Some(Tier::Warden)) && open(Some(Tier::Sovereign)));
    }
}
