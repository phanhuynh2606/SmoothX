//! Desktop cards are non-activating tool windows below applications, never children of Explorer.
use crate::app::{App, Tick};
use crate::overlay::Overlay;
use crate::state::{Page, Quick, State, What};
use crate::ui::{bytes, g, Ctx, Ui};
use crate::views::{bar, topic};
use crate::win::{self, Button, Ev};
use smooth_compose::{Gfx, Layer};
use smooth_core::config::{DeskWidget as Kind, Island, Placement};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{self, tr};
use smooth_core::{rect, Rect};
use smooth_platform::util;
use std::rc::Rc;
use windows::core::{Interface, Result};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use Kind::*;

pub fn title(k: Kind) -> &'static str {
    match k {
        Clock => tr("Clock"),
        Calendar => tr("Calendar"),
        Weather => tr("Weather"),
        Notes => tr("Notes"),
        Cpu => "CPU",
        Memory => tr("Memory"),
        Network => tr("Network"),
        Battery => tr("Battery"),
        Music => tr("Music"),
    }
}

fn topic_for(k: Kind) -> u32 {
    match k {
        Clock => topic::CLOCK,
        Calendar => topic::CLOCK | topic::AGENDA,
        Weather => topic::WEATHER,
        Notes => topic::VIEW,
        Cpu | Memory | Network => topic::STATS,
        Battery => topic::POWER,
        Music => topic::MEDIA,
    }
}
fn open(k: Kind) -> What {
    match k {
        Notes => What::Widget(Island::Notes),
        Weather => What::Weather,
        Cpu => What::Widget(Island::Cpu),
        Memory => What::Widget(Island::Memory),
        Network => What::Widget(Island::Network),
        Battery => What::Quick(Quick::Main),
        _ => What::Home,
    }
}

fn sizes(a: Rect) -> Vec<Rect> {
    rect(a.cx() - 54., a.bottom() - 37., 108., 30.).columns(3, 3.)
}

mod mac;

fn month(ui: &Ui, mut grid: Rect, accent: smooth_core::color::Color, selected: smooth_core::color::Color) {
    let (st, c) = (ui.st, ui.c);
    let day = Date::of(st.now);
    let start = Date::new(day.y, day.m, 1).week_start(st.cfg.general.week_starts_monday);
    let rows = if st.cfg.bar.mac() && start.add(35).m != day.m { 6 } else { 7 };
    let h = grid.h / rows as f32;
    for row in 0..rows {
        for (col, r) in grid.cut_top(h).columns(7, 0.).into_iter().enumerate() {
            let d = start.add((row - 1) * 7 + col as i64);
            if row == 0 {
                ui.center(i18n::weekday_short(d.weekday()), r, 11., 500, c.dim);
            } else if d.m == day.m {
                if let Some(l) = st.lunar(d).filter(|_| h >= 31.) {
                    let q = r.center(39., h.min(38.) - 1.);
                    if d == day {
                        ui.p.fill(q, 10., accent);
                    }
                    let ink = if d == day {
                        selected
                    } else if l.day == 1 || l.day == 15 {
                        accent
                    } else {
                        c.dim
                    };
                    ui.center(&d.d.to_string(), q.offset(0., -7.), 13., 600, if d == day { selected } else { c.text });
                    ui.center(&l.cell(), q.offset(0., 6.), 10., 500, ink);
                    if !st.agenda(d).is_empty() {
                        ui.p.circle(q.right() - 6., q.y + 7., 1.7, if d == day { selected } else { accent });
                    }
                    continue;
                }
                if d == day {
                    ui.p.circle(r.cx(), r.cy(), h * 0.46, accent);
                }
                ui.center(&d.d.to_string(), r, 12., 600, if d == day { selected } else { c.text });
                if st.cfg.bar.mac() && h > 26. && !st.agenda(d).is_empty() {
                    ui.p.circle(r.cx(), r.bottom() - 4., 1.8, if d == day { selected } else { accent });
                }
            }
        }
    }
}

