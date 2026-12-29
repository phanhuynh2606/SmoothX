//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
pub use smooth_core::config::Launcher;
use smooth_core::config::{Agents, AppsOn, Bar, Config, Island, VisualPreset};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{Memo, OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start(Launcher),
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    Icon(String),
    App(String),
    StartApp(String),
    GridApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Explorer,
    Bar,
    Power,
    /// The languages to choose from.
    Language,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(isize, u32, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    ThemeEditor,
    Motion,
    Displays,
    Desktop,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 15] = [
        Page::General,
        Page::Look,
        Page::ThemeEditor,
        Page::Motion,
        Page::Displays,
        Page::Desktop,
        Page::Bar,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Ai,
        Page::Feeds,
        Page::Privacy,
        Page::About,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoView {
    List,
    Write(Option<usize>),
    Delete(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Memo,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    Font,
    ThemeName,
    WidgetLabel(Island),
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    Opacity,
    Rim,
    Spread,
    Offset,
    BarScale,
    PanelScale,
    Radius,
    Thickness,
    Margin(f32),
    EndRadius,
    NotchWidth,
    NotchHeight(u8),
    Curve,
    Blur,
    IconSize,
    BounceHeight,
    BounceSpeed,
    MaxHops,
    DisplayThickness(String),
    GenieDuration,
    GenieTiles,
    MagnifyScale,
    RevealDelay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// Which programs of Claude tell its limits. Claude Code has to be connected; the app is read as well then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claude {
    Off,
    App,
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    All,
    Widgets,
    Shortcut,
}

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    ArrangeDesktop,
    ClickThrough(Through),
    AppMenu(isize, os::wins::MenuItem),
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    TestBounce,
    RecycleBin,
    Monochrome(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(isize, u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    CycleActivity,
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    MemoView(MemoView),
    MemoCopy(usize),
    MemoDelete,
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize, u64),
    SelectApp(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    TrayOptions(usize),
    Wallpaper(String),
    ScreenDay(i64),
    RefreshDeveloper,
    Project(os::developer::Open),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Preview(Option<VisualPreset>),
    ApplyPreset,
    ThemeEdit(smooth_core::themes::Command),
    Autostart(bool),
    BlueFolders(bool),
    Claude(Claude),
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Missing,
    Deferred,
    RolledBack,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    Download,
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub preview: Option<VisualPreset>,
    pub editor: Option<smooth_core::themes::Session>,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub app_menu: Vec<os::wins::MenuItem>,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub activity: Option<Pill>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub memos: Vec<Memo>,
    pub memo_view: MemoView,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub developer: os::developer::Dashboard,
    pub developer_busy: bool,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub revision: u64,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub displays: BTreeMap<isize, String>,
    pub click_through: bool,
    pub through_key: Option<bool>,
    pub drop_zone: Option<(isize, crate::views::menu_bar::Part, smooth_core::config::Zone)>,
    pub claude_ready: bool,
    pub autostart: bool,
    pub blue_folders: bool,
}

impl State {
    pub fn style_palette(&mut self) {
        let l = &self.cfg.look;
        let p = &mut self.pal;
        if let Some(text) = Color::parse(&l.text).filter(|t| t.contrast(p.solid) >= 4.5) {
            p.text = text;
        }
        let opacity = l.opacity as f32 / 100. * if self.cfg.bar.visual_preset == VisualPreset::Classic { 0.88 } else { 1. };
        for tint in [&mut p.tint.0, &mut p.tint.1] {
            *tint = tint.mix(p.accent, (l.tint - 0.3) * 0.10).alpha(tint.a * opacity);
        }
        p.rim.a = (p.rim.a * l.rim as f32 / 100.).min(1.);
    }

    /// A local sample, never part of the configuration saved by the shell.
    pub fn display(&self, monitor: isize) -> Option<&smooth_core::config::Display> {
        self.displays.get(&monitor).filter(|_| self.cfg.menu.per_monitor).and_then(|name| self.cfg.menu.displays.get(name))
    }
    pub fn thickness(&self, monitor: isize) -> u8 {
        if self.cfg.bar.visual_preset == VisualPreset::Minimal {
            return 32;
        }
        self.display(monitor).and_then(|d| d.thickness).unwrap_or(self.cfg.menu.thickness)
    }
    pub fn zone(&self, monitor: isize, i: Island) -> smooth_core::config::Zone {
        self.display(monitor).and_then(|d| d.zones.get(&i)).copied().unwrap_or_else(|| self.cfg.menu.zone(i))
    }
    pub fn preview_bar(&self) -> Bar {
        let bar = &self.cfg.bar;
        Bar { visual_preset: self.preview.unwrap_or(bar.visual_preset), dual: bar.dual, radius: bar.radius, edge: bar.edge, ..Bar::default() }
    }

    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            preview: None,
            editor: None,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            app_menu: vec![],
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            activity: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            memos: vec![],
            memo_view: MemoView::List,
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            developer: Default::default(),
            developer_busy: false,
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            drafts: Default::default(),
            field: None,
            revision: 0,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            displays: Default::default(),
            click_through: false,
            through_key: None,
            drop_zone: None,
            claude_ready: false,
            autostart: false,
            blue_folders: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn show_lunar(&self) -> bool {
        self.cfg.home.lunar.unwrap_or_else(|| smooth_core::i18n::language_code() == "vi")
    }
    pub fn lunar(&self, day: Date) -> Option<smooth_core::lunar::Lunar> {
        if self.show_lunar() {
            smooth_core::lunar::of(day)
        } else {
            None
        }
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn app_icon(&self, id: &str) -> Option<Rc<Bitmap>> {
        let original = self.icon(id);
        let Some(path) = self.cfg.bar.icons.get(id) else {
            return original;
        };
        if path != Bar::MONO {
            return self.icon(&format!("custom:{path}")).or(original);
        }
        let src = original?;
        let key = format!("mono:{id}");
        self.icons
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let mut data = src.bgra.clone();
                for p in data.as_chunks_mut::<4>().0 {
                    let gray = ((p[0] as u32 * 29 + p[1] as u32 * 150 + p[2] as u32 * 77) >> 8) as u8;
                    p[..3].fill(gray);
                }
                Some(Bitmap::new(src.w, src.h, data))
            })
            .clone()
    }
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    pub fn explorer_id(&self) -> Option<&str> {
        self.wins.iter().find(|w| w.exe.to_ascii_lowercase().ends_with("\\explorer.exe")).and_then(|w| self.owner.get(&w.hwnd)).map(String::as_str)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        let mut tasks =
            if self.own_only(monitor) { smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor)) } else { self.tasks.clone() };
        tasks.sort_by_key(|t| !t.pinned);
        let b = &self.cfg.bar;
        if b.show_recent && (!self.own_only(monitor) || monitor == self.main) {
            for id in &b.recent {
                if !b.hidden_apps.contains(id) && !self.tasks.iter().any(|t| t.id == *id) && !self.pins().contains(id) {
                    tasks.push(Task { id: id.clone(), ..Default::default() });
                }
            }
        }
        if b.mac() {
            let id = self.explorer_id();
            tasks.retain(|t| Some(t.id.as_str()) != id && !t.id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER));
        }
        tasks
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let menu = &self.cfg.menu;
        let toast = self.toast.as_ref().filter(|_| menu.notifications).map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if menu.volume && self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if menu.notifications && self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else {
            let mut live = self.activities();
            let first = live.next().unwrap_or(Pill::Idle);
            self.activity.as_ref().and_then(|chosen| live.find(|p| p == chosen)).unwrap_or(first)
        }
    }
    pub fn activities(&self) -> impl Iterator<Item = Pill> {
        let menu = &self.cfg.menu;
        let playing = self.track.as_ref().is_some_and(|t| t.playing);
        [
            (menu.downloads && matches!(self.update.stage, Stage::Fetching(_))).then_some(Pill::Download),
            (menu.timer && self.timer.is_some()).then_some(Pill::Timer),
            (menu.music && playing).then_some(Pill::Media),
            self.next_event().filter(|_| menu.calendar).map(|(start, title)| Pill::Next(start, title.into())),
            self.active_agents().next().map(|_| Pill::Agents),
            (menu.music && !playing && self.track.is_some()).then_some(Pill::Media),
        ]
        .into_iter()
        .flatten()
    }
    pub fn cycle_activity(&mut self) {
        let shown = self.pill();
        let mut live = self.activities();
        if live.any(|p| p == shown) {
            self.activity = live.next();
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// Show requests first. Disabled sources must stay hidden even if a read was in flight.
    pub fn active_agents(&self) -> impl Iterator<Item = &Agent> {
        let mode = self.cfg.alerts.agents;
        let all = || self.agents.iter().flatten();
        all().filter(move |a| mode != Agents::Off && a.phase.waits()).chain(all().filter(move |a| mode == Agents::All && a.phase == Phase::Working))
    }
    /// The pill summarises just one group at a time.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let mut active = self.active_agents().peekable();
        let waits = active.peek().is_some_and(|a| a.phase.waits());
        active.take_while(|a| a.phase.waits() == waits).collect()
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_and_cancel_keep_the_legacy_file_and_notes_untouched() {
        let path = std::env::temp_dir().join(format!("smooth-preview-{}.toml", std::process::id()));
        let text = "[bar]\norder = ['notes','status','pill','apps']\nhide_idle_pill = true\nradius = 7.0\n";
        std::fs::write(&path, text).unwrap();
        let cfg = Config::load(&path);
        let mut st = State::new(cfg.clone(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "vi", accent: None });
        st.memos = (1..=5).map(|at| Memo { text: format!("Ghi chú {at}\n東京"), at }).collect();
        let notes = st.memos.clone();
        for &preset in VisualPreset::ALL {
            st.preview = Some(preset);
            let sample = st.preview_bar();
            assert_eq!(sample.visual_preset, preset);
            assert_eq!(sample.dual_bar(), preset != VisualPreset::SmoothX);
            assert_eq!(st.cfg, cfg);
            st.preview = None;
            assert_eq!(st.preview_bar().corner_radius(), 7.0);
        }
        assert_eq!(st.memos, notes);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn closed_apps_never_duplicate_live_or_pinned_apps() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let task = |id: &str, pinned| Task { id: id.into(), pinned, windows: vec![1] };
        st.tasks = vec![task("live", false), task("pin", true)];
        let b = &mut st.cfg.bar;
        b.show_recent = true;
        b.recent = vec!["pin".into(), "live".into(), "closed".into()];
        assert!(b.remember_closed(&[task("closed", false), task("pin", true)], &st.tasks));
        assert_eq!(b.recent, ["closed"]);
        let ids = |st: &State| st.tasks_on(1).into_iter().map(|t| t.id).collect::<Vec<_>>();
        assert_eq!(ids(&st), ["pin", "live", "closed"]);
        st.tasks.push(task("closed", false));
        assert!(st.cfg.bar.remember_closed(&[], &st.tasks));
        assert!(st.cfg.bar.recent.is_empty());
        assert_eq!(ids(&st), ["pin", "live", "closed"]);
    }
    #[test]
    fn missing_and_corrupt_icons_fall_back_and_monochrome_reverts() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let system = Bitmap::new(1, 1, vec![20, 60, 110, 128]);
        st.icons.borrow_mut().insert("app".into(), Some(system.clone()));
        let p = std::env::temp_dir().join(format!("smooth-icon-{}.png", std::process::id()));
        let key = format!("custom:{}", p.display());
        st.cfg.bar.icons.insert("app".into(), p.display().to_string());
        for corrupt in [false, true] {
            if corrupt {
                std::fs::write(&p, b"invalid").unwrap();
            }
            assert!(crate::icons::load(&key, None).is_none());
            st.icons.borrow_mut().insert(key.clone(), None);
            assert!(Rc::ptr_eq(&system, &st.app_icon("app").unwrap()));
        }
        std::fs::remove_file(p).unwrap();
        st.cfg.bar.icons.insert("app".into(), Bar::MONO.into());
        let gray = st.app_icon("app").unwrap();
        assert_eq!(gray.bgra, [70, 70, 70, 128]);
        st.cfg.bar.icons.remove("app");
        assert!(Rc::ptr_eq(&system, &st.app_icon("app").unwrap()));
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn dashboard_respects_agent_visibility_and_pill_prioritises_requests() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.agents = Some([Phase::Working, Phase::Done, Phase::Approval].map(|phase| Agent { id: String::new(), title: String::new(), project: String::new(), run: String::new(), phase }).into());
        assert_eq!(st.active_agents().count(), 0);
        st.cfg.alerts.agents = Agents::Needed;
        assert_eq!(st.active_agents().count(), 1);
        st.cfg.alerts.agents = Agents::All;
        assert_eq!(st.active_agents().map(|a| a.phase).collect::<Vec<_>>(), [Phase::Approval, Phase::Working]);
        assert_eq!(st.busy_agents().len(), 1);
    }
    #[test]
    fn cycles_live_activities_but_transient_controls_still_take_priority() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.update.stage = Stage::Fetching(0.3);
        st.timer = Some(Timer { total: 60, ends: Instant::now() + Duration::from_secs(60), focus: true, paused: None });
        assert_eq!(st.pill(), Pill::Download);
        st.cycle_activity();
        assert_eq!(st.pill(), Pill::Timer);
        st.volume_until = Some(Instant::now() + Duration::from_secs(5));
        assert_eq!(st.pill(), Pill::Volume);
        st.volume_until = None;
        st.cycle_activity();
        assert_eq!(st.pill(), Pill::Download);
        st.update.stage = Stage::Rest;
        assert_eq!(st.pill(), Pill::Timer);
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
