//! Draws any view into a file, without touching the screen: `smoothx --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{Agents, Bar, Config, DockEdge, Island, VisualPreset};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Sky, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::profiles::{Preset, Profile};
use smooth_core::release::{Note, Release, Version};
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [en|pl|ru|…] [scale=1.5] [wall=picture.jpg] [accent=#rrggbb]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        gfx.shared.set_locale(smooth_core::i18n::tag());
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let sample = |wall| {
            let mut st = demo(!has("light"), wall, val("accent").and_then(Color::parse));
            if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                let tint = smooth_core::color::accent(&p.rgba());
                st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
            }
            if let Some(profile) = val("profile").and_then(|s| Profile::ALL.into_iter().find(|p| format!("{p:?}").eq_ignore_ascii_case(s))) {
                st.cfg.switch_profile(profile);
            }
            if let Some(preset) = val("preset").and_then(|s| Preset::ALL.into_iter().find(|p| p.name.eq_ignore_ascii_case(s))) {
                preset.apply(&mut st.cfg.look);
                st.pal = Palette::new(preset.theme == smooth_core::config::Theme::Dark, Color::parse(preset.accent).unwrap_or(st.accent), preset.tint);
            }
            st.preview = val("preview").and_then(|s| VisualPreset::ALL.iter().copied().find(|p| format!("{p:?}").eq_ignore_ascii_case(s)));
            if let Some(preset) = val("menu").and_then(|s| VisualPreset::ALL.iter().copied().find(|p| format!("{p:?}").eq_ignore_ascii_case(s))) {
                st.cfg.bar.visual_preset = preset;
                st.cfg.menu.margin = val("margin").and_then(|s| s.parse().ok());
                st.cfg.bar.order = vec![Island::Notes, Island::Cpu, Island::Memory, Island::Disk, Island::Network, Island::Status, Island::Pill, Island::Apps];
                st.cfg.ai.t3 = false;
                st.cfg.ai.codex = false;
                st.cfg.ai.claude = false;
                st.cfg.alerts.agents = Agents::Off;
                st.code = None;
                if !has("media") {
                    st.track = None;
                }
                if has("app-menu") {
                    st.app_menu = ["File", "Edit", "View", "Help"].into_iter().enumerate().map(|(i, name)| os::wins::MenuItem { pid: 1, index: i as i32, name: name.into() }).collect();
                }
                st.events.clear();
                st.own.clear();
                if has("timer") {
                    st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true });
                }
                if preset == VisualPreset::Custom {
                    use smooth_core::config::MenuLayout;
                    st.cfg.menu.layout = match val("layout") {
                        Some("corners") => MenuLayout::Corners,
                        Some("cluster") => MenuLayout::Cluster,
                        _ => MenuLayout::Full,
                    };
                    st.cfg.menu.zones.insert(Island::Notes, smooth_core::config::Zone::Center);
                    st.cfg.menu.zones.insert(Island::Network, smooth_core::config::Zone::Right);
                    st.cfg.menu.radius = Some(10);
                    st.cfg.menu.thickness = 46;
                }
                st.cfg.repair();
            }
            if let Some(edge) = val("dock").and_then(|v| DockEdge::ALL.iter().copied().find(|e| format!("{e:?}").eq_ignore_ascii_case(v))) {
                let b = &mut st.cfg.bar;
                b.dock_edge = edge;
                b.icon_size = val("size").and_then(|v| v.parse().ok()).unwrap_or(42.0);
                b.recycle_bin = true;
                b.show_recent = true;
                b.recent = vec![st.apps[7].id.clone()];
                st.tasks.truncate(7);
                st.tasks[5].windows = vec![52];
                st.attention.insert(61);
                if !b.order.contains(&Island::ShowDesktop) {
                    b.order.push(Island::ShowDesktop);
                }
                if has("mono") {
                    b.icons.insert(st.apps[0].id.clone(), Bar::MONO.into());
                }
                if let Some(path) = val("custom") {
                    b.icons.insert(st.apps[1].id.clone(), path.into());
                }
                if has("overflow") {
                    st.tasks.extend((0..40).map(|i| Task { id: format!("App {i}"), windows: vec![100 + i], pinned: false }));
                }
                st.cfg.repair();
            }
            if has("displays") {
                st.displays = [(1, "DISPLAY1".into()), (2, "DISPLAY2".into())].into();
                st.cfg.menu.per_monitor = true;
                st.cfg.bar.order.retain(|i| matches!(i, Island::Apps | Island::Pill | Island::Notes));
                st.cfg.bar.all_screens = true;
                st.cfg.menu.displays.entry("DISPLAY1".into()).or_default().thickness = Some(48);
            }
            if has("widgets") {
                use smooth_core::config::{WidgetIcon, WidgetStyle, Zone};
                st.cfg.menu.widgets.insert(Island::Notes, WidgetStyle { icon: WidgetIcon::Star, label: "Studio".into(), color: "#facc15".into(), compact: false });
                st.cfg.menu.widgets.insert(Island::Memory, WidgetStyle { compact: true, color: "#4ade80".into(), ..Default::default() });
                st.cfg.menu.widgets.insert(Island::Cpu, WidgetStyle { icon: WidgetIcon::Hidden, label: "CPU".into(), color: "#7aa2f7".into(), compact: false });
                if has("drag") {
                    st.drop_zone = Some((1, views::menu_bar::Part::Widget(Island::Notes), Zone::Center));
                }
            }
            st.cfg.bar.dual |= has("dual");
            st.cfg.bar.hide_idle_pill = val("greeting") == Some("off") || st.cfg.bar.menu_bar();
            if let Some(radius) = val("radius").and_then(|s| s.parse().ok()) {
                st.cfg.bar.radius = radius;
                st.cfg.repair();
            }
            st
        };
        let mut st = sample(val("wall"));
        let name = args.first().map_or("bar", |s| s.as_str());
        if has("solid") {
            st.cfg.look.glass = smooth_core::config::Glass::Solid;
        }
        if let Some(font) = val("font") {
            st.cfg.look.font = font.into();
            gfx.shared.set_family(font);
        }
        st.style_palette();
        if name == "settings-desktop" || has("cards") {
            use smooth_core::config::{DeskWidget::*, Placement, WidgetTemplate};
            st.cfg.look.widget_template = match val("template") {
                Some("glass") => WidgetTemplate::Glass,
                Some("minimal") => WidgetTemplate::Minimal,
                _ => WidgetTemplate::Color,
            };
            st.displays.insert(1, "DISPLAY1".into());
            let mut cards = std::collections::BTreeMap::new();
            for (kind, x, y, size) in [(Clock, 24, 96, 0), (Weather, 216, 96, 0), (Calendar, 408, 96, 2), (Cpu, 24, 272, 0), (Memory, 216, 272, 0), (Network, 792, 96, 1), (Music, 792, 272, 1)] {
                cards.insert(kind, Placement { x, y, size });
            }
            if has("all-cards") {
                cards.insert(Notes, Placement { x: 24, y: 448, size: 0 });
                cards.insert(Battery, Placement { x: 216, y: 448, size: 0 });
                cards.insert(Weather, Placement { x: 24, y: 96, size: 1 });
                cards.insert(Clock, Placement { x: 24, y: 272, size: 0 });
                cards.insert(Cpu, Placement { x: 408, y: 448, size: 1 });
                cards.insert(Network, Placement { x: 792, y: 448, size: 1 });
                cards.insert(Music, Placement { x: 792, y: 96, size: 2 });
            }
            st.cfg.desktop.insert("DISPLAY1".into(), cards);
        }
        if let Some(style) = val("genie") {
            use smooth_core::config::GenieStyle;
            st.cfg.genie.style = if style == "modern" { GenieStyle::Modern } else { GenieStyle::Classic };
        }
        if name == "settings-themeeditor" {
            use smooth_core::themes::{Command, Section, Session};
            let mut session = Session::new(&st.cfg);
            session.section = match val("section") {
                Some("glass") => Section::Glass,
                Some("colors") => Section::Colors,
                Some("saved") => Section::Saved,
                _ => Section::Menu,
            };
            if session.section == Section::Saved {
                for n in ["Hà Nội", "Đà Lạt"] {
                    session.command(&mut st.cfg, Command::Save, n);
                }
            }
            st.drafts.insert(Field::Font, TextBox::new(&st.cfg.look.font));
            st.editor = Some(session);
        }
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && *a != "dual" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = sample(None);
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let dimension = |key, default| val(key).and_then(|s| s.parse::<u32>().ok()).unwrap_or(default).clamp(320, 8192) as f32;
            let (w, h, px) = paint(&gfx, &st, &list, scale, dimension("width", 1920), dimension("height", 1080))?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" => return Some(vec![]),
        "home" => What::Home,
        "widget-notes" | "note-edit" | "note-delete" => {
            let now = os::util::now();
            st.memos = [
                ("Ghi chú mẫu 1\nCà phê ☕ 東京 1\nĐánh giá thiết kế, độ tương phản và cách xuống dòng tự động khi nội dung dài hơn chiều rộng của khung soạn thảo.", 180),
                ("Ghi chú mẫu 2\nCà phê ☕ 東京 2", 1200),
                ("Ghi chú mẫu 3\nCà phê ☕ 東京 3", 7800),
                ("Ghi chú mẫu 4\nCà phê ☕ 東京 4", 10800),
                ("Ghi chú mẫu 5\nCà phê ☕ 東京 5", 86400),
            ]
            .into_iter()
            .map(|(text, age)| smooth_core::store::Memo { text: text.into(), at: now - age })
            .collect();
            if name == "note-edit" {
                st.memo_view = MemoView::Write(Some(0));
                st.drafts.insert(Field::Memo, TextBox::new(&st.memos[0].text));
                st.field = Some(Field::Memo);
            } else if name == "note-delete" {
                st.memo_view = MemoView::Delete(0);
            }
            What::Widget(Island::Notes)
        }
        "widget-ai" => {
            st.cfg.alerts.agents = Agents::All;
            st.agents = Some(vec![agent("Review changes", Phase::Approval), agent("Build desktop", Phase::Working)]);
            What::Widget(Island::Ai)
        }
        "widget-developer" => {
            use os::developer::Status;
            use smooth_core::developer::{Project, Tone, Widget};
            let row = |name: &str, branch: &str, changed, port, online| Status {
                project: Project { name: name.into(), path: format!(r"C:\Projects\{name}"), port: std::num::NonZeroU16::new(port), git: true },
                available: true,
                git: Some((branch.into(), changed)),
                online,
            };
            st.developer.editor = true;
            st.developer.projects = vec![row("Storefront", "feat/checkout", 7, 5173, true), row("Orders API", "main", 0, 8080, false), row("SmoothX", "feature/widgets", 3, 0, false)];
            st.developer.widgets = vec![
                Widget::parse(include_str!("../../../docs/widgets/build.json")).unwrap(),
                Widget { version: 1, title: "API · p95".into(), value: "126 ms".into(), detail: "localhost · 60 s".into(), tone: Tone::Accent, progress: Some(42) },
            ];
            What::Widget(Island::Developer)
        }
        "month" => {
            st.month = true;
            st.tab = Tab::Todo;
            What::Home
        }
        "notes" => {
            st.tab = Tab::Notes;
            What::Home
        }
        "launchpad" => {
            st.selected = 0;
            let base = st.apps.clone();
            for i in 1..9 {
                for mut a in base.clone() {
                    a.name = format!("{} {i}", a.name);
                    a.id = format!("{}-{i}", a.id);
                    st.apps.push(a);
                }
            }
            st.field = Some(Field::Search);
            What::Start(Launcher::Launchpad)
        }
        "spotlight" | "spotlight-calc" | "spotlight-empty" => {
            st.selected = 0;
            let q = match name {
                "spotlight-calc" => "(215+35)*4",
                "spotlight-empty" => "xyz987654321",
                _ => "ghi chú",
            };
            st.apps[6].name = "Ghi chú · Tiếng Việt".into();
            st.drafts.insert(Field::Search, TextBox::new(q));
            st.field = Some(Field::Search);
            st.results = crate::search::query_hits(st, q, false);
            What::Start(Launcher::Spotlight)
        }
        "start" => What::Start(Launcher::Start),
        "search-files" => {
            st.selected = 0;
            st.field = Some(Field::Search);
            st.drafts.insert(Field::Search, TextBox::new("Studio"));
            st.results = ["Studio", "Studio.pdf", "Studio.docx", "Studio.xlsx", "Studio.zip", "Studio.ts", "Studio.txt"]
                .into_iter()
                .map(|name| crate::search::file_hit(&os::files::Hit { name: name.into(), path: format!(r"C:\Projects\{name}"), folder: name == "Studio" }))
                .collect();
            What::Start(Launcher::Spotlight)
        }
        "search" => {
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "no");
            What::Start(Launcher::Start)
        }
        "code" => What::Code,
        "settings-themeeditor" => What::Settings(Page::ThemeEditor),
        "about-current" | "about-new" | "about-missing" | "about-error" | "about-deferred" | "about-rollback" | "about-checking" | "about-download" => {
            st.update = match name {
                "about-current" => new_version(false),
                "about-new" | "about-deferred" | "about-download" => new_version(true),
                _ => Update::default(),
            };
            st.update.stage = match name {
                "about-missing" => Stage::Missing,
                "about-error" => Stage::Failed(tr("GitHub does not answer").into()),
                "about-deferred" => Stage::Deferred,
                "about-rollback" => Stage::RolledBack,
                "about-checking" => Stage::Looking,
                "about-download" => Stage::Fetching(0.46),
                _ => Stage::Rest,
            };
            What::Settings(Page::About)
        }
        "update" | "updating" | "updated" | "stuck" => {
            st.update = new_version(name != "updated");
            match name {
                "updating" => st.update.stage = Stage::Fetching(0.46),
                "stuck" => st.update.stage = Stage::Failed(tr("What arrived is not what was published").into()),
                _ => {}
            }
            What::Update
        }
        "clips" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" => {
            copy(st);
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            match name {
                "shot" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "about" => {
            st.update = new_version(true);
            What::Settings(Page::About)
        }
        "newer" => {
            st.update = new_version(true);
            What::Home
        }
        "switcher" => What::Switcher,
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "control" => {
            st.cfg.menu.control_center = true;
            What::Quick(Quick::Main)
        }
        "quick" => What::Quick(Quick::Main),
        "tray-quick" | "tray-pins" | "tray-bar" => {
            for (id, label) in [
                ("Microsoft.Windows.Explorer", "Explorer"),
                (r"C:\Windows\System32\notepad.exe", "Notepad"),
                (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
                ("MSEdge", "Microsoft Edge"),
                (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
                (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
            ] {
                let Some(p) = crate::icons::load(id, None) else { continue };
                let i = st.tray.len();
                st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
                let mut icon = os::tray::Icon::default();
                icon.tip = label.into();
                icon.pin_key = id.into();
                icon.image = Some(Arc::new(p));
                st.tray.push(icon);
                if matches!(i, 0 | 2 | 3) {
                    st.cfg.bar.toggle_tray_pin(id);
                }
            }
            match name {
                "tray-bar" => {
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-quick" => What::Quick(Quick::Main),
                _ => What::Quick(Quick::Tray),
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "mixer" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "sound" => What::Quick(Quick::Sound),
        "power" => What::Quick(Quick::Power),
        "weather" => What::Weather,
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-language" => What::Menu(Menu::Language),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "tip" => What::Tip("Visual Studio Code".into()),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        _ => match name.split_once('-') {
            Some(("settings", p)) => What::Settings(page(p)?),
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("pill", mode)) => {
                if !matches!(mode, "music" | "live") {
                    st.track = None;
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender }),
                    "agent" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Question)]),
                    "agents" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Working), agent("Release notes", Phase::Working)]),
                    "code" => {}
                    "volume" => st.volume_until = Some(soon),
                    "download" => st.update.stage = Stage::Fetching(0.46),
                    "live" | "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true }),
                    _ => {}
                }
                st.cfg.alerts.agents = Agents::All;
                if mode != "code" {
                    st.code = None;
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t }),
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                st.results = crate::search::results(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx, None).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.out;
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::radius(&st, &what, r.h), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

