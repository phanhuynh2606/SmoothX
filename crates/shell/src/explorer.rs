//! Temporary styling of Windows 11 folder windows. Never touch the desktop or file dialogs.
mod toolbar;
use crate::app::{App, Tick};
use smooth_core::{
    color::{rgb, Color},
    config::Glass,
};
use smooth_platform::{
    util::{self, hwnd, id},
    wins,
};
use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Win32::UI::Controls::{TVM_GETBKCOLOR, TVM_GETITEMHEIGHT, TVM_SETBKCOLOR, TVM_SETITEMHEIGHT};
use windows::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::Registry::HKEY_LOCAL_MACHINE,
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
};

fn high_contrast() -> bool {
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    let mut mode = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, mode.cbSize, Some(&mut mode as *mut _ as _), Default::default()).is_ok() && mode.dwFlags.contains(HCF_HIGHCONTRASTON) }
}

pub fn windhawk() -> bool {
    util::reg_u32(HKEY_LOCAL_MACHINE, r"SOFTWARE\Windhawk\Engine\Mods\windows-11-file-explorer-styler", "Disabled") == Some(0)
}

pub type Frames = HashMap<isize, Frame>;

pub struct Frame {
    window: isize,
    pid: u32,
    original: Option<(i32, i32)>,
    clip: Option<Clip>,
    pane: Option<Pane>,
    toolbar: toolbar::Toolbar,
}
struct Clip {
    bridge: isize,
    height: i32,
    cut: i32,
}

impl App {
    pub fn explorer_menu(&mut self) {
        if !self.run.trial {
            if let Err(e) = crate::folder_icon::menu(self.st.cfg.general.explorer_icons) {
                self.say("File Explorer", &e.message());
            }
        }
    }
    pub fn style_explorer(&mut self) {
        let g = &self.st.cfg.general;
        let look = &self.st.cfg.look;
        let glass = (g.explorer_glass && self.st.look.transparency && look.glass != Glass::Solid && !high_contrast()).then(|| Material::new(look.glass, self.st.accent, look.tint));
        let compact = g.explorer_compact;
        if self.run.trial || (glass.is_none() && !compact) || windhawk() {
            self.explorer.clear();
            return;
        }
        self.explorer.retain(|&h, f| self.st.wins.iter().any(|w| w.hwnd == h && w.pid == f.pid));
        let mut tracking = false;
        for w in &self.st.wins {
            if !w.exe.to_ascii_lowercase().ends_with("\\explorer.exe") || !folder(hwnd(w.hwnd)) {
                continue;
            }
            let f = self.explorer.entry(w.hwnd).or_insert(Frame { window: w.hwnd, pid: w.pid, original: None, clip: None, pane: None, toolbar: Default::default() });
            tracking |= f.update(glass.filter(|_| !w.minimized), compact && !w.minimized);
        }
        if !self.explorer.is_empty() {
            // Explorer can lay out a different tab or finish loading after the shell notification.
            self.after(Tick::Explorer, if tracking { 65 } else { 350 });
        }
    }
}

fn folder(h: HWND) -> bool {
    wins::class(h) == "CabinetWClass"
}

#[derive(Clone, Copy, PartialEq)]
struct Material {
    backdrop: i32,
    dark: usize,
    light: usize,
}
impl Material {
    fn new(mode: Glass, accent: Color, tint: f32) -> Self {
        let bgr = |c: Color| {
            let byte = |f: f32| (f.clamp(0., 1.) * 255.).round() as usize;
            byte(c.r) | byte(c.g) << 8 | byte(c.b) << 16
        };
        let strength = tint.clamp(0., 1.);
        Self {
            backdrop: if mode == Glass::Live { DWMSBT_TRANSIENTWINDOW.0 } else { DWMSBT_MAINWINDOW.0 },
            dark: bgr(rgb(0x202022).mix(accent, strength * 0.075)),
            light: bgr(rgb(0xf5f5f7).mix(accent, strength * 0.07)),
        }
    }
}

