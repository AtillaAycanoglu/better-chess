use super::PAGE;
use crate::art::{self, Art};
use crate::emblems;
use crate::player::Player;
use crate::screens::online::wrap;
use crate::text_input::{TextEvent, TextInput};
use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::prelude::*;
use ranking::{Avatar, Banner, Frame, Name, NameError, Tint, Title, Unlock, NAME_MAX, NAME_MIN};

/// The column with the name and the sections.
const LEFT_W: f32 = 300.0;
const NAME: Rect = Rect::new(PAGE.x, 344.0, LEFT_W, 52.0);
/// The choices, below their heading.
const GRID: Rect = Rect::new(380.0, 344.0, 860.0, 352.0);
const GAP: f32 = 12.0;
const HEADING_Y: f32 = 327.0;
const LOCK: Vec2 = vec2(28.0, 36.0);
/// How much locked things are covered.
const DIM: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Avatar,
    Frame,
    Title,
    Banner,
}

/// The page where the player changes name, avatar, frame, title and banner.
pub struct Customize {
    section: Section,
    name: TextInput,
    /// The name before the player started to change it.
    old_name: Name,
    /// White, for tinting.
    lock: Texture2D,
}

/// One thing to choose, where it is drawn and how.
struct Card {
    area: Rect,
    open: bool,
    chosen: bool,
    hover: bool,
}

impl Customize {
    pub fn new() -> Customize {
        Customize {
            section: Section::Avatar,
            name: TextInput::new(NAME_MAX, Name::allows),
            old_name: Name::default(),
            lock: art::render(
                Rect::new(0.0, 0.0, LOCK.x, LOCK.y),
                r##"<path d="M6 16V11a8 8 0 0 1 16 0V16" fill="none" stroke="#fff" stroke-width="4"/><path d="M0 15H28V36H0zM12 21V30H16V21z" fill="#fff" fill-rule="evenodd"/>"##,
            ),
        }
    }

    pub fn frame(&mut self, ui: &mut Ui, art: &Art, player: &mut Player) {
        self.name_field(ui, player);
        self.sections(ui, player);
        match self.section {
            Section::Avatar => self.avatars(ui, art, player),
            Section::Frame => self.frames(ui, art, player),
            Section::Title => self.titles(ui, player),
            Section::Banner => self.banners(ui, art, player),
        }
    }

    /// A valid name counts while it is typed, so the header shows it and it is
    /// not lost when the player leaves the page. Otherwise the old one stays.
    fn name_field(&mut self, ui: &mut Ui, player: &mut Player) {
        heading(ui, "NAME", PAGE.x);
        if !self.name.is_focused() {
            self.old_name = player.identity.name;
            self.name.set_text(&self.old_name.to_string());
        }
        let checked = Name::new(&self.name.text());
        let event = self.name.frame(ui, NAME, checked.is_err());
        let checked = Name::new(&self.name.text());
        match event {
            Some(TextEvent::Changed) => player.identity.name = checked.unwrap_or(self.old_name),
            Some(TextEvent::Confirmed) => {
                if let Ok(name) = checked {
                    player.identity.name = name;
                    self.name.leave();
                }
            }
            Some(TextEvent::Left) => match checked {
                Ok(name) => player.identity.name = name,
                Err(error) => {
                    player.identity.name = self.old_name;
                    ui.toast(format!("Name not changed. {}", error.message()));
                }
            },
            Some(TextEvent::Cancelled) => player.identity.name = self.old_name,
            None => {}
        }

        let count = format!("{} / {NAME_MAX}", self.name.text().chars().count());
        let (note, color) = if !self.name.is_focused() {
            (format!("{NAME_MIN} to {NAME_MAX} characters. Click to change."), theme::FAINT)
        } else if self.name.refused() {
            (NameError::BadCharacter.message(), theme::RED)
        } else if let Err(error) = checked {
            (error.message(), theme::RED)
        } else {
            ("Enter to keep, Esc to undo".to_owned(), theme::FAINT)
        };
        let y = NAME.bottom() + 17.0;
        ui.text_mid(&note, NAME.x, y, 17.0, Weight::SemiBold, color, Align::Left);
        if self.name.is_focused() {
            let x = NAME.right();
            ui.text_mid(&count, x, HEADING_Y, 17.0, Weight::Bold, theme::FAINT, Align::Right);
        }
    }

