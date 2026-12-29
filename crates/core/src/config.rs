//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Launcher { Start, Spotlight, Launchpad });
choice!(
    #[derive(Hash)]
    Tile { Wifi, Bluetooth, Sound, Brightness, Power, Focus, Media }
);
choice!(Edge { Bottom, Top });
choice!(DockEdge { Bottom, Left, Right });
choice!(Indicator { Auto, Dot, Pill, Hidden });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(VisualPreset { SmoothX, MacBookPro, LiquidGlass, Classic, Minimal, Custom });
choice!(MenuLayout { Full, Corners, Cluster });
choice!(WidgetTemplate { Color, Glass, Minimal });
choice!(GenieStyle { Off, Classic, Modern });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Genie {
    pub style: GenieStyle,
    pub duration_ms: u16,
    pub tiles: u8,
    pub restore: bool,
    pub excluded: Vec<String>,
}

impl Default for Genie {
    fn default() -> Self {
        Self { style: GenieStyle::Off, duration_ms: 300, tiles: 35, restore: true, excluded: Vec::new() }
    }
}
choice!(
    #[derive(PartialOrd, Ord)]
    DeskWidget { Clock, Calendar, Weather, Notes, Cpu, Memory, Network, Battery, Music }
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub size: u8,
}

choice!(Zone { Right, Left, Center });
choice!(WidgetIcon { Auto, Star, Hidden });

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetStyle {
    pub icon: WidgetIcon,
    pub label: String,
    pub color: String,
    pub compact: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub clock: Option<Zone>,
    pub battery: Option<Zone>,
    pub sound: Option<Zone>,
    pub thickness: Option<u8>,
    pub zones: BTreeMap<Island, Zone>,
}
choice!(Notch { Always, ActiveOnly, Off });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(UpdateMode { NotifyOnly, Off, Automatic });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    Developer,
    Notes,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::Developer,
        Island::Notes,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub genie: Genie,
    pub profiles: crate::profiles::Profiles,
    pub desktop: BTreeMap<String, BTreeMap<DeskWidget, Placement>>,
    pub general: General,
    pub look: Look,
    pub themes: crate::themes::Library,
    pub bar: Bar,
    pub menu: MenuBar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub desktop_click_through: bool,
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub explorer_icons: bool,
    pub known_icons: bool,
    pub explorer_glass: bool,
    pub explorer_compact: bool,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    #[serde(deserialize_with = "update_mode")]
    pub updates: UpdateMode,
}

