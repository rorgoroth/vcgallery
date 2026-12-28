//! The app window: remembering where it was, how big it was and whether it
//! was maximized, and putting it back on the next launch.

use std::path::Path;
use std::time::Duration;

use slint::{ComponentHandle, PhysicalPosition, PhysicalSize, TimerMode};

use crate::app::{with_app, App};
use crate::backend::keys;
use crate::AppWindow;
use gallery_win::ScreenRect;

/// How often the window is checked for a move or resize. Sampling while it is
/// open also gives the bounds to return to after "maximize, then close".
const SAMPLE_EVERY: Duration = Duration::from_millis(500);

/// Smallest size a restored window may have (the Slint window has its own minimum too).
const MIN_W: i32 = 640;
const MIN_H: i32 = 480;

/// Window bounds in physical pixels (outer position, inner size).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub maximized: bool,
}

impl Geometry {
    /// `"x,y,w,h,m"` as stored in the settings.
    pub fn encode(&self) -> String {
        format!("{},{},{},{},{}", self.x, self.y, self.w, self.h, self.maximized as u8)
    }

    pub fn decode(s: &str) -> Option<Geometry> {
        let mut it = s.trim().split(',').map(|p| p.trim().parse::<i32>());
        let (x, y, w, h, m) = (it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?);
        if it.next().is_some() || w <= 0 || h <= 0 {
            return None;
        }
        Some(Geometry { x, y, w, h, maximized: m != 0 })
    }
}

/// Keep a saved window on a monitor that is still there: the monitor holding
/// most of it (else the nearest centre) decides; the size is capped to that
/// work area and the window is moved fully inside it. `None` without monitors.
pub fn clamp_geometry(g: Geometry, areas: &[ScreenRect]) -> Option<Geometry> {
    let overlap = |a: &ScreenRect| {
        let w = (g.x + g.w).min(a.right) - g.x.max(a.left);
        let h = (g.y + g.h).min(a.bottom) - g.y.max(a.top);
        if w > 0 && h > 0 { w as i64 * h as i64 } else { 0 }
    };
    let (cx, cy) = (g.x + g.w / 2, g.y + g.h / 2);
    let dist = |a: &ScreenRect| {
        let dx = (cx - ((a.left + a.right) / 2)) as i64;
        let dy = (cy - ((a.top + a.bottom) / 2)) as i64;
        dx * dx + dy * dy
    };
    let area = areas.iter().max_by_key(|a| (overlap(a), std::cmp::Reverse(dist(a))))?;
    let (aw, ah) = (area.right - area.left, area.bottom - area.top);
    let w = g.w.clamp(MIN_W.min(aw), aw);
    let h = g.h.clamp(MIN_H.min(ah), ah);
    let x = g.x.clamp(area.left, area.right - w);
    let y = g.y.clamp(area.top, area.bottom - h);
    Some(Geometry { x, y, w, h, maximized: g.maximized })
}

/// The bounds to remember, given what was remembered and what the window looks
/// like now. While maximized only the flag changes, so the normal bounds survive.
fn observe(previous: Option<Geometry>, bounds: Geometry, maximized: bool) -> Geometry {
    match previous {
        Some(p) if maximized => Geometry { maximized, ..p },
        _ => Geometry { maximized, ..bounds },
    }
}

/// The saved bounds read straight from the library database, so the window can
/// be placed before its first frame (the app itself is not built yet).
pub fn load(db: &Path) -> Option<Geometry> {
    if !db.is_file() {
        return None;
    }
    let index = gallery_core::index::Index::open(db).ok()?;
    Geometry::decode(&index.get_setting(keys::MAIN_WINDOW).ok()??)
}

/// Apply saved bounds, keeping the window on a monitor that still exists.
pub fn restore(ui: &AppWindow, saved: Geometry) {
    let Some(g) = clamp_geometry(saved, &gallery_win::work_areas()) else { return };
    let w = ui.window();
    w.set_position(PhysicalPosition::new(g.x, g.y));
    w.set_size(PhysicalSize::new(g.w as u32, g.h as u32));
    w.set_maximized(g.maximized);
}