pub fn draw(ui: &mut Ui, k: Kind, preview: bool, editing: Option<u8>) {
    if ui.st.cfg.bar.mac() {
        mac::draw(ui, preview, k, editing.is_some());
    } else {
        standard(ui, k, preview, editing);
    }
    if let Some(size) = editing {
        edit_controls(ui, size);
    }
}

fn edit_controls(ui: &Ui, size: u8) {
    let a = ui.p.area();
    let c = ui.c;
    let mut head = a.inset(17., 14.).cut_top(23.);
    ui.p.stroke(a.inset(1.5, 1.5), 22., 2.5, c.accent);
    let done = head.cut_right(26.);
    ui.p.circle(done.cx(), done.cy(), 13., c.accent);
    ui.p.icon(g::CHECK, done, 14., c.on_accent);
    for (i, r) in sizes(a).into_iter().enumerate() {
        let selected = i == size as usize;
        ui.p.fill(r, 10., if selected { c.accent } else { c.track });
        ui.center(["S", "M", "L"][i], r, 13., 600, if selected { c.on_accent } else { c.text });
    }
}

fn standard(ui: &mut Ui, k: Kind, preview: bool, editing: Option<u8>) {
    let st = ui.st;
    let a = ui.p.area();
    let c = ui.c;
    let day = Date::of(st.now);
    use smooth_core::color::rgb;
    let tint = match k {
        Calendar => rgb(0xff645c),
        Weather => rgb(0x459ce8),
        Notes => rgb(0xf6bf44),
        Music => rgb(0xf269a3),
        Cpu => rgb(0x7ba3fc),
        Battery | Memory => rgb(0x32bd92),
        Network => rgb(0x44c4ce),
        Clock => c.accent,
    };
    use smooth_core::config::WidgetTemplate;
    let template = st.cfg.look.widget_template;
    let minimal = template == WidgetTemplate::Minimal;
    let accent = if minimal { c.dim } else { tint.mix(c.text, if c.dark { 0.36 } else { 0.55 }) };
    let big = a.h > 200.;
    match template {
        WidgetTemplate::Color => {
            ui.p.fill_gradient(a, 23., &[(0., c.solid.mix(tint, if k == Weather { 0.62 } else { 0.34 })), (1., c.solid.mix(tint, 0.06).alpha(0.96))], false);
        }
        WidgetTemplate::Glass => {
            ui.p.fill_gradient(a, 23., &[(0., c.solid.mix(c.accent, 0.2).alpha(0.87)), (1., c.solid.alpha(0.78))], true);
            ui.p.fill_gradient(a, 23., &[(0., c.text.alpha(0.1)), (0.45, c.text.alpha(0.))], false);
        }
        WidgetTemplate::Minimal => ui.p.fill(a, 23., c.solid),
    }
    ui.p.stroke(a.inset(0.6, 0.6), 23., 1., if template == WidgetTemplate::Glass { c.text.alpha(0.32) } else { c.rim });
    let mut inner = a.inset(17., 14.);
    let mut head = inner.cut_top(23.);
    let icon = match k {
        Clock => g::CLOCK,
        Calendar => g::CALENDAR,
        Weather => g::SUN,
        Notes => g::EDIT,
        Cpu => g::CPU,
        Memory => g::MEMORY,
        Network => g::NETWORK,
        Battery => g::BATTERY[8],
        Music => g::HEADPHONES,
    };
    if !minimal {
        let badge = head.cut_left(23.);
        ui.p.circle(badge.cx(), badge.cy(), 12., tint.alpha(0.2));
        ui.p.icon(icon, badge, 14., accent);
        head.cut_left(7.);
    }
    if editing.is_some() {
        head.cut_right(26.);
        inner.cut_bottom(28.);
    }
    if minimal {
        ui.center(title(k), head, 13., 600, accent);
    } else {
        ui.text(title(k), head, 13., 600, accent);
    }
    let s = &st.stats;
    let mut detail = String::new();
    let mut gauge = None;
    let value = match k {
        Clock => {
            detail = format!("{}  ·  {}/{}", i18n::weekday(day.weekday()), day.d, day.m);
            st.clock(minutes(st.now))
        }
        Calendar => {
            detail = i18n::month_year(day);
            if let Some(l) = st.lunar(day) {
                if big {
                    ui.right(&l.label(), rect(inner.x, inner.y, inner.w, 36.), 13., 500, accent);
                } else {
                    detail = l.label();
                }
            }
            if !big && st.show_lunar() {
                format!("{}/{}", day.d, day.m)
            } else {
                format!("{}  {}", i18n::weekday_short(day.weekday()), day.d)
            }
        }
        Weather => st
            .weather
            .as_ref()
            .map(|w| {
                detail = st.cfg.weather.town.as_ref().map(|t| t.name.clone()).unwrap_or_default();
                format!("{} {}", bar::sky_glyph(w.sky, w.day), bar::degrees(st, w.temp))
            })
            .unwrap_or_default(),
        // Notes can contain credentials. Only show their contents inside the notes panel.
        Notes => {
            detail = if st.memos.is_empty() { tr("New note") } else { tr("Open") }.into();
            st.memos.len().to_string()
        }
        Cpu => bar::percent(s.cpu),
        Memory if s.mem_total > 0 => {
            detail = format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total));
            let used = s.mem_used as f32 / s.mem_total as f32;
            gauge = Some(used);
            bar::percent(used)
        }
        Network => {
            detail = format!("↑  {}", bar::speed(s.up));
            format!("↓  {}", bar::speed(s.down))
        }
        Battery => st
            .battery
            .as_ref()
            .map(|b| {
                gauge = Some(b.percent as f32 / 100.);
                i18n::percent(b.percent)
            })
            .unwrap_or_default(),
        Music => st
            .track
            .as_ref()
            .map(|t| {
                detail = t.artist.clone();
                t.title.clone()
            })
            .unwrap_or_default(),
        _ => String::new(),
    };
    if k == Calendar && big {
        ui.text(&detail, inner.cut_top(36.), 19., 600, c.text);
        month(ui, inner, c.accent, c.solid);
    } else {
        if let Some(ratio) = gauge {
            if template == WidgetTemplate::Color && (inner.w >= 265. || preview) {
                let side = if preview { 46. } else { 78. };
                let r = inner.cut_right(side);
                ui.p.ring(r.cx(), r.cy(), side * 0.38, side * 0.09, ratio.clamp(0., 1.), accent, c.track);
            } else {
                let r = inner.cut_bottom(12.).inset(0., 3.);
                ui.p.fill(r, 3., c.track);
                ui.p.fill(rect(r.x, r.y, r.w * ratio.clamp(0., 1.), r.h), 3., accent);
            }
        }
        if k == Cpu && st.cpu.len() > 1 {
            let r = inner.cut_bottom(inner.h * 0.41);
            ui.p.chart(r, &st.cpu.iter().copied().collect::<Vec<_>>(), 2., accent, true);
        }
        if !detail.is_empty() {
            let foot = inner.cut_bottom(29.);
            if minimal {
                ui.center(&detail, foot, 13., 500, c.dim);
            } else {
                ui.text(&detail, foot, 13., 500, c.dim);
            }
        }
        let value = if value.is_empty() { tr("Not available") } else { &value };
        let mut size = if preview {
            22.
        } else if matches!(k, Music | Network) {
            21.
        } else if big {
            56.
        } else {
            36.
        };
        while size > 14. && ui.p.measure(value, size, 600) > inner.w {
            size -= 2.;
        }
        if minimal {
            ui.center(value, inner, size, 500, c.text);
        } else {
            ui.text(value, inner, size, 600, c.text);
        }
    }
    if preview {
        return;
    }
    for i in 0..3 {
        ui.p.circle(a.w - 22. + i as f32 * 4., a.h - 11. - i as f32 * 4., 1.2, c.faint);
    }
}

