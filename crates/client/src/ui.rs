//! Drawing and input in design coordinates.
//!
//! The design is 1280x720 with a 36 px window bar on top. Where the game draws
//! that bar itself (see `window.rs`), the window shows all of it. Elsewhere the
//! system draws a bar and the window shows y 36 to 720. A camera maps that area
//! to the window: every coordinate in the client, macroquad's own draw calls
//! included, is a design coordinate.

use crate::theme;
use macroquad::prelude::*;
use sounds::Sound;

pub const WIDTH: f32 = 1280.0;
pub const BOTTOM: f32 = 720.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
    Black,
    /// Black, slanted: titles and main buttons.
    BlackItalic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Slant of `BlackItalic`, the same as browsers use for a synthetic italic.
const SLANT: f32 = 0.25;
/// Height of capital letters relative to the font size.
const CAP_HEIGHT: f32 = 0.7;

/// A number of Crowns with commas, such as `1,200`.
pub fn grouped(number: u32) -> String {
    if number < 1000 {
        return number.to_string();
    }
    format!("{},{:03}", grouped(number / 1000), number % 1000)
}

pub struct Ui {
    /// First visible y: 0 with our own window bar, otherwise its height.
    top: f32,
    fonts: [Font; 5],
    pub mouse: Vec2,
    /// The left button went down this frame.
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
    /// Design units to window units.
    scale: f32,
    pointer: bool,
    /// Where the mouse really is while [`Ui::cover`] hides it.
    covered: Option<(Vec2, bool)>,
    /// The short message, its seconds left and its y.
    toast: Option<(String, f32, f32)>,
    /// Sounds asked for and the seconds until each. `Audio` takes them.
    pub sounds: Vec<(Sound, f32)>,
}

impl Ui {
    pub fn new(top: f32) -> Ui {
        let font = |bytes: &[u8]| {
            let mut font = load_ttf_font_from_bytes(bytes).expect("the built-in font is valid");
            font.set_filter(FilterMode::Linear);
            font
        };
        Ui {
            top,
            fonts: [
                font(include_bytes!("../assets/fonts/SairaCondensed-Medium.ttf")),
                font(include_bytes!("../assets/fonts/SairaCondensed-SemiBold.ttf")),
                font(include_bytes!("../assets/fonts/SairaCondensed-Bold.ttf")),
                font(include_bytes!("../assets/fonts/SairaCondensed-ExtraBold.ttf")),
                font(include_bytes!("../assets/fonts/SairaCondensed-Black.ttf")),
            ],
            mouse: Vec2::ZERO,
            pressed: false,
            released: false,
            down: false,
            scale: 1.0,
            pointer: false,
            covered: None,
            toast: None,
            sounds: Vec::new(),
        }
    }

    pub fn begin_frame(&mut self) {
        clear_background(theme::BACKGROUND);
        self.set_camera(Vec2::ZERO);
        self.scale = screen_width() / WIDTH;
        self.mouse = vec2(
            mouse_position().0 / screen_width() * WIDTH,
            self.top + mouse_position().1 / screen_height() * (BOTTOM - self.top),
        );
        self.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.released = is_mouse_button_released(MouseButton::Left);
        self.down = is_mouse_button_down(MouseButton::Left);
        self.pointer = false;
    }

    pub fn end_frame(&mut self) {
        self.draw_toast();
        miniquad::window::set_mouse_cursor(if self.pointer {
            miniquad::CursorIcon::Pointer
        } else {
            miniquad::CursorIcon::Default
        });
    }

    /// Moves everything drawn from now on by `shift`. Pass zero to undo.
    pub fn set_camera(&self, shift: Vec2) {
        set_camera(&Camera2D {
            target: vec2(WIDTH / 2.0, (self.top + BOTTOM) / 2.0) - shift,
            zoom: vec2(2.0 / WIDTH, 2.0 / (BOTTOM - self.top)),
            ..Default::default()
        });
    }

    pub fn hover(&self, area: Rect) -> bool {
        area.contains(self.mouse)
    }

    /// Plays `sound` in `delay` seconds.
    pub fn play(&mut self, sound: Sound, delay: f32) {
        self.sounds.push((sound, delay));
    }

    /// Whether `area` was clicked this frame. Also shows the hand cursor and
    /// makes the click heard.
    pub fn click(&mut self, area: Rect) -> bool {
        let hover = self.hover(area);
        self.pointer |= hover;
        let clicked = hover && self.pressed;
        if clicked {
            self.play(Sound::Click, 0.0);
        }
        clicked
    }

    /// Shows the hand cursor this frame.
    pub fn show_pointer(&mut self) {
        self.pointer = true;
    }

    /// Shows a short message at the bottom of the window.
    pub fn toast(&mut self, message: impl Into<String>) {
        self.toast_at(message.into(), BOTTOM - 84.0);
    }