impl App {
    /// Start watching the app window for moves and resizes.
    pub(crate) fn track_main_window(&self) {
        self.main_timer.start(TimerMode::Repeated, SAMPLE_EVERY, || with_app(|a| a.save_main_window()));
    }

    /// Remember the app window's bounds, if it is on screen.
    pub(crate) fn save_main_window(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let w = ui.window();
        // A minimized window reports a placeholder position and size, and
        // full screen (video, slideshow) is not a place to come back to.
        if !w.is_visible() || w.is_minimized() || w.is_fullscreen() {
            return;
        }
        let (size, pos) = (w.size(), w.position());
        if size.width == 0 || size.height == 0 || pos.x <= -32000 || pos.y <= -32000 {
            return;
        }
        let bounds = Geometry { x: pos.x, y: pos.y, w: size.width as i32, h: size.height as i32, maximized: false };
        let previous = self.main_saved.get();
        let g = observe(previous, bounds, w.is_maximized());
        if previous != Some(g) {
            self.main_saved.set(Some(g));
            self.backend.set_setting(keys::MAIN_WINDOW, &g.encode());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: i32, y: i32, w: i32, h: i32) -> Geometry {
        Geometry { x, y, w, h, maximized: false }
    }

    #[test]
    fn maximizing_keeps_the_normal_bounds() {
        let normal = observe(None, bounds(100, 100, 800, 600), false);
        let max = observe(Some(normal), bounds(0, 0, 1920, 1040), true);
        assert_eq!(max, Geometry { maximized: true, ..normal });
        let restored = observe(Some(max), bounds(50, 60, 900, 700), false);
        assert_eq!(restored, bounds(50, 60, 900, 700));
    }

    fn rect(l: i32, t: i32, r: i32, b: i32) -> ScreenRect {
        ScreenRect { left: l, top: t, right: r, bottom: b }
    }

    #[test]
    fn geometry_round_trips() {
        let g = Geometry { x: -1920, y: 40, w: 1600, h: 900, maximized: true };
        assert_eq!(Geometry::decode(&g.encode()), Some(g));
        assert_eq!(Geometry::decode("1,2,3"), None);
        assert_eq!(Geometry::decode("1,2,0,4,0"), None);
        assert_eq!(Geometry::decode("1,2,3,4,0,9"), None);
        assert_eq!(Geometry::decode("a,2,3,4,0"), None);
    }

    #[test]
    fn clamp_keeps_a_window_on_a_monitor() {
        let one = [rect(0, 0, 1920, 1040)];
        // Fully inside: unchanged.
        let g = Geometry { x: 100, y: 100, w: 800, h: 600, maximized: false };
        assert_eq!(clamp_geometry(g, &one), Some(g));
        // Saved on a monitor that is gone: moves onto the remaining one.
        let far = Geometry { x: 2500, y: 100, w: 800, h: 600, maximized: false };
        let c = clamp_geometry(far, &one).unwrap();
        assert_eq!((c.x, c.w), (1920 - 800, 800));
        // Bigger than the monitor: capped.
        let big = Geometry { x: -50, y: -50, w: 5000, h: 4000, maximized: true };
        let c = clamp_geometry(big, &one).unwrap();
        assert_eq!((c.x, c.y, c.w, c.h, c.maximized), (0, 0, 1920, 1040, true));
        assert_eq!(clamp_geometry(g, &[]), None);
    }

    #[test]
    fn clamp_prefers_the_monitor_holding_the_window() {
        let two = [rect(0, 0, 1920, 1040), rect(1920, 0, 3840, 1040)];
        let g = Geometry { x: 2000, y: 50, w: 800, h: 600, maximized: false };
        assert_eq!(clamp_geometry(g, &two), Some(g));
        // Straddling: the monitor with more of it wins.
        let g = Geometry { x: 1800, y: 50, w: 800, h: 600, maximized: false };
        let c = clamp_geometry(g, &two).unwrap();
        assert!(c.x >= 1920);
    }
}