impl Frame {
    fn backdrop(&mut self, h: HWND, value: Option<i32>) {
        if self.original.is_none() && value.is_none() {
            return;
        }
        let key = DWMWA_SYSTEMBACKDROP_TYPE;
        let mut current = 0i32;
        if unsafe { DwmGetWindowAttribute(h, key, &mut current as *mut _ as _, 4) }.is_err() {
            return;
        }
        let original = self.original.filter(|&(_, last)| last == current).map_or(current, |(old, _)| old);
        let next = value.unwrap_or(original);
        if next != current && unsafe { DwmSetWindowAttribute(h, key, &next as *const _ as _, 4) }.is_err() {
            return;
        }
        self.original = (original != next).then_some((original, next));
    }
}
impl Drop for Frame {
    fn drop(&mut self) {
        let h = hwnd(self.window);
        if wins::pid(h) == self.pid && folder(h) {
            self.update(None, false);
        }
    }
}
impl Frame {
    fn update(&mut self, glass: Option<Material>, compact: bool) -> bool {
        let h = hwnd(self.window);
        self.backdrop(h, glass.map(|g| g.backdrop));
        let bridge = unsafe { FindWindowExW(Some(h), None, w!("Microsoft.UI.Content.DesktopChildSiteBridge"), PCWSTR::null()).ok() };
        self.command_bar(h, bridge, compact);
        let target = if glass.is_some() || self.clip.is_some() { bridge.and_then(|b| Body::find(h, b, glass, self.clip.is_some())) } else { None };
        if self.pane.as_ref().map(|p| p.body) != target {
            if let Some(p) = self.pane.take() {
                p.restore(h);
            }
            self.pane = target.and_then(|body| Pane::apply(h, body));
        }
        self.toolbar.update(bridge.filter(|_| glass.is_some()))
    }

    fn command_bar(&mut self, h: HWND, bridge: Option<HWND>, compact: bool) {
        if !compact && self.clip.is_none() {
            return;
        }
        unsafe {
            let mut r = RECT::default();
            let height = bridge.filter(|&b| GetWindowRect(b, &mut r).is_ok()).map_or(0, |_| r.bottom - r.top);
            let cut = command_height(height, GetDpiForWindow(h));
            if let Some(c) = &self.clip {
                if !compact || bridge != Some(hwnd(c.bridge)) || cut != Some(c.cut) || height != c.height || !c.owns_region() {
                    self.clip.take().unwrap().restore(h);
                }
            }
            if !compact {
                return;
            }
            let (Some(b), Some(cut)) = (bridge, cut) else { return };
            if let Some(c) = &self.clip {
                if !c.tabs(h, true) {
                    self.clip.take().unwrap().restore(h);
                }
                return;
            }
            if GetWindowRgnBox(b, &mut r).0 != 0 {
                return;
            }
            let c = Clip { bridge: id(b), height, cut };
            let region = CreateRectRgn(0, 0, 32767, height - cut);
            if region.is_invalid() {
                return;
            }
            if SetWindowRgn(b, Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
            } else if c.tabs(h, true) {
                self.clip = Some(c);
            } else {
                c.restore(h);
            }
        }
    }
}