fn new_version(newer: bool) -> Update {
    let own = Version::own();
    let item = |t: &str| Note::Item(t.into());
    let notes = vec![
        Note::Head("New".into()),
        item("SmoothX updates itself: the pill tells when there is a new version, one click brings it."),
        item("Windows can be moved to another screen by dragging their preview."),
        Note::Head("Better".into()),
        item("Alt+Tab lays windows out wider than tall."),
        item("Notifications show the picture of whoever wrote."),
    ];
    let version = if newer { Version(own.0, own.1 + 1, 0) } else { own };
    let release = Release { version, notes, url: String::new(), api: String::new(), size: 1, sum: String::new(), page: String::new() };
    Update { release: Some(release), stage: Stage::Rest, looked: Some(Date::new(2026, 5, 14).at(16 * 60)) }
}

fn agent(title: &str, phase: Phase) -> Agent {
    Agent { id: title.into(), title: title.into(), project: "Notes".into(), run: String::new(), phase }
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32) {
    let l = &st.cfg.look;
    let shadow = Color::parse(&l.shadow).unwrap_or(Color::BLACK);
    for i in (1..=14).rev() {
        let g = i as f32 * l.spread as f32 / 21.;
        p.fill(rect(r.x - g, r.y - g + l.offset as f32, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, shadow.alpha(if st.pal.dark { 0.018 } else { 0.007 }));
    }
    if l.glass == smooth_core::config::Glass::Solid {
        p.fill(r, radius, st.pal.solid);
    } else {
        p.fill_gradient(r, radius, &[(0.0, st.pal.tint.0), (1.0, st.pal.tint.1)], false);
    }
    if l.glass != smooth_core::config::Glass::Solid && st.cfg.bar.menu_bar() && st.cfg.menu.highlight {
        p.fill_gradient(r, radius, &[(0.0, Color::WHITE.alpha(0.14)), (0.14, Color::WHITE.alpha(0.0))], false);
    }
    if st.cfg.bar.menu_bar() {
        p.stroke(r.inset(0.5, 0.5), radius, 1.0, Color::WHITE.alpha(l.rim as f32 * 0.004));
    } else {
        p.stroke(r, radius, 1.0, st.pal.rim);
    }
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect) -> Out {
    let mut out = Out::default();
    p.inner(r, |p| {
        let mut ui = Ui::new(p, st, ctx);
        views::draw(&mut ui, w);
        out = ui.out;
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        for s in &out.sprites {
            draw_sprite(p, &st.pal, &s.draw, s.r);
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        if let Some((r, t, s)) = &out.marquee {
            p.text(t, *r, *s);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            p.inner(rect(r.x, r.y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                views::body(&mut ui, w);
                let o = ui.out;
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
    });
    out
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], scale: f32, width: f32, height: f32) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { apps: 10, monitor: 1, w: width, h: height };
    let (w, h) = match list.first() {
        None if st.cfg.bar.dual_bar() => (ctx.w, ctx.h),
        None => (1920.0, 130.0),
        Some(What::Start(Launcher::Spotlight)) => (ctx.w, ctx.h),
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match &st.wallpaper {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                if let Some(cards) = st.cfg.desktop.get("DISPLAY1") {
                    for (&kind, &pos) in cards {
                        let r = crate::desktop::bounds(pos, ctx);
                        p.inner(r, |p| crate::desktop::draw(&mut Ui::new(p, st, ctx), kind, false, None));
                    }
                }
                let all = layout::islands(st, sh, &mut ctx, None);
                for (i, r) in all {
                    let r = r.offset(0.0, h - ctx.h);
                    let what = What::Island(i);
                    if !views::menu_bar::plain(st, &what) {
                        glass(p, st, r, views::radius(st, &what, r.h));
                    }
                    view(p, st, ctx, &what, r);
                }
            }
            Some(x) => {
                let r = if *x == What::Start(Launcher::Spotlight) { layout::middle(ctx, views::size(st, sh, ctx, x)) } else { rect(40.0, 40.0, w - 80.0, h - 80.0) };
                glass(p, st, r, views::radius(st, x, r.h));
                view(p, st, ctx, x, r);
            }
        }
    })?;
    Ok((pw, ph, px))
}

#[test]
fn lunar_month_keeps_the_event_field_and_day_targets_on_screen() {
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.month = true;
    st.cfg.general.week_starts_monday = true;
    st.day = Date::new(2026, 3, 1);
    st.own = (0..4).map(|i| OwnEvent { title: i.to_string(), start: st.day.at(i * 60) }).collect();
    for enabled in [true, false] {
        st.cfg.home.lunar = Some(enabled);
        for height in [720., 768., 1080.] {
            let ctx = Ctx { w: 1280., h: height, monitor: 1, apps: 0 };
            let (w, h) = views::home::size(&st, ctx);
            gfx.offscreen(w as u32, h as u32, 1., |p| {
                let mut ui = Ui::new(p, &st, ctx);
                views::home::draw(&mut ui);
                let spots = &ui.out.spots;
                let add = spots.iter().find(|s| matches!(s.act, Act::Field(Field::Agenda))).unwrap();
                assert!(add.r.h >= 32. && add.r.bottom() <= h);
                let days = spots.iter().filter(|s| matches!(s.act, Act::Day(_)) && matches!(s.role, Role::Radio(_))).collect::<Vec<_>>();
                assert_eq!(days.len(), 42);
                assert!(days.iter().all(|s| s.label.contains(tr("Lunar")) == enabled));
            })
            .unwrap();
        }
    }
}

#[test]
fn bar_settings_offer_separate_menu_and_dock_visibility() {
    use smooth_core::config::Hide;
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.cfg.bar = Bar { visual_preset: VisualPreset::Custom, hide: Hide::Never, dock_hide: Some(Hide::Covered), ..Default::default() };
    let ctx = Ctx { w: 1366., h: 768., monitor: 1, apps: 0 };
    gfx.offscreen(612, 500, 1., |p| {
        let mut ui = Ui::new(p, &st, ctx);
        views::body(&mut ui, &What::Settings(Page::Bar));
        let mut cfg = st.cfg.clone();
        for (row, label, expected) in [
            ("Dock", "Hide by itself", (Hide::Never, Some(Hide::Always))),
            ("Menu Bar", "When in the way", (Hide::Covered, Some(Hide::Always))),
            ("Dock", "Always visible", (Hide::Covered, Some(Hide::Never))),
        ] {
            let button = ui.out.spots.iter().find(|s| s.detail == tr(row) && s.label == tr(label)).unwrap();
            let Act::Set(set) = &button.act else { panic!("missing visibility action") };
            set(&mut cfg);
            assert_eq!((cfg.bar.hide, cfg.bar.dock_hide), expected);
        }
    })
    .unwrap();
}

#[test]
fn overflow_and_magnified_targets_fit_every_dock_edge() {
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.cfg.bar.visual_preset = VisualPreset::LiquidGlass;
    st.cfg.bar.recycle_bin = true;
    st.cfg.bar.magnify_scale = 2.0;
    st.tasks = (0..48).map(|i| Task { id: format!("App {i}"), windows: vec![i + 1], pinned: i < 3 }).collect();
    for &edge in DockEdge::ALL {
        st.cfg.bar.dock_edge = edge;
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            for icon in [16.0, 42.0, 80.0] {
                st.cfg.bar.icon_size = icon;
                let mut ctx = Ctx { apps: 0, monitor: 1, w: 1366.0 / dpi, h: 768.0 / dpi };
                let row = layout::islands(&st, &gfx.shared, &mut ctx, None);
                let find = |i| row.iter().find(|r| r.0 == i).unwrap().1;
                let dock = find(Island::Apps);
                let desk = find(Island::ShowDesktop);
                assert!(dock.x >= 0.0 && dock.right() <= ctx.w && dock.bottom() <= ctx.h && dock.y >= find(Island::Status).bottom());
                assert!(dock.bottom() <= desk.y || dock.right() <= desk.x, "{dock:?} {desk:?}");
                let mut out = Out::default();
                gfx.offscreen(1366, 768, dpi, |p| out = view(p, &st, ctx, &What::Island(Island::Apps), dock)).unwrap();
                assert!(ctx.apps < st.tasks.len());
                assert_eq!(out.spots.len(), ctx.apps + 3);
                assert!(matches!(out.spots.last().unwrap().act, Act::RecycleBin));
                let more = out.spots.iter().find(|s| matches!(s.act, Act::Toggle(What::Widget(Island::Apps)))).unwrap();
                let panel = layout::above(&st, ctx, more.r.offset(dock.x, dock.y), (444.0, 600.0), 10.0);
                assert!(panel.x >= 0.0 && panel.right() <= ctx.w && panel.bottom() <= ctx.h);
                let scale = views::bar::Dock::new(&st.cfg.bar, ctx).scale;
                for pic in out.sprites.iter().filter(|s| s.magnify) {
                    let spot = out.spots.iter().find(|s| s.pic.as_ref() == Some(&pic.key)).unwrap();
                    assert!(spot.r.contains(pic.r.cx(), pic.r.cy()));
                    assert!((if st.cfg.bar.vertical() { spot.r.h } else { spot.r.w }) >= scale * icon);
                }
                let w = What::Widget(Island::Apps);
                let mut grid = Out::default();
                gfx.offscreen(500, 500, 1.0, |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    views::body(&mut ui, &w);
                    grid = ui.out;
                })
                .unwrap();
                assert_eq!(grid.spots.len() + ctx.apps, st.tasks.len());
                assert!(matches!(&grid.spots.last().unwrap().act,Act::App(id) if id=="App 47"));
            }
        }
    }
}