pub fn bounds(p: Placement, ctx: Ctx) -> Rect {
    let w = if p.size == 0 { 176.0_f32 } else { 368. }.min((ctx.w - 16.).max(1.));
    let h = if p.size < 2 { 160.0_f32 } else { 336. }.min((ctx.h - 16.).max(1.));
    let x = (p.x as f32).clamp(8., (ctx.w - w - 8.).max(8.));
    let y = (p.y as f32).clamp(80., (ctx.h - h - 96.).max(80.)).min((ctx.h - h - 8.).max(8.));
    rect(x, y, w, h)
}
fn fits(r: Rect, others: &[Rect]) -> bool {
    others.iter().all(|q| r.right() + 8. <= q.x || q.right() + 8. <= r.x || r.bottom() + 8. <= q.y || q.bottom() + 8. <= r.y)
}
fn place(p: Placement, ctx: Ctx, others: &[Rect]) -> Rect {
    let r = bounds(p, ctx);
    if fits(r, others) {
        return r;
    }
    for y in (88..ctx.h as i32).step_by(176) {
        for x in (24..ctx.w as i32).step_by(192) {
            let next = bounds(Placement { x, y, ..p }, ctx);
            if fits(next, others) {
                return next;
            }
        }
    }
    r
}

pub fn select(widgets: &mut std::collections::BTreeMap<Kind, Placement>, kind: Kind, size: u8, ctx: Ctx) {
    if let Some(p) = widgets.get_mut(&kind) {
        p.size = size;
        return;
    }
    let others: Vec<_> = widgets.values().map(|&p| bounds(p, ctx)).collect();
    let r = place(Placement { x: 24, y: 88, size }, ctx, &others);
    widgets.insert(kind, Placement { x: r.x as i32, y: r.y as i32, size });
}

