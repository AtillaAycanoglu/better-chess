// Windows would otherwise open a console next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod audio;
mod effects;
mod history;
mod nav;
mod screens;
mod settings;
mod theme;
mod ui;
mod window;

use art::Art;
use audio::Audio;
use history::{FinishedMatch, History};
use macroquad::prelude::*;
use screens::{
    collection::Collection, computer::Computer, home::Home, loading::Loading,
    match_screen::MatchScreen, result::ResultScreen, settings::SettingsScreen, welcome::Welcome,
    Screen,
};
use settings::{Profile, WINDOW_SIZES};
use sounds::Sound;
use ui::Ui;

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
    /// The match and, once it is over, what goes to the result screen.
    Match(Box<MatchScreen>, Option<Box<FinishedMatch>>),
    Result(ResultScreen, Box<FinishedMatch>),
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
    let mut view = View::Loading(Loading::new());

    loop {
        ui.begin_frame();
        let next = match &mut view {
            View::Loading(s) => {
                let stay = cfg!(debug_assertions)
                    && std::env::var("BC_SCREEN").is_ok_and(|name| name == "loading");
                if s.frame(&mut ui, &mut art, audio.arrived()) && !stay {
                    view = first_view(&profile);
                }
                None
            }
            View::Welcome(s) => s.frame(&mut ui, &mut profile),
            View::Home(s) => s.frame(&mut ui, &art),
            View::Computer(s) => s.frame(&mut ui, &art, &mut profile.setup),
            View::Collection(s) => s.frame(&mut ui, &art, &mut profile.loadout),
            View::Settings(s) => s.frame(&mut ui, &art, &mut profile),
            View::Result(s, done) => s.frame(&mut ui, &art, done),
            View::Match(s, finished) => {
                if let Some(done) = s.frame(&mut ui, &art) {
                    // Saved at once, in case the game is closed during the ending.
                    if let Err(error) = history.add(done.record.clone()) {
                        eprintln!("could not save the match: {error}");
                        ui.toast("This match could not be saved");
                    }
                    *finished = Some(Box::new(done));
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
                view = View::Match(Box::new(MatchScreen::new(&profile)), None);
            }
            Some(Screen::Settings) => {
                view = View::Settings(Box::new(SettingsScreen::new(&profile)));
            }
            None => {}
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
        frame.draw(&mut ui, &art);
        audio.update(&mut ui, &profile.settings).await;
        ui.end_frame();
        next_frame().await;
    }
}

/// What follows Loading: Home, or Welcome as long as the player has not answered
/// it. In debug builds also the screen named by `BC_SCREEN`: `loading` (stays
/// open), `welcome`, `home`, `computer`, `collection`, `settings`, `match`, `victory`, `defeat` or `draw`.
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
            View::Result(ResultScreen::new(), Box::new(done))
        };
        let mate = "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7";
        match name.as_str() {
            "welcome" => return View::Welcome(Welcome::new(profile)),
            "home" => return View::Home(Home::new()),
            "computer" => return View::Computer(Computer::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => return View::Match(Box::new(MatchScreen::new(profile)), None),
            "settings" => return View::Settings(Box::new(SettingsScreen::new(profile))),
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    if profile.answered {
        View::Home(Home::new())
    } else {
        View::Welcome(Welcome::new(profile))
    }
}