#[test]
fn mac_dock_uses_one_explorer_slot_with_a_folder_menu() {
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.cfg.bar.visual_preset = VisualPreset::MacBookPro;
    st.wins[0].exe = r"C:\Windows\explorer.exe".into();
    let id = st.explorer_id().unwrap();
    assert!(!st.tasks_on(1).iter().any(|t| t.id == id));
    let mut ctx = Ctx { w: 1366., h: 768., monitor: 1, apps: 0 };
    let dock = layout::islands(&st, &gfx.shared, &mut ctx, None).into_iter().find(|r| r.0 == Island::Apps).unwrap().1;
    let mut out = Out::default();
    gfx.offscreen(1366, 768, 1., |p| out = view(p, &st, ctx, &What::Island(Island::Apps), dock)).unwrap();
    assert_eq!(out.sprites.iter().filter(|s| s.key == id).count(), 1);
    assert!(matches!(out.spots[0].alt, Act::Open(What::Menu(Menu::Explorer))));
    assert!(matches!(&out.spots[0].act, Act::App(app) if app == id));
    st.wins.clear();
    gfx.offscreen(1366, 768, 1., |p| out = view(p, &st, ctx, &What::Island(Island::Apps), dock)).unwrap();
    assert!(matches!(&out.spots[0].act, Act::Url(path) if path == "explorer.exe"));
}

