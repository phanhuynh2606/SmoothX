use super::*;
use smooth_core::color::{rgb, Color};
use smooth_core::config::WidgetTemplate;
use smooth_platform::media::Cmd;

fn fit(ui: &Ui, text: &str, r: Rect, size: f32, weight: u16, ink: Color) {
    let scale = (r.w / ui.p.measure(text, size, weight).max(1.)).min(1.);
    ui.text(text, r, (size * scale).max(10.), weight, ink);
}

fn dial(ui: &Ui, area: Rect) {
    let (x, y) = (area.cx(), area.cy());
    let r = area.w.min(area.h) * 0.49;
    let ink = rgb(0x17191f);
    ui.p.circle(x, y + 2., r, Color::BLACK.alpha(0.22));
    ui.p.circle(x, y, r, rgb(0xfcfbf7));
    let point = |turns: f32, length: f32| {
        let (s, c) = (turns * std::f32::consts::TAU).sin_cos();
        (x + s * r * length, y - c * r * length)
    };
    for tick in 0..60 {
        let t = tick as f32 / 60.;
        let hour = tick % 5 == 0;
        ui.p.line(point(t, if hour { 0.84 } else { 0.90 }), point(t, 0.96), if hour { 1.8 } else { 0.7 }, ink);
        if hour && (r >= 60. || tick % 15 == 0) {
            let (x, y) = point(t, 0.68);
            ui.center(&(if tick == 0 { 12 } else { tick / 5 }).to_string(), rect(x - r * 0.22, y - r * 0.2, r * 0.44, r * 0.4), r * 0.255, 600, ink);
        }
    }
    let time = minutes(ui.st.now) as f32;
    for (t, length, weight) in [(time / 720., 0.49, 0.075), (time / 60., 0.81, 0.047)] {
        let end = point(t, length);
        ui.p.line((x, y), end, r * weight, ink);
        ui.p.circle(end.0, end.1, r * weight * 0.5, ink);
    }
    ui.p.circle(x, y, r * 0.066, ink);
    ui.p.circle(x, y, r * 0.038, rgb(0xff9326));
}

