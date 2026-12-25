//! A one-line text field: [`TextEdit`] holds the text and the caret,
//! [`TextInput`] connects it to the keyboard, the mouse and the screen.

use crate::theme;
use crate::ui::{Align, Ui, Weight};
use macroquad::miniquad::window;
use macroquad::prelude::*;
use std::ops::Range;

/// Seconds a key is held before it repeats, and between the repeats.
const REPEAT_DELAY: f32 = 0.4;
const REPEAT_EVERY: f32 = 0.035;
/// Seconds the caret is shown, and then hidden.
const BLINK: f32 = 0.5;
const PADDING: f32 = 16.0;

/// Text being edited. Positions count characters.
#[derive(Clone, Debug)]
pub struct TextEdit {
    chars: Vec<char>,
    caret: usize,
    /// The other end of the selection; equal to `caret` when nothing is selected.
    anchor: usize,
    max: usize,
    allows: fn(char) -> bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Home,
    End,
}

impl TextEdit {
    /// An empty text of at most `max` characters, all of which `allows` accepts.
    pub fn new(max: usize, allows: fn(char) -> bool) -> TextEdit {
        TextEdit { chars: Vec::new(), caret: 0, anchor: 0, max, allows }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    /// Replaces everything and puts the caret at the end.
    pub fn set(&mut self, text: &str) {
        self.select_all();
        self.remove(self.selection());
        self.insert(text);
    }

    /// Types `text` over the selection. Returns whether all of its characters
    /// are allowed; those that are not, or do not fit, are left out.
    pub fn insert(&mut self, text: &str) -> bool {
        let good: Vec<char> = text.chars().filter(|&c| (self.allows)(c)).collect();
        if !good.is_empty() {
            self.remove(self.selection());
            for &c in good.iter().take(self.max - self.chars.len()) {
                self.chars.insert(self.caret, c);
                self.caret += 1;
            }
            self.anchor = self.caret;
        }
        good.len() == text.chars().count()
    }

    pub fn selection(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    pub fn selected_text(&self) -> String {
        self.chars[self.selection()].iter().collect()
    }

    pub fn select_all(&mut self) {
        (self.anchor, self.caret) = (0, self.chars.len());
    }

    fn remove(&mut self, range: Range<usize>) {
        self.caret = range.start;
        self.anchor = range.start;
        self.chars.drain(range);
    }

    /// Removes the selection, or the character before the caret.
    pub fn backspace(&mut self) {
        let mut range = self.selection();
        if range.is_empty() {
            range.start = range.start.saturating_sub(1);
        }
        self.remove(range);
    }

    /// Removes the selection, or the character after the caret.
    pub fn delete(&mut self) {
        let mut range = self.selection();
        if range.is_empty() {
            range.end = (range.end + 1).min(self.chars.len());
        }
        self.remove(range);
    }

    /// Moves the caret. With `select` the selection grows along.
    pub fn go(&mut self, motion: Motion, select: bool) {
        let selected = self.selection();
        let jump = !select && !selected.is_empty();
        let to = match motion {
            Motion::Left if jump => selected.start,
            Motion::Right if jump => selected.end,
            Motion::Left => self.caret.saturating_sub(1),
            Motion::Right => self.caret + 1,
            Motion::Home => 0,
            Motion::End => self.chars.len(),
        };
        self.place(to, select);
    }

    /// Puts the caret before the character at `position`.
    pub fn place(&mut self, position: usize, select: bool) {
        self.caret = position.min(self.chars.len());
        if !select {
            self.anchor = self.caret;
        }
    }
}

/// What the player did to a [`TextInput`] this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEvent {
    Changed,
    /// Enter was pressed. The field stays focused until [`TextInput::leave`].
    Confirmed,
    /// The player clicked somewhere else.
    Left,
    /// Escape was pressed. The text is what it was before editing.
    Cancelled,
}

/// A text field on the screen. Call [`TextInput::frame`] in every frame, also
/// when it is not used, so that keys meant for other things are thrown away.
pub struct TextInput {
    edit: TextEdit,
    focused: bool,
    /// The text when the field got the focus.
    before: String,
    /// Seconds since the caret last moved.
    blink: f32,
    /// The held editing key and the seconds until it repeats.
    held: Option<(KeyCode, f32)>,
    /// The mouse is selecting.
    dragging: bool,
    refused: bool,
}

impl TextInput {
    pub fn new(max: usize, allows: fn(char) -> bool) -> TextInput {
        TextInput {
            edit: TextEdit::new(max, allows),
            focused: false,
            before: String::new(),
            blink: 0.0,
            held: None,
            dragging: false,
            refused: false,
        }
    }

    pub fn text(&self) -> String {
        self.edit.text()
    }

