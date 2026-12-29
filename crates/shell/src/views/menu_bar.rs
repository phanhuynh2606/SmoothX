//! The top row is one sheet of glass. Widget views contribute their own hit targets.
use super::bar;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Island, VisualPreset, WidgetIcon, WidgetStyle, Zone};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{tr, weekday_short};
use smooth_core::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Sound,
    Search,
    Controls,
    App,
    Command(usize),
    Clock,
    Battery,
    Weather,
    Widget(Island),
}

impl Part {
    pub fn zone(self, st: &State, monitor: Option<isize>) -> Zone {
        let m = &st.cfg.menu;
        let d = monitor.and_then(|id| st.display(id));
        match self {
            Part::Clock => d.and_then(|d| d.clock).unwrap_or_else(|| if st.cfg.bar.mac() { m.mac_clock.unwrap_or(if m.clock == Zone::Left { Zone::Right } else { m.clock }) } else { m.clock }),
            Part::Search | Part::Controls => Zone::Right,
            Part::Battery => d.and_then(|d| d.battery).unwrap_or(m.battery),
            Part::Sound => d.and_then(|d| d.sound).or(m.sound).unwrap_or_else(|| monitor.map_or_else(|| m.zone(Island::Status), |id| st.zone(id, Island::Status))),
            Part::Widget(i) => monitor.map_or_else(|| m.zone(i), |id| st.zone(id, i)),
            _ => Zone::Left,
        }
    }

    pub fn place(self, cfg: &mut smooth_core::config::Config, name: Option<&str>, z: Zone) {
        let m = &mut cfg.menu;
        if let Part::Widget(i) = self {
            return m.set_zone(name, i, z);
        }
        if let Some(name) = name.filter(|_| m.per_monitor) {
            let d = m.displays.entry(name.into()).or_default();
            match self {
                Part::Clock => d.clock = Some(z),
                Part::Battery => d.battery = Some(z),
                Part::Sound => d.sound = Some(z),
                _ => {}
            }
        } else {
            match self {
                Part::Clock if cfg.bar.mac() => m.mac_clock = Some(z),
                Part::Clock => m.clock = z,
                Part::Battery => m.battery = z,
                Part::Sound => m.sound = Some(z),
                _ => {}
            }
        }
    }
}

pub fn plain(st: &State, what: &What) -> bool {
    st.cfg.bar.menu_bar() && (*what == What::Island(Island::Pill) || *what == What::Island(Island::Status) && st.cfg.menu.corners(st.cfg.bar.visual_preset))
}

struct Cell {
    part: Part,
    zone: Zone,
    width: f32,
    small: f32,
}

fn arrange(mut cells: Vec<Cell>, a: Rect, reserve: f32, mac: bool) -> Vec<(Part, Rect)> {
    let mut result = vec![];
    let mut space = [a.w * 0.5 - reserve * 0.5 - 12.0; 2];
    // Center widgets hug the shoulders. Keep the outer controls at the ends.
    cells.sort_by_key(|c| match c.part {
        Part::Clock if mac => 0,
        Part::Controls | Part::Search => 1,
        Part::App | Part::Sound | Part::Widget(Island::Status) => 0,
        Part::Clock | Part::Command(_) => 1,
        Part::Widget(Island::Notes) => 1,
        Part::Battery => 2,
        _ => 3,
    });
    let mut reserve = reserve;
    if reserve == 0.0 {
        if let Some(n) = cells.iter().position(|c| c.zone == Zone::Center && c.width <= a.w - 400.0) {
            let center = cells.remove(n);
            reserve = center.width;
            space = [(a.w - reserve) * 0.5 - 12.0; 2];
            result.push((center.part, a.center(reserve, a.h)));
        }
    }
    let mut placed = vec![];
    for c in cells {
        let side = match c.zone {
            Zone::Left => 0,
            Zone::Right => 1,
            Zone::Center => usize::from(space[1] > space[0]),
        };
        if space[side] >= c.small {
            space[side] -= c.small;
            placed.push((c, side));
        }
    }
    let mut outer = [8.0; 2];
    let mut inner = [(a.w - reserve) * 0.5 - 4.0; 2];
    for (c, k) in placed {
        let extra = (c.width - c.small).min(space[k]);
        space[k] -= extra;
        let w = c.small + extra;
        let offset = if c.zone == Zone::Center {
            inner[k] -= w;
            inner[k]
        } else {
            outer[k] += w;
            outer[k] - w
        };
        let x = if k == 0 { offset } else { a.w - offset - w };
        result.push((c.part, rect(x, 0.0, w, a.h)));
    }
    result
}

