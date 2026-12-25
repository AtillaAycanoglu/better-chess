//! A list that shows some of its rows at a time.

use crate::theme;
use crate::ui::Ui;
use macroquad::prelude::*;

/// What the wheel reports for one notch: Windows counts in finer steps.
const NOTCH: f32 = if cfg!(windows) { 120.0 } else { 1.0 };
/// The bar never gets shorter than this.
const SHORTEST: f32 = 32.0;

/// Moves by whole rows, so nothing has to be cut off at the edges.
#[derive(Debug)]
pub struct Scroll {
    /// The first row in view.
    first: usize,
    /// Rows in the list and in view.
    total: usize,
    fits: usize,
    /// Part of a row that the wheel has turned so far. Touchpads send less
    /// than a notch at a time.
    wheel: f32,
    /// While the bar is dragged: where on it the mouse took hold.
    grip: Option<f32>,
}

impl Scroll {
    pub fn new(total: usize, fits: usize) -> Scroll {
        Scroll { first: 0, total, fits, wheel: 0.0, grip: None }
    }

    /// The rows in view.
    pub fn rows(&self) -> std::ops::Range<usize> {
        self.first..(self.first + self.fits).min(self.total)
    }

    fn last_first(&self) -> usize {
        self.total.saturating_sub(self.fits)
    }

    /// Scrolls just far enough that `row` is in view.
    pub fn show(&mut self, row: usize) {
        self.first =
            self.first.clamp((row + 1).saturating_sub(self.fits), row).min(self.last_first());
    }

    fn turn(&mut self, rows: f32) {
        self.wheel += rows;
        let whole = self.wheel.trunc();
        self.wheel -= whole;
        self.first = self.first.saturating_add_signed(whole as isize).min(self.last_first());
    }

    /// Top and height of the bar in a track of `height`.
    fn thumb(&self, height: f32) -> (f32, f32) {
        let size = (height * self.fits as f32 / self.total.max(1) as f32).clamp(SHORTEST, height);
        (self.first as f32 / self.last_first().max(1) as f32 * (height - size), size)
    }

    /// The first row in view when the top of the bar is at `top`.
    fn first_at(&self, top: f32, height: f32) -> usize {
        let room = (height - self.thumb(height).1).max(1.0);
        ((top / room).clamp(0.0, 1.0) * self.last_first() as f32).round() as usize
    }

    /// Follows the wheel over `list`, `per_notch` rows at a time, and draws
    /// the bar in `track` unless everything is in view.
    pub fn frame(&mut self, ui: &mut Ui, list: Rect, track: Rect, per_notch: f32) {
        if self.last_first() == 0 {
            return;
        }
        // Easier to hit than the narrow bar.
        let handle = Rect::new(track.x - 6.0, track.y, track.w + 12.0, track.h);
        if ui.hover(list) || ui.hover(handle) {
            self.turn(-mouse_wheel().1 / NOTCH * per_notch);
        }
        let (top, size) = self.thumb(track.h);
        let at = ui.mouse.y - track.y;
        if ui.pressed && ui.hover(handle) {
            // Beside the bar, its middle comes to the mouse.
            let on_bar = (top..top + size).contains(&at);
            self.grip = Some(if on_bar { at - top } else { size / 2.0 });
        }
        if !ui.down {
            self.grip = None;
        }
        if let Some(grip) = self.grip {
            self.first = self.first_at(at - grip, track.h);
        }
        let active = ui.hover(handle) || self.grip.is_some();
        if active {
            ui.show_pointer();
        }
        let (top, size) = self.thumb(track.h);
        ui.fill(track, theme::OPTION);
        let color = if active { theme::ICE } else { theme::BUTTON_BORDER };
        ui.fill(Rect::new(track.x, track.y + top, track.w, size), color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside_the_list() {
        let mut scroll = Scroll::new(10, 6);
        scroll.turn(-3.0);
        assert_eq!(scroll.rows(), 0..6);
        scroll.turn(100.0);
        assert_eq!(scroll.rows(), 4..10);
        let mut short = Scroll::new(3, 6);
        short.turn(2.0);
        assert_eq!(short.rows(), 0..3);
        assert_eq!(Scroll::new(0, 6).rows(), 0..0);
    }

    #[test]
    fn adds_up_small_turns() {
        let mut scroll = Scroll::new(100, 6);
        for _ in 0..4 {
            scroll.turn(0.25);
        }
        assert_eq!(scroll.first, 1);
    }

    #[test]
    fn shows_a_row_with_the_least_movement() {
        let mut scroll = Scroll::new(100, 6);
        scroll.show(5);
        assert_eq!(scroll.first, 0);
        scroll.show(6);
        assert_eq!(scroll.first, 1);
        scroll.show(99);
        assert_eq!(scroll.first, 94);
        scroll.show(97);
        assert_eq!(scroll.first, 94);
        scroll.show(20);
        assert_eq!(scroll.first, 20);
        let mut short = Scroll::new(3, 6);
        short.show(2);
        assert_eq!(short.first, 0);
    }

    #[test]
    fn the_bar_reaches_both_ends() {
        let mut scroll = Scroll::new(5000, 6);
        assert_eq!(scroll.thumb(400.0), (0.0, SHORTEST));
        assert_eq!(scroll.first_at(1000.0, 400.0), 4994);
        scroll.show(4999);
        assert_eq!(scroll.thumb(400.0), (400.0 - SHORTEST, SHORTEST));
        assert_eq!(scroll.first_at(-20.0, 400.0), 0);
        for row in [0, 1234, 4994] {
            scroll.first = row;
            let there = scroll.first_at(scroll.thumb(400.0).0, 400.0);
            assert!(there.abs_diff(row) <= 1, "{row} became {there}");
        }
    }
}