    fn sections(&mut self, ui: &mut Ui, player: &Player) {
        let me = &player.identity;
        let look = format!("{}, {}", me.avatar.name(), me.tint.name());
        for (i, (section, label, now)) in [
            (Section::Avatar, "AVATAR", look.as_str()),
            (Section::Frame, "FRAME", me.frame.name()),
            (Section::Title, "TITLE", me.title.name()),
            (Section::Banner, "BANNER", me.banner.name()),
        ]
        .into_iter()
        .enumerate()
        {
            let area = Rect::new(PAGE.x, 440.0 + 66.0 * i as f32, LEFT_W, 58.0);
            let on = self.section == section;
            let hover = ui.hover(area);
            ui.fill(area, if on { theme::OPTION } else { theme::PANEL });
            if on {
                ui.fill(Rect::new(area.x, area.y, 4.0, area.h), theme::RED);
            }
            let color = match (on, hover) {
                (true, _) => theme::TEXT,
                (_, true) => theme::ICE,
                _ => theme::FAINT,
            };
            let cy = area.center().y;
            ui.text_mid(label, area.x + 20.0, cy, 21.0, Weight::Bold, color, Align::Left);
            let x = area.right() - 16.0;
            ui.text_mid(now, x, cy, 18.0, Weight::SemiBold, theme::MUTED, Align::Right);
            if ui.click(area) {
                self.section = section;
            }
        }
    }

    fn avatars(&self, ui: &mut Ui, art: &Art, player: &mut Player) {
        heading(ui, "AVATAR", GRID.x);
        let mut hint = None;
        for (i, &avatar) in Avatar::ALL.iter().enumerate() {
            let area = cell(GRID.x, GRID.y, i, 6, 108.0);
            let card = card(ui, player, area, avatar.unlock(), avatar == player.identity.avatar);
            let picture = Rect::new(area.center().x - 39.0, area.y + 6.0, 78.0, 78.0);
            art.emblems.avatar(avatar, player.identity.tint, picture);
            if !card.open {
                self.cover(ui, picture, area);
                if card.hover {
                    hint = Some(avatar.unlock().goal());
                }
            }
            let (c, y) = (area.center().x, area.bottom() - 13.0);
            ui.text_mid(avatar.name(), c, y, 17.0, Weight::Bold, card.name_color(), Align::Center);
            if self.picked(ui, &card, avatar.unlock()) {
                player.identity.avatar = avatar;
            }
        }
        match hint {
            // There is no room for it on the card.
            Some(goal) => {
                let x = GRID.right();
                let width = ui.text_width(&goal, 18.0, Weight::Bold);
                ui.text_mid(&goal, x, HEADING_Y, 18.0, Weight::Bold, theme::GOLD, Align::Right);
                let lock = Rect::new(x - width - 22.0, HEADING_Y - 9.0, 14.0, 18.0);
                art::draw(&self.lock, lock, theme::GOLD);
            }
            None => count(ui, player, Avatar::ALL.iter().map(|a| a.unlock())),
        }

        let y = 596.0;
        ui.text_mid("COLOR", GRID.x, y, 21.0, Weight::Bold, theme::MUTED, Align::Left);
        for (i, &tint) in Tint::ALL.iter().enumerate() {
            let area = cell(GRID.x, 616.0, i, 8, 80.0);
            let card = card(ui, player, area, tint.unlock(), tint == player.identity.tint);
            let (dark, bright) = emblems::tint_colors(tint);
            let (x, y, w, h) = (area.x, area.y, area.w, 52.0);
            ui.fill(Rect::new(x, y, w, h), dark);
            // The same slash as between the red and the blue side.
            let slash = [
                vec2(x + w * 0.62, y),
                vec2(x + w, y),
                vec2(x + w, y + h),
                vec2(x + w * 0.38, y + h),
            ];
            ui.polygon(&slash, bright);
            let (c, y) = (area.center().x, area.bottom() - 14.0);
            ui.text_mid(tint.name(), c, y, 17.0, Weight::Bold, card.name_color(), Align::Center);
            if self.picked(ui, &card, tint.unlock()) {
                player.identity.tint = tint;
            }
        }
    }

    fn frames(&self, ui: &mut Ui, art: &Art, player: &mut Player) {
        heading(ui, "FRAME", GRID.x);
        count(ui, player, Frame::ALL.iter().map(|f| f.unlock()));
        for (i, &frame) in Frame::ALL.iter().enumerate() {
            let area = cell(GRID.x, GRID.y, i, 5, 170.0);
            let card = card(ui, player, area, frame.unlock(), frame == player.identity.frame);
            let picture = Rect::new(area.center().x - 42.0, area.y + 18.0, 84.0, 84.0);
            art.emblems.portrait(&ranking::Identity { frame, ..player.identity }, picture);
            if !card.open {
                // The frame lies outside the picture.
                let around = Rect::new(picture.x - 12.0, picture.y - 12.0, 108.0, 108.0);
                self.cover(ui, around, area);
            }
            let c = area.center().x;
            card.words(ui, frame.name(), frame.unlock(), c, area.bottom() - 48.0, Align::Center);
            if self.picked(ui, &card, frame.unlock()) {
                player.identity.frame = frame;
            }
        }
    }