struct Card {
    h: isize,
    _target: DesktopWindowTarget,
    layer: Layer,
    monitor: isize,
    kind: Kind,
    r: Rect,
    size: u8,
    editing: bool,
    controls: Vec<crate::ui::Spot>,
}
impl Drop for Card {
    fn drop(&mut self) {
        win::destroy(self.h)
    }
}
impl Card {
    fn new(gfx: &Rc<Gfx>, screen: &Overlay, kind: Kind, editing: bool, through: bool) -> Result<Self> {
        let layer = gfx.layer()?;
        let h = win::floating_window(title(kind), through)?;
        let target = unsafe { gfx.compositor.cast::<ICompositorDesktopInterop>().and_then(|c| c.CreateDesktopWindowTarget(util::hwnd(h), false)) }.inspect_err(|_| win::destroy(h))?;
        let card = Self { h, _target: target, layer, monitor: screen.m.id, kind, r: Rect::default(), size: 0, editing, controls: vec![] };
        card._target.SetRoot(&card.layer.visual)?;
        Ok(card)
    }
    fn update(&mut self, screen: &Overlay, st: &State, r: Rect, size: u8, dirty: u32) -> Result<()> {
        let scale = screen.scale;
        let size_changed = self.r.w != r.w || self.r.h != r.h;
        if size_changed || dirty & topic::APPS != 0 {
            let background = st.cfg.bar.mac() && !self.editing && st.wins.iter().any(|w| w.hwnd == st.active && w.monitor == self.monitor && !w.minimized);
            self.layer.visual.SetOpacity(if background && st.look.transparency { 0.78 } else { 1. })?;
        }
        if size_changed || self.size != size || dirty & topic_for(self.kind) != 0 {
            self.size = size;
            self.layer.paint(r.w, r.h, scale, |p| {
                let mut ui = Ui::new(p, st, screen.ctx);
                draw(&mut ui, self.kind, false, self.editing.then_some(size));
                self.controls = ui.out.spots;
            })?;
        }
        if r != self.r {
            let px = crate::surface::px(r, scale);
            win::place(self.h, screen.m.x + px.x as i32, screen.m.y + px.y as i32, px.w as i32, px.h as i32);
            if size_changed {
                win::region(self.h, (0, 0), &[(0, 0, px.w as i32, px.h as i32, (23. * scale) as i32)]);
                if self.editing {
                    win::raise(self.h);
                    win::visible(self.h, true);
                } else {
                    win::behind(self.h);
                }
            }
            self.r = r;
        }
        Ok(())
    }
}

struct Drag {
    h: isize,
    start: (i32, i32),
    initial: Rect,
    resize: bool,
    physical: bool,
    draft: Option<Placement>,
}
#[derive(Default)]
pub struct Desktop {
    cards: Vec<Card>,
    editing: bool,
    through: bool,
    drag: Option<Drag>,
}
impl Desktop {
    pub fn end_edit(&mut self) {
        if self.editing {
            *self = Self::default();
        }
    }