#[test]
fn mac_widgets_keep_transport_buttons_inside_cards_and_out_of_edit_mode() {
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.cfg.bar.visual_preset = VisualPreset::MacBookPro;
    let ctx = Ctx { w: 1366., h: 768., monitor: 1, apps: 0 };
    use smooth_core::config::{DeskWidget, Placement};
    for size in 0..=2 {
        let area = crate::desktop::bounds(Placement { x: 24, y: 96, size }, ctx);
        for editing in [None, Some(size)] {
            for &kind in DeskWidget::ALL {
                gfx.offscreen(area.w as u32, area.h as u32, 1., |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    crate::desktop::draw(&mut ui, kind, false, editing);
                    let buttons = &ui.out.spots;
                    assert_eq!(buttons.len(), if kind == DeskWidget::Music && editing.is_none() { 3 } else { 0 });
                    for s in buttons {
                        assert!(matches!(s.act, Act::Media(_)));
                        assert!(s.r.x >= 0. && s.r.right() <= area.w && s.r.y >= 0. && s.r.bottom() <= area.h);
                    }
                })
                .unwrap();
            }
        }
    }
}

#[test]
fn menu_controls_fit_their_painted_row_and_follow_the_live_source() {
    let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
    let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
    let gfx = Gfx::new().unwrap();
    let mut st = demo(true, None, None);
    st.cfg.bar.visual_preset = VisualPreset::MacBookPro;
    st.cfg.bar.hide_idle_pill = true;
    st.cfg.menu.margin = Some(120);
    st.cfg.bar.order = vec![Island::Notes, Island::Cpu, Island::Memory, Island::Network, Island::Disk, Island::Status, Island::Pill, Island::Apps];
    let paint_row = |st: &State, w: f32, i: Island| {
        let mut ctx = Ctx { w, h: 768., monitor: 1, apps: 0 };
        let r = layout::islands(st, &gfx.shared, &mut ctx, None).into_iter().find(|p| p.0 == i).unwrap().1;
        let mut out = Out::default();
        gfx.offscreen(w as u32, 100, 1.0, |p| out = view(p, st, ctx, &What::Island(i), r)).unwrap();
        for s in &out.spots {
            assert!(s.r.x >= 0. && s.r.right() <= r.w && s.r.y >= 0. && s.r.bottom() <= r.h, "{} {:?} {:?}", s.label, s.r, r);
        }
        out.spots
    };
    for w in [1051., 1171., 1366., 1920., 3284.] {
        for mode in [smooth_core::config::Notch::Off, smooth_core::config::Notch::Always] {
            st.cfg.menu.notch = mode;
            let spots = paint_row(&st, w, Island::Status);
            assert!(spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Home))));
            for target in [Quick::Main, Quick::Wifi, Quick::Sound] {
                assert_eq!(spots.iter().filter(|s| matches!(s.act, Act::Toggle(What::Quick(q)) if q == target)).count(), 1);
            }
            assert!(spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Widget(Island::Notes)))));
            assert!(spots.iter().any(|s| matches!(s.act, Act::Open(What::Menu(Menu::Bar)))));
            let center = (w - 240.) / 2.;
            for (n, s) in spots.iter().enumerate() {
                assert!((s.r.cx() - center).abs() >= st.cfg.menu.reserve(w) * 0.5 + s.r.w * 0.5);
                assert!(spots[..n].iter().all(|p| p.r.right() <= s.r.x || s.r.right() <= p.r.x));
            }
        }
    }
    let spots = paint_row(&st, 1366., Island::Status);
    let clock = spots.iter().find(|s| matches!(s.act, Act::Toggle(What::Home))).unwrap();
    assert!(clock.r.x > 683.);
    assert!(spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Start(Launcher::Spotlight)))));
    st.active = 0;
    let fallback = paint_row(&st, 1051., Island::Status);
    assert!(fallback.iter().any(|s| s.label == smooth_core::APP && matches!(s.act, Act::Open(What::Menu(Menu::Bar)))));
    st.owner.insert(0, "mock".into());
    st.names.insert("mock".into(), "Very long application name ".repeat(24));
    let long = paint_row(&st, 1051., Island::Status);
    assert_eq!(fallback.iter().map(|s| s.r).collect::<Vec<_>>(), long.iter().map(|s| s.r).collect::<Vec<_>>());
    st.cfg.menu.notch = smooth_core::config::Notch::Off;
    st.cfg.menu.clock = smooth_core::config::Zone::Center;
    let centered = paint_row(&st, 1051., Island::Status);
    let clock = centered.iter().find(|s| matches!(s.act, Act::Toggle(What::Home))).unwrap();
    assert_eq!(clock.r.cx(), (1051. - 240.) * 0.5);
    st.cfg.menu.notch = smooth_core::config::Notch::ActiveOnly;
    let until = Instant::now() + Duration::from_secs(120);
    st.timer = Some(Timer { total: 120, ends: until, paused: None, focus: false });
    st.cfg.menu.notifications = false;
    assert_eq!(st.pill(), Pill::Timer);
    let buttons = paint_row(&st, 1051., Island::Pill);
    assert!(buttons.iter().any(|s| matches!(s.act, Act::TimerPause)));
    assert!(buttons.iter().any(|s| matches!(s.act, Act::CycleActivity)));
    st.cycle_activity();
    assert_eq!(st.pill(), Pill::Media);
    assert!(paint_row(&st, 1051., Island::Pill).iter().any(|s| matches!(s.act, Act::Media(_))));
    st.code = None;
    st.cfg.menu.notifications = true;
    st.toast = Some(Toast { note: st.notes[0].clone(), until, to: To::Sender });
    assert_eq!(st.pill(), Pill::Toast);
    st.volume_until = Some(until);
    assert_eq!(st.pill(), Pill::Volume);
    st.cfg.menu.volume = false;
    assert_eq!(st.pill(), Pill::Toast);
    st.toast.as_mut().unwrap().until = Instant::now();
    assert_eq!(st.pill(), Pill::Media);
    st.cfg.menu.music = false;
    assert_eq!(st.pill(), Pill::Timer);
    st.cfg.menu.timer = false;
    assert!(matches!(st.pill(), Pill::Next(..)));
    st.cfg.menu.calendar = false;
    st.update.stage = Stage::Fetching(0.5);
    assert_eq!(st.pill(), Pill::Download);
    st.cfg.menu.downloads = false;
    assert_eq!(st.pill(), Pill::Idle);
    assert!(views::bar::greeting(&st).is_none());
}