    /// Like [`Ui::toast`], under the navigation bar. For screens with a main
    /// button at the bottom.
    pub fn toast_on_top(&mut self, message: impl Into<String>) {
        self.toast_at(message.into(), 112.0);
    }

    fn toast_at(&mut self, message: String, y: f32) {
        // Longer sentences take longer to read.
        let time = (0.07 * message.chars().count() as f32).max(2.2);
        self.toast = Some((message, time, y));
    }

    fn font(&self, weight: Weight) -> &Font {
        &self.fonts[match weight {
            Weight::Medium => 0,
            Weight::SemiBold => 1,
            Weight::Bold => 2,
            Weight::ExtraBold => 3,
            Weight::Black | Weight::BlackItalic => 4,
        }]
    }

    fn font_size(&self, size: f32) -> u16 {
        (size * self.scale).round().max(1.0) as u16
    }

    pub fn text_width(&self, text: &str, size: f32, weight: Weight) -> f32 {
        measure_text(text, Some(self.font(weight)), self.font_size(size), 1.0 / self.scale).width
    }

    /// `text`, or as much of it as fits in `width` with dots at the end.
    pub fn fitted(&self, text: &str, width: f32, size: f32, weight: Weight) -> String {
        if self.text_width(text, size, weight) <= width {
            return text.to_owned();
        }
        let mut short = String::new();
        for c in text.chars() {
            short.push(c);
            if self.text_width(&format!("{short}..."), size, weight) > width {
                short.pop();
                break;
            }
        }
        short.trim_end().to_owned() + "..."
    }