pub(super) fn draw(ui: &mut Ui, preview: bool, k: Kind, editing: bool) {
    let (st, c, a) = (ui.st, ui.c, ui.p.area());
    let template = st.cfg.look.widget_template;
    let color = template == WidgetTemplate::Color;
    let glass = template == WidgetTemplate::Glass && st.look.transparency;
    let wide = a.w > 260.;
    let large = a.h > 200.;
    let day = Date::of(st.now);
    let tint = match k {
        Clock => rgb(0x7390ad),
        Calendar => rgb(0xff534c),
        Weather => rgb(0x47a6f0),
        Battery => rgb(0x32d36f),
        Memory => rgb(0x20c9ba),
        Cpu => rgb(0x5ba8ff),
        Network => rgb(0x5e87ff),
        Music => bar::music_color(st),
        Notes => rgb(0xffbd29),
    };
    let accent = if color { tint.mix(c.text, if c.dark { 0.1 } else { 0.35 }) } else { c.text };
    let (top, bottom) = if color && k == Weather {
        use smooth_core::feeds::Sky;
        match &st.weather {
            Some(w) if !w.day => (rgb(0x121d49), rgb(0x4e629f)),
            Some(w) if matches!(w.sky, Sky::Clear | Sky::Partly) => (rgb(0x1265bb), rgb(0x348cd1)),
            _ => (rgb(0x334866), rgb(0x637e9b)),
        }
    } else if color && k == Notes {
        let paper = if c.dark { rgb(0x292725) } else { rgb(0xfffdf5) };
        (paper, paper)
    } else if glass {
        (c.solid.mix(st.accent, 0.18).alpha(0.76), c.solid.alpha(0.64))
    } else if color {
        (
            c.solid.mix(
                tint,
                match k {
                    Music => 0.42,
                    Clock => 0.20,
                    Calendar => 0.,
                    _ => 0.11,
                },
            ),
            c.solid.mix(tint, 0.03),
        )
    } else {
        (c.solid, c.solid)
    };
    ui.p.fill_gradient(a, 23., &[(0., top), (1., bottom)], false);
    let mut body = a.inset(16., 13.);
    if editing {
        body.cut_bottom(30.);
        body.cut_top(17.);
    }
    match k {
        Clock => {
            let mut face = a.inset(7., 7.);
            if editing {
                face = body;
            }
            if wide && !large {
                let square = face.cut_left(face.h);
                face.cut_left(10.);
                fit(ui, &st.clock(minutes(st.now)), face.cut_top(face.h * 0.57), 37., 500, c.text);
                fit(ui, &format!("{}  {}/{}", i18n::weekday(day.weekday()), day.d, day.m), face.cut_top(24.), 14., 500, c.dim);
                face = square;
            }
            dial(ui, face);
        }
        Calendar => {
            let mut date = if wide && !large { body.cut_left(115.) } else { body };
            if large {
                let header = body.cut_top(52.);
                ui.text(&i18n::month_year(day), header, 23., 650, accent);
                ui.right(&day.d.to_string(), header, 32., 600, c.text);
                month(ui, body, accent, if color { Color::WHITE } else { c.solid });
            } else {
                ui.text(i18n::weekday(day.weekday()), date.cut_top(21.), 14., 650, accent);
                if let Some(l) = st.lunar(day) {
                    fit(ui, &l.label(), date.cut_bottom(18.), 12., 500, accent);
                }
                let footer = date.cut_bottom(21.);
                ui.text(&day.d.to_string(), date, date.h.min(72.), 350, c.text);
                ui.text(i18n::month(day.m), footer, 14., 500, c.dim);
                if wide && !editing {
                    month(ui, body, accent, if color { Color::WHITE } else { c.solid });
                }
            }
        }
        Weather => {
            let ink = if color { Color::WHITE } else { c.text };
            let Some(w) = &st.weather else {
                ui.p.icon(g::SUN, body.cut_top(42.), 28., ink);
                ui.center(title(k), body.cut_top(23.), 16., 600, ink);
                ui.center(tr("Not available"), body, 13., 450, ink);
                return;
            };
            let city = st.cfg.weather.town.as_ref().map_or(title(k), |t| &t.name);
            let mut now = if wide && !large {
                body.cut_left(133.)
            } else if large {
                body.cut_top(115.)
            } else {
                body
            };
            fit(ui, city, now.cut_top(21.), 16., 600, ink);
            let mut temp = now.cut_top((now.h - 24.).min(60.));
            if !editing {
                let symbol = temp.cut_right(if large { 78. } else { 46. });
                ui.center(bar::sky_glyph(w.sky, w.day), symbol, if large { 43. } else { 30. }, 500, ink);
            }
            let degrees = bar::degrees(st, w.temp);
            let size = temp.h.min(46.);
            fit(ui, &degrees, temp, size, 350, ink);
            if now.h >= 46. {
                if let Some((_, lo, hi, _)) = w.days.first() {
                    ui.text(&format!("↑ {}    ↓ {}", bar::degrees(st, *hi), bar::degrees(st, *lo)), now.cut_bottom(20.), 13., 550, ink);
                }
            }
            let sky = now.cut_bottom(26.);
            fit(ui, crate::views::widgets::sky_name(w.sky), sky, 12., 550, ink);
            if wide && !editing {
                let hours = if large { body.cut_top(66.) } else { body };
                for (mut q, (h, t, sky, _)) in hours.columns(if large { 6 } else { 4 }, 0.).into_iter().zip(&w.hours) {
                    ui.center(&format!("{h:02}"), q.cut_top(18.), 12., 500, ink);
                    ui.center(&bar::degrees(st, *t), q.cut_bottom(22.), 14., 600, ink);
                    ui.center(bar::sky_glyph(*sky, (6..18).contains(h)), q, 19., 500, ink);
                }
                if large {
                    for (d, lo, hi, sky) in w.days.iter().take(4) {
                        let mut row = body.cut_top(30.);
                        ui.text(i18n::weekday(d.weekday()), row.cut_left(112.), 13., 550, ink);
                        ui.center(bar::sky_glyph(*sky, true), row.cut_left(52.), 17., 500, ink);
                        ui.right(&format!("{}   –   {}", bar::degrees(st, *lo), bar::degrees(st, *hi)), row, 14., 600, ink);
                    }
                }
            }
        }
        Notes => {
            let label = body.cut_top(24.);
            if color && !editing {
                ui.p.fill_gradient(rect(0., 0., a.w, 40.), 20., &[(0., rgb(0xffdb57)), (1., tint)], false);
                ui.p.fill(rect(0., 21., a.w, 19.), 0., tint);
            }
            ui.text(title(k), label, 15., 650, if color && !editing { rgb(0x543505) } else { c.text });
            let foot = body.cut_bottom(26.);
            ui.text(&st.memos.len().to_string(), body, body.h.min(52.), 500, c.text);
            ui.p.line((foot.x, foot.y), (foot.right(), foot.y), 1., c.track);
            ui.text(if st.memos.is_empty() { tr("New note") } else { tr("Open") }, foot, 13., 550, accent);
            ui.p.icon(g::EDIT, rect(foot.right() - 20., foot.y, 20., foot.h), 14., accent);
        }
        Cpu => {
            ui.text("CPU", body.cut_top(19.), 14., 650, accent);
            ui.text(&bar::percent(st.stats.cpu), body.cut_top(if editing { 28. } else { 42. }), if preview || editing { 24. } else { 34. }, 500, c.text);
            let chart = body.inset(0., 3.);
            for i in 1..4 {
                let y = chart.y + chart.h * i as f32 / 4.;
                ui.p.line((chart.x, y), (chart.right(), y), 0.7, c.track);
            }
            ui.p.chart(chart, &st.cpu.iter().copied().collect::<Vec<_>>(), 2., accent, true);
        }
        Network => {
            ui.text(title(k), body.cut_top(22.), 15., 600, c.text);
            let rows = if wide && !large { body.columns(2, 10.) } else { vec![body.cut_top(body.h / 2.), body] };
            for (i, mut row) in rows.into_iter().enumerate() {
                let (arrow, speed) = if i == 0 { ("↓", st.stats.down) } else { ("↑", st.stats.up) };
                let col = if i == 0 && color { rgb(0x2ac692) } else { accent };
                let mut line = row.cut_top(34.);
                ui.text(arrow, line.cut_left(20.), 21., 600, col);
                ui.text(&bar::speed(speed), line, if preview || editing { 15. } else { 18. }, 550, c.text);
                if row.h > 18. {
                    let mut v: Vec<_> = st.traffic.iter().map(|&(d, u)| if i == 0 { d } else { u }).collect();
                    let max = v.iter().copied().fold(1., f32::max);
                    for value in &mut v {
                        *value /= max;
                    }
                    ui.p.chart(row.inset(0., 4.), &v, 2., col, true);
                }
            }
        }
        Memory | Battery => {
            let stats = &st.stats;
            let value = match k {
                Memory if stats.mem_total > 0 => Some(stats.mem_used as f32 / stats.mem_total as f32),
                Memory => None,
                _ => st.battery.map(|b| b.percent as f32 / 100.),
            };
            let mut label = body;
            let ring = if wide && !large { label.cut_left(body.h + 8.) } else { label.cut_top(body.h * 0.72) };
            ui.p.ring(ring.cx(), ring.cy(), ring.h * 0.39, ring.h * 0.075, value.unwrap_or(0.), accent, accent.alpha(0.18));
            ui.p.icon(if k == Memory { g::MEMORY } else { st.battery.as_ref().map_or(g::BATTERY[0], bar::battery_glyph) }, ring, ring.h * 0.28, accent);
            let value = value.map_or_else(|| tr("Not available").to_owned(), bar::percent);
            if wide && !large {
                label.cut_left(12.);
                ui.text(title(k), label.cut_top(26.), 15., 600, c.dim);
                fit(ui, &value, label.cut_top(50.), 30., 500, c.text);
                if k == Memory && !editing {
                    ui.text(&format!("{} / {}", bytes(stats.mem_used), bytes(stats.mem_total)), label, 14., 500, c.dim);
                }
            } else {
                let full = format!("{}  {}", title(k), value);
                let size = if preview || editing { 13. } else { 15. };
                let label_text = if ui.p.measure(&full, size, 600) <= label.w { &full } else { &value };
                ui.center(label_text, label, size, 600, c.text);
            }
        }
        Music => {
            let Some(t) = &st.track else {
                ui.p.icon(g::HEADPHONES, body.cut_top(body.h * 0.6), 38., accent);
                ui.center(tr("Nothing is playing"), body, 14., 500, c.text);
                return;
            };
            let art = if wide && !large { body.cut_left(body.h) } else { body.cut_top(if large { 203. } else { body.h * 0.4 }) };
            if let Some((_, cover, _)) = &st.cover {
                ui.p.image(cover, art.center(art.h, art.h), art.h * 0.15, 1.);
            } else {
                ui.p.icon(g::HEADPHONES, art, art.h * 0.56, accent);
            }
            if wide && !large {
                body.cut_left(14.);
            }
            if !preview && !editing {
                let keys = body.cut_bottom(32.);
                crate::views::home::transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
            }
            if wide || preview {
                let mut text = body.center(body.w, 48.);
                ui.center(&t.title, text.cut_top(26.), 16., 650, c.text);
                ui.center(&t.artist, text, 13., 500, c.dim);
            } else {
                ui.center(&t.title, body, 14., 600, c.text);
            }
        }
    }
    ui.p.stroke(a, 23., 1., Color::WHITE.alpha(if glass { 0.28 } else { 0.13 }));
}
