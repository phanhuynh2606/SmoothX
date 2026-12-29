//! A short-lived, click-through visual above the desktop. The source window stays owned by Windows.
use crate::app::{App, Tick};
use crate::overlay::Slot;
use crate::views::topic;
use crate::{surface, win};
use smooth_compose::thumbs::genie::Warp;
use smooth_core::config::{GenieStyle, Island};
use smooth_core::Rect;
use smooth_platform::{util, wins};
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::UI::WindowsAndMessaging::IsIconic;

pub fn windhawk_enabled() -> bool {
    util::reg_u32(HKEY_LOCAL_MACHINE, r"SOFTWARE\Windhawk\Engine\Mods\macos-minimize-animation", "Disabled") == Some(0)
}

struct Window(isize);
impl Drop for Window {
    fn drop(&mut self) {
        win::destroy(self.0);
    }
}

pub struct Flight {
    warp: Warp,
    _window: Window,
    pub monitor: isize,
    source: isize,
    pid: u32,
    foreground: isize,
    restore: bool,
    from: Rect,
    to: Rect,
    start: Instant,
    duration: Duration,
    handoff: Option<Instant>,
}

fn disable_transition(h: isize, disabled: bool) -> bool {
    let flag = i32::from(disabled);
    unsafe { DwmSetWindowAttribute(util::hwnd(h), DWMWA_TRANSITIONS_FORCEDISABLED, &flag as *const _ as _, size_of::<i32>() as u32).is_ok() }
}

impl Drop for Flight {
    fn drop(&mut self) {
        if self.handoff.is_some() && wins::pid(util::hwnd(self.source)) == self.pid {
            disable_transition(self.source, false);
        }
    }
}

impl Flight {
    fn valid(&self) -> bool {
        wins::pid(util::hwnd(self.source)) == self.pid && (!self.restore || wins::foreground() == self.foreground)
    }
}

impl App {
    fn start_genie(&mut self, h: isize, restore: bool) -> bool {
        let cfg = &self.st.cfg.genie;
        if cfg.style == GenieStyle::Off || (restore && !cfg.restore) || !self.visible || self.game || self.motion.reduced || self.st.battery.as_ref().is_some_and(|b| b.saver) {
            return false;
        }
        let Some(owner) = self.st.owner.get(&h) else { return false };
        let Some(w) = self.st.wins.iter().find(|w| w.hwnd == h) else { return false };
        if w.pid == 0 || wins::pid(util::hwnd(h)) != w.pid || cfg.excluded.contains(owner) || windhawk_enabled() {
            return false;
        }
        let Some(s) = self.screen(w.monitor) else { return false };
        let Some(dock) = s.surface(Slot::Bar(Island::Apps)) else { return false };
        let Some(icon) = dock.page.out.sprites.iter().find(|p| p.magnify && p.key == *owner) else { return false };
        let Some(bounds) = wins::animation_bounds(h) else { return false };
        let from = bounds.offset(-s.m.x as f32, -s.m.y as f32);
        if from.w < 48. || from.h < 48. || from.right() <= 0. || from.bottom() <= 0. || from.x >= s.m.w as f32 || from.y >= s.m.h as f32 {
            return false;
        }
        let to = surface::px(icon.r.offset(dock.rect.x, dock.rect.y), s.scale);
        let Ok(window) = win::floating_window("", true).map(Window) else { return false };
        win::place(window.0, s.m.x, s.m.y, s.m.w, s.m.h);
        let Some(warp) = Warp::new(window.0, h, self.st.cfg.bar.vertical(), cfg.tiles, cfg.style == GenieStyle::Modern) else { return false };
        if warp.frame(from, to, if restore { 1. } else { 0. }).is_err() {
            return false;
        }
        win::raise(window.0);
        win::visible(window.0, true);
        self.genie = Some(Flight {
            warp,
            _window: window,
            monitor: w.monitor,
            source: h,
            pid: w.pid,
            foreground: wins::foreground(),
            restore,
            from,
            to,
            start: Instant::now(),
            duration: Duration::from_millis(cfg.duration_ms.into()),
            handoff: None,
        });
        self.dirty |= topic::APPS;
        self.later(Tick::Genie, 12);
        true
    }

    pub fn minimizing(&mut self, h: isize) {
        if self.st.cfg.genie.style != GenieStyle::Off && self.genie.is_none() && self.st.wins.iter().any(|w| w.hwnd == h && !w.minimized) {
            self.start_genie(h, false);
        }
    }
    pub fn activate_window(&mut self, h: isize) {
        // A second request should take effect immediately, never refocus a previous app later.
        let previous = self.genie.take();
        if previous.is_some() {
            self.dirty |= topic::APPS;
        }
        let repeat = previous.is_some_and(|g| g.restore && g.source == h);
        if repeat || !unsafe { IsIconic(util::hwnd(h)) }.as_bool() || !self.start_genie(h, true) {
            wins::activate(h);
        }
    }
    pub fn finish_genie(&mut self) {
        self.cancel(Tick::Genie);
        if let Some(g) = self.genie.take() {
            self.dirty |= topic::APPS;
            if g.restore && g.handoff.is_none() && g.valid() && unsafe { IsIconic(util::hwnd(g.source)) }.as_bool() {
                wins::activate(g.source);
            }
        }
    }
    pub fn genie_tick(&mut self) {
        let Some(g) = &mut self.genie else { return };
        if let Some(since) = g.handoff {
            // ShowWindowAsync only queues the restore. Keep the last frame until the real window catches up.
            let elapsed = since.elapsed();
            let focus = wins::foreground();
            if wins::pid(util::hwnd(g.source)) != g.pid
                || (focus != 0 && focus != g.foreground && focus != g.source)
                || elapsed >= Duration::from_millis(200)
                || elapsed >= Duration::from_millis(24) && !unsafe { IsIconic(util::hwnd(g.source)) }.as_bool()
            {
                self.finish_genie();
            } else {
                self.after(Tick::Genie, 12);
            }
            return;
        }
        let t = (g.start.elapsed().as_secs_f32() / g.duration.as_secs_f32()).min(1.);
        if !g.valid()
            || self.game
            || !self.visible
            || self.motion.reduced
            || self.st.cfg.genie.style == GenieStyle::Off
            || self.st.battery.as_ref().is_some_and(|b| b.saver)
            || g.warp.frame(g.from, g.to, if g.restore { 1. - t } else { t }).is_err()
        {
            self.finish_genie();
            return;
        }
        if t >= 1. {
            if !g.restore || !unsafe { IsIconic(util::hwnd(g.source)) }.as_bool() || !disable_transition(g.source, true) {
                self.finish_genie();
                return;
            }
            g.handoff = Some(Instant::now());
            wins::activate(g.source);
        }
        self.after(Tick::Genie, 12);
    }
}
