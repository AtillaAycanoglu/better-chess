// Windows would otherwise open a console next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod audio;
mod effects;
mod emblems;
mod history;
mod nav;
mod net;
mod notices;
mod player;
mod preview;
mod screens;
mod settings;
mod text_input;
mod theme;
mod ui;
mod unfinished;
mod wardrobe;
mod window;

use art::Art;
use audio::Audio;
use history::{FinishedMatch, History};
use macroquad::prelude::*;
use net::{Event, Net, Status};
use notices::Notices;
use player::{News, Player};
use protocol::{ClientMessage, RECONNECT_SECONDS};
use ranking::{Identity, Name};
use screens::{
    collection::Collection, computer::Computer, crowns::Crowns, friend::Friend, home::Home,
    loading::Loading, match_screen::MatchScreen, matches::Matches, online::Online,
    profile::ProfileScreen, result::ResultScreen, review::Review, settings::SettingsScreen,
    store::Store, welcome::Welcome, Screen,
};
use settings::{Profile, WINDOW_SIZES};
use sounds::Sound;
use ui::Ui;
use unfinished::Unfinished;
use wardrobe::Wardrobe;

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
    Friend(Box<Friend>),
    Online(Online),
    Collection(Collection),
    Settings(Box<SettingsScreen>),
    Store(Box<Store>),
    Crowns(Crowns),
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
    let mut net = Net::new(shown_identity(&player));
    let mut notices = Notices::default();
    let mut wardrobe = Wardrobe::load(&net);
    let mut view = View::Loading(Loading::new());
    // Closing goes through this loop. When the player was last warned.
    prevent_quit();
    let mut warned = f64::NEG_INFINITY;

    loop {
        ui.begin_frame();
        net.update();
        if let Some(account) = &net.account {
            player.online = net.is_online().then_some(account.card.standing);
        }
        wardrobe.update(&net, &mut ui);
        // What the player sees: the saved looks, without those not owned.
        let dressed = Profile { loadout: wardrobe.wearable(profile.loadout), ..profile };
        // Its message would be gone before the loading screen is.
        if !matches!(view, View::Loading(_)) {
            if let Some(other) = leave_dead_match(&mut ui, &mut net, &view) {
                view = other;
            }
        }
        // Events wait until there are pieces to draw a match with.
        while !matches!(view, View::Loading(_)) {
            let Some(event) = net.next_event() else { break };
            if !wardrobe.hear(&event, &mut ui) {
                react(&event, &mut ui, &net, &dressed, &mut view);
            }
        }
        if !matches!(view, View::Loading(_)) && std::mem::take(&mut left_match) {
            ui.toast("The match you left was counted as a loss");
        }
        let show_search = !matches!(view, View::Online(_));
        let show_notices = !matches!(view, View::Loading(_) | View::Match(..));
        if show_notices {
            notices.cover(&mut ui, &net, show_search);
        }
        let next = match &mut view {
            View::Home(s) => s.frame(&mut ui, &art, &net, &player),
            View::Computer(s) => s.frame(&mut ui, &art, &net, &mut profile.setup),
            View::Friend(s) => s.frame(&mut ui, &art, &mut net, &mut profile.online),
            View::Online(s) => s.frame(&mut ui, &art, &mut net, &mut profile.online),
            View::Collection(s) => s.frame(&mut ui, &art, &net, &wardrobe, &mut profile.loadout),
            View::Settings(s) => {
                let mut edited = dressed;
                let next = s.frame(&mut ui, &art, &net, &mut edited);
                profile = Profile { loadout: profile.loadout, ..edited };
                next
            }
            View::Profile(s) => s.frame(&mut ui, &art, &net, &mut player),
            View::Store(s) => s.frame(&mut ui, &art, &mut net, &mut wardrobe, &mut profile.loadout),
            View::Crowns(s) => s.frame(&mut ui, &mut net, &mut wardrobe),
            View::Result(s, done) => {
                s.frame(&mut ui, &art, &mut net, &done.0, &done.1, &player.identity)
            }
            View::Loading(s) => {
                let stay = cfg!(debug_assertions)
                    && std::env::var("BC_SCREEN").is_ok_and(|name| name == "loading");
                if s.frame(&mut ui, &mut art, audio.arrived()) && !stay {
                    view = first_view(&profile, &wardrobe, &history);
                }
                None
            }
            View::Welcome(s) => s.frame(&mut ui, &mut profile),
            View::Matches(s) => s.frame(&mut ui, &art, &net, &history, &dressed.loadout),
            View::Review(s, _) => s.frame(&mut ui, &art),
            View::Match(s, finished) => {
                if let Some(done) = s.frame(&mut ui, &art, &mut net) {
                    // Saved at once, in case the game is closed during the ending.
                    let mut news = News::default();
                    if !history.has_online(done.record.online) {
                        if let Err(error) = history.add(done.record.clone()) {
                            eprintln!("could not save the match: {error}");
                            ui.toast("This match could not be saved");
                        }
                        news = player.add(&done.record);
                    }
                    if let Some(id) = done.record.online {
                        net.send(ClientMessage::ResultSeen { id });
                    }
                    let over = net.current.as_ref().and_then(|m| m.over.as_ref());
                    if let (true, Some(over)) = (s.is_online(), over) {
                        news.change = over.rating.map(Into::into);
                    }
                    *finished = Some(Box::new((done, news)));
                }
                if s.is_done() {
                    if let Some(done) = finished.take() {
                        let online = net.current.as_ref().filter(|m| m.over.is_some());
                        let screen = online.map_or_else(ResultScreen::new, ResultScreen::online);
                        view = View::Result(screen, done);
                    }
                }
                None
            }
        };
        if show_notices {
            notices.draw(&mut ui, &mut net, show_search);
        }
        if next.is_some() {
            net.leave_match();
        }
        match next {
            Some(Screen::Home) => view = View::Home(Home::new()),
            Some(Screen::Computer) => view = View::Computer(Computer::new()),
            Some(Screen::Collection) => view = View::Collection(Collection::new()),
            Some(Screen::Friend) => view = View::Friend(Box::new(Friend::new())),
            Some(Screen::Online) => view = View::Online(Online::new()),
            Some(Screen::OnlineMatch) => {
                if let Some(current) = &net.current {
                    let screen = MatchScreen::online(&dressed, &net, current);
                    view = View::Match(Box::new(screen), None);
                }
            }
            Some(Screen::Match) => {
                // Nobody should find you in the middle of this match.
                if net.searching.is_some() {
                    net.send(ClientMessage::StopSearch);
                }
                if net.sent_invite.is_some() {
                    net.send(ClientMessage::CancelInvite);
                }
                let screen = MatchScreen::new(&dressed, player.identity.name);
                view = View::Match(Box::new(screen), None);
            }
            Some(Screen::Settings) => {
                view = View::Settings(Box::new(SettingsScreen::new(&dressed)));
            }
            Some(Screen::Profile) => view = View::Profile(Box::new(ProfileScreen::new())),
            Some(Screen::Store(item)) => {
                let store = Store::new(item, &wardrobe, &profile.loadout);
                view = View::Store(Box::new(store));
            }
            Some(Screen::Crowns(item)) => view = View::Crowns(Crowns::new(item)),
            Some(Screen::Matches) => {
                view = match view {
                    // As it was left, with the same match picked.
                    View::Review(_, matches) => View::Matches(matches),
                    _ => View::Matches(Box::new(Matches::new(&history, None))),
                };
            }
            Some(Screen::Review) => view = review(view, &history, &dressed, player.identity.name),
            None => {}
        }
        net.set_identity(shown_identity(&player));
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
            let warning = match &view {
                _ if if_left.is_some() => Some("Closing now counts as a loss.".to_owned()),
                View::Match(s, None) if s.is_online() && !net.is_first_moves() => Some(format!(
                    "You lose this match unless you are back in {RECONNECT_SECONDS} seconds."
                )),
                _ => None,
            };
            match warning {
                // Closing again within a few seconds means it.
                Some(text) if get_time() - warned > 6.0 => {
                    warned = get_time();
                    ui.toast(text + " Close again to leave.");
                }
                _ => miniquad::window::order_quit(),
            }
        }
        frame.draw(&mut ui, &art);
        audio.update(&mut ui, &profile.settings).await;
        ui.end_frame();
        next_frame().await;
    }
}

