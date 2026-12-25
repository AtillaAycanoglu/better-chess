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
    collection::Collection, computer::Computer, home::Home, match_screen::MatchScreen,
    profile::ProfileScreen, result::ResultScreen, settings::SettingsScreen, Screen,
};
use settings::{Profile, WINDOW_SIZES};
use sounds::Sound;
use ui::Ui;
use unfinished::Unfinished;

fn window_conf() -> Conf {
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
    Home(Home),
    Computer(Computer),
    Collection(Collection),
    Settings(Box<SettingsScreen>),
    Profile(Box<ProfileScreen>),
    /// The match and, once it is over, what goes to the result screen.
    Match(Box<MatchScreen>, Option<Box<(FinishedMatch, News)>>),
    Result(ResultScreen, Box<(FinishedMatch, News)>),
}

#[macroquad::main(window_conf)]
async fn main() {
    // First, so the system's bar is gone before anything slow happens.
    let mut profile = Profile::load();
    let mut frame = window::Frame::new(WINDOW_SIZES[profile.settings.window_size]);
    let mut ui = Ui::new(if frame.is_custom() { 0.0 } else { window::BAR });
    let art = Art::new();
    let mut audio = Audio::new();
    let mut saved = profile;
    let mut history = History::load();
    let (mut unfinished, left) = Unfinished::open(&history);
    if let Some(record) = left {
        if let Err(error) = history.add(record) {
            eprintln!("could not save the match that was left: {error}");
        }
        ui.toast("The match you left was counted as a loss");
    }
    report(unfinished.clear());
    let mut player = load_player(&history);
    let mut view = first_view(&profile);
    // Closing goes through this loop. When the player was last warned.
    prevent_quit();
    let mut warned = f64::NEG_INFINITY;

    loop {
        ui.begin_frame();
        let next = match &mut view {
            View::Home(s) => s.frame(&mut ui, &art, &player),
            View::Computer(s) => s.frame(&mut ui, &art, &mut profile.setup),
            View::Collection(s) => s.frame(&mut ui, &art, &mut profile.loadout),
            View::Settings(s) => s.frame(&mut ui, &art, &mut profile),
            View::Profile(s) => s.frame(&mut ui, &art, &mut player),
            View::Result(s, done) => s.frame(&mut ui, &art, &done.0, &done.1, &player.identity),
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

/// Home, or in debug builds the screen named by `BC_SCREEN`: `home`,
/// `computer`, `collection`, `settings`, `match`, `victory`, `defeat` or `draw`.
fn first_view(profile: &Profile) -> View {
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
            "computer" => return View::Computer(Computer::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => {
                return View::Match(Box::new(MatchScreen::new(profile, Name::default())), None)
            }
            "profile" => return View::Profile(Box::new(ProfileScreen::new())),
            "settings" => return View::Settings(Box::new(SettingsScreen::new(profile))),
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    let _ = profile;
    View::Home(Home::new())
}
