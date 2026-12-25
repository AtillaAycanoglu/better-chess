// Windows would otherwise open a console next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod audio;
mod effects;
mod emblems;
mod history;
mod nav;
mod player;
mod screens;
mod settings;
mod text_input;
mod theme;
mod ui;
mod unfinished;
mod window;

use art::Art;
use audio::Audio;
use history::{FinishedMatch, History};
use macroquad::prelude::*;
use player::{News, Player};
use ranking::Name;
use screens::{
    collection::Collection, computer::Computer, home::Home, loading::Loading,
    match_screen::MatchScreen, matches::Matches, profile::ProfileScreen, result::ResultScreen,
    review::Review, settings::SettingsScreen, welcome::Welcome, Screen,
};
use settings::{Profile, WINDOW_SIZES};
use sounds::Sound;
use ui::Ui;
use unfinished::Unfinished;

fn window_conf() -> Conf {
    // Here because macroquad asks for this right before it creates the window.
    window::hide_until_drawn();
    Conf {
        window_title: "Better Chess".to_owned(),
        window_width: ui::WIDTH as i32,
        window_height: (ui::BOTTOM - window::BAR) as i32,
        // The game is never fullscreen, so the window cannot be maximised.
        window_resizable: false,
        fullscreen: false,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

/// The open screen with its state.
enum View {
    Loading(Loading),
    Welcome(Welcome),
    Home(Home),
    Computer(Computer),
    Collection(Collection),
    Settings(Box<SettingsScreen>),
    Profile(Box<ProfileScreen>),
    /// The match and, once it is over, what goes to the result screen.
    Match(Box<MatchScreen>, Option<Box<(FinishedMatch, News)>>),
    Result(ResultScreen, Box<(FinishedMatch, News)>),
    Matches(Box<Matches>),
    /// The replay, and the list to go back to.
    Review(Box<Review>, Box<Matches>),
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut profile = Profile::load();
    let mut frame = window::Frame::new(WINDOW_SIZES[profile.settings.window_size]);
    let mut ui = Ui::new(if frame.is_custom() { 0.0 } else { window::BAR });
    let mut audio = Audio::new();
    let mut art = Art::new();
    let mut saved = profile;
    let mut history = History::load();
    let (mut unfinished, left) = Unfinished::open(&history);
    // Said once the loading screen is gone.
    let mut left_match = left.is_some();
    if let Some(record) = left {
        if let Err(error) = history.add(record) {
            eprintln!("could not save the match that was left: {error}");
        }
    }
    report(unfinished.clear());
    let mut player = load_player(&history);
    let mut view = View::Loading(Loading::new());
    // Closing goes through this loop. When the player was last warned.
    prevent_quit();
    let mut warned = f64::NEG_INFINITY;

    loop {
        ui.begin_frame();
        let next = match &mut view {
            View::Loading(s) => {
                let stay = cfg!(debug_assertions)
                    && std::env::var("BC_SCREEN").is_ok_and(|name| name == "loading");
                if s.frame(&mut ui, &mut art, audio.arrived()) && !stay {
                    view = first_view(&profile, &history);
                    if std::mem::take(&mut left_match) {
                        ui.toast("The match you left was counted as a loss");
                    }
                }
                None
            }
            View::Welcome(s) => s.frame(&mut ui, &mut profile),
            View::Home(s) => s.frame(&mut ui, &art, &player),
            View::Computer(s) => s.frame(&mut ui, &art, &mut profile.setup),
            View::Collection(s) => s.frame(&mut ui, &art, &mut profile.loadout),
            View::Settings(s) => s.frame(&mut ui, &art, &mut profile),
            View::Profile(s) => s.frame(&mut ui, &art, &mut player),
            View::Result(s, done) => s.frame(&mut ui, &art, &done.0, &done.1, &player.identity),
            View::Matches(s) => s.frame(&mut ui, &art, &history, &profile.loadout),
            View::Review(s, _) => s.frame(&mut ui, &art),
            View::Match(s, finished) => {
                if let Some(done) = s.frame(&mut ui, &art) {
                    // Saved at once, in case the game is closed during the ending.
                    if let Err(error) = history.add(done.record.clone()) {
                        eprintln!("could not save the match: {error}");
                        ui.toast("This match could not be saved");
                    }
                    let news = player.add(&done.record);
                    *finished = Some(Box::new((done, news)));
                }
                if s.is_done() {
                    if let Some(done) = finished.take() {
                        view = View::Result(ResultScreen::new(), done);
                    }
                }
                None
            }
        };
        match next {
            Some(Screen::Home) => view = View::Home(Home::new()),
            Some(Screen::Computer) => view = View::Computer(Computer::new()),
            Some(Screen::Collection) => view = View::Collection(Collection::new()),
            Some(Screen::Match) => {
                view =
                    View::Match(Box::new(MatchScreen::new(&profile, player.identity.name)), None);
            }
            Some(Screen::Settings) => {
                view = View::Settings(Box::new(SettingsScreen::new(&profile)));
            }
            Some(Screen::Matches) => {
                view = match view {
                    // As it was left, with the same match picked.
                    View::Review(_, matches) => View::Matches(matches),
                    _ => View::Matches(Box::new(Matches::new(&history, None))),
                };
            }
            Some(Screen::Review) => view = review(view, &history, &profile, player.identity.name),
            Some(Screen::Profile) => view = View::Profile(Box::new(ProfileScreen::new())),
            None => {}
        }
        if let Err(error) = player.save_changes() {
            eprintln!("could not save the profile: {error}");
            ui.toast("Your profile could not be saved");
        }
        // Not in the middle of dragging a slider.
        if profile != saved && !ui.down {
            let (old, new) = (saved.settings, profile.settings);
            if old.window_size != new.window_size {
                let (width, height) = WINDOW_SIZES[new.window_size];
                window::set_size(width, height);
            }
            if old.sounds != new.sounds {
                // An example of the new volume.
                ui.play(Sound::Move, 0.0);
            }
            saved = profile;
            if let Err(error) = profile.save() {
                eprintln!("could not save the settings: {error}");
                ui.toast("Your settings could not be saved");
            }
        }
        let if_left = match &view {
            View::Match(s, _) => s.if_left(),
            _ => None,
        };
        report(unfinished.update(if_left.as_ref()));
        if is_quit_requested() {
            // Closing again within a few seconds means it.
            if if_left.is_none() || get_time() - warned < 6.0 {
                miniquad::window::order_quit();
            }
            warned = get_time();
            ui.toast("Closing now counts as a loss. Close again to leave.");
        }
        frame.draw(&mut ui, &art);
        audio.update(&mut ui, &profile.settings).await;
        ui.end_frame();
        next_frame().await;
    }
}

/// The replay of the match that `view` is about.
fn review(view: View, history: &History, profile: &Profile, name: Name) -> View {
    let matches = match view {
        View::Matches(matches) => matches,
        View::Result(_, done) => {
            let matches = Matches::new(history, Some(&done.0.record));
            return View::Review(Box::new(Review::new(done.0, profile, name)), Box::new(matches));
        }
        other => return other,
    };
    match matches.picked().cloned() {
        Some(done) => View::Review(Box::new(Review::new(done, profile, name)), matches),
        None => View::Matches(matches),
    }
}

/// Not worth a message on the screen: only the penalty for leaving is lost.
fn report(result: std::io::Result<()>) {
    if let Err(error) = result {
        eprintln!("could not keep the unfinished match: {error}");
    }
}

/// The player, or in debug builds with `BC_SAMPLE` set one with made-up matches.
fn load_player(history: &History) -> Player {
    #[cfg(debug_assertions)]
    if std::env::var_os("BC_SAMPLE").is_some() {
        return Player::sample();
    }
    Player::load(history)
}

/// What follows Loading: Home, or Welcome as long as the player has not answered
/// it. In debug builds also the screen named by `BC_SCREEN`: `loading` (stays
/// open), `welcome`, `home`, `computer`, `collection`, `matches`, `review` (the
/// newest match), `settings`, `match`, `victory`, `defeat` or `draw`.
fn first_view(profile: &Profile, history: &History) -> View {
    #[cfg(debug_assertions)]
    if let Ok(name) = std::env::var("BC_SCREEN") {
        use chess_core::{Color, Game, Move};
        let done = |moves: &str, player| {
            let mut game = Game::new();
            for m in moves.split(' ') {
                game.play(Move::parse_uci(m).expect("a valid move"));
            }
            if game.outcome().is_none() {
                game.agree_draw();
            }
            let rival = history::Rival::Computer(profile.setup.level);
            let done = FinishedMatch::new(game, player, rival, profile.setup.minutes, 0);
            let news = load_player(&History::load()).add(&done.record);
            View::Result(ResultScreen::new(), Box::new((done, news)))
        };
        let mate = "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7";
        match name.as_str() {
            "welcome" => return View::Welcome(Welcome::new(profile)),
            "home" => return View::Home(Home::new()),
            "computer" => return View::Computer(Computer::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => {
                return View::Match(Box::new(MatchScreen::new(profile, Name::default())), None)
            }
            "matches" => return View::Matches(Box::new(Matches::new(history, None))),
            "review" => {
                return review(
                    View::Matches(Box::new(Matches::new(history, None))),
                    history,
                    profile,
                    Name::default(),
                );
            }
            "profile" => return View::Profile(Box::new(ProfileScreen::new())),
            "settings" => return View::Settings(Box::new(SettingsScreen::new(profile))),
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    let _ = history;
    if profile.answered {
        View::Home(Home::new())
    } else {
        View::Welcome(Welcome::new(profile))
    }
}