    pub fn set_text(&mut self, text: &str) {
        self.edit.set(text);
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Whether the last thing typed had a character that is not allowed.
    pub fn refused(&self) -> bool {
        self.refused
    }

    /// Takes the focus away.
    pub fn leave(&mut self) {
        self.focused = false;
        self.dragging = false;
        self.refused = false;
        self.held = None;
        self.edit.go(Motion::End, false);
    }

    /// Handles the input and draws the field. `error` gives it a red border.
    pub fn frame(&mut self, ui: &mut Ui, area: Rect, error: bool) -> Option<TextEvent> {
        // The queue keeps what was typed before, on other screens too.
        let typed: String = std::iter::from_fn(get_char_pressed).collect();
        let was = self.edit.text();
        let mut event = None;
        self.blink += get_frame_time();
        if self.focused {
            event = self.keyboard(&typed);
        }

        let look = self.look(ui, area);
        if ui.click(area) {
            if !self.focused {
                self.focused = true;
                self.before = self.edit.text();
            }
            self.dragging = true;
            self.edit.place(look.position_at(ui.mouse.x), false);
            self.blink = 0.0;
        } else if ui.pressed && self.focused {
            self.leave();
            event = Some(TextEvent::Left);
        } else if self.dragging {
            self.edit.place(look.position_at(ui.mouse.x), true);
            self.dragging = ui.down;
        }

        self.draw(ui, area, error);
        event.or((self.edit.text() != was).then_some(TextEvent::Changed))
    }

    fn keyboard(&mut self, typed: &str) -> Option<TextEvent> {
        if is_key_pressed(KeyCode::Escape) {
            self.edit.set(&self.before.clone());
            self.leave();
            return Some(TextEvent::Cancelled);
        }
        let either = |check: fn(KeyCode) -> bool, a, b| check(a) || check(b);
        // A quick shortcut can be over by now, but its letter still arrives.
        let held = |a, b| either(is_key_down, a, b) || either(is_key_released, a, b);
        let control = held(KeyCode::LeftControl, KeyCode::RightControl)
            || held(KeyCode::LeftSuper, KeyCode::RightSuper);
        let shift = held(KeyCode::LeftShift, KeyCode::RightShift);
        // On Windows AltGr, which types letters, also counts as Ctrl.
        let shortcut = control && !held(KeyCode::LeftAlt, KeyCode::RightAlt);

        if shortcut {
            if is_key_pressed(KeyCode::A) {
                self.edit.select_all();
            }
            let copy = is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::X);
            if copy && !self.edit.selection().is_empty() {
                window::clipboard_set(&self.edit.selected_text());
                if is_key_pressed(KeyCode::X) {
                    self.edit.delete();
                }
            }
            if is_key_pressed(KeyCode::V) {
                let text = window::clipboard_get().unwrap_or_default();
                self.refused = !self.edit.insert(text.trim());
                self.blink = 0.0;
            }
        } else {
            // Backspace, Enter and the like arrive as characters too.
            let text: String = typed.chars().filter(|c| !c.is_control()).collect();
            if !text.is_empty() {
                self.refused = !self.edit.insert(&text);
                self.blink = 0.0;
            }
        }

        for key in [
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Home,
            KeyCode::End,
        ] {
            for _ in 0..self.strokes(key) {
                match key {
                    KeyCode::Backspace => self.edit.backspace(),
                    KeyCode::Delete => self.edit.delete(),
                    KeyCode::Left => self.edit.go(Motion::Left, shift),
                    KeyCode::Right => self.edit.go(Motion::Right, shift),
                    KeyCode::Home => self.edit.go(Motion::Home, shift),
                    _ => self.edit.go(Motion::End, shift),
                }
                self.refused = false;
                self.blink = 0.0;
            }
        }
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        enter.then_some(TextEvent::Confirmed)
    }

    /// How often `key` counts as pressed this frame, with repeats when held.
    fn strokes(&mut self, key: KeyCode) -> usize {
        if is_key_pressed(key) {
            self.held = Some((key, REPEAT_DELAY));
            return 1;
        }
        let Some((held, left)) = &mut self.held else { return 0 };
        if *held != key {
            return 0;
        }
        if !is_key_down(key) {
            self.held = None;
            return 0;
        }
        // At most one a frame, so a hiccup does not wipe the text.
        *left -= get_frame_time();
        if *left > 0.0 {
            return 0;
        }
        *left = REPEAT_EVERY;
        1
    }

