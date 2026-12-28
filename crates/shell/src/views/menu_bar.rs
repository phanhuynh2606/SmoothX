//! The top row is one sheet of glass. Widget views contribute their own hit targets.
use super::bar;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Island, VisualPreset, Zone};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{tr, weekday_short};
use smooth_core::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    App,
    Clock,
    Battery,
    Weather,
    Widget(Island),
}

struct Cell {
    part: Part,
    zone: Zone,
    width: f32,
    small: f32,
}

fn arrange(mut cells: Vec<Cell>, a: Rect, reserve: f32) -> Vec<(Part, Rect)> {
    let mut result = vec![];
    let mut space = [a.w * 0.5 - reserve * 0.5 - 12.0; 2];
    // Center widgets hug the shoulders. Keep the outer controls at the ends.
    cells.sort_by_key(|c| match c.part {
        Part::App | Part::Clock | Part::Widget(Island::Status) => 0,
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

pub(super) fn draw(ui: &mut Ui) {
    let (st, ctx, a, c) = (ui.st, ui.ctx, ui.p.area(), ui.c);
    let m = &st.cfg.menu;
    let preset = st.cfg.bar.visual_preset;
    let mut cells = vec![];
    if preset == VisualPreset::MacBookPro || (preset == VisualPreset::Custom && m.active_app) {
        cells.push(Cell { part: Part::App, zone: Zone::Left, width: 182.0, small: 36.0 });
    }
    cells.push(Cell { part: Part::Clock, zone: m.clock, width: 132.0, small: 78.0 });
    if st.battery.is_some() {
        cells.push(Cell { part: Part::Battery, zone: m.battery, width: 72.0, small: 32.0 });
    }
    if st.weather.is_some() {
        cells.push(Cell { part: Part::Weather, zone: m.zone(Island::Status), width: 72.0, small: 72.0 });
    }
    let mic = !st.in_use.microphone.is_empty();
    let camera = !st.in_use.camera.is_empty();
    for &i in &st.cfg.bar.order {
        if matches!(i, Island::Pill | Island::Apps | Island::ShowDesktop) {
            continue;
        }
        let width = if i == Island::Status {
            64.0 + 20.0 * (mic as u8 + camera as u8) as f32
        } else if i == Island::Notes {
            96.0
        } else {
            bar::size(st, ui.p.shared(), ctx, i).0
        };
        if width == 0.0 {
            continue;
        }
        let small = match i {
            Island::Notes => 40.0,
            Island::Cpu | Island::Memory | Island::Network | Island::Disk => 32.0,
            _ => width,
        };
        cells.push(Cell { part: Part::Widget(i), zone: m.zone(i), width, small });
    }
    for (part, r) in arrange(cells, a, m.reserve(ctx.w)) {
        let (label, act) = match part {
            Part::App => {
                let id = st.owner.get(&st.active);
                let name = id.map_or_else(|| smooth_core::APP.into(), |id| st.app_name(id));
                let icon = rect(r.x + 6.0, r.cy() - 10.0, 20.0, 20.0);
                if let Some(id) = id {
                    ui.picture(&IconRef::App(id.clone()), icon);
                } else {
                    super::welcome::mark(ui, icon);
                }
                if r.w > 54.0 {
                    ui.text(&name, rect(r.x + 34.0, 0.0, r.w - 38.0, r.h), 13.5, 600, c.text);
                }
                (name, Act::Open(What::Menu(Menu::Bar)))
            }
            Part::Clock => {
                let day = Date::of(st.now);
                let time = st.clock(minutes(st.now));
                let text = if r.w >= 126.0 { format!("{} {}   {}", weekday_short(day.weekday()), day.d, time) } else { time };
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
                (tr("Battery").into(), Act::Toggle(What::Quick(Quick::Main)))
            }
            Part::Widget(Island::Notes) => {
                ui.p.icon(g::EDIT, rect(r.x, 0.0, 36.0, r.h), 16.0, c.text);
                if r.w > 76.0 {
                    ui.text(tr("Notes"), rect(r.x + 36.0, 0.0, r.w - 36.0, r.h), 12.5, 600, c.text);
                }
                (tr("Notes").into(), Act::Toggle(What::Widget(Island::Notes)))
            }
            Part::Widget(Island::Status) => {
                ui.p.icon(bar::net_glyph(st), rect(r.x, 0.0, 32.0, r.h), 16.0, c.text);
                ui.p.icon(bar::volume_glyph(st), rect(r.x + 32.0, 0.0, 32.0, r.h), 16.0, c.text);
                let mut x = r.x + 64.0;
                for (on, glyph, col) in [(mic, g::MIC, c.warn), (camera, g::CAMERA, c.good)] {
                    if on {
                        ui.p.icon(glyph, rect(x, 0.0, 20.0, r.h), 13.0, col);
                        x += 20.0;
                    }
                }
                (tr("Quick settings").into(), Act::Toggle(What::Quick(Quick::Main)))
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
        spot.tip = Some(label);
    }
}
