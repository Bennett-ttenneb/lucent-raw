//! Remembers where the main window was, how big it was and whether it was maximised, so it opens the same way next time.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
struct State {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    maximized: bool,
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    // a Store copy keeps its own: in the ordinary version's folder it would change that version's window too
    let dir = if crate::update::packaged() { app.path().home_dir().map(|d| d.join("Lucent Raw")) } else { app.path().app_config_dir() };
    dir.ok().map(|d| d.join("window.json"))
}

fn read(app: &AppHandle) -> Option<State> {
    serde_json::from_str(&std::fs::read_to_string(file(app)?).ok()?).ok()
}

/// A saved window is used only if a good part of it is on a screen that is connected now (a laptop taken off a second monitor must
/// not open its window out of sight) and it is not smaller than the program can work in. `screens` are (x, y, width, height).
fn fits(s: &State, screens: &[(i32, i32, u32, u32)]) -> bool {
    if s.w < 800 || s.h < 500 || s.w > 20_000 || s.h > 20_000 {
        return false;
    }
    // the middle of the title bar must be on a screen, so it can be grabbed
    let (cx, cy) = (s.x as i64 + s.w as i64 / 2, s.y as i64 + 20);
    screens.iter().any(|&(x, y, w, h)| cx >= x as i64 && cx < x as i64 + w as i64 && cy >= y as i64 && cy < y as i64 + h as i64)
}

/// Put the window where it was. Nothing is done when nothing was saved or the saved place is no longer on a screen.
pub fn restore(win: &WebviewWindow) {
    let app = win.app_handle();
    let Some(s) = read(app) else { return };
    let screens: Vec<(i32, i32, u32, u32)> =
        win.available_monitors().unwrap_or_default().iter().map(|m| (m.position().x, m.position().y, m.size().width, m.size().height)).collect();
    if !fits(&s, &screens) {
        return;
    }
    let _ = win.set_size(PhysicalSize::new(s.w, s.h));
    let _ = win.set_position(PhysicalPosition::new(s.x, s.y));
    if s.maximized {
        let _ = win.maximize();
    }
}

/// Write down where the window is. A minimised window has no real place, and a maximised one keeps the size it had before.
pub fn save(win: &WebviewWindow) {
    let app = win.app_handle();
    if win.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = win.is_maximized().unwrap_or(false);
    let now = match (win.outer_position(), win.outer_size()) {
        (Ok(p), Ok(z)) => Some(State { x: p.x, y: p.y, w: z.width, h: z.height, maximized }),
        _ => None,
    };
    let state = match (maximized, read(app), now) {
        (true, Some(old), _) => State { maximized: true, ..old },
        (_, _, Some(n)) => n,
        _ => return,
    };
    if let (Some(f), Ok(text)) = (file(app), serde_json::to_string(&state)) {
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(f, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: [(i32, i32, u32, u32); 1] = [(0, 0, 1920, 1080)];
    const TWO: [(i32, i32, u32, u32); 2] = [(0, 0, 1920, 1080), (1920, 0, 1920, 1080)];

    fn at(x: i32, y: i32, w: u32, h: u32) -> State {
        State { x, y, w, h, maximized: false }
    }

    #[test]
    fn a_window_on_a_connected_screen_is_kept_and_one_that_is_off_screen_is_not() {
        assert!(fits(&at(100, 50, 1440, 900), &ONE));
        assert!(fits(&at(2000, 50, 1440, 900), &TWO));
        assert!(!fits(&at(2000, 50, 1440, 900), &ONE), "the second monitor was unplugged");
        assert!(!fits(&at(-32000, -32000, 1440, 900), &ONE), "a minimised window has no place");
        assert!(!fits(&at(100, 50, 200, 200), &ONE), "too small to work in");
    }
}