/// The old switch only allowed checks. It never gave permission to install.
fn update_mode<'de, D: serde::Deserializer<'de>>(d: D) -> Result<UpdateMode, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Setting {
        Mode(UpdateMode),
        Legacy(bool),
    }
    Ok(match Setting::deserialize(d)? {
        Setting::Mode(mode) => mode,
        Setting::Legacy(true) => UpdateMode::NotifyOnly,
        Setting::Legacy(false) => UpdateMode::Off,
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub widget_template: WidgetTemplate,
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub text: String,
    pub bar_scale: u8,
    pub panel_scale: u8,
    pub bar_weight: u16,
    pub panel_weight: u16,
    pub opacity: u8,
    pub rim: u8,
    pub shadow: String,
    pub spread: u8,
    pub offset: i8,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// Keep the single-bar edge when switching to widgets above and the dock below.
    pub dual: bool,
    pub visual_preset: VisualPreset,
    pub hide_idle_pill: bool,
    /// Corner radius of resting islands, in device-independent pixels.
    pub radius: f32,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub mac_icon_size: Option<f32>,
    pub dock_edge: DockEdge,
    /// Unset inherits the original bar policy.
    pub dock_hide: Option<Hide>,
    pub dock_reserve_space: Option<bool>,
    pub reveal_delay_ms: u16,
    pub magnify_scale: f32,
    // Kept for round trips with older SmoothX versions.
    pub magnify_range: u8,
    pub show_recent: bool,
    pub recent: Vec<String>,
    pub indicator: Indicator,
    pub active_color: String,
    pub attention: bool,
    pub recycle_bin: bool,
    pub magnify: bool,
    /// None follows the motion style as in 0.6.0.
    pub launch_bounce: Option<bool>,
    pub bounce_height: u8,
    pub bounce_speed: f32,
    pub max_hops: u8,
    pub animate_panels: bool,
    pub animate_content: bool,
    pub animate_notch: bool,
    pub press_feedback: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const RADIUS_MAX: f32 = 24.0;
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 80.0;
    pub const MAX_DELAY: u16 = 1500;
    pub const MONO: &'static str = "monochrome";

    pub fn vertical(&self) -> bool {
        self.dock_edge != DockEdge::Bottom
    }
    pub fn dock(&self, edge: Edge) -> bool {
        self.dual_bar() && edge == Edge::Bottom
    }
    pub fn hiding(&self, edge: Edge) -> Hide {
        if self.dock(edge) {
            self.dock_hide.unwrap_or(if self.visual_preset == VisualPreset::Minimal { Hide::Covered } else { self.hide })
        } else {
            self.hide
        }
    }
    pub fn reserves(&self, edge: Edge) -> bool {
        self.hiding(edge) == Hide::Never && if self.dock(edge) { self.dock_reserve_space.unwrap_or(self.reserve_space) } else { self.reserve_space }
    }
    pub fn remember_closed(&mut self, before: &[crate::tasks::Task], now: &[crate::tasks::Task]) -> bool {
        if !self.show_recent {
            return false;
        }
        let old = self.recent.clone();
        for t in before.iter().rev().filter(|t| !t.windows.is_empty() && !t.pinned) {
            if !now.iter().any(|a| a.id == t.id) && !self.hidden_apps.contains(&t.id) {
                self.recent.insert(0, t.id.clone());
            }
        }
        self.recent.retain(|id| !now.iter().any(|a| &a.id == id) && !self.hidden_apps.contains(id));
        self.trim_recent();
        old != self.recent
    }
    fn trim_recent(&mut self) {
        if !self.show_recent {
            self.recent.clear();
        }
        let mut seen = std::collections::HashSet::new();
        self.recent.retain(|id| !id.trim().is_empty() && seen.insert(id.clone()));
        self.recent.truncate(5);
    }

    // Presets overlay the profile's layout so returning to SmoothX restores it.
    pub fn dual_bar(&self) -> bool {
        self.dual || self.menu_bar() || self.vertical()
    }

    pub fn menu_bar(&self) -> bool {
        self.visual_preset != VisualPreset::SmoothX
    }

    pub fn mac(&self) -> bool {
        self.visual_preset == VisualPreset::MacBookPro
    }

    pub fn configured_icon_size(&self) -> f32 {
        if self.mac() {
            self.mac_icon_size.unwrap_or(if self.icon_size == 26. { 40. } else { self.icon_size })
        } else {
            self.icon_size
        }
    }

    pub fn dock_icon(&self) -> f32 {
        if self.visual_preset == VisualPreset::Minimal {
            self.icon_size.min(22.)
        } else {
            self.configured_icon_size()
        }
    }
    pub fn corner_radius(&self) -> f32 {
        match self.visual_preset {
            VisualPreset::MacBookPro => 14.,
            VisualPreset::Minimal => 8.0,
            VisualPreset::Classic => 14.,
            VisualPreset::LiquidGlass => 21.0,
            _ => self.radius,
        }
    }

    pub fn edges(&self) -> &[Edge] {
        if self.dual_bar() {
            Edge::ALL
        } else {
            std::slice::from_ref(&self.edge)
        }
    }

    pub fn edge_for(&self, island: Island) -> Edge {
        match island {
            _ if !self.dual_bar() => self.edge,
            Island::Apps | Island::ShowDesktop => Edge::Bottom,
            _ => Edge::Top,
        }
    }

    pub fn island_radius(&self, height: f32) -> f32 {
        self.corner_radius().min(height / 2.0)
    }

    /// Reorder one row, keeping the other row's slots for a return to a single bar.
    pub fn order_before(&self, island: Island, next: Option<Island>) -> Vec<Island> {
        let same = |i| self.edge_for(i) == self.edge_for(island);
        let mut row = self.order.clone();
        row.retain(|i| *i != island && same(*i));
        let at = next.and_then(|k| row.iter().position(|i| *i == k)).unwrap_or(row.len());
        row.insert(at, island);
        if !self.dual_bar() {
            return row;
        }
        let mut order = self.order.clone();
        for (dst, src) in order.iter_mut().filter(|i| same(**i)).zip(row) {
            *dst = src;
        }
        order
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub lunar: Option<bool>,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub order: Vec<String>,
    pub button: Launcher,
    pub win: Launcher,
    pub shortcut: Launcher,
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl General {
    pub fn system_shortcuts(&self) -> bool {
        self.win_key || self.alt_tab || self.media_keys || self.clips_key
    }
    pub fn restore_shortcuts(&mut self) {
        self.win_key = false;
        self.alt_tab = false;
        self.media_keys = false;
        self.clips_key = false;
    }
}
impl Default for General {
    fn default() -> Self {
        Self {
            desktop_click_through: false,
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            explorer_icons: false,
            known_icons: false,
            explorer_glass: false,
            explorer_compact: false,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: UpdateMode::default(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuBar {
    pub click_through_gaps: bool,
    pub layout: MenuLayout,
    pub sound: Option<Zone>,
    pub control_center: bool,
    pub tiles: Vec<Tile>,
    pub thickness: u8,
    pub margin: Option<u8>,
    pub radius: Option<u8>,
    pub notch: Notch,
    pub width: u16,
    pub height: u8,
    pub curve: u8,
    pub active_app: bool,
    pub clock: Zone,
    pub mac_clock: Option<Zone>,
    pub battery: Zone,
    pub zones: BTreeMap<Island, Zone>,
    pub widgets: BTreeMap<Island, WidgetStyle>,
    pub per_monitor: bool,
    pub displays: BTreeMap<String, Display>,
    pub music: bool,
    pub timer: bool,
    pub volume: bool,
    pub calendar: bool,
    pub notifications: bool,
    pub downloads: bool,
    pub blur: u8,
    pub highlight: bool,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            control_center: false,
            click_through_gaps: false,
            layout: MenuLayout::Full,
            sound: None,
            tiles: Tile::ALL.to_vec(),
            thickness: 40,
            margin: None,
            radius: None,
            notch: Notch::Always,
            width: 194,
            height: 58,
            curve: 14,
            active_app: true,
            clock: Zone::Left,
            mac_clock: None,
            battery: Zone::Right,
            zones: BTreeMap::new(),
            widgets: BTreeMap::new(),
            per_monitor: false,
            displays: BTreeMap::new(),
            music: true,
            timer: true,
            volume: true,
            calendar: true,
            notifications: true,
            downloads: true,
            blur: 6,
            highlight: true,
        }
    }
}

impl MenuBar {
    pub const MIN_THICKNESS: u8 = 26;
    pub const MAX_THICKNESS: u8 = 52;
    pub fn thickness_at(v: f32) -> u8 {
        Self::MIN_THICKNESS + ((Self::MAX_THICKNESS - Self::MIN_THICKNESS) as f32 * v.clamp(0., 1.)).round() as u8
    }
    pub fn corners(&self, preset: VisualPreset) -> bool {
        preset == VisualPreset::Custom && self.layout == MenuLayout::Corners
    }
    pub fn set_zone(&mut self, name: Option<&str>, i: Island, z: Zone) {
        if let Some(name) = name.filter(|_| self.per_monitor) {
            self.displays.entry(name.to_owned()).or_default().zones.insert(i, z);
        } else {
            self.zones.insert(i, z);
        }
    }
    pub fn zone(&self, i: Island) -> Zone {
        self.zones.get(&i).copied().unwrap_or(if matches!(i, Island::Status | Island::Tray | Island::Cpu | Island::Memory | Island::Disk | Island::Network) { Zone::Right } else { Zone::Left })
    }
    pub fn notch_for(&self, preset: VisualPreset) -> Notch {
        match preset {
            VisualPreset::Classic => Notch::Off,
            VisualPreset::Minimal if self.notch != Notch::Off => Notch::ActiveOnly,
            _ => self.notch,
        }
    }
    pub fn reserve(&self, screen: f32) -> f32 {
        if self.notch == Notch::Off {
            0.0
        } else {
            (self.width as f32).max(306.0).min((screen - 320.0).max(0.0))
        }
    }
    pub fn max_margin(&self, screen: f32) -> f32 {
        ((screen - self.reserve(screen) - 400.0) * 0.5).floor().clamp(0.0, 120.0)
    }
    pub fn margin(&self, preset: VisualPreset, screen: f32) -> f32 {
        if matches!(preset, VisualPreset::Classic | VisualPreset::Minimal) {
            return 0.;
        }
        (self.margin.unwrap_or(if preset == VisualPreset::MacBookPro { 0 } else { 18 }) as f32).min(self.max_margin(screen))
    }
    pub fn radius(&self, preset: VisualPreset) -> f32 {
        if matches!(preset, VisualPreset::Classic | VisualPreset::Minimal) {
            return 0.;
        }
        self.radius.unwrap_or(if preset == VisualPreset::MacBookPro { 0 } else { 21 }) as f32
    }
    pub fn top(&self, preset: VisualPreset) -> f32 {
        if matches!(preset, VisualPreset::MacBookPro | VisualPreset::Classic | VisualPreset::Minimal) {
            0.0
        } else {
            10.0
        }
    }
    pub fn notch_height(&self) -> f32 {
        self.notch_height_for(self.thickness)
    }
    pub fn notch_height_for(&self, thickness: u8) -> f32 {
        (self.height as f32).max(thickness as f32 + 12.0)
    }
}

impl Default for Look {
    fn default() -> Self {
        Self {
            widget_template: WidgetTemplate::Color,
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            text: String::new(),
            bar_scale: 100,
            panel_scale: 100,
            bar_weight: 0,
            panel_weight: 0,
            opacity: 100,
            rim: 100,
            shadow: String::new(),
            spread: 34,
            offset: 6,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
#[test]
fn mac_dock_size_is_independent_and_bounded() {
    let mut cfg = Config::default();
    let original = cfg.bar.dock_icon();
    cfg.bar.visual_preset = VisualPreset::MacBookPro;
    assert_eq!(cfg.bar.dock_icon(), 40.);
    cfg.bar.mac_icon_size = Some(101.);
    cfg.repair();
    assert_eq!(cfg.bar.dock_icon(), Bar::ICON_SIZE_MAX);
    cfg.bar.visual_preset = VisualPreset::SmoothX;
    assert_eq!(cfg.bar.dock_icon(), original);
}

impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            dual: false,
            visual_preset: VisualPreset::default(),
            hide_idle_pill: false,
            radius: Self::RADIUS_MAX,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            mac_icon_size: None,
            dock_edge: DockEdge::Bottom,
            dock_hide: None,
            dock_reserve_space: None,
            reveal_delay_ms: 30,
            magnify_scale: 1.4,
            magnify_range: 2,
            show_recent: false,
            recent: vec![],
            indicator: Indicator::Auto,
            active_color: String::new(),
            attention: true,
            recycle_bin: false,
            magnify: true,
            launch_bounce: None,
            bounce_height: 15,
            bounce_speed: 1.0,
            max_hops: 8,
            animate_panels: true,
            animate_content: true,
            animate_notch: true,
            press_feedback: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, lunar: None, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { order: Vec::new(), button: Launcher::Start, win: Launcher::Start, shortcut: Launcher::Start, engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    pub fn has_sources(&self) -> bool {
        self.t3 || self.claude || self.codex || !self.sources.is_empty()
    }

    /// A read that started before a source was disabled must not put it back on screen.
    pub fn same_sources(&self, other: &Self) -> bool {
        self.t3 == other.t3 && self.claude == other.claude && self.codex == other.codex && self.sources == other.sources
    }
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            genie: section(&t, "genie"),
            profiles: section(&t, "profiles"),
            desktop: section(&t, "desktop"),
            general: section(&t, "general"),
            look: section(&t, "look"),
            themes: section(&t, "themes"),
            bar: section(&t, "bar"),
            menu: section(&t, "menu"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    pub fn launch_bounce(&self) -> bool {
        self.bar.launch_bounce.unwrap_or(self.look.style != MotionStyle::Calm)
    }

    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        self.genie.duration_ms = self.genie.duration_ms.clamp(50, 2000);
        self.genie.tiles = self.genie.tiles.clamp(8, 96);
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        let mut tiles = std::collections::HashSet::new();
        self.menu.tiles.retain(|i| tiles.insert(*i));
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        let b = &mut self.bar;
        b.bounce_height = b.bounce_height.clamp(6, 36);
        b.max_hops = b.max_hops.clamp(1, 12);
        b.bounce_speed = if b.bounce_speed.is_finite() { b.bounce_speed.clamp(0.5, 2.0) } else { 1.0 };
        b.reveal_delay_ms = b.reveal_delay_ms.min(Bar::MAX_DELAY);
        b.magnify_scale = if b.magnify_scale.is_finite() { b.magnify_scale.clamp(1.0, 2.0) } else { 1.4 };
        b.magnify_range = b.magnify_range.clamp(1, 5);
        if Color::parse(&b.active_color).is_none() {
            b.active_color.clear();
        }
        b.trim_recent();
        for position in self.desktop.values_mut().flat_map(|screen| screen.values_mut()) {
            position.size = position.size.min(2);
            position.x = position.x.clamp(0, 65535);
            position.y = position.y.clamp(0, 65535);
        }
        let m = &mut self.menu;
        for d in m.displays.values_mut() {
            d.thickness = d.thickness.map(|t| t.clamp(MenuBar::MIN_THICKNESS, MenuBar::MAX_THICKNESS));
        }
        for style in m.widgets.values_mut() {
            if Color::parse(&style.color).is_none() {
                style.color.clear();
            }
            style.label = style.label.trim().chars().filter(|c| !c.is_control()).take(32).collect();
        }
        m.thickness = m.thickness.clamp(MenuBar::MIN_THICKNESS, MenuBar::MAX_THICKNESS);
        m.margin = m.margin.map(|v| v.min(120));
        m.radius = m.radius.map(|v| v.min(24));
        m.width = m.width.clamp(120, 400);
        m.height = m.height.clamp(46, 90);
        m.curve = m.curve.min(22);
        m.blur = m.blur.min(24);
        let l = &mut self.look;
        for color in [&mut l.shadow, &mut l.text] {
            if Color::parse(color).is_none() {
                color.clear();
            }
        }
        for s in [&mut l.bar_scale, &mut l.panel_scale] {
            *s = (*s).clamp(85, 115);
        }
        for w in [&mut l.bar_weight, &mut l.panel_weight] {
            if *w != 0 {
                *w = (*w).clamp(300, 800);
            }
        }
        l.font = l.font.trim().chars().filter(|c| !c.is_control()).take(64).collect();
        l.opacity = l.opacity.clamp(30, 100);
        l.rim = l.rim.min(200);
        l.spread = l.spread.clamp(8, 64);
        l.offset = l.offset.clamp(-18, 18);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.radius = if self.bar.radius.is_finite() { self.bar.radius.clamp(0.0, Bar::RADIUS_MAX) } else { Bar::RADIUS_MAX };
        self.bar.mac_icon_size = self.bar.mac_icon_size.filter(|s| s.is_finite()).map(|s| s.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round());
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dragging_an_island_only_changes_its_own_row() {
        use Island::*;
        let mut bar = Bar { dual: true, order: vec![Cpu, Apps, Pill, Status, ShowDesktop], ..Bar::default() };
        assert_eq!(bar.order_before(Cpu, None), [Pill, Apps, Status, Cpu, ShowDesktop]);
        assert_eq!(bar.order_before(ShowDesktop, Some(Apps)), [Cpu, ShowDesktop, Pill, Status, Apps]);
        bar.dual = false;
        assert_eq!(bar.order_before(Cpu, None), [Apps, Pill, Status, ShowDesktop, Cpu]);
    }

    #[test]
    fn dual_bar_preserves_the_single_edge_and_roundness() {
        let mut c = Config::parse("[bar]\nedge = 'top'");
        assert!(!c.bar.dual);
        assert_eq!(c.bar.edges(), &[Edge::Top]);
        assert_eq!(c.bar.island_radius(40.0), 20.0);
        assert_eq!(c.bar.island_radius(62.0), 24.0);
        c.bar.dual = true;
        c.bar.radius = 6.0;
        let mut bar = Config::parse(&toml::to_string_pretty(&c).unwrap()).bar;
        assert_eq!(bar.edges().len(), 2);
        assert_eq!(bar.island_radius(46.0), 6.0);
        assert_eq!(bar.edge_for(Island::Apps), Edge::Bottom);
        assert_eq!(bar.edge_for(Island::Pill), Edge::Top);
        bar.dual = false;
        assert_eq!(bar.edge_for(Island::Apps), Edge::Top);
        for (raw, expected) in [("-9", 0.0), ("8", 8.0), ("99.0", 24.0), ("nan", 24.0), ("'bad'", 24.0)] {
            let bar = Config::parse(&format!("[bar]\ndual = true\nradius = {raw}")).bar;
            assert!(bar.dual);
            assert_eq!(bar.radius, expected);
        }
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn changing_ai_visibility_does_not_replace_the_sources() {
        let a = Ai::default();
        let mut b = a.clone();
        b.accounts.insert("codex".into(), Seat::Hidden);
        assert!(a.same_sources(&b));
        b.codex = false;
        assert!(!a.same_sources(&b));
        b.codex = a.codex;
        b.sources.push("data.json".into());
        assert!(!a.same_sources(&b));
    }
    #[test]
    fn update_mode_requires_explicit_opt_in() {
        let read = |value: &str| Config::parse(&format!("[general]\nupdates = {value}\nname = 'Ola'"));
        assert_eq!(Config::default().general.updates, UpdateMode::NotifyOnly);
        assert_eq!(read("false").general.updates, UpdateMode::Off);
        assert_eq!(Config::parse("[general]\nupdates = false\nsize = 'unknown'").general.updates, UpdateMode::Off);
        assert_eq!(read("true").general.updates, UpdateMode::NotifyOnly);
        assert_eq!(read("'unknown'").general.updates, UpdateMode::NotifyOnly);
        assert_eq!(read("'unknown'").general.name, "Ola");
        for (value, mode) in [("'off'", UpdateMode::Off), ("'notify-only'", UpdateMode::NotifyOnly), ("'automatic'", UpdateMode::Automatic)] {
            let c = read(value);
            assert_eq!(c.general.updates, mode);
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        }
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_only_poll_enabled_sources() {
        let mut c = Config::parse("[ai]\nt3 = false\nclaude = false\ncodex = false");
        c.switch_profile(crate::profiles::Profile::Developer);
        assert!(!c.ai.has_sources());
        c.ai.codex = true;
        assert!(c.ai.has_sources());
        c.ai.codex = false;
        c.ai.sources.push("limits.json".into());
        assert!(c.ai.has_sources());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}

#[test]
fn genie_is_opt_in_and_bounds_the_work_per_frame() {
    assert_eq!(Config::parse("").genie.style, GenieStyle::Off);
    let c = Config::parse("[genie]\nstyle='modern'\nduration_ms=42\ntiles=125\nexcluded=['editor.exe']");
    assert_eq!((c.genie.style, c.genie.duration_ms, c.genie.tiles), (GenieStyle::Modern, 50, 96));
    assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).genie, c.genie);
}

#[test]
fn desktop_layout_survives_restart_and_old_configs_have_no_cards() {
    assert!(Config::parse("[menu]\nclock='left'").desktop.is_empty());
    let cfg = Config::parse("[general]\ndesktop_click_through=true\n[look]\nwidget_template='glass'\n[menu]\nclick_through_gaps=true\nlayout='corners'\nsound='center'\n[desktop.external]\nclock={x=80,y=160,size=1}\ncpu={x=-20,size=9}");
    let cards = &cfg.desktop["external"];
    assert_eq!(cards[&DeskWidget::Cpu].x, 0);
    assert_eq!(cards[&DeskWidget::Cpu].size, 2);
    let loaded = Config::parse(&toml::to_string(&cfg).unwrap());
    assert_eq!(loaded.desktop, cfg.desktop);
    assert!(loaded.general.desktop_click_through && loaded.menu.click_through_gaps);
    assert_eq!(loaded.look.widget_template, WidgetTemplate::Glass);
    assert_eq!(loaded.menu.sound, Some(Zone::Center));
    assert_eq!(loaded.menu.layout, MenuLayout::Corners);
}