// shortcut: only clip the measured Windows 11 three-row layout. Recheck bounds on new shell builds.
fn command_height(height: i32, dpi: u32) -> Option<i32> {
    let px = |v: i32| (v * dpi as i32 + 48) / 96;
    (dpi != 0 && (height - px(134)).abs() <= 1).then(|| px(47))
}
impl Clip {
    fn owns_region(&self) -> bool {
        let mut r = RECT::default();
        unsafe { GetWindowRgnBox(hwnd(self.bridge), &mut r) == SIMPLEREGION && r == RECT { left: 0, top: 0, right: 32767, bottom: self.height - self.cut } }
    }
    fn restore(&self, h: HWND) {
        unsafe {
            let b = hwnd(self.bridge);
            if IsChild(h, b).as_bool() {
                if self.owns_region() {
                    SetWindowRgn(b, None, true);
                }
                self.tabs(h, false);
            }
        }
    }
    fn tabs(&self, h: HWND, compact: bool) -> bool {
        // Leave Explorer's address bar and tab strip intact. Resize only panes adjoining that strip.
        unsafe {
            let mut bar = RECT::default();
            if GetWindowRect(hwnd(self.bridge), &mut bar).is_err() {
                return false;
            }
            let mut prev = None;
            let mut found = false;
            while let Ok(tab) = FindWindowExW(Some(h), prev, w!("ShellTabWindowClass"), PCWSTR::null()) {
                prev = Some(tab);
                let mut r = RECT::default();
                if GetWindowRect(tab, &mut r).is_err() || r.left != bar.left || r.right != bar.right {
                    continue;
                }
                let target = if compact { bar.bottom - self.cut } else { bar.bottom };
                if r.top == target {
                    found = true;
                    continue;
                }
                let expected = if compact { bar.bottom } else { bar.bottom - self.cut };
                if r.top != expected || target >= r.bottom {
                    continue;
                }
                let mut p = POINT { x: r.left, y: target };
                if ScreenToClient(h, &mut p).as_bool() {
                    found |= SetWindowPos(tab, None, p.x, p.y, r.right - r.left, r.bottom - target, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS).is_ok();
                }
            }
            found
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Body {
    tab: isize,
    tree: isize,
    dpi: u32,
    glass: Option<Material>,
    compact: bool,
}

fn child(h: HWND, name: PCWSTR) -> Option<HWND> {
    unsafe { FindWindowExW(Some(h), None, name, PCWSTR::null()).ok() }
}

impl Body {
    fn find(h: HWND, bridge: HWND, glass: Option<Material>, compact: bool) -> Option<Self> {
        unsafe {
            let mut prev = None;
            let tab = loop {
                let tab = FindWindowExW(Some(h), prev, w!("ShellTabWindowClass"), PCWSTR::null()).ok()?;
                if IsWindowVisible(tab).as_bool() {
                    break tab;
                }
                prev = Some(tab);
            };
            let mut bar = RECT::default();
            let mut r = RECT::default();
            GetWindowRect(bridge, &mut bar).ok()?;
            GetWindowRect(tab, &mut r).ok()?;
            let dpi = GetDpiForWindow(h);
            let cut = if compact { command_height(bar.bottom - bar.top, dpi)? } else { 0 };
            if r.top != bar.bottom - cut || bar.left != r.left || bar.right != r.right || r.bottom <= r.top {
                return None;
            }
            let tree = child(tab, w!("DUIViewWndClassName")).and_then(|v| child(v, w!("DirectUIHWND"))).and_then(|v| {
                let mut prev = None;
                while let Ok(sink) = FindWindowExW(Some(v), prev, w!("CtrlNotifySink"), PCWSTR::null()) {
                    prev = Some(sink);
                    if let Some(ns) = child(sink, w!("NamespaceTreeControl")) {
                        return child(ns, w!("SysTreeView32")).or_else(|| child(ns, w!("Static")).and_then(|s| child(s, w!("SysTreeView32"))));
                    }
                }
                None
            });
            Some(Self { tab: id(tab), tree: tree.map_or(0, id), dpi, glass, compact })
        }
    }
}

fn tree_message(h: HWND, msg: u32, w: usize, l: isize) -> Option<usize> {
    let mut result = 0;
    unsafe { (SendMessageTimeoutW(h, msg, WPARAM(w), LPARAM(l), SMTO_ABORTIFHUNG | SMTO_BLOCK, 40, Some(&mut result)).0 != 0).then_some(result) }
}

struct Pane {
    body: Body,
    layered: bool,
    color: Option<(usize, usize)>,
    height: Option<(usize, usize)>,
}
impl Pane {
    fn apply(h: HWND, body: Body) -> Option<Self> {
        let tab = hwnd(body.tab);
        let tree = hwnd(body.tree);
        unsafe {
            if GetParent(tab).ok() != Some(h) {
                return None;
            }
            // Keep the file list and preview opaque so text retains its native contrast.
            let style = GetWindowLongW(tab, GWL_EXSTYLE) as u32;
            // The clipped command strip otherwise shows through the top 47 px of the tab.
            let layered = body.compact && style & WS_EX_LAYERED.0 == 0;
            if layered {
                SetWindowLongW(tab, GWL_EXSTYLE, (style | WS_EX_LAYERED.0) as i32);
                if SetLayeredWindowAttributes(tab, COLORREF(0), 255, LWA_ALPHA).is_err() {
                    SetWindowLongW(tab, GWL_EXSTYLE, style as i32);
                    return None;
                }
            }
            let mut pane = Self { body, layered, color: None, height: None };
            if body.tree != 0 && IsChild(tab, tree).as_bool() {
                if let Some(material) = body.glass {
                    if let Some(old) = tree_message(tree, TVM_GETBKCOLOR, 0, 0) {
                        let color = match old {
                            0x191919 | 0x1a1a1a | 0x202020 => Some(material.dark),
                            0xffffff | 0xfafafa => Some(material.light),
                            _ => None,
                        };
                        if let Some(new) = color {
                            pane.color = tree_message(tree, TVM_SETBKCOLOR, 0, new as isize).map(|_| (old, new));
                        }
                    }
                }
                if body.compact {
                    let row = ((body.dpi * 28 + 48) / 96) as usize;
                    if let Some(old) = tree_message(tree, TVM_GETITEMHEIGHT, 0, 0).filter(|v| *v > row) {
                        if tree_message(tree, TVM_SETITEMHEIGHT, row, 0).is_some() {
                            pane.height = tree_message(tree, TVM_GETITEMHEIGHT, 0, 0).map(|new| (old, new));
                        }
                    }
                }
            }
            let _ = RedrawWindow(Some(tab), None, None, RDW_INVALIDATE | RDW_ALLCHILDREN);
            Some(pane)
        }
    }
    fn restore(self, h: HWND) {
        let tab = hwnd(self.body.tab);
        let tree = hwnd(self.body.tree);
        unsafe {
            if GetParent(tab).ok() != Some(h) || wins::class(tab) != "ShellTabWindowClass" {
                return;
            }
            if IsChild(tab, tree).as_bool() && wins::class(tree) == "SysTreeView32" {
                if let Some((old, _)) = self.color.filter(|(_, new)| tree_message(tree, TVM_GETBKCOLOR, 0, 0) == Some(*new)) {
                    tree_message(tree, TVM_SETBKCOLOR, 0, old as isize);
                }
                if let Some((old, _)) = self.height.filter(|(_, new)| tree_message(tree, TVM_GETITEMHEIGHT, 0, 0) == Some(*new)) {
                    tree_message(tree, TVM_SETITEMHEIGHT, old, 0);
                }
            }
            let mut alpha = 0;
            if self.layered && GetLayeredWindowAttributes(tab, None, Some(&mut alpha), None).is_ok() && alpha == 255 {
                let style = GetWindowLongW(tab, GWL_EXSTYLE) as u32;
                SetWindowLongW(tab, GWL_EXSTYLE, (style & !WS_EX_LAYERED.0) as i32);
            }
            let _ = RedrawWindow(Some(h), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the HWND of a disposable File Explorer window"]
    fn live_explorer_roundtrip() {
        let await_toolbar = |f: &mut Frame| {
            for _ in 0..12 {
                if f.toolbar.window != 0 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(90));
                f.update(Some(Material::new(Glass::Live, rgb(0x428cff), 0.62)), true);
            }
        };
        let window = std::env::var("SMOOTHX_EXPLORER_TEST_HWND").unwrap().parse().unwrap();
        let h = hwnd(window);
        assert!(folder(h) && !windhawk());
        let read = || {
            let mut v = 0;
            unsafe {
                DwmGetWindowAttribute(h, DWMWA_SYSTEMBACKDROP_TYPE, &mut v as *mut _ as _, 4).unwrap();
            }
            v
        };
        let original = read();
        let mut f = Frame { window, pid: wins::pid(h), original: None, clip: None, pane: None, toolbar: Default::default() };
        f.update(Some(Material::new(Glass::Live, rgb(0x428cff), 0.62)), true);
        std::thread::sleep(std::time::Duration::from_millis(250));
        f.update(Some(Material::new(Glass::Live, rgb(0x428cff), 0.62)), true);
        assert_eq!(read(), DWMSBT_TRANSIENTWINDOW.0);
        await_toolbar(&mut f);
        let layer = hwnd(f.toolbar.window);
        assert!(!layer.is_invalid());
        assert_eq!(unsafe { GetParent(layer) }.unwrap(), h);
        assert_ne!(unsafe { GetWindowLongW(layer, GWL_EXSTYLE) } as u32 & WS_EX_TRANSPARENT.0, 0);
        let clip = f.clip.as_ref().expect("supported layout");
        assert!(clip.owns_region());
        let bridge = clip.bridge;
        let clip_height = clip.cut;
        let pane = f.pane.as_ref().expect("native content");
        let tab = hwnd(pane.body.tab);
        assert!(pane.body.glass.is_some() && pane.body.compact);
        let mut alpha = 0;
        unsafe { GetLayeredWindowAttributes(tab, None, Some(&mut alpha), None).unwrap() };
        assert_eq!(alpha, 255);
        let tree = hwnd(pane.body.tree);
        let colors = pane.color;
        let heights = pane.height;
        if let Some((_, new)) = colors {
            assert_eq!(tree_message(tree, TVM_GETBKCOLOR, 0, 0), Some(new));
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
        let mut before = RECT::default();
        unsafe {
            GetWindowRect(h, &mut before).unwrap();
            SetWindowPos(h, None, 0, 0, before.right - before.left + 60, before.bottom - before.top + 30, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE).unwrap();
        }
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(180));
            f.update(Some(Material::new(Glass::Live, rgb(0x428cff), 0.62)), true);
        }
        await_toolbar(&mut f);
        let resized = hwnd(f.toolbar.window);
        assert!(!resized.is_invalid());
        let mut bar = RECT::default();
        let mut content = RECT::default();
        unsafe {
            GetWindowRect(hwnd(bridge), &mut bar).unwrap();
            GetWindowRect(tab, &mut content).unwrap();
            assert_eq!(GetWindowRgnBox(tab, &mut RECT::default()).0, 0);
        }
        assert_eq!((content.left, content.top, content.right), (bar.left, bar.bottom - clip_height, bar.right));
        f.update(Some(Material::new(Glass::Wallpaper, rgb(0x428cff), 0.62)), true);
        assert_eq!(read(), DWMSBT_MAINWINDOW.0);
        drop(f);
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert_eq!(unsafe { GetWindowLongW(tab, GWL_EXSTYLE) } as u32 & WS_EX_LAYERED.0, 0);
        if let Some((old, _)) = colors {
            assert_eq!(tree_message(tree, TVM_GETBKCOLOR, 0, 0), Some(old));
        }
        if let Some((old, _)) = heights {
            assert_eq!(tree_message(tree, TVM_GETITEMHEIGHT, 0, 0), Some(old));
        }
        assert_eq!(read(), original);
        assert!(!unsafe { IsWindow(Some(resized)) }.as_bool());
        assert_eq!(unsafe { GetWindowRgnBox(tab, &mut RECT::default()) }.0, 0);
        assert_eq!(unsafe { GetWindowRgnBox(hwnd(bridge), &mut RECT::default()) }.0, 0);
    }

    #[test]
    fn glass_keeps_sidebar_text_legible() {
        for accent in [Color::WHITE, Color::BLACK, rgb(0xff0077)] {
            let m = Material::new(Glass::Live, accent, 1.);
            for shift in [0, 8, 16] {
                assert!((m.dark >> shift) & 255 < 90);
                assert!((m.light >> shift) & 255 > 200);
            }
        }
    }

    #[test]
    fn clips_only_the_measured_layout() {
        assert_eq!(command_height(134, 96), Some(47));
        assert_eq!(command_height(201, 144), Some(71));
        assert_eq!(command_height(88, 96), None);
        assert_eq!(command_height(134, 144), None);
        assert_eq!(command_height(0, 0), None);
    }
}
