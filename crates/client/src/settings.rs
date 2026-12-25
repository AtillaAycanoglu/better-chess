//! What the player has chosen, and keeping it on disk between runs.
//!
//! The file has one `name = value` per line. Lines that are missing, unknown
//! or damaged fall back to the default on their own, so a file from another
//! version of the game never costs the player the rest of the settings.

use crate::screens::{MatchSetup, OnlineSetup, SideChoice};
use crate::theme::{EffectStyle, Loadout, BOARDS, PIECE_SETS};
use chess_ai::Level;
use protocol::SideWish;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// The window sizes on offer, in pixels and with the window bar.
pub const WINDOW_SIZES: [(u32, u32); 3] = [(1280, 720), (1600, 900), (1920, 1080)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectLevel {
    Full,
    /// Only the squares light up, with a short trail.
    Reduced,
    Off,
}

/// The player's own answer to "How well do you play?".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skill {
    New,
    KnowsRules,
    PlaysOften,
}

impl Skill {
    /// The rival suggested to a player of this skill.
    pub const fn rival(self) -> Level {
        match self {
            Skill::New => Level::Pawn,
            Skill::KnowsRules => Level::Knight,
            Skill::PlaysOften => Level::Queen,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Index into `WINDOW_SIZES`.
    pub window_size: usize,
    /// Volumes from 0 to 100.
    pub music: u8,
    pub sounds: u8,
    pub skill: Skill,
    pub effects: EffectLevel,
    pub screen_shake: bool,
    pub legal_moves: bool,
    pub coordinates: bool,
    pub confirm_resign: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            window_size: 0,
            music: 60,
            sounds: 80,
            skill: Skill::KnowsRules,
            effects: EffectLevel::Full,
            screen_shake: true,
            legal_moves: true,
            coordinates: true,
            confirm_resign: true,
        }
    }
}

/// Everything that is kept between runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    /// Whether the player has said how well they play. Until then the Welcome
    /// screen asks at every start.
    pub answered: bool,
    pub settings: Settings,
    pub loadout: Loadout,
    pub setup: MatchSetup,
    pub online: OnlineSetup,
}

const SIZE_NAMES: [(&str, usize); 3] = [("1280x720", 0), ("1600x900", 1), ("1920x1080", 2)];
const SKILLS: [(&str, Skill); 3] =
    [("new", Skill::New), ("rules", Skill::KnowsRules), ("often", Skill::PlaysOften)];
const EFFECT_LEVELS: [(&str, EffectLevel); 3] =
    [("full", EffectLevel::Full), ("reduced", EffectLevel::Reduced), ("off", EffectLevel::Off)];
const SWITCH: [(&str, bool); 2] = [("on", true), ("off", false)];
const STYLES: [(&str, EffectStyle); 3] = [
    ("spark", EffectStyle::Spark),
    ("ice-shatter", EffectStyle::IceShatter),
    ("ink-splash", EffectStyle::InkSplash),
];
const LEVELS: [(&str, Level); 5] = [
    ("pawn", Level::Pawn),
    ("knight", Level::Knight),
    ("rook", Level::Rook),
    ("queen", Level::Queen),
    ("king", Level::King),
];
const SIDES: [(&str, SideChoice); 3] =
    [("white", SideChoice::White), ("black", SideChoice::Black), ("random", SideChoice::Random)];
const TIMES: [(&str, Option<u32>); 4] =
    [("none", None), ("5", Some(5)), ("10", Some(10)), ("30", Some(30))];

const ONLINE_TIMES: [(&str, u32); 4] = [("3", 3), ("5", 5), ("10", 10), ("30", 30)];
const WISHES: [(&str, SideWish); 3] =
    [("white", SideWish::White), ("black", SideWish::Black), ("random", SideWish::Random)];

/// Sets `target` to the value called `name`, if there is one.
fn pick<T: Copy>(names: &[(&str, T)], name: &str, target: &mut T) {
    if let Some(&(_, value)) = names.iter().find(|(n, _)| *n == name) {
        *target = value;
    }
}

