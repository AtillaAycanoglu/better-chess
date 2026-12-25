//! The game's own window bar.
//!
//! macroquad always asks for a window with the system's title bar. On Windows
//! that bar is taken off right after the start and the game draws its own. On
//! other systems the system's bar stays, and `Frame::is_custom` is false.

use crate::art::Art;
use crate::theme;
use crate::ui::{Ui, WIDTH};
use chess_core::PieceKind;
use macroquad::prelude::*;

/// Height of the bar in design units. Screens start below it.
pub const BAR: f32 = 36.0;
const BUTTON: f32 = 46.0;

pub struct Frame {
    custom: bool,
    /// While the bar is dragged: from the window's corner to the mouse, in
    /// screen pixels.
    grab: Option<(i32, i32)>,
}

impl Frame {
    /// Takes off the system's bar and gives the window its size, like
    /// `set_size`.
    pub fn new((width, height): (u32, u32)) -> Frame {
        let custom = system::remove_bar();
        set_size(width, height);
        Frame { custom, grab: None }
    }

    /// Whether the game draws the bar itself.
    pub fn is_custom(&self) -> bool {
        self.custom
    }

    /// Draws the bar and handles dragging, minimizing and closing.
    pub fn draw(&mut self, ui: &mut Ui, art: &Art) {
        if !self.custom {
            return;
        }
        ui.fill(Rect::new(0.0, 0.0, WIDTH, BAR), theme::WINDOW_BAR);
        // The two sides of the arena, cut by the same slash as the big art.
        let slash = |x: f32, width: f32, color| {
            let lean = 9.0;
            let (left, right) = (x + lean, x + lean + width);
            let (low_left, low_right) = (x, x + width);
            ui.polygon(
                &[vec2(left, 0.0), vec2(right, 0.0), vec2(low_right, BAR), vec2(low_left, BAR)],
                color,
            );
        };
        ui.fill(Rect::new(0.0, 0.0, 50.0, BAR), theme::RED_SIDE);
        slash(44.0, 30.0, theme::BLUE_SIDE);
        slash(42.0, 5.0, theme::TEXT);
        art.icon(PieceKind::Knight, 14.0, 7.0, 22.0, theme::TEXT);

        let minimize = Rect::new(WIDTH - 2.0 * BUTTON, 0.0, BUTTON, BAR);
        let close = Rect::new(WIDTH - BUTTON, 0.0, BUTTON, BAR);
        let line = |a: Vec2, b: Vec2, color| draw_line(a.x, a.y, b.x, b.y, 2.0, color);

        let color = button(ui, minimize, theme::OPTION);
        let c = minimize.center();
        line(c - vec2(6.0, 0.0), c + vec2(6.0, 0.0), color);

        let color = button(ui, close, theme::RED);
        let c = close.center();
        line(c - vec2(5.0, 5.0), c + vec2(5.0, 5.0), color);
        line(c + vec2(5.0, -5.0), c + vec2(-5.0, 5.0), color);

        if ui.click(minimize) {
            system::minimize();
        } else if ui.click(close) {
            // The main loop decides, as for the system's own ways to close.
            miniquad::window::request_quit();
        } else if ui.pressed && ui.hover(Rect::new(0.0, 0.0, minimize.x, BAR)) {
            self.grab = system::grab_offset();
        }
        if !ui.down {
            self.grab = None;
        }
        if let Some(offset) = self.grab {
            system::move_to_mouse(offset);
        }
    }
}

/// Resizes the window around the middle of the screen. The size counts the
/// window bar, like the design's 1280x720. It is for a 100% display and grows
/// with the system's scaling, up to 90% of the screen.
///
/// Use this instead of macroquad's `request_new_screen_size`, which would add
/// the size of the bar that is no longer there.
pub fn set_size(width: u32, height: u32) {
    system::set_size(width as f32, height as f32);
}

/// Lights up a hovered button and returns the colour of its symbol.
fn button(ui: &Ui, area: Rect, lit: Color) -> Color {
    if !ui.hover(area) {
        return theme::FAINT;
    }
    ui.fill(area, lit);
    theme::TEXT
}