fn widget_text(st: &State, i: Island, style: &WidgetStyle) -> String {
    if style.compact && style.icon != WidgetIcon::Hidden {
        return String::new();
    }
    let detail = bar::detail(st, i);
    let name = if style.label.is_empty() { super::settings::island_name(i) } else { &style.label };
    if detail.is_empty() || style.compact {
        name.into()
    } else if style.label.is_empty() {
        detail
    } else {
        format!("{name} {detail}")
    }
}

fn glyph(st: &State, i: Island) -> char {
    match i {
        Island::Cpu => g::CPU,
        Island::Memory => g::MEMORY,
        Island::Disk => g::DISK,
        Island::Network => bar::net_glyph(st),
        Island::Notes => g::EDIT,
        Island::ScreenTime => g::CLOCK,
        Island::Wallpaper => g::PICTURE,
        Island::Ai => g::BOLT,
        Island::Developer => g::CODE,
        _ => g::GLOBE,
    }
}

pub(super) fn draw(ui: &mut Ui) {
    let (st, ctx, a, c) = (ui.st, ui.ctx, ui.p.area(), ui.c);
    let m = &st.cfg.menu;
    let preset = st.cfg.bar.visual_preset;
    let mac = st.cfg.bar.mac();
    let preview = st.drop_zone.filter(|(id, _, _)| *id == ctx.monitor);
    let zone = |part: Part| preview.filter(|(_, k, _)| *k == part).map_or_else(|| part.zone(st, Some(ctx.monitor)), |(_, _, z)| z);
    let style = |i| m.widgets.get(&i).filter(|s| !matches!(i, Island::Status | Island::Tray) && **s != WidgetStyle::default());
    let mut cells = vec![];
    if preset == VisualPreset::MacBookPro || (preset == VisualPreset::Custom && m.active_app) {
        cells.push(Cell { part: Part::App, zone: Zone::Left, width: if mac { 132. } else { 182. }, small: 36.0 });
        for (index, item) in st.app_menu.iter().enumerate() {
            let width = (ui.p.measure(&item.name, 13., 500) + 24.).min(154.);
            cells.push(Cell { part: Part::Command(index), zone: Zone::Left, width, small: width });
        }
    }
    cells.push(Cell { part: Part::Clock, zone: zone(Part::Clock), width: 132.0, small: 78.0 });
    let mut add_control = |part| cells.push(Cell { part, zone: Zone::Right, width: 32., small: 32. });
    add_control(Part::Controls);
    if mac {
        add_control(Part::Search);
    }
    if st.battery.is_some() {
        cells.push(Cell { part: Part::Battery, zone: zone(Part::Battery), width: if mac { 32. } else { 72. }, small: 32.0 });
    }
    if preset != VisualPreset::Minimal && st.weather.is_some() {
        cells.push(Cell { part: Part::Weather, zone: zone(Part::Widget(Island::Status)), width: 72.0, small: 72.0 });
    }
    let mic = !st.in_use.microphone.is_empty();
    let camera = !st.in_use.camera.is_empty();
    for &i in &st.cfg.bar.order {
        if preset == VisualPreset::Minimal && i != Island::Status {
            continue;
        }
        if matches!(i, Island::Pill | Island::Apps | Island::ShowDesktop) {
            continue;
        }
        if let Some(s) = style(i) {
            let text = widget_text(st, i, s);
            let icon = if s.icon == WidgetIcon::Hidden { 0.0 } else { 32.0 };
            let width = (ui.p.measure(&text, 12.5, 500).ceil() + icon + 12.0).clamp(36.0, 220.0);
            cells.push(Cell { part: Part::Widget(i), zone: zone(Part::Widget(i)), width, small: width.min(44.0) });
            continue;
        }
        let width = if mac && matches!(i, Island::Cpu | Island::Memory | Island::Network | Island::Disk | Island::Notes) {
            32.
        } else if i == Island::Status {
            cells.push(Cell { part: Part::Sound, zone: zone(Part::Sound), width: 32., small: 32. });
            32.0 + 20.0 * (mic as u8 + camera as u8) as f32
        } else if i == Island::Notes {
            96.0
        } else {
            bar::size(st, ui.p.shared(), ctx, i).0
        };
        if width == 0.0 {
            continue;
        }
        let small = match i {
            Island::Notes if mac => 32.,
            Island::Notes => 40.0,
            Island::Cpu | Island::Memory | Island::Network | Island::Disk => 32.0,
            _ => width,
        };
        cells.push(Cell { part: Part::Widget(i), zone: zone(Part::Widget(i)), width, small });
    }
    if let Some((_, _, z)) = preview {
        let x = match z {
            Zone::Left => 0.0,
            Zone::Center => a.w / 3.0,
            Zone::Right => 2.0 * a.w / 3.0,
        };
        ui.p.fill(rect(x, 1.0, a.w / 3.0, a.h - 2.0), 10.0, c.accent.alpha(0.2));
    }
    let items = arrange(cells, a, if preset == VisualPreset::Classic { 0. } else { m.reserve(ctx.w) }, mac);
    if m.corners(preset) {
        let radius = m.radius(preset).min(a.h * 0.5);
        let mut spans: Vec<Rect> = items.iter().map(|(_, r)| *r).collect();
        spans.sort_by(|l, r| l.x.total_cmp(&r.x));
        for r in spans {
            let x = (r.x - 6.).max(0.);
            let end = (r.right() + 6.).min(a.w);
            if let Some(last) = ui.out.groups.last_mut().filter(|q| q.right() + 4. >= x) {
                last.w = end - last.x;
            } else {
                ui.out.groups.push(rect(x, 0., end - x, a.h));
            }
        }
        for r in &ui.out.groups {
            ui.p.fill(*r, radius, c.solid);
            ui.p.fill_gradient(*r, radius, &[(0., c.tint.0), (1., c.tint.1)], false);
            ui.p.stroke(r.inset(0.5, 0.5), radius, 1., c.rim);
        }
    }
    for (part, r) in items {
        if preview.is_some_and(|(_, i, _)| part == i) {
            ui.p.stroke(r.inset(1.5, 1.5), 9.0, 2.0, c.accent);
        }
        let (label, act) = match part {
            Part::Search => {
                ui.p.icon(g::SEARCH, r, 15., c.text);
                (tr("Search").into(), Act::Toggle(What::Start(smooth_core::config::Launcher::Spotlight)))
            }
            Part::Controls => {
                for offset in [-3.6, 3.6] {
                    let pill = rect(r.cx() - 8., r.cy() + offset - 2.8, 16., 5.6);
                    ui.p.fill(pill, 3., c.text);
                    ui.p.circle(pill.cx() + offset, pill.cy(), 1.9, c.solid);
                }
                (if m.control_center { tr("Control Center") } else { tr("Quick settings") }.into(), Act::Toggle(What::Quick(Quick::Main)))
            }
            Part::App => {
                let id = st.owner.get(&st.active);
                let name = id.map_or_else(|| smooth_core::APP.into(), |id| st.app_name(id));
                let icon = rect(r.x + 6.0, r.cy() - 10.0, 20.0, 20.0);
                if mac {
                    draw_sprite(ui.p, &c, &Drawn::Mark, icon);
                } else if let Some(id) = id {
                    ui.picture(&IconRef::App(id.clone()), icon);
                } else {
                    super::welcome::mark(ui, icon);
                }
                if r.w > 54.0 {
                    ui.text(&name, rect(r.x + 34.0, 0.0, r.w - 38.0, r.h), 13.5, 600, c.text);
                }
                (name, Act::Open(What::Menu(Menu::Bar)))
            }
            Part::Command(i) => {
                let item = &st.app_menu[i];
                ui.center(&item.name, r.inset(6., 0.), 13., 500, c.text);
                (item.name.clone(), Act::AppMenu(st.active, item.clone()))
            }
            Part::Clock => {
                let day = Date::of(st.now);
                let time = st.clock(minutes(st.now));
                let full = format!("{} {}/{}   {}", weekday_short(day.weekday()), day.d, day.m, time);
                let text = if mac && ui.p.measure(&full, 13.5, 600) <= r.w - 6. {
                    full
                } else if r.w >= 126.0 {
                    format!("{} {}   {}", weekday_short(day.weekday()), day.d, time)
                } else {
                    time
                };
                ui.center(&text, r, 13.5, 600, c.text);
                (tr("Home").into(), Act::Toggle(What::Home))
            }
            Part::Weather => {
                let Some(weather) = &st.weather else {
                    continue;
                };
                let text = format!("{} {}", bar::sky_glyph(weather.sky, weather.day), bar::degrees(st, weather.temp));
                ui.center(&text, r, 13.0, 600, c.text);
                (tr("Weather").into(), Act::Toggle(What::Weather))
            }
            Part::Battery => {
                let Some(b) = &st.battery else {
                    continue;
                };
                ui.p.icon(bar::battery_glyph(b), rect(r.x, 0.0, 32.0, r.h), 18.0, c.text);
                if r.w >= 68.0 {
                    ui.text(&smooth_core::i18n::percent(b.percent), rect(r.x + 32.0, 0.0, r.w - 32.0, r.h), 12.0, 500, c.text);
                }
                (tr("Battery").into(), Act::Toggle(What::Quick(Quick::Power)))
            }
            Part::Widget(i) if style(i).is_some() => {
                let s = &m.widgets[&i];
                let color = smooth_core::color::Color::parse(&s.color).unwrap_or(c.text);
                let mut area = r;
                if s.icon != WidgetIcon::Hidden {
                    let icon = if s.icon == WidgetIcon::Star { '\u{E735}' } else { glyph(st, i) };
                    let glyph = if r.w < 60.0 { area.cut_left(r.w) } else { area.cut_left(32.0) };
                    ui.p.icon(icon, glyph, 16.0, color);
                } else {
                    area = area.inset(5.0, 0.0);
                }
                let text = widget_text(st, i, s);
                if area.w > 12.0 && !text.is_empty() {
                    let value = bar::detail(st, i);
                    let fallback = if i == Island::Memory { value.split(',').next().unwrap_or("") } else { &value };
                    let label = if ui.p.measure(&text, 12.5, 500) <= area.w {
                        &text
                    } else if !fallback.is_empty() && ui.p.measure(fallback, 12.5, 500) <= area.w {
                        fallback
                    } else if ui.p.measure(&s.label, 12.5, 500) <= area.w {
                        &s.label
                    } else {
                        ""
                    };
                    if !label.is_empty() {
                        ui.text(label, area, 12.5, 500, color);
                    } else if s.icon == WidgetIcon::Hidden {
                        ui.p.icon(glyph(st, i), r, 15., color);
                    }
                }
                let label = if s.label.is_empty() { super::settings::island_name(i).into() } else { s.label.clone() };
                (label, Act::Toggle(What::Widget(i)))
            }
            Part::Widget(Island::Notes) => {
                ui.p.icon(g::EDIT, rect(r.x, 0.0, r.w.min(36.), r.h), 16.0, c.text);
                if r.w > 76.0 {
                    ui.text(tr("Notes"), rect(r.x + 36.0, 0.0, r.w - 36.0, r.h), 12.5, 600, c.text);
                }
                (tr("Notes").into(), Act::Toggle(What::Widget(Island::Notes)))
            }
            Part::Sound => {
                ui.p.icon(bar::volume_glyph(st), r, 16., c.text);
                (tr("Volume").into(), Act::Toggle(What::Quick(Quick::Sound)))
            }
            Part::Widget(Island::Status) => {
                ui.p.icon(bar::net_glyph(st), rect(r.x, 0.0, 32.0, r.h), 16.0, c.text);
                let mut x = r.x + 32.0;
                for (on, glyph, col) in [(mic, g::MIC, c.warn), (camera, g::CAMERA, c.good)] {
                    if on {
                        ui.p.icon(glyph, rect(x, 0.0, 20.0, r.h), 13.0, col);
                        x += 20.0;
                    }
                }
                if st.net.wifi.is_some() {
                    ("Wi-Fi".into(), Act::Toggle(What::Quick(Quick::Wifi)))
                } else {
                    (tr("Network settings").into(), Act::Url("ms-settings:network".into()))
                }
            }
            Part::Widget(i) if mac && matches!(i, Island::Cpu | Island::Memory | Island::Network | Island::Disk) => {
                if i == Island::Network {
                    ui.center("↓↑", r, 15., 600, c.text);
                } else {
                    ui.p.icon(glyph(st, i), r, 15., c.text);
                }
                (super::settings::island_name(i).into(), Act::Toggle(What::Widget(i)))
            }
            Part::Widget(i) => {
                if r.w < bar::size(st, ui.p.shared(), ctx, i).0 {
                    let glyph = match i {
                        Island::Cpu => g::CPU,
                        Island::Memory => g::MEMORY,
                        Island::Disk => g::DISK,
                        _ => bar::net_glyph(st),
                    };
                    ui.p.icon(glyph, rect(r.x, 0.0, 32.0, r.h), 15.0, c.dim);
                    if r.w > 76.0 {
                        let detail = bar::detail(st, i);
                        if ui.p.measure(&detail, 12.5, 500) <= r.w - 36.0 {
                            ui.text(&detail, rect(r.x + 32.0, 0.0, r.w - 36.0, r.h), 12.5, 500, c.text);
                        }
                    }
                    (super::settings::island_name(i).into(), Act::Toggle(What::Widget(i)))
                } else {
                    ui.p.clip(r);
                    ui.p.inner(r, |p| {
                        let mut child = Ui::new(p, st, ctx);
                        bar::draw(&mut child, i);
                        for mut spot in child.out.spots {
                            spot.r = spot.r.offset(r.x, r.y);
                            spot.widget = Some(part);
                            ui.out.spots.push(spot);
                        }
                    });
                    ui.p.unclip();
                    continue;
                }
            }
        };
        let spot = ui.spot(r, &label, 9.0, act);
        spot.alt = Act::Open(What::Menu(Menu::Bar));
        if matches!(part, Part::Clock | Part::Sound | Part::Battery | Part::Widget(_)) {
            spot.widget = Some(part);
        }
        if let Part::Widget(i) = part {
            spot.detail = bar::detail(st, i);
        }
        spot.tip = Some(label);
    }
}