    pub fn needs_stats(&self) -> bool {
        self.cards.iter().any(|c| topic_for(c.kind) == topic::STATS)
    }
    pub fn refresh(&mut self, gfx: &Rc<Gfx>, st: &State, screens: &[Overlay], dirty: u32, hidden: bool) {
        if hidden || st.cfg.desktop.values().all(|v| v.is_empty()) {
            *self = Self::default();
            return;
        }
        let through = (st.click_through || st.cfg.general.desktop_click_through) && !self.editing;
        if self.through != through {
            self.through = through;
            self.cards.clear();
        }
        self.cards.retain(|c| st.displays.get(&c.monitor).and_then(|name| st.cfg.desktop.get(name)).is_some_and(|d| d.contains_key(&c.kind)));
        for screen in screens {
            let Some(widgets) = st.cfg.desktop.get(&screen.m.name) else { continue };
            if widgets.is_empty() {
                continue;
            }
            let mut placed = Vec::with_capacity(widgets.len());
            for (&kind, &p) in widgets {
                let card = if let Some(c) = self.cards.iter_mut().find(|c| c.monitor == screen.m.id && c.kind == kind) {
                    c
                } else {
                    let Ok(c) = Card::new(gfx, screen, kind, self.editing, through) else { continue };
                    self.cards.push(c);
                    self.cards.last_mut().unwrap()
                };
                let r = place(p, screen.ctx, &placed);
                placed.push(r);
                let draft = self.drag.as_ref().filter(|d| d.h == card.h).and_then(|d| d.draft);
                let r = draft.map_or(r, |p| bounds(p, screen.ctx));
                if card.update(screen, st, r, draft.unwrap_or(p).size, dirty).is_err() {
                    win::visible(card.h, false);
                    card.r = Rect::default();
                }
            }
        }
    }
}

impl App {
    pub fn arrange_desktop(&mut self) {
        self.close(false);
        self.desktop.drag = None;
        self.desktop.editing = !self.desktop.editing;
        self.desktop.cards.clear();
        self.dirty |= topic::VIEW;
        util::pressed(VK_ESCAPE);
        self.later(Tick::DesktopEdit, 50);
    }