/// How others see you. Debug builds take the name from `BC_NAME`.
fn shown_identity(player: &Player) -> Identity {
    #[cfg(debug_assertions)]
    if let Some(name) = std::env::var("BC_NAME").ok().and_then(|n| Name::new(&n).ok()) {
        return Identity { name, ..player.identity };
    }
    player.identity
}

/// Shows what the server reported, and opens a match that has begun.
fn react(event: &Event, ui: &mut Ui, net: &Net, profile: &Profile, view: &mut View) {
    if let Some(text) = notices::event_text(net, event) {
        ui.toast(text);
    }
    match (event, &mut *view, &net.current) {
        (Event::FriendRequested { .. }, View::Friend(screen), _) => screen.code_accepted(),
        (Event::MatchLost, View::Match(..) | View::Online(_), _) => *view = View::Home(Home::new()),
        (Event::MatchStarted, _, Some(current)) => {
            // Strangers are introduced first, unless they just had a match.
            let known = !current.rated || matches!(view, View::Result(..));
            *view = if known || !current.game.moves().is_empty() {
                let screen = MatchScreen::online(profile, net, current);
                View::Match(Box::new(screen), None)
            } else {
                View::Online(Online::found(ui, current))
            };
        }
        _ => {}
    }
}

/// Where to go when the running match cannot go on: it was called off, or the
/// server does not want this client any more.
fn leave_dead_match(ui: &mut Ui, net: &mut Net, view: &View) -> Option<View> {
    let current = net.current.as_ref()?;
    let rated = current.rated;
    if current.called_off() {
        ui.toast("The match was called off. It does not count.");
        net.leave_match();
    } else if current.over.is_none() && matches!(net.status, Status::Refused(_)) {
        net.current = None;
    } else {
        return None;
    }
    match view {
        View::Match(..) | View::Online(_) if rated => Some(View::Online(Online::new())),
        View::Match(..) => Some(View::Friend(Box::new(Friend::new()))),
        _ => None,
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

/// The replay of the match that `view` is about.
fn review(view: View, history: &History, profile: &Profile, name: Name) -> View {
    let matches = match view {
        View::Matches(matches) => matches,
        View::Result(_, done) => {
            let done = done.0;
            let matches = Matches::new(history, Some(&done.record));
            return View::Review(Box::new(Review::new(done, profile, name)), Box::new(matches));
        }
        other => return other,
    };
    match matches.picked().cloned() {
        Some(done) => View::Review(Box::new(Review::new(done, profile, name)), matches),
        None => View::Matches(matches),
    }
}

/// What follows Loading: Home, or Welcome as long as the player has not answered
/// it. In debug builds also the screen named by `BC_SCREEN`: `loading` (stays
/// open), `welcome`, `home`, `computer`, `friend`, `online`, `collection`,
/// `matches`, `review` (the newest match), `settings`, `profile`, `store`,
/// `crowns`, `match`, `victory`, `defeat` or `draw`.
fn first_view(profile: &Profile, wardrobe: &Wardrobe, history: &History) -> View {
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
            let news = load_player(&History::load()).add(&done.record);
            View::Result(ResultScreen::new(), Box::new((done, news)))
        };
        let mate = "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7";
        match name.as_str() {
            "welcome" => return View::Welcome(Welcome::new(profile)),
            "home" => return View::Home(Home::new()),
            "computer" => return View::Computer(Computer::new()),
            "friend" => return View::Friend(Box::new(Friend::new())),
            "online" => return View::Online(Online::new()),
            "collection" => return View::Collection(Collection::new()),
            "match" => {
                let screen = MatchScreen::new(&dressed, Name::default());
                return View::Match(Box::new(screen), None);
            }
            "profile" => return View::Profile(Box::new(ProfileScreen::new())),
            "settings" => return View::Settings(Box::new(SettingsScreen::new(&dressed))),
            "store" => {
                let store = Store::new(None, wardrobe, &profile.loadout);
                return View::Store(Box::new(store));
            }
            "crowns" => return View::Crowns(Crowns::new(None)),
            "matches" => return View::Matches(Box::new(Matches::new(history, None))),
            "review" => {
                return review(
                    View::Matches(Box::new(Matches::new(history, None))),
                    history,
                    &dressed,
                    Name::default(),
                );
            }
            "victory" => return done(mate, Color::White),
            "defeat" => return done(mate, Color::Black),
            "draw" => return done("e2e4 e7e5", Color::White),
            _ => {}
        }
    }
    let _ = (wardrobe, history);
    if profile.answered {
        View::Home(Home::new())
    } else {
        View::Welcome(Welcome::new(profile))
    }
}
