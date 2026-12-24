// Windows would otherwise open a console next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod audio;
mod effects;
mod history;
mod nav;
// The screens for playing online will use the rest.
#[allow(dead_code)]
mod net;
mod preview;
mod screens;
mod settings;
mod theme;
mod ui;
mod wardrobe;
mod window;

use art::Art;
use audio::Audio;
use history::{FinishedMatch, History};
use macroquad::prelude::*;
use net::Net;
use screens::{
    collection::Collection, computer::Computer, crowns::Crowns, home::Home,
    match_screen::MatchScreen, result::ResultScreen, settings::SettingsScreen, store::Store,
    Screen,
};
use settings::{Profile, WINDOW_SIZES};
use sounds::Sound;
use ui::Ui;
use wardrobe::Wardrobe;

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
    Store(Box<Store>),
    Crowns(Crowns),
    /// The match and, once it is over, what goes to the result screen.
    Match(Box<MatchScreen>, Option<Box<FinishedMatch>>),
    Result(ResultScreen, Box<FinishedMatch>),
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
    let mut net = Net::new(protocol::Profile::default());
    let mut wardrobe = Wardrobe::load(&net);
    let mut view = first_view(&profile, &wardrobe);

    loop {
        ui.begin_frame();
        net.update();
        wardrobe.update(&net, &mut ui);
        while let Some(event) = net.next_event() {
            wardrobe.hear(&event, &mut ui);
        }
        // What the player sees: the saved looks, without those not owned.
        let dressed = Profile { loadout: wardrobe.wearable(profile.loadout), ..profile };
        let next = match &mut view {
            View::Home(s) => s.frame(&mut ui, &art, &net),
            View::Computer(s) => s.frame(&mut ui, &art, &net, &mut profile.setup),
            View::Collection(s) => s.frame(&mut ui, &art, &net, &wardrobe, &mut profile.loadout),
            View::Settings(s) => {
                let mut edited = dressed;
                let next = s.frame(&mut ui, &art, &net, &mut edited);
                profile = Profile { loadout: profile.loadout, ..edited };
                next
            }
            View::Store(s) => s.frame(&mut ui, &art, &mut net, &mut wardrobe, &mut profile.loadout),
            View::Crowns(s) => s.frame(&mut ui, &mut net, &mut wardrobe),
            View::Result(s, done) => s.frame(&mut ui, &art, &net, done),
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
                view = View::Match(Box::new(MatchScreen::new(&dressed)), None);
            }
            Some(Screen::Settings) => {
                view = View::Settings(Box::new(SettingsScreen::new(&dressed)));
            }
            Some(Screen::Store(item)) => {
                let store = Store::new(item, &wardrobe, &profile.loadout);
                view = View::Store(Box::new(store));
            }
            Some(Screen::Crowns(item)) => view = View::Crowns(Crowns::new(item)),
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

/// Home, or in debug builds the screen named by `BC_SCREEN`: `home`,
/// `computer`, `collection`, `settings`, `store`, `crowns`, `match`, `victory`,
/// `defeat` or `draw`.
fn first_view(profile: &Profile, wardrobe: &Wardrobe) -> View {
    #[cfg(debug_assertions)]
    let dressed = Profile { loadout: wardrobe.wearable(profile.loadout), ..*profile };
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
            "computer" => return View::Computer(Computer::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => return View::Match(Box::new(MatchScreen::new(&dressed)), None),
            "settings" => return View::Settings(Box::new(SettingsScreen::new(&dressed))),
            "store" => {
                let store = Store::new(None, wardrobe, &profile.loadout);
                return View::Store(Box::new(store));
            }
            "crowns" => return View::Crowns(Crowns::new(None)),
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    let _ = (profile, wardrobe);
    View::Home(Home::new())
}