/// A made-up day, so that every view has something to show.
fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.general.name = "Ada".into();
    cfg.bar.order = vec![Island::Wallpaper, Island::Github, Island::Cpu, Island::Memory, Island::Status, Island::Pill, Island::Apps, Island::Ai, Island::Disk, Island::ShowDesktop];
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
    }
    if let Some(mut p) = picture {
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
            }
            None => {
                st.accent = smooth_core::color::accent(&p.rgba()).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.wallpaper = Some(Bitmap::new(p.w, p.h, p.bgra));
    }
    st.pal = Palette::new(dark, st.accent, st.cfg.look.tint);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.active = 21;
    st.attention.insert(61);
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            let d = ((x as f32 - 60.0).hypot(y as f32 - 38.0) / 26.0).min(1.0);
            cover.extend_from_slice(&[(150.0 - 70.0 * d) as u8, (120.0 + 60.0 * (1.0 - d)) as u8, (240.0 - 60.0 * d - y as f32 * 0.6) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    st.track = Some(os::media::Track {
        app: "MSEdge".into(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: true,
        sources: 2,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: &str, connected, battery| os::net::Bluetooth { name: n.into(), connected, battery };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        blocked: false,
        failed: Some("Harbour Guest".into()),
        devices: vec![bt("Headphones", true, Some(80)), bt("Keyboard", false, None)],
    };
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7 }];
    st.mode = Some(os::power::Mode::Balanced);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    st.stats = os::stats::Stats { cpu: 0.41, mem_used: 27 * GB, mem_total: 32 * GB, disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)], down: 1.4e6, up: 9.2e4 };
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20 })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        link: None,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    st.todos = [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| Todo { text: t.0.into(), done: t.1, day }).collect();
    let ev = |t: &str, place: &str, d: i64, m: i64, len: i64| Event { title: t.into(), place: place.into(), start: day.add(d).at(m), end: day.add(d).at(m + len), all_day: false };
    st.events = vec![ev("Design review", "Small room", 0, 990, 45), ev("Dinner with Ola", "", 0, 1140, 90), ev("Dentist", "", 2, 600, 30), ev("Release day", "", 4, 540, 60)];
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24).map(|i| (((16 + i) % 24) as u8, 17.0 - i as f32 * 0.4, if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, i as f32 * 7.0 % 60.0)).collect(),
        days: (0..7).map(|i| (day.add(i), 6.0 + i as f32, 15.0 + (i % 3) as f32 * 2.0, [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3])).collect(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, ..Default::default() };
    st.accounts = vec![
        plan("claude", "Claude Code", "Claude", vec![win("", 58.0, 7200, 18000), win("", 34.0, 4 * 86400, 7 * 86400)], 0),
        plan("codex", "Codex", "Codex", vec![win("", 81.0, 9000, 18000), win("", 61.0, 2 * 86400, 7 * 86400)], 4000),
    ];
    st.accounts[0].tokens = Some(12846);
    st.accounts[0].cost_usd = Some(0.43);
    st.accounts[1].tokens = Some(78204);
    st.found = crate::jobs::Found { t3: Some(2), claude: true, ..Default::default() };
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("notepad.exe".into(), r"C:\Windows\notepad.exe".into()), ("win.ini".into(), r"C:\Windows\win.ini".into())];
    st.wallpapers = os::wallpaper::choices(12);
    st.towns = vec![];
    st
}