fn name_of<T: Copy + PartialEq>(names: &[(&'static str, T)], value: T) -> String {
    let found = names.iter().find(|(_, v)| *v == value);
    found.map_or("", |(name, _)| name).to_owned()
}

fn pick_volume(text: &str, target: &mut u8) {
    if let Ok(volume) = text.parse::<u8>() {
        *target = volume.min(100);
    }
}

impl Profile {
    fn parse(text: &str) -> Profile {
        let mut profile = Profile::default();
        let Profile { answered, settings: s, loadout, setup, online } = &mut profile;
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            match name.trim() {
                "window-size" => pick(&SIZE_NAMES, value, &mut s.window_size),
                "music-volume" => pick_volume(value, &mut s.music),
                "sound-volume" => pick_volume(value, &mut s.sounds),
                // Older versions always wrote this line, so their players are
                // not asked and keep the rival they had picked.
                "skill" => {
                    *answered = SKILLS.iter().any(|(name, _)| *name == value);
                    pick(&SKILLS, value, &mut s.skill);
                }
                "move-effects" => pick(&EFFECT_LEVELS, value, &mut s.effects),
                "screen-shake" => pick(&SWITCH, value, &mut s.screen_shake),
                "legal-moves" => pick(&SWITCH, value, &mut s.legal_moves),
                "coordinates" => pick(&SWITCH, value, &mut s.coordinates),
                "confirm-resign" => pick(&SWITCH, value, &mut s.confirm_resign),
                "effect" => pick(&STYLES, value, &mut loadout.effect),
                "pieces" => {
                    let found = PIECE_SETS.iter().position(|skin| skin.name == value);
                    loadout.pieces = found.unwrap_or(loadout.pieces);
                }
                "board" => {
                    let found = BOARDS.iter().position(|skin| skin.name == value);
                    loadout.board = found.unwrap_or(loadout.board);
                }
                "rival" => pick(&LEVELS, value, &mut setup.level),
                "side" => pick(&SIDES, value, &mut setup.side),
                "minutes" => pick(&TIMES, value, &mut setup.minutes),
                "online-minutes" => pick(&ONLINE_TIMES, value, &mut online.minutes),
                "friend-side" => pick(&WISHES, value, &mut online.side),
                _ => {}
            }
        }
        profile
    }

    fn to_text(self) -> String {
        let Profile { answered, settings: s, loadout, setup, online } = self;
        // Written only once it is a real answer, not the default.
        let skill = if answered { name_of(&SKILLS, s.skill) } else { String::new() };
        [
            ("window-size", name_of(&SIZE_NAMES, s.window_size)),
            ("music-volume", s.music.to_string()),
            ("sound-volume", s.sounds.to_string()),
            ("skill", skill),
            ("move-effects", name_of(&EFFECT_LEVELS, s.effects)),
            ("screen-shake", name_of(&SWITCH, s.screen_shake)),
            ("legal-moves", name_of(&SWITCH, s.legal_moves)),
            ("coordinates", name_of(&SWITCH, s.coordinates)),
            ("confirm-resign", name_of(&SWITCH, s.confirm_resign)),
            ("effect", name_of(&STYLES, loadout.effect)),
            ("pieces", PIECE_SETS[loadout.pieces].name.to_owned()),
            ("board", BOARDS[loadout.board].name.to_owned()),
            ("rival", name_of(&LEVELS, setup.level)),
            ("side", name_of(&SIDES, setup.side)),
            ("minutes", name_of(&TIMES, setup.minutes)),
            ("online-minutes", name_of(&ONLINE_TIMES, online.minutes)),
            ("friend-side", name_of(&WISHES, online.side)),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name} = {value}\n"))
        .collect()
    }

    /// The saved profile, or the defaults on the first run.
    pub fn load() -> Profile {
        let text = file("settings.txt").and_then(|path| fs::read(path).ok()).unwrap_or_default();
        Profile::parse(&String::from_utf8_lossy(&text))
    }

    pub fn save(self) -> io::Result<()> {
        let path = file("settings.txt").ok_or(io::ErrorKind::NotFound)?;
        self.save_to(&path)
    }

    fn save_to(self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        // Written aside first, so a crash never leaves half a file.
        let draft = path.with_extension("new");
        fs::write(&draft, self.to_text())?;
        fs::rename(draft, path)
    }
}

/// Where the file called `name` is kept on this system.
pub fn file(name: &str) -> Option<PathBuf> {
    let folder = |name: &str| env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        folder("APPDATA")?
    } else if cfg!(target_os = "macos") {
        folder("HOME")?.join("Library/Application Support")
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))?
    };
    Some(base.join("Better Chess").join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed() -> Profile {
        Profile {
            answered: true,
            settings: Settings {
                window_size: 2,
                music: 0,
                sounds: 35,
                skill: Skill::PlaysOften,
                effects: EffectLevel::Reduced,
                screen_shake: false,
                legal_moves: false,
                coordinates: false,
                confirm_resign: false,
            },
            loadout: Loadout { effect: EffectStyle::InkSplash, pieces: 2, board: 1 },
            setup: MatchSetup { level: Level::King, side: SideChoice::Random, minutes: None },
            online: OnlineSetup { minutes: 3, side: SideWish::Black },
        }
    }

    #[test]
    fn survives_a_round_trip() {
        for profile in [Profile::default(), changed()] {
            assert_eq!(Profile::parse(&profile.to_text()), profile);
        }
    }

    #[test]
    fn damaged_lines_only_cost_themselves() {
        let text = "sound-volume = 250\nmusic-volume = loud\nboard = Walnut\nnonsense\n\
                    pieces = Glass\nfuture = 1\nscreen-shake = off\r\nskill =";
        let profile = Profile::parse(text);
        let mut expected = Profile::default();
        expected.settings.sounds = 100;
        expected.settings.screen_shake = false;
        expected.loadout.board = 1;
        assert_eq!(profile, expected);
    }

    #[test]
    fn asks_for_the_skill_until_it_is_answered() {
        // The first run, before and after something else was saved.
        assert!(!Profile::parse("").answered);
        assert!(!Profile::parse(&Profile::default().to_text()).answered);
        assert!(!Profile::parse("skill = grandmaster").answered);

        // Even when the answer is the same as the default.
        let answered = Profile { answered: true, ..Profile::default() };
        assert_ne!(answered, Profile::default());
        assert_eq!(Profile::parse(&answered.to_text()), answered);
    }

    #[test]
    fn a_file_from_before_the_question_counts_as_an_answer() {
        let old = Profile::parse("music-volume = 10\nskill = rules\nrival = king\n");
        assert!(old.answered);
        assert_eq!((old.settings.music, old.setup.level), (10, Level::King));
    }

    #[test]
    fn saves_over_an_older_file() {
        let folder = env::temp_dir().join(format!("better-chess-{}", std::process::id()));
        let path = folder.join("deeper/settings.txt");
        Profile::default().save_to(&path).unwrap();
        changed().save_to(&path).unwrap();
        assert_eq!(Profile::parse(&fs::read_to_string(&path).unwrap()), changed());
        fs::remove_dir_all(folder).unwrap();
    }
}