    pub fn desktop_tick(&mut self) {
        if self.desktop.drag.is_none() && !self.desktop.editing {
            return;
        }
        if util::pressed(VK_ESCAPE) {
            if self.desktop.drag.take().is_some() {
                win::capture(None);
                self.dirty |= topic::VIEW;
            } else {
                self.arrange_desktop();
                return;
            }
        } else if let Some(d) = self.desktop.drag.as_ref().filter(|d| d.physical) {
            // Non-activating windows can miss mouse events outside their bounds.
            let (x, y) = util::cursor();
            let event = if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0 { Ev::Move(d.h, x, y) } else { Ev::Release(d.h, Button::Left, x, y) };
            self.desktop_event(&event);
        }
        self.after(Tick::DesktopEdit, if self.desktop.drag.is_some() { 16 } else { 60 });
    }
    pub fn desktop_event(&mut self, e: &Ev) -> bool {
        let (h, x, y) = match *e {
            Ev::Press(h, _, x, y) | Ev::Move(h, x, y) | Ev::Release(h, _, x, y) => (h, x, y),
            Ev::Lost if !win::captured() && self.desktop.drag.is_some() => {
                self.desktop.drag = None;
                self.dirty |= topic::VIEW;
                return true;
            }
            _ => return false,
        };
        let Some(card) = self.desktop.cards.iter().find(|c| c.h == h) else { return false };
        let (kind, monitor, r) = (card.kind, card.monitor, card.r);
        let Some(screen) = self.screens.iter().find(|s| s.m.id == monitor) else { return false };
        let (ctx, scale, name) = (screen.ctx, screen.scale, &screen.m.name);
        match *e {
            Ev::Press(_, Button::Right, ..) => {
                if self.desktop.editing {
                    self.arrange_desktop();
                }
                self.open(What::Settings(Page::Desktop), Some(monitor), None);
            }
            Ev::Press(_, Button::Left, ..) => {
                let (u, v) = screen.desktop_point(x, y);
                let physical = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0;
                self.desktop.drag = Some(Drag { h, physical, start: (x, y), initial: r, resize: u > r.right() - 26. && v > r.bottom() - 26., draft: None });
                util::pressed(VK_ESCAPE);
                win::capture(Some(h));
                self.later(Tick::DesktopEdit, 16);
            }
            Ev::Move(..) | Ev::Release(_, Button::Left, ..) => {
                let Some(d) = self.desktop.drag.as_mut().filter(|d| d.h == h) else { return true };
                let (dx, dy) = ((x - d.start.0) as f32 / scale, (y - d.start.1) as f32 / scale);
                if dx.hypot(dy) > 4. || d.draft.is_some() {
                    let snap = |n: f32| (n / 8.).round() as i32 * 8;
                    let Some(saved) = self.st.cfg.desktop.get(name).and_then(|d| d.get(&kind)) else { return true };
                    let mut p = Placement { x: d.initial.x as i32, y: d.initial.y as i32, size: saved.size };
                    if d.resize {
                        p.size = if d.initial.h + dy > 248. {
                            2
                        } else if d.initial.w + dx > 272. {
                            1
                        } else {
                            0
                        };
                    } else {
                        p.x = snap(d.initial.x + dx);
                        p.y = snap(d.initial.y + dy);
                    }
                    let q = bounds(p, ctx);
                    p.x = q.x as i32;
                    p.y = q.y as i32;
                    if d.draft != Some(p) {
                        d.draft = Some(p);
                        self.dirty |= topic::VIEW;
                    }
                }
                if matches!(e, Ev::Release(..)) {
                    let draft = d.draft;
                    let name = name.clone();
                    self.desktop.drag = None;
                    win::capture(None);

                    if let Some(p) = draft {
                        if !util::pressed(VK_ESCAPE) {
                            self.set(|c| {
                                c.desktop.entry(name).or_default().insert(kind, p);
                            });
                        }
                    } else if self.desktop.editing {
                        let (u, v) = screen.desktop_point(x, y);
                        if u > r.right() - 46. && v < r.y + 45. {
                            self.arrange_desktop();
                        } else if let Some(size) = sizes(r).iter().position(|s| s.contains(u, v)) {
                            self.set(|c| select(c.desktop.entry(name).or_default(), kind, size as u8, ctx));
                        }
                    } else {
                        let (u, v) = screen.desktop_point(x, y);
                        if let Some(button) = card.controls.iter().find(|s| s.r.contains(u - r.x, v - r.y)) {
                            self.act(button.act.clone(), crate::acts::At { monitor, slot: crate::overlay::Slot::Pop, from: r, x: u, y: v });
                        } else {
                            self.open(open(kind), Some(monitor), Some(r));
                        }
                    }
                }
            }
            _ => {}
        }
        true
    }
}

#[test]
fn cards_fit_and_keep_the_saved_position_on_a_smaller_screen() {
    let ctx = Ctx { apps: 0, monitor: 0, w: 1366., h: 768. };
    let p = Placement { x: 24, y: 88, size: 0 };
    let a = place(p, ctx, &[]);
    let buttons = sizes(a);
    assert_eq!(buttons.len(), 3);
    assert!(buttons[1].contains(a.cx(), a.bottom() - 22.));
    assert!(buttons[2].right() < a.right() - 26.);
    let b = place(p, ctx, &[a]);
    assert!(fits(a, &[b]));
    let mut cfg = smooth_core::config::Config::default();
    cfg.desktop.entry("test".into()).or_default().insert(Clock, p);
    let small = Ctx { w: 400., h: 350., ..ctx };
    let r = bounds(Placement { x: 2000, y: 1000, size: 2 }, small);
    assert!(r.right() <= small.w && r.bottom() <= small.h);
    let widgets = cfg.desktop.get_mut("test").unwrap();
    select(widgets, Cpu, 0, ctx);
    assert_eq!(bounds(widgets[&Cpu], ctx), b);
    assert_eq!(widgets[&Clock], p);
}
