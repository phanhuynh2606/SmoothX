//! Settings. Each page is a list of rows; only visual presets wait for Apply.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::profiles::{Preset, Profile};
use smooth_core::release::Version;
use smooth_core::themes::{Command, Section};
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Motion => (g::PLAY, tr("Motion")),
        Page::Desktop => (g::APPS, tr("Desktop widgets")),
        Page::Displays => (g::SCREEN, tr("Displays")),
        Page::ThemeEditor => (g::EDIT, tr("Theme editor")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI dashboard")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    let step = (nav.h / (Page::ALL.len() - 1) as f32).min(40.0);
    for x in Page::ALL.into_iter().filter(|x| *x != Page::ThemeEditor) {
        let r = nav.cut_top(step).inset(0.0, 1.5);
        let on = x == p || x == Page::Look && p == Page::ThemeEditor;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(if p == Page::Motion { 86.0 } else { 42.0 });
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    if p == Page::Motion {
        let width = (ui.p.measure(tr("Test bounce"), 13.0, 600) + 52.0).clamp(128.0, 206.0);
        ui.button(head.cut_right(width + 8.0).center(width, 34.0), Some(g::PLAY), tr("Test bounce"), Kind::Normal, Act::TestBounce);
        let sample = head.cut_right(116.0).center(30.0, 30.0);
        ui.out.sprites.push(Sprite { key: crate::surface::SAMPLE.into(), r: sample, draw: Drawn::Mark, magnify: false });
    }
    if p == Page::Desktop && ui.st.cfg.desktop.values().any(|w| !w.is_empty()) {
        let label = tr("Arrange widgets");
        let width = (ui.p.measure(label, 13., 600) + 48.).min(head.w * 0.52);
        ui.button(head.cut_right(width + 8.).center(width, 34.), Some(g::EDIT), label, Kind::Primary, Act::ArrangeDesktop);
    }
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    if p == Page::ThemeEditor {
        let section = ui.st.editor.as_ref().map(|s| s.section).unwrap_or_default();
        for row in Section::ALL.chunks(3) {
            let tabs = row.iter().map(|&s| (section_name(s), s == section, Act::ThemeEdit(Command::Section(s)))).collect::<Vec<_>>();
            ui.segments(a.cut_top(36.).inset(0., 2.), &tabs);
        }
        let mut actions = a.cut_bottom(42.).inset(0., 4.);
        if let Some(error) = ui.st.editor.as_ref().and_then(|s| s.error.as_ref()) {
            ui.text(&format!("{} · {error}", tr("That did not work")), a.cut_bottom(28.), 13., 500, c.bad);
        }
        for (name, cmd, kind) in [
            (tr("Apply"), Command::Apply, Kind::Primary),
            (tr("Cancel"), Command::Cancel, Kind::Normal),
            (tr("Reset"), Command::Reset, Kind::Quiet),
            (tr("Redo"), Command::Redo, Kind::Quiet),
            (tr("Undo"), Command::Undo, Kind::Quiet),
        ] {
            if section == Section::Saved && matches!(cmd, Command::Reset) {
                continue;
            }
            let width = (ui.p.measure(name, 13., 600) + 30.).max(78.).min((a.w / 5.).max(1.));
            ui.button(actions.cut_right(width).inset(2., 0.), None, name, kind, Act::ThemeEdit(cmd));
        }
    }
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn slider(&mut self, title: &str, value: f32, min: f32, max: f32, slide: Slide) {
        if let Some(q) = self.row(title, "", 250.0) {
            let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
            let label = match slide {
                Slide::Opacity | Slide::Rim | Slide::PanelScale | Slide::BarScale => format!("{value:.0}%"),
                Slide::MaxHops | Slide::GenieTiles => format!("{value:.0}"),
                Slide::BounceSpeed | Slide::MagnifyScale => format!("{value:.2}×"),
                Slide::RevealDelay | Slide::GenieDuration => format!("{value:.0} ms"),
                _ => format!("{value:.0} px"),
            };
            self.ui.slider(slider, (value - min) / (max - min), None, title, slide);
            self.ui.right(&label, rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, self.ui.c.text);
        }
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choice_limit(&self) -> f32 {
        (self.a.w - 2.0 * ROW_PAD) * 0.62
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min(self.choice_limit());
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI dashboard"),
        Island::Github => "GitHub",
        Island::Developer => tr("Developer"),
        Island::Notes => tr("Notes"),
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn through_switch(l: &mut List, mode: Through, on: bool) {
    let key = crate::win::THROUGH_KEY;
    let hint = match l.ui.st.through_key {
        Some(true) => key.to_owned(),
        Some(false) => format!("{key} · {}", tr("Not available")),
        None => format!("{} · {key}", tr("Turn on to enable the shortcut")),
    };
    let label = if mode == Through::Widgets { tr("Click through widgets") } else { tr("Click through bars and widgets") };
    l.switch(label, &hint, on, Act::ClickThrough(mode));
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::ThemeEditor => editor(l),
        Page::General => {
            l.section(tr("Profiles"));
            profiles(l);
            l.section(tr("Basics"));
            through_switch(l, Through::All, st.click_through);
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("File Explorer");
            l.switch(tr("Blue folders"), tr("All Windows users · Administrator"), st.blue_folders, Act::BlueFolders(!st.blue_folders));
            l.toggle(tr("Personal folder icons"), "File Explorer · SmoothX", cfg.general.known_icons, |c| c.general.known_icons ^= true);
            l.toggle(tr("Folder icon menu"), "File Explorer · SmoothX", cfg.general.explorer_icons, |c| c.general.explorer_icons ^= true);
            if crate::explorer::windhawk() {
                l.note("Windhawk · Windows 11 File Explorer Styler");
            } else {
                l.toggle(
                    tr("Glass"),
                    match cfg.look.glass {
                        Glass::Live => "Liquid Glass · Acrylic",
                        Glass::Wallpaper => "File Explorer · Mica",
                        Glass::Solid => tr("Solid"),
                    },
                    cfg.general.explorer_glass,
                    |c| c.general.explorer_glass ^= true,
                );
                l.toggle(tr("Hide the command bar"), tr("Compact"), cfg.general.explorer_compact, |c| c.general.explorer_compact ^= true);
            }
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Preview"));
            appearance(l);
            l.section(tr("Theme presets"));
            presets(l);
            l.button(tr("Theme editor"), tr("Preview"), tr("Open"), Act::Open(What::Settings(Page::ThemeEditor)));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
        }
        Page::Motion => {
            l.section("Genie");
            let g = &cfg.genie;
            l.pick(tr("Minimize window"), "", picks!(g.style,genie.style;tr("Off")=>GenieStyle::Off,"Classic"=>GenieStyle::Classic,"Modern"=>GenieStyle::Modern));
            if crate::genie::windhawk_enabled() {
                l.note(tr("Genie is paused while macOS Minimize Animation is enabled in Windhawk."));
            }
            if g.style != GenieStyle::Off {
                l.toggle(tr("Restore from Dock"), "", g.restore, |c| c.genie.restore ^= true);
                l.slider(tr("Duration"), g.duration_ms as f32, 50., 2000., Slide::GenieDuration);
                l.slider(tr("Bands"), g.tiles as f32, 8., 96., Slide::GenieTiles);
                for id in &g.excluded {
                    let key = id.clone();
                    l.button(&st.app_name(id), tr("Skip Genie"), tr("Reset"), Act::Set(Rc::new(move |c| c.genie.excluded.retain(|i| *i != key))));
                }
            }
            l.section(tr("Motion"));
            motion_style(l);
            l.section(tr("Dock"));
            bounce_controls(l);

            l.section(tr("Panels"));
            panel_controls(l);

            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Desktop => {
            l.pick(
                tr("Theme"),
                "",
                picks!(cfg.look.widget_template,look.widget_template;tr("Accent")=>WidgetTemplate::Color,tr("Glass")=>WidgetTemplate::Glass,tr("Minimal")=>WidgetTemplate::Minimal),
            );
            through_switch(l, Through::Widgets, cfg.general.desktop_click_through);
            l.note(tr("Arrange widgets above open windows. Drag to move, choose a size, then press Esc or ✓."));
            for name in st.displays.values() {
                if st.displays.len() > 1 {
                    l.section(name);
                }
                let saved = cfg.desktop.get(name);
                let ctx = l.ui.ctx;
                let cols = ((l.a.w + 12.) / 200.).floor().clamp(1., 3.) as usize;
                for group in DeskWidget::ALL.chunks(cols) {
                    let row = l.a.cut_top(172.);
                    if l.dry {
                        continue;
                    }
                    for (&kind, mut r) in group.iter().zip(row.columns(cols, 12.)) {
                        let controls = r.cut_bottom(47.).inset(0., 5.);
                        let ui = &mut l.ui;
                        ui.p.inner(r, |p| crate::desktop::draw(&mut Ui::new(p, st, ctx), kind, true, None));
                        let current = saved.and_then(|d| d.get(&kind)).map(|p| p.size);
                        let off = tr("Off");
                        let short = ui.p.measure(off, 12.5, 600) * st.cfg.look.panel_scale as f32 / 100. > (controls.w - 15.) * 0.25 - 10.;
                        let choices = [(if short { "×" } else { off }, None), ("S", Some(0)), ("M", Some(1)), ("L", Some(2))].map(|(label, size)| {
                            let screen = name.clone();
                            (
                                label.into(),
                                size == current,
                                Act::Set(Rc::new(move |c| {
                                    let widgets = c.desktop.entry(screen.clone()).or_default();
                                    if let Some(size) = size {
                                        crate::desktop::select(widgets, kind, size, ctx);
                                    } else {
                                        widgets.remove(&kind);
                                    }
                                })),
                            )
                        });
                        let from = ui.out.spots.len();
                        ui.segments(controls, &choices);
                        if short {
                            ui.out.spots[from].label = off.into();
                            ui.out.spots[from].tip = Some(off.into());
                        }
                        for spot in &mut ui.out.spots[from..] {
                            spot.detail = format!("{} · {}", name, crate::desktop::title(kind));
                        }
                    }
                }
            }
        }
        Page::Displays => {
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Shared across monitors"), "", !cfg.menu.per_monitor, |c| c.menu.per_monitor ^= true);
            if !cfg.bar.menu_bar() {
                l.note(tr("Widgets and pill at the top, apps at the bottom"));
            }
            if cfg.menu.per_monitor {
                for (&id, name) in &st.displays {
                    l.section(name);
                    extra_zones(l, Some(id));
                    if cfg.bar.visual_preset != VisualPreset::Minimal {
                        l.slider(tr("Thickness"), st.thickness(id) as f32, MenuBar::MIN_THICKNESS as f32, MenuBar::MAX_THICKNESS as f32, Slide::DisplayThickness(name.clone()));
                    }
                    for &i in &cfg.bar.order {
                        if matches!(i, Island::Pill | Island::Apps | Island::ShowDesktop) {
                            continue;
                        }
                        zones(l, i, Some(id));
                    }
                    let key = name.clone();
                    l.button(
                        tr("Shared across monitors"),
                        "",
                        tr("Reset"),
                        Act::Set(Rc::new(move |c| {
                            c.menu.displays.remove(&key);
                        })),
                    );
                }
            }
        }
        Page::Bar => {
            visibility_controls(l);
            l.section(if cfg.bar.menu_bar() { tr("Menu Bar") } else { tr("Position") });
            if !cfg.bar.menu_bar() {
                if !cfg.bar.vertical() {
                    l.toggle(tr("Dual Bar"), tr("Widgets and pill at the top, apps at the bottom"), cfg.bar.dual, |c| c.bar.dual ^= true);
                }
                if !cfg.bar.dual_bar() {
                    l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
                }
            }
            menu_controls(l);
            if cfg.bar.menu_bar() {
                l.toggle(tr("Click through empty space"), tr("Menu Bar"), cfg.menu.click_through_gaps, |c| c.menu.click_through_gaps ^= true);
            }
            l.toggle(tr("Hide the pill when idle"), tr("Click the clock to open Home. Live activities still appear."), cfg.bar.hide_idle_pill, |c| c.bar.hide_idle_pill ^= true);
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            if cfg.bar.menu_bar() {
                notch_controls(l);
            }
            l.section(tr("Quick settings"));
            l.toggle(tr("Control Center"), "", cfg.menu.control_center, |c| c.menu.control_center ^= true);
            if cfg.menu.control_center {
                let tiles = &cfg.menu.tiles;
                for (index, &tile) in tiles.iter().chain(Tile::ALL.iter().filter(|t| !tiles.contains(t))).enumerate() {
                    let title = match tile {
                        Tile::Wifi => "Wi-Fi",
                        Tile::Bluetooth => "Bluetooth",
                        Tile::Sound => tr("Sound"),
                        Tile::Power => tr("Power"),
                        Tile::Brightness => tr("Brightness"),
                        Tile::Focus => tr("Focus"),
                        Tile::Media => tr("Music"),
                    };
                    let visible = index < tiles.len();
                    let mut items = vec![(
                        if visible { tr("Off") } else { tr("On") }.into(),
                        false,
                        Act::Set(Rc::new(move |c| {
                            if visible {
                                c.menu.tiles.retain(|t| *t != tile);
                            } else {
                                c.menu.tiles.push(tile);
                            }
                        })),
                    )];
                    if visible {
                        for (label, to) in [("↑", index.saturating_sub(1)), ("↓", index + 1)] {
                            if to != index && to < tiles.len() {
                                items.push((
                                    label.into(),
                                    false,
                                    Act::Set(Rc::new(move |c| {
                                        if c.menu.tiles.get(index) == Some(&tile) && to < c.menu.tiles.len() {
                                            c.menu.tiles.swap(index, to)
                                        }
                                    })),
                                ));
                            }
                        }
                    }
                    l.choose(title, "", &items);
                }
            }
            l.section(tr("What is on the bar"));
            if !cfg.bar.menu_bar() {
                l.note(tr("Drag islands along the bar to arrange them."));
            }
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            if cfg.bar.menu_bar() {
                widget_controls(l);
            }
            l.section(tr("Dock"));
            let b = &cfg.bar;
            l.pick(tr("Position"), "", picks!(b.dock_edge,bar.dock_edge;tr("Bottom")=>DockEdge::Bottom,tr("Left")=>DockEdge::Left,tr("Right")=>DockEdge::Right));
            l.toggle(tr("Recycle Bin"), "", b.recycle_bin, |c| c.bar.recycle_bin ^= true);
            l.toggle(tr("Recently closed apps"), "", b.show_recent, |c| c.bar.show_recent ^= true);
            indicator_controls(l);

            l.toggle(tr("Attention badge"), "", b.attention, |c| c.bar.attention ^= true);
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            dock_controls(l);

            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            let lunar = st.show_lunar();
            l.switch(tr("Vietnamese lunar calendar"), "UTC+7", lunar, Act::Set(Rc::new(move |c| c.home.lunar = Some(!lunar))));
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Start and search"));
            for (title, mode, which) in [(tr("Start"), cfg.search.button, 0), ("Win", cfg.search.win, 1), ("Win + S", cfg.search.shortcut, 2)] {
                let items = Launcher::ALL
                    .iter()
                    .map(|&v| {
                        (
                            super::start::label(v).into(),
                            mode == v,
                            Act::Set(Rc::new(move |c| match which {
                                0 => c.search.button = v,
                                1 => c.search.win = v,
                                _ => c.search.shortcut = v,
                            })),
                        )
                    })
                    .collect::<Vec<_>>();
                l.choose(title, "", &items);
            }
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if !cfg.ai.t3 || st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            if cfg.general.system_shortcuts() {
                l.button(tr("Overrides Windows shortcuts"), "", tr("Restore Windows shortcuts"), Act::Set(Rc::new(|c| c.general.restore_shortcuts())));
            }
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", super::start::label(cfg.search.win)),
                ("Win + S", super::start::label(cfg.search.shortcut)),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", if cfg.menu.control_center { tr("Control Center") } else { tr("Quick settings") }),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                (crate::win::THROUGH_KEY, tr("Click through bars and widgets")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            let sub = match st.found.t3 {
                Some(n) => format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits")),
                None if cfg.ai.t3 => tr("T3 Code is not on this computer").to_string(),
                None => tr("Nothing is read").to_string(),
            };
            l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true);
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
                (true, _, false) => (Claude::App, tr("No numbers yet")),
                (false, _, _) => (Claude::Off, tr("Nothing is read")),
            };
            let ways = [(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.name.starts_with(&p.maker) { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when SmoothX closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| tr("looked at {}").replace("{}", &st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (Stage::Missing, _) => l.button(&title, tr("No matching release"), tr("Look again"), Act::LookForUpdate),
                (Stage::RolledBack, _) => l.button(&title, tr("Update rolled back"), tr("Look again"), Act::LookForUpdate),
                (Stage::Deferred, _) => l.button(&title, tr("Update deferred"), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, Some(r)) => l.button(&title, &tr("SmoothX {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Rest, None) if u.release.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.pick(
                tr("Update mode"),
                "",
                picks!(cfg.general.updates, general.updates; tr("Off") => UpdateMode::Off, tr("Notify Only") => UpdateMode::NotifyOnly, tr("Automatic") => UpdateMode::Automatic),
            );
            l.note(tr("Automatic installs verified updates and restarts SmoothX when no game or full-screen app is active."));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn profiles(l: &mut List) {
    let mut area = l.a.cut_top(100.0);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let c = ui.c;
    for row in Profile::ALL.chunks(3) {
        for (&profile, tile) in row.iter().zip(area.cut_top(50.0).inset(0.0, 3.0).columns(3, 7.0)) {
            let (icon, title) = match profile {
                Profile::Personal => (g::PERSON, tr("Personal")),
                Profile::Developer => (g::CODE, tr("Developer")),
                Profile::Gaming => (g::SPEED, tr("Gaming")),
                Profile::Media => (g::HEADPHONES, tr("Music")),
                Profile::Focus => (g::FOCUS, tr("Focus")),
                Profile::Minimal => (g::LEAF, tr("Minimal")),
            };
            let active = ui.st.cfg.profiles.active == profile;
            ui.p.fill(tile, 13.0, if active { c.accent.alpha(0.17) } else { c.card });
            let mut q = tile.inset(12.0, 0.0);
            ui.p.icon(icon, q.cut_left(20.0), 15.0, if active { c.accent } else { c.dim });
            q.cut_left(8.0);
            if active {
                ui.p.stroke(tile.inset(0.5, 0.5), 13.0, 1.0, c.accent);
                ui.p.icon(g::CHECK, q.cut_right(16.0), 12.0, c.accent);
            }
            ui.text(title, q, 13.0, 600, c.text);
            ui.spot(tile, title, 13.0, Act::Set(Rc::new(move |cfg| cfg.switch_profile(profile)))).role = Role::Radio(active);
        }
    }
}

fn extra_zones(l: &mut List, monitor: Option<isize>) {
    use super::menu_bar::Part;
    for (title, part) in [(tr("Clock"), Part::Clock), (tr("Battery"), Part::Battery), (tr("Volume"), Part::Sound)] {
        let st = l.ui.st;
        let current = part.zone(st, monitor);
        let choices = [(tr("Left"), Zone::Left), (tr("Center"), Zone::Center), (tr("Right"), Zone::Right)].map(|(label, z)| {
            let name = monitor.and_then(|id| st.displays.get(&id)).cloned();
            (label.into(), current == z, Act::Set(Rc::new(move |c| part.place(c, name.as_deref(), z))))
        });
        l.choose(title, "", &choices);
    }
}
fn zones(l: &mut List, i: Island, monitor: Option<isize>) {
    let st = l.ui.st;
    let zone = monitor.map_or_else(|| st.cfg.menu.zone(i), |id| st.zone(id, i));
    let choices = [(tr("Left"), Zone::Left), (tr("Center"), Zone::Center), (tr("Right"), Zone::Right)].map(|(label, z)| {
        let name = monitor.and_then(|id| st.displays.get(&id)).cloned();
        (label.into(), zone == z, Act::Set(Rc::new(move |c| c.menu.set_zone(name.as_deref(), i, z))))
    });
    l.choose(if i == Island::Status { tr("Quick settings") } else { island_name(i) }, "", &choices);
}

fn appearance(l: &mut List) {
    let mut choices = l.a.cut_top(72.0);
    let mut row = l.a.cut_top(80.0).inset(0.0, 6.0);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let sample = ui.st.preview_bar();
    let items = VisualPreset::ALL
        .iter()
        .map(|&preset| {
            let name = match preset {
                VisualPreset::SmoothX => "SmoothX",
                VisualPreset::MacBookPro => "MacBook Pro",
                VisualPreset::LiquidGlass => "Liquid Glass",
                VisualPreset::Classic => tr("Classic"),
                VisualPreset::Minimal => tr("Minimal"),
                VisualPreset::Custom => tr("Custom"),
            };
            let act = if ui.st.editor.is_some() { Act::Set(Rc::new(move |c| c.bar.visual_preset = preset)) } else { Act::Preview(Some(preset)) };
            (name.into(), preset == sample.visual_preset, act)
        })
        .collect::<Vec<_>>();
    for row in items.chunks(3) {
        ui.segments(choices.cut_top(36.).inset(0., 2.), row);
    }

    let mut screen = row.cut_left(if ui.st.editor.is_some() { row.w } else { row.w * 0.55 });
    let minimal = sample.visual_preset == VisualPreset::Minimal;
    ui.p.fill_gradient(screen, 9.0, &[(0.0, ui.c.track), (1.0, ui.c.accent.alpha(0.45))], true);
    screen = screen.inset(8.0, 6.0);
    for &edge in sample.edges() {
        let height = if minimal || sample.dock(edge) { 18. } else { ui.st.cfg.menu.thickness as f32 * 0.4 };
        let mut strip = if edge == Edge::Top { screen.cut_top(height) } else { screen.cut_bottom(height) };
        if sample.dual_bar() && edge == Edge::Bottom {
            strip = if minimal { strip.center(strip.w * 0.36, 14.) } else { strip.center(strip.w * 0.5, strip.h) };
        }
        if sample.menu_bar() && edge == Edge::Top {
            let m = &ui.st.cfg.menu;
            strip = strip.inset(m.margin(sample.visual_preset, ui.ctx.w) * 0.2, 0.0);
            if minimal {
                strip.h = 14.;
            }
            ui.p.fill(strip, m.radius(sample.visual_preset) * 0.375, ui.c.raised);
            ui.text("16:29", strip.inset(8., 0.), 10., 500, ui.c.text);
            for j in 0..if minimal { 2 } else { 5 } {
                ui.p.circle(strip.right() - 9. - j as f32 * 10., strip.cy(), 2.5, ui.c.text);
            }
            if m.notch_for(sample.visual_preset) == Notch::Always {
                let notch = rect(strip.cx() - m.width as f32 * 0.15, strip.y - 5.0, m.width as f32 * 0.3, 24.0);
                ui.p.inner(notch, |p| p.notch(m.curve as f32 * 0.3, smooth_core::color::Color::BLACK));
            }
            continue;
        }
        ui.p.fill(strip, sample.corner_radius() * 0.375, ui.c.raised);
        if sample.visual_preset == VisualPreset::Classic {
            ui.p.fill(rect(strip.cx() + 9., strip.y + 2., 1., strip.h - 4.), 0., ui.c.dim);
        }
        for i in -2..=2 {
            ui.p.circle(strip.cx() + i as f32 * if minimal { 13. } else { 18. }, strip.cy(), if minimal { 3. } else { 4. }, ui.c.accent);
        }
    }
    if ui.st.preview.is_some() {
        let buttons = row.inset(8.0, 16.0).columns(2, 6.0);
        ui.button(buttons[0], None, tr("Cancel"), Kind::Normal, Act::Preview(None));
        ui.button(buttons[1], None, tr("Apply"), Kind::Primary, Act::ApplyPreset);
    }
}

fn presets(l: &mut List) {
    let area = l.a.cut_top(88.0);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let c = ui.c;
    let look = &ui.st.cfg.look;
    for (p, tile) in Preset::ALL.into_iter().zip(area.inset(0.0, 3.0).columns(4, 8.0)) {
        let active = (look.theme, look.glass, look.accent.as_str(), look.tint) == (p.theme, p.glass, p.accent, p.tint);
        let accent = smooth_core::color::Color::parse(p.accent).unwrap_or(c.accent);
        let base = if p.theme == Theme::Dark { smooth_core::color::rgb(0x111523) } else { smooth_core::color::rgb(0xf2f3fa) };
        ui.p.fill(tile, 13.0, c.card);
        let mut q = tile.inset(5.0, 5.0);
        let preview = q.cut_top(47.0);
        ui.p.fill_gradient(preview, 9.0, &[(0.0, base), (1.0, base.mix(accent, 0.68))], true);
        let bar = preview.center(86.0, 23.0);
        ui.p.fill(bar, 11.5, base.alpha(0.86));
        ui.p.circle(bar.x + 12.0, bar.cy(), 5.0, accent);
        ui.p.fill(rect(bar.x + 23.0, bar.cy() - 2.0, 32.0, 4.0), 2.0, accent.alpha(0.62));
        ui.p.circle(bar.right() - 12.0, bar.cy(), 3.0, accent);
        if active {
            ui.p.stroke(tile.inset(0.75, 0.75), 13.0, 1.5, c.accent);
            ui.p.icon(g::CHECK, q.cut_right(19.0), 12.0, c.accent);
            q.cut_left(19.0);
        }
        ui.center(p.name, q, 12.5, 600, c.text);
        ui.spot(tile, p.name, 13.0, Act::Set(Rc::new(move |cfg| p.apply(&mut cfg.look)))).role = Role::Radio(active);
    }
}

fn accent(l: &mut List, target: Option<Island>) {
    let st = l.ui.st;
    let (cur, title, sub) = match target {
        Some(Island::Apps) => (st.cfg.bar.active_color.as_str(), tr("Active app"), tr("Accent")),
        Some(i) => (st.cfg.menu.widgets.get(&i).map_or("", |style| style.color.as_str()), tr("Accent"), island_name(i)),
        None => (st.cfg.look.accent.as_str(), tr("Accent"), tr("Automatic follows the wallpaper")),
    };
    let Some(q) = l.row(title, sub, 321.0) else {
        return;
    };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev().filter(|hex| target.is_none() || **hex != "windows") {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(if target.is_some() { c.accent } else { st.accent });
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(
            r,
            name,
            13.0,
            Act::Set(Rc::new(move |c| match target {
                Some(Island::Apps) => c.bar.active_color = v.clone(),
                Some(i) => c.menu.widgets.entry(i).or_default().color = v.clone(),
                None => c.look.accent = v.clone(),
            })),
        )
        .role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
fn glass_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    l.section(tr("Glass"));
    l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
    l.pick(
        tr("Background"),
        tr("Live blurs what is behind; wallpaper costs less"),
        picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
    );
    if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
        let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
        l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
    }
    if cfg.bar.menu_bar() {
        l.slider(tr("Blur"), cfg.menu.blur as f32, 0.0, 24.0, Slide::Blur);
        l.toggle(tr("Highlight"), "", cfg.menu.highlight, |c| c.menu.highlight ^= true);
    }
    l.slider(tr("Opacity"), cfg.look.opacity as f32, 30., 100., Slide::Opacity);
    l.slider(tr("Rim"), cfg.look.rim as f32, 0., 200., Slide::Rim);
    ink(l, true);
    l.slider(tr("Spread"), cfg.look.spread as f32, 8., 64., Slide::Spread);
    l.slider(tr("Offset"), cfg.look.offset as f32, -18., 18., Slide::Offset);
}
fn color_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    accent(l, None);
    l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
    ink(l, false);
    l.slider(tr("Size"), cfg.look.bar_scale as f32, 85., 115., Slide::BarScale);
    l.pick(tr("Weight"), tr("Bar"), picks!(cfg.look.bar_weight,look.bar_weight;tr("Auto")=>0,"400"=>400,"500"=>500,"600"=>600,"700"=>700));
    l.slider(tr("Panels"), cfg.look.panel_scale as f32, 85., 115., Slide::PanelScale);
    l.pick(tr("Weight"), tr("Panels"), picks!(cfg.look.panel_weight,look.panel_weight;tr("Auto")=>0,"400"=>400,"500"=>500,"600"=>600,"700"=>700));
}
fn motion_style(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
    l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
}
fn bounce_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let b = &cfg.bar;
    l.toggle(tr("Bounce on app launch"), "", cfg.launch_bounce(), |c| c.bar.launch_bounce = Some(!c.launch_bounce()));
    l.slider(tr("Height"), b.bounce_height as f32, 6.0, 36.0, Slide::BounceHeight);
    l.slider(tr("Speed"), b.bounce_speed, 0.5, 2.0, Slide::BounceSpeed);
    l.slider(tr("Maximum hops"), b.max_hops as f32, 1.0, 12.0, Slide::MaxHops);
}
fn panel_controls(l: &mut List) {
    let b = &l.ui.st.cfg.bar;
    l.toggle(tr("Panels"), "", b.animate_panels, |c| c.bar.animate_panels ^= true);
    l.toggle(tr("Page transitions"), "", b.animate_content, |c| c.bar.animate_content ^= true);
    l.toggle(tr("Notch"), "", b.animate_notch, |c| c.bar.animate_notch ^= true);
    l.toggle(tr("Press feedback"), "", b.press_feedback, |c| c.bar.press_feedback ^= true);
}
fn indicator_controls(l: &mut List) {
    let b = &l.ui.st.cfg.bar;
    l.pick(tr("Running indicator"), "", picks!(b.indicator,bar.indicator;tr("Auto")=>Indicator::Auto,tr("Dot")=>Indicator::Dot,tr("Line")=>Indicator::Pill,tr("Off")=>Indicator::Hidden));
    accent(l, Some(Island::Apps));
}
fn dock_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let b = &cfg.bar;
    l.slider(tr("App icon size"), cfg.bar.configured_icon_size(), Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX, Slide::IconSize);

    l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
    if b.magnify {
        l.slider(tr("Magnification"), b.magnify_scale, 1.0, 2.0, Slide::MagnifyScale);
    }
}
fn visibility_controls(l: &mut List) {
    let b = &l.ui.st.cfg.bar;
    let top = if b.menu_bar() {
        tr("Menu Bar")
    } else if b.dual_bar() {
        tr("Top")
    } else {
        tr("Bar")
    };
    let dock = b.hiding(Edge::Bottom);
    let hide = tr("Hide by itself");
    l.section(hide);
    let auto = if l.ui.p.measure(hide, 12.5, 600) + 12.0 > l.choice_limit() / 3.0 { tr("Auto") } else { hide };
    for &edge in b.edges().iter().rev() {
        let is_dock = b.dock(edge);
        let title = if is_dock { tr("Dock") } else { top };
        let current = b.hiding(edge);
        let modes = [(tr("Always visible"), Hide::Never), (tr("When in the way"), Hide::Covered), (auto, Hide::Always)]
            .map(|(name, mode)| (name.into(), current == mode, Act::Set(Rc::new(move |c| if is_dock { c.bar.dock_hide = Some(mode) } else { c.bar.hide = mode }))));
        l.choose(title, "", &modes);
    }
    if b.hide != Hide::Never || (b.dual_bar() && dock != Hide::Never) {
        l.note(tr("Touch the screen edge to bring it back"));
    }
    match b.hide {
        Hide::Never => {
            let title = if b.dual_bar() { format!("{top} · {}", tr("Keep space for the bar")) } else { tr("Keep space for the bar").to_string() };
            let sub = if b.dual_bar() { "" } else { tr("Maximised windows end above it") };
            l.toggle(&title, sub, b.reserve_space, |c| c.bar.reserve_space ^= true);
        }
        Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
        Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
    }
    if b.dual_bar() {
        if dock == Hide::Never {
            l.toggle(&format!("{} · {}", tr("Dock"), tr("Keep space for the bar")), "", b.reserves(Edge::Bottom), |c| c.bar.dock_reserve_space = Some(!c.bar.reserves(Edge::Bottom)));
        } else {
            l.slider(&format!("{} · {}", tr("Dock"), tr("Reveal delay")), b.reveal_delay_ms as f32, 0.0, Bar::MAX_DELAY as f32, Slide::RevealDelay);
        }
    }
}
fn menu_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let m = &cfg.menu;
    let preset = cfg.bar.visual_preset;
    let w = l.ui.ctx.w;
    let max = m.max_margin(w);
    if preset == VisualPreset::Minimal {
        return;
    }
    l.slider(tr("Thickness"), m.thickness as f32, MenuBar::MIN_THICKNESS as f32, MenuBar::MAX_THICKNESS as f32, Slide::Thickness);
    if preset == VisualPreset::SmoothX {
        l.slider(tr("Corner radius"), cfg.bar.radius, 0.0, Bar::RADIUS_MAX, Slide::Radius);
        return;
    }
    if preset == VisualPreset::Classic {
        return;
    }
    if max > 0.0 {
        l.slider(tr("Margin"), m.margin(preset, w), 0.0, max, Slide::Margin(max));
    }
    l.slider(tr("Corner radius"), m.radius(preset).min(m.thickness as f32 / 2.0), 0.0, (m.thickness as f32 / 2.0).min(24.0), Slide::EndRadius);
    if preset == VisualPreset::Custom {
        l.pick(tr("Layout"), "", picks!(m.layout,menu.layout;tr("Full bar")=>MenuLayout::Full,tr("Two corners")=>MenuLayout::Corners,tr("Center cluster")=>MenuLayout::Cluster));
        l.toggle(tr("Active app"), "", m.active_app, |c| c.menu.active_app ^= true);
    }
}
fn notch_controls(l: &mut List) {
    let m = &l.ui.st.cfg.menu;
    l.section(tr("Notch"));
    let r = l.a.cut_top(44.0).inset(0.0, 4.0);
    if !l.dry {
        let modes = [(tr("Off"), Notch::Off), (tr("Active only"), Notch::ActiveOnly), (tr("Always visible"), Notch::Always)]
            .map(|(name, mode)| (name.into(), mode == m.notch, Act::Set(Rc::new(move |c| c.menu.notch = mode))));
        l.ui.segments(r, &modes);
    }
    if m.notch != Notch::Off {
        l.slider(tr("Width"), m.width as f32, 120.0, 400.0, Slide::NotchWidth);
        let min = m.thickness + 12;
        l.slider(tr("Height"), m.notch_height(), min as f32, 90.0, Slide::NotchHeight(min));
        l.slider(tr("Curve"), m.curve as f32, 0.0, 22.0, Slide::Curve);
        l.toggle(tr("Music"), "", m.music, |c| c.menu.music ^= true);
        l.toggle(tr("Timer"), "", m.timer, |c| c.menu.timer ^= true);
        l.toggle(tr("Volume"), "", m.volume, |c| c.menu.volume ^= true);
        l.toggle(tr("Calendar"), "", m.calendar, |c| c.menu.calendar ^= true);
        l.toggle(tr("Notifications"), "", m.notifications, |c| c.menu.notifications ^= true);
        l.toggle(tr("Download"), "", m.downloads, |c| c.menu.downloads ^= true);
    }
}
fn widget_controls(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let m = &cfg.menu;
    l.section(tr("Position"));
    l.note(tr("Drag islands along the bar to arrange them."));
    extra_zones(l, None);
    for &i in &cfg.bar.order {
        if matches!(i, Island::Apps | Island::Pill | Island::ShowDesktop) {
            continue;
        }
        zones(l, i, None);
        if matches!(i, Island::Status | Island::Tray) {
            continue;
        }
        let style = m.widgets.get(&i).cloned().unwrap_or_default();
        let icons = [(tr("Auto"), WidgetIcon::Auto), ("★", WidgetIcon::Star), (tr("Hidden"), WidgetIcon::Hidden)]
            .map(|(name, v)| (name.into(), style.icon == v, Act::Set(Rc::new(move |c| c.menu.widgets.entry(i).or_default().icon = v))));
        l.choose(tr("Icon"), island_name(i), &icons);
        l.field(tr("Label"), island_name(i), Field::WidgetLabel(i), island_name(i));
        l.switch(tr("Compact"), island_name(i), style.compact, Act::Set(Rc::new(move |c| c.menu.widgets.entry(i).or_default().compact = !style.compact)));
        accent(l, Some(i));
    }
}
fn ink(l: &mut List, shadow: bool) {
    let look = &l.ui.st.cfg.look;
    let current = if shadow { &look.shadow } else { &look.text };
    let title = if shadow { tr("Shadow") } else { tr("Texts") };
    let Some(mut row) = l.row(title, "", 310.) else { return };
    for hex in ["", "#000000", "#ffffff", "#13223a", "#3d275e", "#cbe4ff", "#ffd8ac", "#8ee7c4"] {
        let r = row.cut_right(36.).center(28., 28.);
        let c = l.ui.c;
        l.ui.p.circle(r.cx(), r.cy(), 10., smooth_core::color::Color::parse(hex).unwrap_or(c.track));
        if hex.is_empty() {
            l.ui.center("A", r, 12., 600, c.text);
        }
        if current == hex {
            l.ui.p.ring(r.cx(), r.cy(), 13., 2., 1., c.accent, c.accent);
        }
        l.ui.spot(r, if hex.is_empty() { tr("Auto") } else { hex }, 12., Act::Set(Rc::new(move |c| if shadow { c.look.shadow = hex.into() } else { c.look.text = hex.into() })));
    }
}
fn section_name(s: Section) -> String {
    match s {
        Section::Menu => tr("Menu Bar").into(),
        Section::Dock => tr("Dock").into(),
        Section::Notch => tr("Notch").into(),
        Section::Glass => format!("{} · {}", tr("Glass"), tr("Shadow")),
        Section::Colors => format!("{} · {}", tr("Colours"), tr("Typeface")),
        Section::Animation => tr("Motion").into(),
        Section::Widgets => tr("Islands").into(),
        Section::Panels => tr("Panels").into(),
        Section::Saved => tr("Saved themes").into(),
    }
}
fn editor(l: &mut List) {
    let st = l.ui.st;
    let Some(session) = &st.editor else { return };
    match session.section {
        Section::Menu => {
            appearance(l);
            menu_controls(l);
        }
        Section::Notch => notch_controls(l),
        Section::Dock => {
            dock_controls(l);
            indicator_controls(l);
        }
        Section::Glass => glass_controls(l),
        Section::Colors => color_controls(l),
        Section::Animation => {
            motion_style(l);
            bounce_controls(l);
        }
        Section::Widgets => widget_controls(l),
        Section::Panels => {
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), st.cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            panel_controls(l);
        }
        Section::Saved => {
            l.field(tr("Theme"), "", Field::ThemeName, tr("Theme"));
            if session.invalid {
                l.note(tr("Invalid or duplicate name"));
            }
            l.button(tr("Appearance"), "", tr("Save"), Act::ThemeEdit(Command::Save));
            for name in st.cfg.themes.saved.keys() {
                let confirm = session.confirm.as_ref() == Some(name);
                let mut actions = vec![(tr("Choose").into(), st.cfg.themes.active.as_ref() == Some(name), Act::ThemeEdit(Command::Select(name.clone())))];
                if !confirm {
                    actions.push((tr("Duplicate").into(), false, Act::ThemeEdit(Command::Duplicate(name.clone()))));
                    actions.push((tr("Rename").into(), false, Act::ThemeEdit(Command::Rename(name.clone()))));
                }
                actions.push((tr("Delete").into(), false, Act::ThemeEdit(if confirm { Command::Delete(name.clone()) } else { Command::Confirm(name.clone()) })));
                if confirm {
                    actions[0] = (tr("Cancel").into(), false, Act::ThemeEdit(Command::Section(Section::Saved)));
                }
                l.choose(name, if confirm { tr("Confirm deletion") } else { "" }, &actions);
            }
        }
    }
}
