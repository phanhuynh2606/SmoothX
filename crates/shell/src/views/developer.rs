//! A project row opens its folder. Optional actions are explicit, independent targets.
use crate::state::{Act, State};
use crate::ui::{g, Kind, Ui};
use smooth_core::developer::Tone;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::developer::{Dashboard, Open, Status};

const HEADING: f32 = 30.0;
const PROJECT: f32 = 72.0;
const WIDGET: f32 = 100.0;

fn height(data: &Dashboard) -> f32 {
    let section = |n: usize, h| if n == 0 { 0.0 } else { HEADING + n as f32 * h };
    section(data.projects.len(), PROJECT) + section(data.widgets.len().div_ceil(2), WIDGET)
}

pub fn size(st: &State, max: f32) -> (f32, f32) {
    (466.0, (36.0 + 34.0 + height(&st.developer).max(115.0) + 46.0).min(max).min(606.0))
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let data = &ui.st.developer;
    let mut head = a.cut_top(34.0);
    ui.icon_button(head.cut_right(30.0).center(30.0, 30.0), g::REFRESH, tr("Refresh"), Act::RefreshDeveloper).tip = Some(tr("Refresh").into());
    let title = tr("Developer");
    ui.text(title, head.cut_left(ui.p.measure(title, 17.0, 600) + 12.0), 17.0, 600, ui.c.text);
    let foot = a.cut_bottom(36.0);
    a.cut_bottom(10.0);
    ui.button(foot, Some(g::FOLDER), tr("Configure widgets"), Kind::Normal, Act::Project(Open::Configure));
    let h = height(data);
    if h == 0.0 {
        let hint = if data.invalid {
            tr("Check your widget files")
        } else if ui.st.developer_busy {
            tr("Refreshing…")
        } else {
            tr("Add projects.toml or a JSON widget")
        };
        ui.empty(a, g::CODE, tr("Projects"), hint);
    } else {
        if data.invalid {
            ui.right(tr("Check your widget files"), head, 11.5, 400, ui.c.warn);
        }
        ui.out.body = Some((a, h));
    }
}

pub fn body(ui: &mut Ui, mut a: Rect) {
    let (data, c) = (&ui.st.developer, ui.c);
    if !data.projects.is_empty() {
        ui.text(tr("Projects"), a.cut_top(HEADING), 12.5, 600, c.dim);
        for p in &data.projects {
            project(ui, a.cut_top(PROJECT).inset(0.0, 4.0), p, data.editor);
        }
    }
    if !data.widgets.is_empty() {
        ui.text(tr("Custom widgets"), a.cut_top(HEADING), 12.5, 600, c.dim);
    }
    for pair in data.widgets.chunks(2) {
        for (w, r) in pair.iter().zip(a.cut_top(WIDGET).inset(0.0, 4.0).columns(pair.len(), 8.0)) {
            ui.card(r);
            let mut block = r.inset(14.0, 9.0);
            let color = match w.tone {
                Tone::Accent => c.accent,
                Tone::Good => c.good,
                Tone::Warn => c.warn,
                Tone::Bad => c.bad,
            };
            ui.text(&w.title, block.cut_top(18.0), 12.0, 600, c.dim);
            ui.text(&w.value, block.cut_top(27.0), 18.0, 600, color);
            ui.text(&w.detail, block.cut_top(18.0), 11.5, 400, c.dim);
            if let Some(v) = w.progress {
                let bar = block.cut_bottom(4.0);
                ui.p.fill(bar, 2.0, c.track);
                if v > 0 {
                    ui.p.fill(rect(bar.x, bar.y, (bar.w * v as f32 / 100.0).max(4.0), bar.h), 2.0, color);
                }
            }
        }
    }
}

fn project(ui: &mut Ui, r: Rect, status: &Status, editor: bool) {
    let (p, c) = (&status.project, ui.c);
    ui.card(r);
    let mut area = r.inset(12.0, 0.0);
    let code = (editor && status.available).then(|| area.cut_right(36.0).center(32.0, 32.0));
    let server = p.port.map(|port| (port.get(), area.cut_right(76.0).center(68.0, 30.0)));
    let folder = area;
    ui.p.icon(g::FOLDER, area.cut_left(24.0), 17.0, if status.available { c.accent } else { c.faint });
    area.cut_left(10.0);
    area = area.inset(0.0, 11.0);
    let detail = match &status.git {
        Some((branch, n)) => {
            let count = if *n == 0 { tr("Clean").to_string() } else { tr("{} changed").replace("{}", &n.to_string()) };
            format!("{branch}  ·  {count}")
        }
        None if !status.available => tr("Folder unavailable").into(),
        None if p.git => tr("Git unavailable").into(),
        None => p.path.clone(),
    };
    ui.text(&p.name, area.cut_top(22.0), 14.0, 600, c.text);
    ui.text(&detail, area, 12.0, 400, c.dim);
    if status.available {
        let spot = ui.spot(folder, &format!("{} · {}", tr("Open folder"), p.name), 12.0, Act::Project(Open::Folder(p.path.clone())));
        spot.tip = Some(p.path.clone());
        spot.detail = detail;
    }
    if let Some((port, chip)) = server {
        let (color, state) = if status.online { (c.good, tr("Online")) } else { (c.faint, tr("Offline")) };
        ui.p.fill(chip, 12.0, color.alpha(0.13));
        if status.online {
            ui.p.circle(chip.x + 12.0, chip.cy(), 3.5, color);
        } else {
            ui.p.fill(rect(chip.x + 8.0, chip.cy() - 1.0, 8.0, 2.0), 1.0, c.dim);
        }
        ui.center(&format!(":{port}"), rect(chip.x + 16.0, chip.y, chip.w - 19.0, chip.h), 12.0, 600, c.text);
        let url = format!("http://127.0.0.1:{port}");
        let tip = format!("{state} · {url}");
        let spot = ui.spot(chip, &format!("{} · {tip}", tr("Open in the browser")), 12.0, Act::Url(url));
        spot.tip = Some(tip);
    }
    if let Some(code) = code {
        let tip = format!("{} · {}", tr("Open in VS Code"), p.name);
        let spot = ui.icon_button(code, g::CODE, &tip, Act::Project(Open::Editor(p.path.clone())));
        spot.tip = Some(tip);
    }
}
