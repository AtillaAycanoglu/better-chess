// Windows would otherwise open a console next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod effects;
mod nav;
mod screens;
mod theme;
mod ui;
mod window;

use art::Art;
use macroquad::prelude::*;
use screens::{
    collection::Collection, computer::Computer, home::Home, match_screen::MatchScreen,
    result::ResultScreen, FinishedMatch, MatchSetup, Screen,
};
use theme::Loadout;
use ui::Ui;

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
    Match(Box<MatchScreen>),
    Result(ResultScreen, Box<FinishedMatch>),
}

#[macroquad::main(window_conf)]
async fn main() {
    // First, so the system's bar is gone before anything slow happens.
    let mut frame = window::Frame::new();
    let mut ui = Ui::new(if frame.is_custom() { 0.0 } else { window::BAR });
    let art = Art::new();
    let mut setup = MatchSetup::default();
    let mut loadout = Loadout::default();
    let mut view = first_view(setup, loadout);

    loop {
        ui.begin_frame();
        let next = match &mut view {
            View::Home(s) => s.frame(&mut ui, &art),
            View::Computer(s) => s.frame(&mut ui, &art, &mut setup),
            View::Collection(s) => s.frame(&mut ui, &art, &mut loadout),
            View::Result(s, done) => s.frame(&mut ui, &art, done),
            View::Match(s) => {
                if let Some(done) = s.frame(&mut ui, &art) {
                    view = View::Result(ResultScreen::new(), Box::new(done));
                }
                None
            }
        };
        match next {
            Some(Screen::Home) => view = View::Home(Home::new()),
            Some(Screen::Computer) => view = View::Computer(Computer::new()),
            Some(Screen::Collection) => view = View::Collection(Collection::new()),
            Some(Screen::Match) => {
                view = View::Match(Box::new(MatchScreen::new(setup, loadout)));
            }
            None => {}
        }
        frame.draw(&mut ui, &art);
        ui.end_frame();
        next_frame().await;
    }
}

/// Home, or in debug builds the screen named by `BC_SCREEN`: `home`,
/// `computer`, `collection`, `match`, `victory`, `defeat` or `draw`.
fn first_view(setup: MatchSetup, loadout: Loadout) -> View {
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
            let done = FinishedMatch { game, player, level: setup.level };
            View::Result(ResultScreen::new(), Box::new(done))
        };
        let mate = "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7";
        match name.as_str() {
            "computer" => return View::Computer(Computer::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => return View::Match(Box::new(MatchScreen::new(setup, loadout))),
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    let _ = (setup, loadout);
    View::Home(Home::new())
}