#[cfg(windows)]
mod system {
    use macroquad::miniquad;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// miniquad keeps the window handle to itself, so look it up: it is this
    /// thread's only window of that class.
    fn window() -> Option<HWND> {
        unsafe extern "system" fn check(window: HWND, found: LPARAM) -> BOOL {
            let mut name = [0u16; 32];
            let length = GetClassNameW(window, name.as_mut_ptr(), name.len() as i32);
            if String::from_utf16_lossy(&name[..length as usize]) != "MINIQUADAPP" {
                return 1;
            }
            *(found as *mut HWND) = window;
            0
        }
        let mut found: HWND = std::ptr::null_mut();
        // SAFETY: `check` only runs during this call, while `found` is alive.
        unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(check), &raw mut found as LPARAM) };
        (!found.is_null()).then_some(found)
    }

    pub fn remove_bar() -> bool {
        let Some(window) = window() else { return false };
        // The two buttons' flags keep the taskbar menu and minimizing by a
        // click on the taskbar.
        let style =
            WS_POPUP | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | WS_SYSMENU | WS_MINIMIZEBOX;
        // SAFETY: plain calls on our own window.
        unsafe { SetWindowLongPtrW(window, GWL_STYLE, style as i32 as isize) != 0 }
    }

    pub fn set_size(width: f32, height: f32) {
        let Some(window) = window() else { return };
        let mut area = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: `area` is a valid RECT to write to.
        if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) } == 0 {
            return;
        }
        let (room_x, room_y) = ((area.right - area.left) as f32, (area.bottom - area.top) as f32);
        let scale =
            miniquad::window::dpi_scale().min(room_x * 0.9 / width).min(room_y * 0.9 / height);
        let (w, h) = ((width * scale) as i32, (height * scale) as i32);
        let x = area.left + (room_x as i32 - w) / 2;
        let y = area.top + (room_y as i32 - h) / 2;
        let flags = SWP_NOZORDER | SWP_FRAMECHANGED;
        // SAFETY: plain call on our own window.
        unsafe { SetWindowPos(window, std::ptr::null_mut(), x, y, w, h, flags) };
    }

    fn mouse() -> Option<POINT> {
        let mut point = POINT { x: 0, y: 0 };
        // SAFETY: `point` is a valid POINT to write to.
        (unsafe { GetCursorPos(&mut point) } != 0).then_some(point)
    }

    pub fn grab_offset() -> Option<(i32, i32)> {
        let mouse = mouse()?;
        let mut area = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: `area` is a valid RECT to write to.
        let known = unsafe { GetWindowRect(window()?, &mut area) } != 0;
        known.then_some((mouse.x - area.left, mouse.y - area.top))
    }

    pub fn move_to_mouse((dx, dy): (i32, i32)) {
        let (Some(window), Some(mouse)) = (window(), mouse()) else { return };
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        let (x, y) = (mouse.x - dx, mouse.y - dy);
        // SAFETY: plain call on our own window.
        unsafe { SetWindowPos(window, std::ptr::null_mut(), x, y, 0, 0, flags) };
    }

    pub fn minimize() {
        let Some(window) = window() else { return };
        // Posted, so it happens after this frame is drawn.
        // SAFETY: plain call on our own window.
        unsafe { PostMessageW(window, WM_SYSCOMMAND, SC_MINIMIZE as usize, 0) };
    }
}

/// Elsewhere the system's own bar stays, so there is nothing to do.
#[cfg(not(windows))]
mod system {
    pub fn remove_bar() -> bool {
        false
    }

    pub fn set_size(width: f32, height: f32) {
        // The system adds its own bar, so leave ours out.
        let visible = height * (1.0 - super::BAR / 720.0);
        macroquad::window::request_new_screen_size(width, visible);
    }

    pub fn grab_offset() -> Option<(i32, i32)> {
        None
    }

    pub fn move_to_mouse(_: (i32, i32)) {}

    pub fn minimize() {}
}