    /// Where each character goes. Text too long for the field is made smaller.
    fn look(&self, ui: &Ui, area: Rect) -> Look {
        const WEIGHT: Weight = Weight::Bold;
        let text = self.edit.text();
        let room = area.w - 2.0 * PADDING;
        let mut size = (area.h * 0.5).round();
        let width = ui.text_width(&text, size, WEIGHT);
        if width > room {
            size = (size * room / width).floor();
        }
        let ends = text.char_indices().map(|(i, _)| i).chain([text.len()]);
        let edges =
            ends.map(|end| area.x + PADDING + ui.text_width(&text[..end], size, WEIGHT)).collect();
        Look { text, size, weight: WEIGHT, edges }
    }

    fn draw(&self, ui: &Ui, area: Rect, error: bool) {
        let look = self.look(ui, area);
        let border = if error {
            theme::RED
        } else if self.focused || ui.hover(area) {
            theme::ICE
        } else {
            theme::BUTTON_BORDER
        };
        ui.fill(area, if self.focused { theme::WINDOW_BAR } else { theme::PANEL });
        ui.border(area, 2.0, border);
        let cy = area.center().y;
        let height = area.h * 0.56;
        let selected = self.edit.selection();
        if self.focused && !selected.is_empty() {
            let (from, to) = (look.edges[selected.start], look.edges[selected.end]);
            ui.fill(Rect::new(from, cy - height / 2.0, to - from, height), theme::BLUE_SIDE);
        }
        let x = area.x + PADDING;
        ui.text_mid(&look.text, x, cy, look.size, look.weight, theme::TEXT, Align::Left);
        if self.focused && self.blink % (2.0 * BLINK) < BLINK {
            let x = look.edges[self.edit.caret];
            ui.fill(Rect::new(x - 2.0, cy - height / 2.0, 2.0, height), theme::ICE);
        }
    }
}

struct Look {
    text: String,
    size: f32,
    weight: Weight,
    /// The left edge of each character, then the end of the text.
    edges: Vec<f32>,
}

impl Look {
    /// The caret position nearest to `x`.
    fn position_at(&self, x: f32) -> usize {
        self.edges.windows(2).take_while(|e| x > (e[0] + e[1]) / 2.0).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(text: &str) -> TextEdit {
        let mut edit = TextEdit::new(8, |c| c.is_alphanumeric() || c == ' ');
        edit.set(text);
        edit
    }

    #[test]
    fn typing_and_removing() {
        let mut e = edit("Şah");
        assert!(e.insert("ğı"));
        assert_eq!((e.text().as_str(), e.caret), ("Şahğı", 5));
        e.go(Motion::Home, false);
        e.backspace();
        e.delete();
        assert!(e.insert("İ"));
        assert_eq!(e.text(), "İahğı");
        e.go(Motion::Right, false);
        e.backspace();
        assert_eq!(e.text(), "İhğı");
        e.go(Motion::End, false);
        e.delete();
        e.go(Motion::Right, false);
        assert_eq!((e.text().as_str(), e.caret), ("İhğı", 4));
    }

    #[test]
    fn leaves_out_what_is_not_allowed_or_does_not_fit() {
        let mut e = edit("abcdef");
        assert!(!e.insert("@"));
        assert_eq!(e.text(), "abcdef");
        // Too long is not a wrong character.
        assert!(e.insert("ghij"));
        assert_eq!((e.text().as_str(), e.caret), ("abcdefgh", 8));
        assert!(!e.insert("x\n"));
        assert_eq!(e.text(), "abcdefgh");
    }

    #[test]
    fn selection() {
        let mut e = edit("abcdefgh");
        e.select_all();
        // A refused character does not remove the selection.
        assert!(!e.insert("@"));
        assert_eq!(e.selected_text(), "abcdefgh");
        assert!(e.insert("xy"));
        assert_eq!(e.text(), "xy");

        let mut e = edit("abcd");
        e.go(Motion::Left, true);
        e.go(Motion::Left, true);
        assert_eq!(e.selected_text(), "cd");
        e.go(Motion::Left, false);
        assert_eq!((e.caret, e.selection()), (2, 2..2));
        e.go(Motion::Home, true);
        e.delete();
        assert_eq!((e.text().as_str(), e.caret), ("cd", 0));
        e.place(99, true);
        e.backspace();
        assert_eq!((e.text().as_str(), e.caret), ("", 0));
        e.backspace();
        e.delete();
    }

    #[test]
    fn clicking_picks_the_nearest_gap() {
        let look = Look {
            text: "abc".into(),
            size: 1.0,
            weight: Weight::Bold,
            edges: vec![10.0, 20.0, 30.0, 40.0],
        };
        let at = [0.0, 14.0, 16.0, 26.0, 34.0, 36.0, 99.0].map(|x| look.position_at(x));
        assert_eq!(at, [0, 0, 1, 2, 2, 3, 3]);
    }
}