    fn titles(&self, ui: &mut Ui, player: &mut Player) {
        heading(ui, "TITLE", GRID.x);
        count(ui, player, Title::ALL.iter().map(|t| t.unlock()));
        for (i, &title) in Title::ALL.iter().enumerate() {
            let area = cell(GRID.x, GRID.y, i, 3, 352.0 / 6.0 - GAP * 5.0 / 6.0);
            let card = card(ui, player, area, title.unlock(), title == player.identity.title);
            if !card.open {
                self.draw_lock(area);
            }
            let y = area.y + 15.0;
            card.words(ui, title.name(), title.unlock(), area.x + 14.0, y, Align::Left);
            if self.picked(ui, &card, title.unlock()) {
                player.identity.title = title;
            }
        }
    }

    fn banners(&self, ui: &mut Ui, art: &Art, player: &mut Player) {
        heading(ui, "BANNER", GRID.x);
        count(ui, player, Banner::ALL.iter().map(|b| b.unlock()));
        for (i, &banner) in Banner::ALL.iter().enumerate() {
            let area = cell(GRID.x, GRID.y, i, 3, 170.0);
            let card = card(ui, player, area, banner.unlock(), banner == player.identity.banner);
            let picture = Rect::new(area.x, area.y, area.w, 114.0);
            art.emblems.banner(banner, picture);
            if !card.open {
                self.cover(ui, picture, area);
            }
            let (x, y) = (area.x + 14.0, picture.bottom() + 18.0);
            card.words(ui, banner.name(), banner.unlock(), x, y, Align::Left);
            if self.picked(ui, &card, banner.unlock()) {
                player.identity.banner = banner;
            }
        }
    }

    /// Dims the `picture` on a locked card and locks the card.
    fn cover(&self, ui: &Ui, picture: Rect, card: Rect) {
        ui.fill(picture, theme::fade(theme::PANEL, DIM));
        self.draw_lock(card);
    }

    /// A small lock in the corner of a card.
    fn draw_lock(&self, card: Rect) {
        let area = Rect::new(card.right() - 22.0, card.y + 8.0, 14.0, 18.0);
        art::draw(&self.lock, area, theme::MUTED);
    }

    /// Whether the player picked this card. Says what a locked one needs.
    fn picked(&self, ui: &mut Ui, card: &Card, unlock: Unlock) -> bool {
        let clicked = ui.click(card.area);
        if clicked && !card.open {
            ui.toast(format!("Locked: {}", unlock.goal()));
        }
        clicked && card.open
    }
}

impl Card {
    fn name_color(&self) -> Color {
        match (self.open, self.hover) {
            (_, true) => theme::ICE,
            (true, _) => theme::TEXT,
            (false, _) => theme::FAINT,
        }
    }

    /// The name, and under it the goal or whether it is in use.
    fn words(&self, ui: &Ui, name: &str, unlock: Unlock, x: f32, cy: f32, align: Align) {
        ui.text_mid(name, x, cy, 20.0, Weight::ExtraBold, self.name_color(), align);
        let (tag, color) = match (self.chosen, self.open) {
            (true, _) => ("Equipped".to_owned(), theme::ICE),
            (_, true) => ("Equip".to_owned(), theme::MUTED),
            _ => (unlock.goal(), theme::FAINT),
        };
        // The goals of the narrow cards need a second line.
        for (i, line) in wrap(ui, &tag, 16.0, self.area.w - 12.0).iter().enumerate() {
            ui.text_mid(line, x, cy + 21.0 + 17.0 * i as f32, 16.0, Weight::SemiBold, color, align);
        }
    }
}

fn heading(ui: &Ui, text: &str, x: f32) {
    ui.text_mid(text, x, HEADING_Y, 21.0, Weight::Bold, theme::MUTED, Align::Left);
}

/// How many of a section's things are open, at the right of its heading.
fn count(ui: &Ui, player: &Player, unlocks: impl ExactSizeIterator<Item = Unlock>) {
    let all = unlocks.len();
    let open = unlocks.filter(|&u| player.is_open(u)).count();
    let text = format!("{open} of {all} unlocked");
    let x = GRID.right();
    ui.text_mid(&text, x, HEADING_Y, 18.0, Weight::SemiBold, theme::FAINT, Align::Right);
}

/// The `i`th place in a grid as wide as `GRID` that starts at `x`, `y`.
fn cell(x: f32, y: f32, i: usize, columns: usize, height: f32) -> Rect {
    let width = (GRID.w + GAP) / columns as f32 - GAP;
    let (column, row) = ((i % columns) as f32, (i / columns) as f32);
    Rect::new(x + column * (width + GAP), y + row * (height + GAP), width, height)
}

/// Draws the ground of a card, with the ice outline when it is in use.
fn card(ui: &Ui, player: &Player, area: Rect, unlock: Unlock, chosen: bool) -> Card {
    ui.fill(area, if chosen { theme::SELECTED } else { theme::PANEL });
    if chosen {
        let outline = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
        ui.border(outline, 3.0, theme::ICE);
    }
    Card { area, open: player.is_open(unlock), chosen, hover: ui.hover(area) }
}