    /// Draws `text` with its baseline at `y`.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        weight: Weight,
        color: Color,
        align: Align,
    ) {
        let left = match align {
            Align::Left => x,
            Align::Center => x - self.text_width(text, size, weight) / 2.0,
            Align::Right => x - self.text_width(text, size, weight),
        };
        let params = TextParams {
            font: Some(self.font(weight)),
            font_size: self.font_size(size),
            font_scale: 1.0 / self.scale,
            color,
            ..Default::default()
        };
        if weight != Weight::BlackItalic {
            draw_text_ex(text, left, y, params);
            return;
        }
        // x' = x + SLANT * (y - y')
        let shear = Mat4::from_cols(
            Vec4::X,
            vec4(-SLANT, 1.0, 0.0, 0.0),
            Vec4::Z,
            vec4(SLANT * y, 0.0, 0.0, 1.0),
        );
        self.with_matrix(shear, || {
            draw_text_ex(text, left, y, params);
        });
    }

    /// Like [`Ui::text`], with the capitals centred vertically on `cy`.
    #[allow(clippy::too_many_arguments)]
    pub fn text_mid(
        &self,
        text: &str,
        x: f32,
        cy: f32,
        size: f32,
        weight: Weight,
        color: Color,
        align: Align,
    ) {
        // Centre a slanted word by its middle instead of its feet.
        let x = if weight == Weight::BlackItalic && align == Align::Center {
            x - SLANT * CAP_HEIGHT * size / 2.0
        } else {
            x
        };
        self.text(text, x, cy + CAP_HEIGHT * size / 2.0, size, weight, color, align);
    }

    /// Makes a name of any length fit into `room`: a little smaller first,
    /// then cut short.
    pub fn fit(&self, text: &str, size: f32, weight: Weight, room: f32) -> (String, f32) {
        let width = self.text_width(text, size, weight);
        if width <= room {
            return (text.to_owned(), size);
        }
        let size = size * (room / width).max(0.62);
        if self.text_width(text, size, weight) <= room + 1.0 {
            return (text.to_owned(), size);
        }
        let mut short = text.to_owned();
        while !short.is_empty() && self.text_width(&(short.clone() + "..."), size, weight) > room {
            short.pop();
        }
        (short.trim_end().to_owned() + "...", size)
    }

    /// Hides the mouse from everything drawn until [`Ui::uncover`], when it
    /// is over `area`. For a panel that is drawn later, on top.
    pub fn cover(&mut self, area: Rect) {
        // What is being dragged stays under the hand of the player.
        if self.hover(area) && (self.pressed || !self.down) {
            self.covered = Some((self.mouse, self.pressed));
            self.mouse = Vec2::splat(-1e4);
            self.pressed = false;
        }
    }

    pub fn uncover(&mut self) {
        if let Some((mouse, pressed)) = self.covered.take() {
            self.mouse = mouse;
            self.pressed = pressed;
        }
    }

    /// Runs `draw` with an extra transform.
    pub fn with_matrix(&self, matrix: Mat4, draw: impl FnOnce()) {
        // SAFETY: the client draws from one thread, and the reference is not
        // held while `draw` runs.
        unsafe { get_internal_gl() }.quad_gl.push_model_matrix(matrix);
        draw();
        unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
    }

    pub fn fill(&self, area: Rect, color: Color) {
        draw_rectangle(area.x, area.y, area.w, area.h, color);
    }

    /// A border of `width` drawn inside `area`.
    pub fn border(&self, area: Rect, width: f32, color: Color) {
        let Rect { x, y, w, h } = area;
        draw_rectangle(x, y, w, width, color);
        draw_rectangle(x, y + h - width, w, width, color);
        draw_rectangle(x, y + width, width, h - 2.0 * width, color);
        draw_rectangle(x + w - width, y + width, width, h - 2.0 * width, color);
    }

    /// Fills a convex polygon.
    pub fn polygon(&self, points: &[Vec2], color: Color) {
        for i in 2..points.len() {
            draw_triangle(points[0], points[i - 1], points[i], color);
        }
    }

    /// The Crowns icon in a `size` square at `x`, `y`.
    pub fn crown(&self, x: f32, y: f32, size: f32, alpha: f32) {
        let at = |(px, py): (f32, f32)| vec2(x, y) + vec2(px, py) * size / 24.0;
        let gold = theme::fade(theme::GOLD, alpha);
        for part in [
            [(2.0, 6.0), (7.0, 11.0), (4.0, 20.0), (4.0, 20.0)],
            [(7.0, 11.0), (12.0, 3.0), (17.0, 11.0), (17.0, 11.0)],
            [(22.0, 6.0), (20.0, 20.0), (17.0, 11.0), (17.0, 11.0)],
            [(7.0, 11.0), (17.0, 11.0), (20.0, 20.0), (4.0, 20.0)],
        ] {
            self.polygon(&part.map(at), gold);
        }
        let (from, to) = (at((4.0, 20.0)), at((20.0, 23.0)));
        let base = Rect::new(from.x, from.y, to.x - from.x, to.y - from.y);
        self.fill(base, theme::fade(theme::GOLD_SHADE, alpha));
    }

    /// The red main button. Returns whether it was clicked.
    pub fn primary_button(&mut self, area: Rect, label: &str, size: f32) -> bool {
        self.main_button(area, label, size, [theme::RED, theme::hex(0xFF5A72)])
    }

    /// The main button in gold, for getting Crowns.
    pub fn gold_button(&mut self, area: Rect, label: &str, size: f32) -> bool {
        self.main_button(area, label, size, [theme::GOLD, theme::hex(0xFFD978)])
    }

    /// `colors` are for the usual look and under the mouse.
    fn main_button(&mut self, area: Rect, label: &str, size: f32, colors: [Color; 2]) -> bool {
        let color = colors[usize::from(self.hover(area))];
        self.fill(area, color);
        let c = area.center();
        self.text_mid(label, c.x, c.y, size, Weight::BlackItalic, theme::ON_RED, Align::Center);
        self.click(area)
    }

    /// Stands where a main button would be when there is nothing to click.
    pub fn idle_button(&self, area: Rect, label: &str, size: f32) {
        self.fill(area, theme::PANEL);
        let (label, size) = self.fit(label, size, Weight::BlackItalic, area.w - 60.0);
        let c = area.center();
        self.text_mid(&label, c.x, c.y, size, Weight::BlackItalic, theme::FAINT, Align::Center);
    }

    /// A dark button with a border. Returns whether it was clicked.
    pub fn secondary_button(&mut self, area: Rect, label: &str, size: f32) -> bool {
        let hover = self.hover(area);
        self.fill(area, theme::PANEL);
        self.border(area, 2.0, if hover { theme::ICE } else { theme::BUTTON_BORDER });
        let c = area.center();
        self.text_mid(label, c.x, c.y, size, Weight::ExtraBold, theme::TEXT, Align::Center);
        self.click(area)
    }

    fn draw_toast(&mut self) {
        let Some((message, left, y)) = self.toast.take() else { return };
        let alpha = (left / 0.3).min(1.0);
        let width = self.text_width(&message, 21.0, Weight::Bold) + 48.0;
        let area = Rect::new((WIDTH - width) / 2.0, y, width, 48.0);
        self.fill(area, theme::fade(theme::TEXT, alpha));
        self.text_mid(
            &message,
            WIDTH / 2.0,
            area.center().y,
            21.0,
            Weight::Bold,
            theme::fade(theme::ON_RED, alpha),
            Align::Center,
        );
        let left = left - get_frame_time();
        if left > 0.0 {
            self.toast = Some((message, left, y));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn big_numbers_have_commas() {
        let shown = [0, 999, 1000, 26_050, 1_000_007].map(super::grouped);
        assert_eq!(shown, ["0", "999", "1,000", "26,050", "1,000,007"]);
    }
}
