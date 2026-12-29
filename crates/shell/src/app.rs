//! The program: one thread that waits, hears what happened, changes the state and repaints
//! what the change touched. Between events it sleeps.
use crate::icons::FACE;
use crate::jobs::{self, Link, Loader, Msg, StatsAsk};
use crate::overlay::{in_the_middle, Overlay, Panel, Scene, Shown, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke, SAMPLE};
use crate::update::Answer;
use crate::views::topic;
use crate::win::{self, Call, Ev};
use smooth_compose::{Bitmap, Gfx};
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, Config, DiskShows, Edge, Glass, Hide, Island, MotionSpeed, MotionStyle, Seat, Theme, UpdateMode};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::release::{Memory, News, Version};
use smooth_core::stash::StashKind;
use smooth_core::store::{self, KeptTimer};
use smooth_core::tray_menu::{self, Foreground, MenuFocus};
use smooth_core::usage::{self, Turn};
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Speed, Style};
use smooth_platform as os;
use smooth_platform::{audio, keys, media, net, notify, power, taskbar, tray, util, wins};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Things that happen at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Minute,
    Second,
    Stats,
    /// Something the pill shows has run out.
    Pill,
    Windows,
    Explorer,
    /// Is anything covering a screen?
    Look,
    Cover,
    Tip,
    /// The pointer left a preview.
    Unhover,
    /// Nothing has come of what was started.
    Passing,
    /// Put what was chosen where the user was writing.
    Paste,
    /// The picture of a screenshot reaches the pill.
    Land,
    /// What is being dragged hangs straight again.
    Level,
    Reveal,
    /// Is the window on the pointer still wanted there?
    Haul,
    WidgetDrag,
    DesktopEdit,
    Genie,
    /// Icons of what is being started hop again.
    Hop,
    Switcher,
    Apps,
    Files,
    Towns,
    Rescan,
    Weather,
    Calendars,
    Github,
    Developer,
    Limits,
    Agents,
    /// Is there a new version?
    Update,
    /// What an update has left behind can go.
    Clean,
    Save,
    Restyle,
    Display,
    Trim,
    /// The second click of a double click on a tray icon did not come.
    TrayClick,
    /// Give a tray app time to take focus or finish exiting.
    TrayMenu,
}

struct TrayMenu {
    window: isize,
    pid: u32,
    input: isize,
    focus: MenuFocus,
}

/// After this many failures the taskbar comes back while we keep trying.
const GIVE_BACK: u32 = 3;
/// How long a login code is offered.
const CODE: Duration = Duration::from_secs(45);
/// How often to look for a new version, in milliseconds.
const LOOK: u64 = 6 * 60 * 60_000;

/// What must be written to disk.
#[derive(Default)]
pub struct Unsaved {
    pub config: bool,
    pub todos: bool,
    pub own: bool,
    pub stash: bool,
    pub screen: bool,
}

/// Something is being started. Until its window comes, the keyboard stays where it was, and that may be
/// with us. Windows lets the new window have it only sometimes: not after the next key, and that is
/// already the release of Enter; and not if a program hands the work to a copy that is running, as browsers do.
struct Passing {
    /// Who had the keyboard at the start, and who gets it back if nothing comes.
    holder: isize,
    before: isize,
    /// The windows that were open then.
    known: Vec<isize>,
}

/// Track actual HWNDs: a replacement window can leave the count unchanged.
struct Launch {
    ticket: u64,
    windows: Vec<isize>,
    pinned: bool,
    left: u8,
    due: Instant,
}
impl Launch {
    fn new(ticket: u64, task: Option<&smooth_core::tasks::Task>, limit: u8, now: Instant) -> Self {
        let windows = task.map(|t| t.windows.clone()).unwrap_or_default();
        let left = if windows.is_empty() { limit } else { limit.min(2) };
        Self { ticket, windows, pinned: task.is_some_and(|t| t.pinned), left, due: now }
    }
    fn waiting(&self, task: Option<&smooth_core::tasks::Task>) -> bool {
        task.is_some_and(|t| (!self.pinned || t.pinned) && t.windows.len() == self.windows.len() && t.windows.iter().all(|w| self.windows.contains(w)))
    }
    fn advance(&mut self, now: Instant, cycle: Duration, visible: bool, waiting: bool) -> Option<Poke> {
        if !visible || !waiting || cycle.is_zero() {
            return Some(Poke::Settle);
        }
        if now < self.due {
            return None;
        }
        if self.left == 0 {
            return Some(Poke::Settle);
        }
        self.left -= 1;
        self.due = now + cycle;
        Some(Poke::Launch(cycle))
    }
}

pub struct Services {
    pub audio: Sender<audio::Cmd>,
    pub media: Sender<media::Cmd>,
    pub net: Sender<net::Cmd>,
    /// While something needs them.
    pub notes: Option<Sender<notify::Cmd>>,
    pub light: Sender<power::Cmd>,
    pub power: Sender<power::Pick>,
    pub stats: Sender<StatsAsk>,
    pub clips: Sender<()>,
    pub loader: Loader,
}
impl Services {
    pub fn notes(&self, c: notify::Cmd) {
        if let Some(to) = &self.notes {
            let _ = to.send(c);
        }
    }
}

/// How it was started.
#[derive(Clone, Copy, Default)]
pub struct Run {
    /// Beside the Windows taskbar: no keys taken, nothing hidden.
    pub trial: bool,
    /// Never take the keyboard; for automatic checks.
    pub hands_off: bool,
    /// Only on these screens: the first is bit 0. None of them means whatever the settings say.
    pub screens: u32,
}

impl Run {
    fn replaces_taskbar(self, cfg: &Config) -> bool {
        !self.trial && cfg.general.replace_taskbar
    }
}

pub struct App {
    pub gfx: Rc<Gfx>,
    pub st: State,
    pub motion: Motion,
    pub run: Run,
    pub link: Link,
    rx: Receiver<Msg>,
    host: isize,
    pub to: Services,
    pub screens: Vec<Overlay>,
    pub desktop: crate::desktop::Desktop,
    pub genie: Option<crate::genie::Flight>,
    pub shown: Shown,
    pub dirty: u32,
    timers: Vec<(Tick, Instant)>,
    pub unsaved: Unsaved,
    lister: wins::Lister,
    pub explorer: crate::explorer::Frames,
    walls: HashMap<isize, Rc<Bitmap>>,
    /// How full each limit was at the last look: account, limit, length.
    used_up: HashMap<(String, String, i64), f32>,
    /// When T3 Code last wrote something.
    agents_at: Option<(u64, std::time::SystemTime)>,
    // The pointer and the keyboard.
    pub hover: Option<(isize, Slot, Option<Place>)>,
    /// Where it is, on which input window.
    pub pointer: Option<(isize, f32, f32)>,
    /// Where the last event had it, on the desktop.
    pub last: (i32, i32),
    /// Cursor position when the switcher opened; hover selection waits until it moves.
    pub switch_cursor: Option<(i32, i32)>,
    /// Parts of a wheel step not used yet.
    pub turned: i32,
    pub grab: crate::input::Grab,
    pub focus_tray: bool,
    pub focus: Option<(isize, Slot, Place)>,
    /// What the place with the focus is called.
    pub focus_name: String,
    /// The last key pressed what has the focus, so the letter it makes is not for the field.
    pub key_used: bool,
    /// The panel was opened by pointing, so it leaves with the pointer and never takes the keyboard.
    pub soft: bool,
    /// Whose keyboard it was before a panel took it.
    pub before: isize,
    active: bool,
    tray_menu: Option<TrayMenu>,
    passing: Option<Passing>,
    // The world outside.
    /// Screens covered by something that is full screen, and those where a window reaches the bar.
    pub covered: Vec<isize>,
    reached: Vec<(isize, Edge)>,
    /// The screen where the pointer called the bar back.
    pub revealed: Option<(isize, Edge)>,
    pub pending_edge: Option<(isize, Edge)>,
    pub game: bool,
    pub visible: bool,
    /// The player whose sound moves the bars.
    listening: Option<String>,
    used: (String, i64),
    /// The last notification shown, and when.
    said: (String, Instant),
    /// How many times in a row the screens could not be set up.
    failed: u32,
    pub tray_click: Option<(usize, Instant)>,
    starting: HashMap<String, Launch>,
    ticket: u64,
    pub switch_all: Vec<isize>,
    // What was copied; see `clips`.
    pub pasting: Option<crate::clips::Pasting>,
    pub flight: Option<crate::clips::Flight>,
    pub shots: smooth_core::stash::ShotOffers,
    /// What Windows shows the volume in, and whether the pill does it instead.
    bubble: (isize, smooth_core::bubble::Bubble),
    /// The last version of a screenshot that is being drawn on.
    pub sketch: Option<u64>,
    /// What is being dragged into another program.
    pub taking: Option<crate::clips::Taking>,
    /// Bring what is selected into view after the next painting.
    pub reveal: bool,
    apps_at: Option<Instant>,
    /// How long to wait before each further look at them, the next one last.
    apps_again: Vec<u64>,
    /// About updates, from one run to the next.
    memory: Memory,
    /// An automatic update waiting for the game or full-screen window to leave.
    auto_pending: bool,
    /// The pins the order of the apps was made for.
    pins_were: Vec<String>,
    quit: bool,
}

pub fn file(name: &str) -> PathBuf {
    util::data_dir().join(name)
}

fn power_source_changed(before: Option<power::Battery>, after: Option<power::Battery>) -> bool {
    before.map(|b| (b.plugged, b.saver)) != after.map(|b| (b.plugged, b.saver))
}

fn bounce_changed(was: &Config, now: &Config) -> bool {
    let key = |c: &Config| (c.profiles.active, c.launch_bounce(), c.bar.bounce_height, c.bar.bounce_speed, c.bar.max_hops, c.bar.attention);
    key(was) != key(now)
}

fn can_auto_restart(mode: UpdateMode, quitting: bool, game: bool, covered: &[isize]) -> bool {
    mode == UpdateMode::Automatic && !quitting && !game && covered.is_empty()
}

fn poll_enabled(c: &Config, game: bool, t: Tick) -> bool {
    match t {
        Tick::Agents => !game && c.alerts.agents != Agents::Off,
        Tick::Limits => !game && c.ai.has_sources(),
        _ => true,
    }
}

// Check again at dispatch: a source can be switched off after the tick was queued.
fn poll_ai(c: &Config, game: bool, t: Tick, link: &jobs::Link, agents_at: &mut Option<(u64, std::time::SystemTime)>) -> Option<u64> {
    if !poll_enabled(c, game, t) {
        return None;
    }
    match t {
        Tick::Limits => {
            jobs::limits(link, &c.ai);
            Some(if c.bar.order.contains(&Island::Ai) { 60_000 } else { 600_000 })
        }
        Tick::Agents => {
            let now = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::stamp(&r));
            if now != *agents_at {
                *agents_at = now;
                jobs::agents(link);
            }
            Some(2000)
        }
        _ => None,
    }
}

fn select_monitors(mut all: Vec<util::Monitor>, every: bool, mask: u32) -> Vec<util::Monitor> {
    all.sort_by_key(|m| !m.primary);
    if mask == 0 {
        if !every {
            all.truncate(1);
        }
        return all;
    }
    let fallback = all.first().cloned();
    let mut chosen: Vec<_> = all.into_iter().enumerate().filter(|(n, _)| mask.checked_shr(*n as u32).unwrap_or(0) & 1 != 0).map(|(_, m)| m).collect();
    if chosen.is_empty() {
        chosen.extend(fallback);
    }
    chosen
}

impl App {
    pub fn new(run: Run) -> Result<App> {
        let _ = std::fs::create_dir_all(util::data_dir());
        let cfg = Config::load(&file("config.toml"));
        let look = util::system_look();
        win::register()?;
        let host = win::host()?;
        let (link, rx) = Link::new(host);
        let gfx = Gfx::new()?;
        gfx.shared.set_family(&cfg.look.font);
        let mut st = State::new(cfg, look);
        st.user = util::user_name();
        st.todos = store::load(&file("todos.json"));
        st.memos = store::load(&file("notes.json"));
        st.own = store::load(&file("events.json"));
        st.stash = store::load(&file("stash.json"));
        st.screen = store::load(&file("screen.json"));
        st.battery = power::battery();
        st.autostart = crate::install::autostart();
        let to = Services {
            audio: audio::start(link.post(Msg::Sound)),
            media: media::start(link.post(Msg::Track), link.post(Msg::Players)),
            net: net::start(link.post(Msg::Net)),
            notes: st.cfg.reads_notifications().then(|| notify::start(link.post(Msg::Notes))),
            light: power::brightness(link.post(Msg::Screens)),
            power: power::schemes(link.post(Msg::Schemes)),
            stats: jobs::stats(&link),
            clips: jobs::clips(&link),
            loader: Loader::new(&link),
        };
        let mut a = App {
            gfx,
            st,
            motion: Motion::default(),
            run,
            link,
            rx,
            host,
            to,
            screens: vec![],
            desktop: Default::default(),
            genie: None,
            shown: Shown::default(),
            dirty: topic::ALL,
            timers: vec![],
            unsaved: Unsaved::default(),
            lister: wins::Lister::default(),
            explorer: Default::default(),
            walls: HashMap::new(),
            used_up: HashMap::new(),
            agents_at: None,
            hover: None,
            pointer: None,
            last: (0, 0),
            switch_cursor: None,
            key_used: false,
            turned: 0,
            grab: crate::input::Grab::None,
            focus_tray: false,
            focus: None,
            focus_name: String::new(),
            soft: false,
            before: 0,
            passing: None,
            active: false,
            tray_menu: None,
            covered: vec![],
            reached: vec![],
            revealed: None,
            pending_edge: None,
            game: false,
            visible: true,
            listening: None,
            used: (String::new(), util::now()),
            said: (String::new(), Instant::now()),
            failed: 0,
            tray_click: None,
            starting: HashMap::new(),
            ticket: 0,
            switch_all: vec![],
            pasting: None,
            flight: None,
            shots: Default::default(),
            bubble: Default::default(),
            sketch: None,
            taking: None,
            reveal: false,
            apps_at: None,
            apps_again: vec![],
            memory: store::load(&crate::update::memory_file()),
            auto_pending: false,
            pins_were: vec![],
            quit: false,
        };
        a.tidy();
        if a.st.stash.forget_codes() {
            a.unsaved.stash = true;
            a.after(Tick::Save, 1000);
        }
        a.st.through_key = (!run.trial).then(|| win::register_through(a.host));
        a.look();
        a.windows();
        a.build()?;
        // take_over reserves space after asking Explorer to hide its bar. Reserving it
        // in build would queue a strip helper per screen ahead of that request.
        a.take_over();
        a.explorer_menu();
        if a.st.cfg.general.known_icons && !run.trial {
            if let Err(e) = crate::folder_icon::personal(true) {
                a.say("File Explorer", &e.to_string());
            }
        }
        // Everything else arrives while the bar is already there.
        wins::watch(a.link.post(Msg::Windows));
        os::privacy::watch(a.link.post(Msg::InUse));
        os::apps::watch(a.link.post(|()| Msg::AppsChanged));
        a.refresh_apps();
        a.wallpaper();
        a.power();
        let now = Instant::now();
        for t in [Tick::Minute, Tick::Weather, Tick::Calendars, Tick::Github, Tick::Limits, Tick::Agents, Tick::Look] {
            a.at(t, now);
        }
        a.arrived();
        if !a.st.cfg.general.welcomed && !run.hands_off {
            a.open(What::Welcome(0), None, None);
        }
        Ok(a)
    }

    // Time.

    /// Do this at `when`; an earlier appointment is kept.
    pub fn at(&mut self, t: Tick, when: Instant) {
        if !poll_enabled(&self.st.cfg, self.game, t) {
            return;
        }
        match self.timers.iter_mut().find(|x| x.0 == t) {
            Some(x) => x.1 = x.1.min(when),
            None => self.timers.push((t, when)),
        }
    }
    pub fn after(&mut self, t: Tick, ms: u64) {
        self.at(t, Instant::now() + Duration::from_millis(ms));
    }
    /// Do this `ms` from now, however often it was asked for before.
    pub fn later(&mut self, t: Tick, ms: u64) {
        self.cancel(t);
        self.after(t, ms);
    }
    pub fn cancel(&mut self, t: Tick) {
        self.timers.retain(|x| x.0 != t);
    }
    pub fn waiting(&self, t: Tick) -> bool {
        self.timers.iter().any(|x| x.0 == t)
    }

    pub fn main_loop(&mut self) {
        while !self.quit {
            let next = self.settle();
            // The compositor sends what was changed from inside `GetMessageW`. Waiting in any
            // other way, however similar, leaves its changes lying around until something else happens.
            unsafe {
                let mut m = MSG::default();
                let due = next.is_some_and(|t| t <= Instant::now());
                if !due {
                    let ms = next.map_or(60_000, |t| t.saturating_duration_since(Instant::now()).as_millis().min(60_000) as u32 + 1);
                    SetTimer(Some(util::hwnd(self.host)), 1, ms, None);
                    if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                        self.quit = true;
                    }
                    // Without this the key that wakes us up types nothing.
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_QUIT {
                        self.quit = true;
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            while let Some(e) = win::next() {
                self.event(e);
            }
            self.link.awake();
            while let Ok(m) = self.rx.try_recv() {
                self.message(m);
            }
            let now = Instant::now();
            let due: Vec<Tick> = self.timers.iter().filter(|t| t.1 <= now).map(|t| t.0).collect();
            for t in due {
                self.cancel(t);
                self.tick(t);
            }
        }
        self.leave();
    }

    /// Repaint what changed and find out when something happens next.
    fn settle(&mut self) -> Option<Instant> {
        if self.dirty != 0 {
            self.aside();
            let dirty = std::mem::take(&mut self.dirty);
            self.refresh(dirty);
        }
        let now = Instant::now();
        let mut next = None::<Instant>;
        for s in &mut self.screens {
            if let Some(t) = s.tick(now) {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }
        self.timers.iter().map(|t| t.1).chain(next).min()
    }

    fn refresh(&mut self, dirty: u32) {
        let mut failed = false;
        for s in &mut self.screens {
            failed |= s.refresh(&self.st, self.motion, &self.shown, dirty).is_err();
        }
        // The graphics device can be taken away at any time: a driver update, a crash, sleep.
        if failed && self.gfx.recover() {
            for s in &mut self.screens {
                s.recover_thumbs();
            }
            self.restyle();
            for s in &mut self.screens {
                let _ = s.refresh(&self.st, self.motion, &self.shown, topic::ALL);
            }
        }
        self.desktop.refresh(&self.gfx, &self.st, &self.screens, dirty, self.game || !self.visible);
        let wanted: Vec<String> = self.st.wanted.borrow_mut().drain().collect();
        self.take_off();
        if std::mem::take(&mut self.reveal) {
            if let Some((n, slot)) = self.front() {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
                    let what = s.what.clone();
                    s.page.reveal(cx, &what)
                });
            }
        }
        if !wanted.is_empty() {
            self.thin_out();
        }
        for k in wanted {
            // Remember that it is on its way, or it would be asked for with every repaint.
            if self.st.icons.borrow_mut().insert(k.clone(), None).is_none() {
                let window = self.st.tasks.iter().find(|t| t.id == k).and_then(|t| t.windows.first().copied());
                self.to.loader.load(k, window);
            }
        }
        if !self.starting.is_empty() {
            self.hop();
        }
        self.check_focus();
        self.demand();
        crate::uia::publish(self);
    }

    /// Start and stop whatever costs something, depending on what is on show.
    fn demand(&mut self) {
        let bar = self.visible && !self.game && self.screens.iter().any(|s| s.side.shows(Island::Status));
        let widget = match self.shown.panel.as_ref().map(|p| &p.what) {
            Some(What::Widget(i)) => Some(*i),
            _ => None,
        };
        let measured = |i: &Island| matches!(i, Island::Memory | Island::Cpu | Island::Disk | Island::Network);
        if widget != Some(Island::Developer) || !self.visible || self.game {
            self.cancel(Tick::Developer);
        } else if !self.st.developer_busy && !self.waiting(Tick::Developer) {
            self.after(Tick::Developer, 0);
        }
        let stats = self.desktop.needs_stats()
            || self.visible && !self.game && self.panel() == Some(&What::Settings(Page::Desktop))
            || widget.is_some_and(|i| measured(&i))
            || bar && self.st.cfg.bar.visual_preset != smooth_core::config::VisualPreset::Minimal && self.st.cfg.bar.order.iter().any(measured);
        if stats && !self.waiting(Tick::Stats) {
            // Real numbers as soon as possible: the processor's load needs two looks.
            self.after(
                Tick::Stats,
                if self.st.cpu.len() < 2 {
                    250
                } else if widget.is_some() {
                    1000
                } else {
                    2000
                },
            );
        } else if !stats {
            self.cancel(Tick::Stats);
        }
        // The second hand: a running timer, or a song that is being looked at.
        let home = self.shown.panel.as_ref().is_some_and(|p| p.what == What::Home);
        let playing = self.st.track.as_ref().is_some_and(|t| t.playing);
        let running = self.st.timer.as_ref().filter(|t| t.paused.is_none()).map(|t| t.left());
        if let Some(left) = running {
            let ms = left.subsec_millis() as u64 + 2;
            self.after(Tick::Second, if ms > 990 || left.is_zero() { 1 } else { ms });
        } else if home && playing {
            self.after(Tick::Second, 1000);
        } else {
            self.cancel(Tick::Second);
        }
        // When does what the pill shows run out?
        let now = Instant::now();
        let ends = [self.st.volume_until, self.st.toast.as_ref().map(|t| t.until), self.st.code.as_ref().map(|c| c.until), self.st.shot.map(|s| s.until)];
        if let Some(t) = ends.into_iter().flatten().filter(|t| *t > now).min() {
            self.cancel(Tick::Pill);
            self.at(Tick::Pill, t);
        }
        let dance = self.visible && !self.game && playing && !self.motion.reduced && self.screens.iter().any(|s| s.has_wave());
        let player = self.st.track.as_ref().filter(|_| dance).map(|t| t.app.clone());
        if player != self.listening {
            self.listening = player.clone();
            if let Some(app) = player {
                audio::listen(app, self.link.post(Msg::Levels));
            } else {
                audio::stop_listening();
                self.st.levels = [0.0; os::audio::BANDS];
                let time = if self.motion.reduced { Duration::from_millis(1) } else { Duration::from_millis(250) };
                for s in &self.screens {
                    s.levels(&[0.0; 5], time);
                }
            }
        }
    }

    fn tick(&mut self, t: Tick) {
        match t {
            Tick::Minute => {
                self.st.now = util::local_now();
                self.dirty |= topic::CLOCK | topic::AGENDA;
                self.power();
                self.screen_time();
                // A custom picture may have moved since the picker returned.
                for path in self.st.cfg.bar.icons.values() {
                    let key = format!("custom:{path}");
                    if self.st.icons.borrow().contains_key(&key) {
                        self.to.loader.load(key, None);
                    }
                }
                self.after(Tick::Minute, (60 - self.st.now.rem_euclid(60)) as u64 * 1000 + 20);
            }
            Tick::Second => {
                if self.st.timer.as_ref().is_some_and(|t| t.paused.is_none() && t.left().is_zero()) {
                    self.timer_done();
                }
                self.dirty |= topic::TIMER | if self.shown.panel.as_ref().is_some_and(|p| p.what == What::Home) { topic::MEDIA } else { 0 };
            }
            Tick::Stats => {
                let widget = match self.shown.panel.as_ref().map(|p| &p.what) {
                    Some(What::Widget(i)) => Some(*i),
                    _ => None,
                };
                let bar = self.visible && !self.game && self.screens.iter().any(|s| s.side.shows(Island::Status));
                let disk_bar = bar && self.st.cfg.bar.visual_preset != smooth_core::config::VisualPreset::Minimal && self.st.cfg.bar.order.contains(&Island::Disk);
                let ask = StatsAsk {
                    disks: widget == Some(Island::Disk) || disk_bar,
                    disk_activity: widget == Some(Island::Disk) || disk_bar && self.st.cfg.bar.disk == DiskShows::Activity,
                    top: match widget {
                        Some(Island::Memory) => Some(true),
                        Some(Island::Cpu) => Some(false),
                        _ => None,
                    },
                };
                let _ = self.to.stats.send(ask);
            }
            Tick::Pill => {
                let now = Instant::now();
                if self.st.toast.as_ref().is_some_and(|t| t.until <= now) {
                    self.st.toast = None;
                }
                if self.st.code.as_ref().is_some_and(|c| c.until <= now) {
                    self.st.code = None;
                    if self.soft && self.panel() == Some(&What::Code) {
                        self.close(false);
                    }
                }
                self.shot_expires();
                self.dirty |= topic::PILL | topic::NOTES;
            }
            Tick::Paste => self.go_on_pasting(),
            Tick::Land => self.land(),
            Tick::Level => self.level(),
            Tick::Windows => {
                self.windows();
                self.look_around();
            }
            Tick::Passing => {
                if let Some(p) = self.passing.take() {
                    let ours = self.screens.iter().any(|s| s.input == p.holder);
                    if ours && wins::foreground() == p.holder && self.shown.panel.is_none() && wins::exists(p.before) {
                        wins::activate(p.before);
                    }
                }
            }
            Tick::Haul => self.haul(),
            Tick::WidgetDrag => self.widget_escape(false),
            Tick::DesktopEdit => self.desktop_tick(),
            Tick::Explorer => self.style_explorer(),
            Tick::Genie => self.genie_tick(),
            Tick::Look => {
                self.look_around();
                self.after(Tick::Look, 2000);
            }
            Tick::Cover => {
                if self.run.replaces_taskbar(&self.st.cfg) {
                    taskbar::cover_again();
                }
            }
            Tick::Tip => self.show_tip(),
            Tick::Unhover => {
                if self.soft {
                    self.close(false);
                }
            }
            Tick::Reveal => {
                if let Some((id, e)) = self.pending_edge.take().filter(|(id, e)| self.screens.iter().any(|s| s.m.id == *id && self.hidden_edge(s) == Some(*e))) {
                    self.revealed = Some((id, e));
                    self.look_around();
                }
            }
            Tick::Hop => self.hop(),
            Tick::Switcher => self.open_switcher(),
            Tick::Apps => {
                self.apps_at = None;
                self.refresh_apps();
                if let Some(ms) = self.apps_again.pop() {
                    self.after(Tick::Apps, ms);
                }
            }
            Tick::Files => {
                let q = self.st.draft(Field::Search).trim().to_string();
                if matches!(self.panel(), Some(What::Start(Launcher::Start | Launcher::Spotlight))) && self.st.cfg.search.files && q.chars().count() >= 2 {
                    jobs::files(&self.link, q, self.st.revision);
                }
            }
            Tick::Towns => {
                let q = self.st.draft(Field::Town).trim().to_string();
                if q.chars().count() >= 2 {
                    jobs::towns(&self.link, &q);
                }
            }
            Tick::Rescan => {
                let cmd = match self.panel() {
                    Some(What::Quick(Quick::Wifi)) => net::Cmd::Scan,
                    Some(What::Quick(Quick::Bluetooth)) => net::Cmd::Devices,
                    _ => return,
                };
                let _ = self.to.net.send(cmd);
                self.after(Tick::Rescan, 10_000);
            }
            Tick::Weather => {
                if let Some(t) = &self.st.cfg.weather.town {
                    jobs::weather(&self.link, t);
                    self.after(Tick::Weather, 30 * 60_000);
                }
            }
            Tick::Calendars => {
                let urls = self.st.cfg.feeds.calendars.clone();
                if !urls.is_empty() {
                    jobs::calendars(&self.link, urls);
                    self.after(Tick::Calendars, 30 * 60_000);
                }
            }
            Tick::Developer => {
                if self.visible && !self.game && self.panel() == Some(&What::Widget(Island::Developer)) && !self.st.developer_busy {
                    self.st.developer_busy = true;
                    if self.st.developer.projects.is_empty() && self.st.developer.widgets.is_empty() {
                        self.dirty |= topic::VIEW;
                    }
                    let link = self.link.clone();
                    util::thread("developer", move || link.send(Msg::Developer(os::developer::read())));
                }
            }
            Tick::Github => {
                if !self.st.cfg.feeds.github.is_empty() {
                    jobs::github(&self.link, &self.st.cfg.feeds.github);
                    self.after(Tick::Github, 60 * 60_000);
                }
            }
            Tick::Limits | Tick::Agents => {
                if let Some(ms) = poll_ai(&self.st.cfg, self.game, t, &self.link, &mut self.agents_at) {
                    self.after(t, ms);
                }
            }
            Tick::Update => {
                if self.st.cfg.general.updates != UpdateMode::Off {
                    self.look_for_update(false);
                    self.after(Tick::Update, LOOK);
                }
            }
            Tick::Clean if self.st.update.busy() => {}
            Tick::Clean => crate::update::clean(),
            Tick::Save => self.save(),
            Tick::Restyle => self.restyle(),
            Tick::Display => self.rebuild(),
            Tick::Trim => {
                if self.shown.panel.is_none() {
                    self.thin_out();
                    self.st.icons.borrow_mut().retain(|k, _| !k.starts_with("preview:") && !k.starts_with("wall:"));
                    self.gfx.trim();
                    util::give_back();
                }
            }
            Tick::TrayClick => {
                self.tray_click = None;
                let ours = self.screens.iter().any(|s| s.input == wins::foreground());
                if !ours && !self.soft && self.tray_menu.is_none() && self.panel().is_some_and(|p| matches!(p, What::Quick(_))) {
                    self.close(false);
                }
            }
            Tick::TrayMenu => self.tray_foreground(true),
        }
    }

    // What the system says.

    fn event(&mut self, e: Ev) {
        if self.desktop_event(&e) {
            return;
        }
        match e {
            Ev::Active(h, on) => {
                if !self.screens.iter().any(|s| s.input == h) {
                    return;
                }
                self.active = on;
                if self.tray_menu.is_some() {
                    self.tray_foreground(false);
                    return;
                }
                // The first click on an icon may bring its program forward; the second one still needs the icon.
                if !on && self.tray_click.is_some() {
                    return;
                }
                // Clicking anywhere else closes what is open. If it is on another screen, the keyboard has only gone there.
                let here = |p: &Option<Panel>| p.as_ref().is_some_and(|p| self.screen(p.monitor).is_none_or(|s| s.input == h));
                // What is in the middle of the screen is a window of its own, and stays next to the others.
                if !on && !self.soft && here(&self.shown.panel) && !matches!(self.panel(), Some(What::Settings(_) | What::Welcome(_) | What::Switcher)) {
                    self.close(false);
                } else if !on {
                    if here(&self.shown.menu) {
                        self.close_menu();
                    }
                    if matches!(self.panel(), Some(What::Settings(_) | What::Welcome(_))) {
                        // What is typed now goes elsewhere.
                        self.set_field(None);
                    }
                }
            }
            Ev::Shell(code, h) => self.shell(code, h),
            Ev::Clipboard => {
                if self.st.cfg.feeds.clipboard {
                    let _ = self.to.clips.send(());
                }
            }
            Ev::Settings(what) => {
                // SPI_SETDESKWALLPAPER
                if what == 0x14 {
                    self.wallpaper();
                }
                let look = util::system_look();
                if look != self.st.look {
                    self.st.look = look;
                    self.look();
                    self.restyle();
                    self.wallpaper();
                }
                self.after(Tick::Display, 400);
            }
            Ev::Display => self.after(Tick::Display, 400),
            Ev::Resumed => {
                self.after(Tick::Display, 800);
                self.after(Tick::Minute, 0);
                for t in [Tick::Weather, Tick::Calendars, Tick::Github] {
                    self.later(t, 8000);
                }
                let _ = self.to.net.send(net::Cmd::Refresh);
                self.power();
                self.refresh_power();
            }
            Ev::Visible(on) => {
                self.screen_time();
                self.visible = on;
                self.dirty |= topic::CLOCK;
            }
            Ev::Power => {
                if self.power() {
                    self.refresh_power();
                }
            }
            Ev::Explorer => {
                // A new taskbar knows nothing about the old one, nor about our strips.
                if self.run.replaces_taskbar(&self.st.cfg) {
                    taskbar::cover_again();
                    self.after(Tick::Cover, 1500);
                }
                for s in &mut self.screens {
                    s.forget_strip();
                }
                self.reserve();
            }
            Ev::Strip => {
                for s in &mut self.screens {
                    s.check_strip(&self.st);
                }
            }
            Ev::Ending => {
                self.screen_time();
                self.save();
            }
            Ev::ClickThrough => self.toggle_click_through(Through::Shortcut),
            Ev::Call(Call::Quit) => self.quit(),
            Ev::Call(Call::Show) => self.open(What::Settings(Page::General), None, None),
            Ev::Drop(h, files, text) => self.dropped(h, files, text),
            Ev::Drag(h, at) => self.dragged(h, at),
            Ev::Ask(h, n, a) => self.asked(h, n, a),
            e => self.input(e),
        }
    }

    fn shell(&mut self, code: u32, h: isize) {
        const ACTIVATED: [u32; 2] = [4, 0x8004];
        const FLASH: u32 = 0x8006;
        if code == FLASH && self.pass_to(h) {
            return;
        }
        if code == FLASH {
            if self.st.cfg.bar.attention && h != self.st.active && self.st.attention.insert(h) {
                self.dirty |= topic::APPS;
                if let Some(id) = self.st.owner.get(&h).cloned() {
                    self.poke(&id, Poke::Attention);
                }
            }
            return;
        }
        if ACTIVATED.contains(&code) {
            self.activated();
            for s in &self.screens {
                // A tray app's own popup must be free to appear over Quick settings.
                if !self.tray_menu.as_ref().is_some_and(|menu| menu.input == s.input) {
                    s.raise();
                }
            }
        }
        self.after(Tick::Windows, 40);
    }
    /// Something is about to be started: its window is to have the keyboard.
    pub fn expect(&mut self) {
        let known = self.st.wins.iter().filter(|w| !w.minimized).map(|w| w.hwnd).collect();
        let holder = wins::foreground();
        self.passing = Some(Passing { holder, before: self.before, known });
        // Started from the bar, the keyboard is with another program, where somebody may go on typing.
        let ours = self.screens.iter().any(|s| s.input == holder);
        self.later(Tick::Passing, if ours { 15_000 } else { 5000 });
        wins::let_forward();
    }
    /// This is the window that was started, or one that wants to come forward and may not.
    fn pass_to(&mut self, h: isize) -> bool {
        let Some(p) = self.passing.take() else { return false };
        self.cancel(Tick::Passing);
        // Somebody else has the keyboard by now, most likely the right one.
        let still = wins::foreground() == p.holder && h != p.holder;
        if still {
            wins::activate(h);
        }
        still
    }
    fn icon_slot(id: &str) -> Slot {
        if id == SAMPLE {
            Slot::Sheet
        } else {
            Slot::Bar(Island::Apps)
        }
    }
    pub fn poke(&mut self, id: &str, p: Poke) -> bool {
        if matches!(p, Poke::Focus | Poke::Dip | Poke::Attention) {
            self.stop_hop(id);
        }
        let mut ok = true;
        for s in &mut self.screens {
            if id == SAMPLE || s.side.shows(Island::Apps) || p == Poke::Settle {
                let result = s.with(&self.st, self.motion, Self::icon_slot(id), |cx, s| s.page.poke(cx, id, p));
                ok &= !matches!(result, Some(Err(_)));
            }
        }
        ok
    }
    pub fn starts(&mut self, id: &str) -> u64 {
        self.ticket = self.ticket.wrapping_add(1);
        let task = self.st.tasks.iter().find(|t| t.id == id);
        let launch = Launch::new(self.ticket, task, self.st.cfg.bar.max_hops, Instant::now());
        self.starting.insert(id.into(), launch);
        self.hop();
        self.ticket
    }
    fn schedule_hop(&mut self) {
        self.cancel(Tick::Hop);
        if let Some(due) = self.starting.values().map(|l| l.due).min() {
            self.at(Tick::Hop, due);
        }
    }
    pub fn stop_hop(&mut self, id: &str) {
        if self.starting.remove(id).is_some() {
            self.poke(id, Poke::Settle);
            self.schedule_hop();
        }
    }
    fn stop_hops(&mut self) {
        for id in std::mem::take(&mut self.starting).keys() {
            self.poke(id, Poke::Settle);
        }
        self.cancel(Tick::Hop);
    }
    fn hop(&mut self) {
        let now = Instant::now();
        let cycle = self.motion.launch_hop(self.st.cfg.launch_bounce()).div_f32(self.st.cfg.bar.bounce_speed);
        let mut list = std::mem::take(&mut self.starting);
        list.retain(|id, l| {
            let visible = self.screens.iter().any(|s| (id == SAMPLE || s.side.shows(Island::Apps)) && s.surface(Self::icon_slot(id)).is_some_and(|f| f.page.has_icon(id)));
            let waiting = id == SAMPLE || l.waiting(self.st.tasks.iter().find(|t| t.id == *id));
            let Some(p) = l.advance(now, cycle, visible, waiting) else { return true };
            if p != Poke::Settle && self.poke(id, p) {
                return true;
            }
            self.poke(id, Poke::Settle);
            false
        });
        self.starting = list;
        self.schedule_hop();
    }
    /// Another window came to the front.
    fn refresh_menu(&mut self) {
        use smooth_core::config::VisualPreset;
        self.st.app_menu.clear();
        let cfg = &self.st.cfg;
        if cfg.bar.visual_preset == VisualPreset::MacBookPro || cfg.bar.visual_preset == VisualPreset::Custom && cfg.menu.active_app {
            jobs::app_menu(&self.link, self.st.active, None);
        }
    }
    fn activated(&mut self) {
        let h = wins::root_owner(wins::foreground());
        if self.screens.iter().any(|s| s.input == h) || h == 0 {
            return;
        }
        if self.st.active != h {
            self.screen_time();
            self.st.active = h;
            self.refresh_menu();
            self.st.attention.remove(&h);
            self.dirty |= topic::APPS;
        }
        self.used.0 = self.st.owner.get(&h).cloned().unwrap_or_default();
    }

    pub fn message(&mut self, m: Msg) {
        let st = &mut self.st;
        match m {
            Msg::AppMenu(h, items) => {
                if st.active == h && wins::foreground() == h {
                    st.app_menu = items;
                    self.dirty |= topic::APPS;
                }
            }
            Msg::FolderIcons(success) => {
                self.st.blue_folders = crate::folder_icon::enabled();
                if success {
                    self.say("File Explorer", tr("Reopen folders to refresh icons"));
                }
                self.dirty |= topic::VIEW;
            }
            Msg::LaunchFailed(id, ticket) => {
                if self.starting.get(&id).is_some_and(|l| l.ticket == ticket) {
                    self.stop_hop(&id);
                }
            }
            Msg::Key(k) => self.key(k),
            Msg::Players(players) => {
                st.players = players;
                self.dirty |= topic::PLAYERS;
            }
            Msg::Track(t) => {
                let new = t.as_ref().and_then(|t| t.cover.clone());
                match new {
                    Some(p) => {
                        if !st.cover.as_ref().is_some_and(|c| std::sync::Arc::ptr_eq(&c.0, &p)) {
                            let tint = smooth_core::color::accent(&p.rgba());
                            st.cover = Some((p.clone(), Bitmap::new(p.w, p.h, p.bgra.clone()), tint));
                        }
                    }
                    None => st.cover = None,
                }
                st.track = t;
                self.dirty |= topic::MEDIA;
            }
            Msg::Levels(v) => {
                let playing = st.track.as_ref().is_some_and(|t| t.playing);
                let Some(v) = active_levels(self.listening.is_some(), playing, v) else { return };
                st.levels = v;
                let flat = v == [0.0; os::audio::BANDS];
                for s in self.screens.iter().filter(|s| flat || s.has_wave()) {
                    s.levels(&v, Duration::from_millis(60));
                }
            }
            Msg::Sound(s) => {
                // While a slider is being dragged it knows better.
                let mine = matches!(&self.grab, crate::input::Grab::Slide(Slide::Volume | Slide::App(_), ..));
                if !mine && st.sound != s {
                    let turned = st.sound.device == s.device && (st.sound.volume, st.sound.muted) != (s.volume, s.muted);
                    st.sound = s;
                    self.dirty |= topic::SOUND;
                    if turned && self.bubble.1.volume(Instant::now()) {
                        self.instead_of_bubble();
                    }
                }
            }
            Msg::Net(n) => {
                if st.net != n {
                    st.net = n;
                    self.dirty |= topic::NET;
                }
            }
            Msg::Screens(v) => {
                if !matches!(&self.grab, crate::input::Grab::Slide(Slide::Brightness(_), ..)) {
                    st.screens = v;
                    self.dirty |= topic::SOUND;
                }
            }
            Msg::Schemes((mode, plans)) => {
                if (st.mode, &st.plans) != (mode, &plans) {
                    (st.mode, st.plans) = (mode, plans);
                    self.dirty |= topic::POWER;
                }
            }
            Msg::InUse(v) => {
                st.in_use = v;
                self.dirty |= topic::PRIVACY;
            }
            Msg::Notes(e) => self.notes(e),
            Msg::Tray(e) => self.tray(e),
            Msg::Windows(wins::Change::Minimize(h)) => {
                self.minimizing(h);
                self.after(Tick::Windows, 40);
            }
            Msg::Windows(wins::Change::List) => self.after(Tick::Windows, 40),
            Msg::Windows(wins::Change::Foreground) => {
                self.tray_foreground(false);
                if self.game {
                    self.after(Tick::Windows, 40);
                }
            }
            Msg::Windows(wins::Change::Moved) => self.after(Tick::Look, 60),
            Msg::Windows(wins::Change::Bubble(h)) => {
                self.bubble.0 = h;
                if self.bubble.1.window(Instant::now()) {
                    self.instead_of_bubble();
                }
            }
            Msg::Windows(wins::Change::Taskbar) => {
                if self.run.replaces_taskbar(&st.cfg) {
                    taskbar::cover();
                    self.after(Tick::Cover, 300);
                }
            }
            Msg::Stats(s, top) => {
                st.cpu.push_back(s.cpu);
                st.traffic.push_back((s.down as f32, s.up as f32));
                while st.cpu.len() > 60 {
                    st.cpu.pop_front();
                }
                while st.traffic.len() > 60 {
                    st.traffic.pop_front();
                }
                st.stats = s;
                if let Some(t) = top {
                    st.top = t;
                }
                self.dirty |= topic::STATS;
            }
            Msg::Copied(c) => self.copied(c),
            Msg::Dragged => self.drag_on(),
            Msg::Taken(yes) => self.taken(yes),
            Msg::Icon(k, p) => {
                // Whatever is still in use will be asked for again.
                if st.icons.borrow().len() > 500 {
                    st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
                }
                st.icons.borrow_mut().remove(&format!("mono:{k}"));
                st.icons.borrow_mut().insert(k, p.map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                self.dirty |= topic::ICONS;
            }
            Msg::Apps(v) => {
                if st.apps == v {
                    return;
                }
                let gone: Vec<String> = st.apps.iter().map(|a| a.id.clone()).filter(|id| !v.iter().any(|a| a.id == *id)).collect();
                if !gone.is_empty() {
                    let mut icons = st.icons.borrow_mut();
                    for id in &gone {
                        icons.remove(id);
                    }
                    self.dirty |= topic::ICONS;
                }
                st.apps = v;
                self.mend_pins();
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH;
            }
            Msg::AppsChanged => {
                self.apps_changed(1200);
            }
            Msg::Uninstalled(_, name, Err(e)) => self.say(&format!("{}: {name}", tr("That did not work")), &e),
            Msg::Uninstalled(id, name, Ok(())) => {
                st.apps.retain(|a| a.id != id);
                st.icons.borrow_mut().remove(&id);
                let start = st.cfg.bar.start_pins.clone().filter(|v| v.contains(&id));
                let bar = Some(st.pins().to_vec()).filter(|v| v.contains(&id));
                if start.is_some() || bar.is_some() {
                    let without = |v: Vec<String>| v.into_iter().filter(|p| *p != id).collect::<Vec<_>>();
                    let (start, bar) = (start.map(without), bar.map(without));
                    self.set(|c| {
                        c.bar.start_pins = start.or(c.bar.start_pins.take());
                        c.bar.pins = bar.or(c.bar.pins.take());
                    });
                }
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH | topic::ICONS;
                // Its shortcut may go a moment later, so rescan once it has settled.
                self.apps_changed(2000);
                self.say(&tr("{} is uninstalled").replace("{}", &name), "");
            }
            Msg::Pins(v) => {
                st.taskbar_pins = v.iter().map(|p| p.id.clone()).collect();
                st.shortcuts = v;
                self.mend_pins();
                self.windows();
            }
            Msg::Name(exe, name) => {
                st.names.insert(exe, name);
                self.dirty |= topic::APPS | topic::STATS;
            }
            Msg::Recent(v) => {
                if st.cfg.search.recent {
                    st.recent = v;
                }
                self.dirty |= topic::SEARCH;
            }
            Msg::Files(revision, v) => {
                if matches!(self.shown.panel.as_ref().map(|p| &p.what), Some(What::Start(_))) && crate::search::accept_files(st, revision, &v) {
                    self.dirty |= topic::SEARCH;
                }
            }
            Msg::Weather(w) => match w {
                Some(w) => {
                    st.weather = Some(w);
                    self.dirty |= topic::WEATHER;
                }
                // Perhaps there is no network yet.
                None => self.later(Tick::Weather, 60_000),
            },
            Msg::Towns(v) => {
                st.towns = v;
                self.dirty |= topic::VIEW;
            }
            Msg::Events(v) => {
                st.events = v;
                self.dirty |= topic::AGENDA;
            }
            Msg::ProjectFailed => self.say(tr("Developer"), tr("Could not open project")),
            Msg::Developer(data) => {
                st.developer_busy = false;
                if self.visible && !self.game && self.shown.panel.as_ref().is_some_and(|p| p.what == What::Widget(Island::Developer)) {
                    if st.developer != data || data.projects.is_empty() && data.widgets.is_empty() {
                        st.developer = data;
                        self.dirty |= topic::VIEW;
                    }
                    self.later(Tick::Developer, 15_000);
                }
            }
            Msg::Github(v) => {
                st.github = v;
                self.dirty |= topic::GITHUB;
            }
            Msg::Limits(accounts, found, requested) => {
                if !requested.same_sources(&st.cfg.ai) {
                    return;
                }
                if st.found.codex_since != found.codex_since {
                    // A new account's lower usage is not a reset of the previous plan.
                    self.used_up.retain(|(id, _, _), _| id != "codex");
                }
                if st.accounts != accounts || st.found != found {
                    (st.accounts, st.found) = (accounts, found);
                    self.dirty |= topic::LIMITS;
                }
                self.limits();
            }
            Msg::Release(a, asked) => self.newest(a, asked),
            Msg::Fetched(v) => {
                if st.update.busy() {
                    st.update.stage = Stage::Fetching(v);
                    self.dirty |= topic::UPDATE;
                }
            }
            Msg::ConfirmUpdate(reply) => {
                self.look_around();
                let _ = reply.send(self.can_restart_for_update());
            }
            Msg::Updated(Ok(false)) => {
                st.update.stage = Stage::Deferred;
                self.auto_pending = st.cfg.general.updates == UpdateMode::Automatic;
                self.dirty |= topic::UPDATE;
            }
            Msg::Updated(Ok(true)) => {
                st.update.stage = Stage::Ready;
                self.dirty |= topic::UPDATE;
                self.keep_timer();
                self.quit();
            }
            Msg::Updated(Err(e)) => {
                if self.panel() != Some(&What::Update) {
                    self.say(tr("That did not work"), &e);
                }
                self.st.update.stage = Stage::Failed(e);
                self.dirty |= topic::UPDATE;
            }
            Msg::Agents(now) => {
                if st.cfg.alerts.agents != Agents::Off && now != st.agents {
                    self.agents(now);
                }
            }
            Msg::Wallpaper(small, accent, blurred) => {
                st.wallpaper = Some(Bitmap::new(small.w, small.h, small.bgra));
                self.walls = blurred.into_iter().filter(|(id, _)| st.displays.contains_key(id)).map(|(id, p)| (id, Bitmap::new(p.w, p.h, p.bgra))).collect();
                let accent = accent.unwrap_or(smooth_core::color::rgb(0x7aa2f7));
                let glass = !self.walls.is_empty();
                if accent != st.accent || glass {
                    st.accent = accent;
                    self.look();
                    self.restyle();
                }
                self.dirty |= topic::WALL;
            }
            Msg::Wallpapers(v) => {
                st.wallpapers = v;
                self.dirty |= topic::WALL;
            }
            Msg::ChosenIcon(id, path) => {
                st.icons.borrow_mut().remove(&format!("custom:{path}"));
                self.dirty |= topic::ICONS;
                self.set(move |c| {
                    c.bar.icons.insert(id, path);
                });
            }
            Msg::Picked(p) => self.picked(p),
        }
    }

    // The desktop around.

    /// Everything about how it looks: language, colours, motion.
    pub fn look(&mut self) {
        let (cfg, sys) = (&self.st.cfg, self.st.look);
        smooth_core::i18n::set_language(smooth_core::i18n::resolve(&cfg.general.language, sys.language));
        smooth_core::i18n::set_typed(&util::typed_languages());
        self.gfx.shared.set_locale(smooth_core::i18n::tag());
        let dark = match cfg.look.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::Auto => sys.dark,
        };
        let accent = match cfg.look.accent.as_str() {
            "windows" => sys.accent.map(|c| smooth_core::color::readable(smooth_core::color::rgb(c))),
            c => Color::parse(c),
        };
        let accent = accent.unwrap_or(self.st.accent);
        self.motion = Motion {
            instant_panels: !cfg.bar.animate_panels,
            instant_content: !cfg.bar.animate_content,
            instant_notch: !cfg.bar.animate_notch,
            no_press: !cfg.bar.press_feedback,
            style: if cfg.look.style == MotionStyle::Calm { Style::Calm } else { Style::Springy },
            speed: match cfg.look.speed {
                MotionSpeed::Relaxed => Speed::Relaxed,
                MotionSpeed::Normal => Speed::Normal,
                MotionSpeed::Snappy => Speed::Snappy,
            },
            reduced: !sys.animations,
        };
        self.st.pal = Palette::new(dark, accent, cfg.look.tint);
        self.st.style_palette();
        if self.motion.reduced {
            self.stop_hops();
        }
    }
    /// Without transparency in Windows there is nothing to blur.
    fn solid(&self) -> bool {
        !self.st.look.transparency || self.st.cfg.look.glass == Glass::Solid
    }
    fn wallpaper_glass(&self) -> bool {
        self.st.cfg.look.glass == Glass::Wallpaper || (self.st.cfg.look.glass == Glass::Live && !util::win11())
    }
    pub fn restyle(&mut self) {
        let b = &self.st.cfg.bar;
        let dpi = self.screens.iter().map(|s| s.scale).fold(1.0, f32::max);
        let size = b.dock_icon() * dpi * if b.magnify { b.magnify_scale } else { 1.0 };
        let px = [64, 96, 128, 192, 256].into_iter().find(|&n| n as f32 >= size).unwrap_or(256);
        if crate::icons::SIZE.swap(px, Relaxed) != px {
            self.st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
        }
        let solid = self.solid();
        let use_wall = self.wallpaper_glass();
        for s in &mut self.screens {
            let wall = self.walls.get(&s.m.id).filter(|_| use_wall);
            let _ = s.restyle(&self.st, self.motion, solid, wall);
        }
        self.dirty = topic::ALL;
    }
    pub fn wallpaper(&self) {
        let v = if self.wallpaper_glass() { self.screens.iter().map(|s| (s.m.id, s.m.x, s.m.y, s.m.w, s.m.h)).collect() } else { vec![] };
        let main = self.screens.first().map_or((0, 0), |s| (s.m.x + s.m.w / 2, s.m.y + s.m.h / 2));
        jobs::wallpaper(&self.link, main, v, if self.st.cfg.bar.menu_bar() { self.st.cfg.menu.blur as usize } else { 9 });
    }

    fn monitors(&self) -> Vec<util::Monitor> {
        select_monitors(util::monitors(), self.st.cfg.bar.all_screens, self.run.screens)
    }
    fn build(&mut self) -> Result<()> {
        self.stop_hops();
        let monitors = self.monitors();
        self.walls.retain(|id, _| monitors.iter().any(|m| m.id == *id));
        if monitors.is_empty() {
            self.after(Tick::Display, 500);
            return Ok(());
        }
        self.finish_genie();
        self.desktop = Default::default();
        self.screens.clear();
        self.st.displays = monitors.iter().map(|m| (m.id, m.name.clone())).collect();
        for m in monitors {
            self.screens.push(Overlay::new(&self.gfx, &self.st, &m)?);
        }
        for s in &self.screens {
            crate::drop::accept(s.input);
        }
        self.st.monitor = self.screens.first().map_or(0, |s| s.m.id);
        self.st.main = self.st.monitor;
        self.restyle();
        // Both take a while to answer, and the panel that shows them should open complete.
        let _ = self.to.light.send(power::Cmd::Refresh);
        let _ = self.to.power.send(power::Pick::Refresh);
        Ok(())
    }
    /// Screens came, went or changed size.
    fn rebuild(&mut self) {
        let same = {
            let now = self.monitors();
            now.len() == self.screens.len() && now.iter().zip(&self.screens).all(|(a, b)| *a == b.m)
        };
        if same && !self.screens.is_empty() {
            if self.gfx.recover() {
                for s in &mut self.screens {
                    s.recover_thumbs();
                }
                self.restyle();
            } else {
                for s in &mut self.screens {
                    s.check_thumbs();
                }
            }
            for s in &mut self.screens {
                s.check_strip(&self.st);
            }
            return;
        }
        let settings = self.shown.panel.as_ref().filter(|p| matches!(p.what, What::Settings(_))).cloned();
        self.start_over();
        if let Some(p) = settings {
            self.open(p.what, Some(p.monitor), None);
        }
    }
    pub fn start_over(&mut self) {
        self.st.drop_zone = None;
        self.cancel(Tick::WidgetDrag);
        self.pending_edge = None;
        self.revealed = None;
        self.cancel(Tick::Reveal);
        (self.shown, self.hover, self.pointer, self.focus, self.switch_cursor) = (Shown::default(), None, None, None, None);
        self.grab = crate::input::Grab::None;
        self.gfx.recover();
        if self.build().is_ok() {
            if self.failed >= GIVE_BACK {
                self.take_over();
            } else {
                self.reserve();
            }
            self.failed = 0;
        } else {
            self.after(Tick::Display, 2000);
            self.failed += 1;
            if self.failed == GIVE_BACK && !self.run.trial {
                // Nothing to show, so nobody should have to do without the real one.
                keys::stop();
                tray::stop();
                taskbar::give_back(Duration::ZERO);
            }
        }
        self.wallpaper();
        self.look_around();
    }

    /// Something other than the keys has changed the volume, and Windows is about to say so.
    fn instead_of_bubble(&mut self) {
        // Whoever leaves the volume keys to Windows wants its bubble, and in a game nothing of ours is in the way.
        if keys::VOLUME.load(Relaxed) && !self.game {
            wins::hide_bubble(self.bubble.0);
            self.volume_shown();
        }
    }
    fn take_keys(&self) {
        let g = &self.st.cfg.general;
        let on = !self.run.trial && !self.game;
        let win_only = !self.run.trial && self.game && g.win_key;
        keys::WIN_ONLY.store(win_only, Relaxed);
        keys::WIN.store(on && g.win_key, Relaxed);
        let alt_tab = !self.run.trial && g.alt_tab;
        keys::ALT_TAB.store(alt_tab, Relaxed);
        keys::VOLUME.store(on && g.media_keys, Relaxed);
        // The list of Windows does the job when ours has nothing to show.
        let clips = g.clips_key && self.st.cfg.feeds.clipboard;
        keys::CLIPS.store(on && clips, Relaxed);
        keys::NOTES.store(on && self.st.cfg.home.notifications, Relaxed);
        if win_only || alt_tab || on && (g.win_key || g.media_keys || clips) {
            keys::start(self.link.post(Msg::Key));
        } else {
            keys::stop();
        }
    }
    /// Hide the taskbar, take the keys: whatever the settings say.
    pub fn take_over(&mut self) {
        self.take_keys();
        if self.run.replaces_taskbar(&self.st.cfg) {
            taskbar::hide();
            self.after(Tick::Cover, 500);
            // Better before there is a tray host of ours in between, but not at any price.
            taskbar::finish(Duration::from_millis(300));
            tray::start(self.link.post(Msg::Tray));
        } else if !self.run.trial {
            self.cancel(Tick::Cover);
            tray::stop();
            taskbar::give_back(Duration::ZERO);
            self.st.tray.clear();
        }
        self.reserve();
    }
    /// Keep maximised windows off the bar, or keep an eye on whether they reach it.
    fn reserve(&mut self) {
        let c = &self.st.cfg;
        wins::FOLLOW.store(c.bar.edges().iter().any(|e| c.bar.hiding(*e) == Hide::Covered), Relaxed);
        let on = self.run.replaces_taskbar(c);
        for s in &mut self.screens {
            s.reserve(&self.st, on);
        }
    }

    pub fn refresh_apps(&mut self) {
        if self.apps_at.is_none_or(|t| t.elapsed().as_secs() > 600) {
            self.apps_at = Some(Instant::now());
            jobs::apps(&self.link);
        }
    }
    /// Look at the apps again in `ms`, and twice more: Windows takes some seconds to put a new shortcut into its own
    /// list, or to drop one, and does not say when it has.
    fn apps_changed(&mut self, ms: u64) {
        self.apps_at = None;
        self.apps_again = vec![10_000, 4000];
        self.later(Tick::Apps, ms);
    }
    fn refresh_search(&mut self) {
        if !matches!(self.panel(), Some(What::Start(Launcher::Start | Launcher::Spotlight))) {
            return;
        }
        let q = self.st.draft(Field::Search).to_string();
        if q.trim().is_empty() {
            return;
        }
        let classic = self.panel() == Some(&What::Start(Launcher::Start));
        self.st.results = crate::search::refresh(&self.st, &q, &self.st.results, classic);
        self.st.selected = self.st.selected.min(self.st.results.len().saturating_sub(1));
    }

    /// Exchange pins that cannot be started for the apps they stand for.
    fn mend_pins(&mut self) {
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mend = |v: &[String]| smooth_core::tasks::mend(v, &st.shortcuts, &apps);
        let (bar, start) = (st.cfg.bar.pins.as_deref().map(mend), st.cfg.bar.start_pins.as_deref().map(mend));
        st.taskbar_pins = mend(&st.taskbar_pins);
        self.set(|c| (c.bar.pins, c.bar.start_pins) = (bar, start));
    }

    /// Read the list of windows and match them with apps.
    pub fn windows(&mut self) {
        let list = self.lister.list();
        if self.st.cfg.general.explorer_glass || self.st.cfg.general.explorer_compact {
            self.after(Tick::Explorer, 160);
        }
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mut owner = HashMap::new();
        for w in &list {
            let own = smooth_core::tasks::own_shortcut(&w.aumid, &st.shortcuts, &apps).map(str::to_string);
            let app = || smooth_core::tasks::match_app(&w.aumid, &w.exe, &apps).map(|i| st.apps[i].id.clone());
            let id = own.or_else(app).unwrap_or_else(|| {
                // A pinned program that is not in the app list goes by its path.
                if !w.exe.is_empty() {
                    w.exe.clone()
                } else {
                    w.aumid.clone()
                }
            });
            owner.insert(w.hwnd, id);
        }
        let pairs: Vec<(isize, String)> = list.iter().map(|w| (w.hwnd, owner[&w.hwnd].clone())).collect();
        let pins = st.pins().to_vec();
        if st.cfg.bar.pins.is_none() && self.pins_were != pins {
            // The taskbar's pins arrive after the first look at the windows, and again with better ids. An arrangement
            // of one's own is in the settings.
            smooth_core::tasks::pins_first(&mut st.order, &pins);
            self.pins_were.clone_from(&pins);
        }
        let tasks = smooth_core::tasks::arrange(&mut st.order, &pins, &pairs, &st.cfg.bar.hidden_apps);
        for id in owner.values() {
            if id.contains(":\\") && !st.apps.iter().any(|a| a.id == *id) && !st.names.contains_key(id) {
                st.names.insert(id.clone(), util::file_stem(id));
                jobs::describe(&self.link, id.clone());
            }
        }
        for t in smooth_core::tasks::opened(&st.tasks, &tasks).filter(|t| t.id.contains(":\\") && st.icons.borrow().contains_key(&t.id)) {
            // Its picture was looked for while there was no window to ask.
            self.to.loader.load(t.id.clone(), t.windows.first().copied());
        }
        if tasks != st.tasks || list != st.wins {
            self.dirty |= topic::APPS;
        }
        if st.cfg.bar.remember_closed(&st.tasks, &tasks) {
            self.unsaved.config = true;
            self.dirty |= topic::APPS;
        }
        st.attention.retain(|h| owner.contains_key(h));
        (st.wins, st.owner, st.tasks) = (list, owner, tasks);
        if !self.starting.is_empty() {
            self.hop();
        }
        if self.unsaved.config {
            self.after(Tick::Save, 400);
        }
        self.activated();
        // The last window of the app that is being looked at is gone, so there is nothing to look at.
        if matches!(self.panel(), Some(What::Windows(id)) if !self.st.owner.values().any(|o| o == id)) {
            self.close(!self.soft);
        }
        if let Some(p) = &self.passing {
            if let Some(h) = self.st.wins.iter().find(|w| !w.minimized && !p.known.contains(&w.hwnd)).map(|w| w.hwnd) {
                self.pass_to(h);
            }
        }
    }

    fn known_game(&self, front: isize) -> bool {
        let exe = self.st.wins.iter().find(|w| w.hwnd == front).map(|w| w.exe.to_lowercase()).unwrap_or_default();
        exe.contains("\\steamapps\\common\\") || self.st.cfg.games.exes.iter().any(|e| exe.ends_with(&e.to_lowercase())) || wins::listed_game(&exe)
    }

    /// Step aside on screens where something covers everything; respect the Start and switcher preferences in games.
    pub fn look_around(&mut self) {
        let foreground = wins::foreground();
        // Start takes focus from the game. Keep checking the window it will return to.
        let front = if self.game && self.panel().is_some() && self.before != 0 && self.screens.iter().any(|s| s.input == foreground) { self.before } else { foreground };
        let mut covered: Vec<isize> = vec![];
        self.reached.clear();
        for s in &self.screens {
            for &edge in self.st.cfg.bar.edges() {
                if self.st.cfg.bar.hiding(edge) == Hide::Covered && self.st.wins.iter().any(|w| !w.minimized && wins::reaches(w.hwnd, s.m.id, s.area(&self.st, edge))) {
                    self.reached.push((s.m.id, edge));
                }
            }
            // What is in front on that screen decides, not only what has the keyboard.
            let top = self.st.wins.iter().find(|w| w.monitor == s.m.id && !w.minimized).map(|w| w.hwnd);
            if [Some(front), top].into_iter().flatten().any(|h| wins::fullscreen(h) == Some(s.m.id)) {
                covered.push(s.m.id);
            }
        }
        let front_is_game = !covered.is_empty() && (wins::fullscreen(front).is_some() && self.known_game(front) || wins::game_running());
        let front_is_shell_overlay = self.game && !front_is_game && wins::shell_overlay(front);
        let game = step_aside_game(self.st.cfg.games.step_aside, self.game, !covered.is_empty(), front_is_game, front_is_shell_overlay);
        if game != self.game {
            self.game = game;
            if game {
                self.cancel(Tick::Agents);
                self.cancel(Tick::Limits);
                self.close(false);
                self.take_keys();
            } else {
                self.take_over();
                self.after(Tick::Limits, 0);
                self.after(Tick::Agents, 0);
            }
            for s in &self.screens {
                s.vanish(game);
            }
            self.dirty |= topic::CLOCK;
        }
        if let Some((m, edge)) = self.revealed {
            // Shown by the pointer at the edge; hidden again once the pointer is elsewhere.
            let near = !covered.contains(&m) && self.screens.iter().any(|s| s.m.id == m && self.near(s, edge));
            let busy = self.shown.panel.is_some() || self.shown.menu.is_some() || !matches!(self.grab, crate::input::Grab::None) || self.in_tray_menu();
            if covered.contains(&m) || !near && !busy {
                self.revealed = None;
            } else {
                self.after(Tick::Look, 400);
            }
        }
        self.covered = covered;
        if self.auto_pending && self.can_restart_for_update() {
            self.fetch_update(true);
        }
        // The settings stay open next to other windows, but not on top of a video.
        if self.shown.panel.as_ref().is_some_and(|p| matches!(p.what, What::Settings(_)) && wins::fullscreen(front) == Some(p.monitor)) {
            self.close(false);
        }
        self.aside();
    }
    /// Show as much of the bar on each screen as is wanted there.
    pub fn aside(&mut self) {
        for n in 0..self.screens.len() {
            let id = self.screens[n].m.id;
            let full = self.covered.contains(&id) || self.game && self.covered.is_empty();
            self.screens[n].keep_off(&self.st, full);
            let s = &self.screens[n];
            let b = &self.st.cfg.bar;
            let away = |e| full || b.hiding(e) == Hide::Always || self.reached.contains(&(id, e));
            let menu_edge = b.edge_for(Island::Status);
            let dock_edge = b.edge_for(Island::Apps);
            if !full && self.revealed.is_none() {
                self.revealed = b.edges().iter().copied().find(|e| away(*e) && s.side.shows(if b.dock(*e) { Island::Apps } else { Island::Status }) && self.near(s, *e)).map(|e| (id, e));
            }
            let flying = !full && self.genie.as_ref().is_some_and(|g| g.monitor == id);
            let panel = self.shown.panel.as_ref().filter(|p| p.monitor == id).map(|p| in_the_middle(&p.what));
            let cargo = self.shown.cargo.as_ref().is_some_and(|c| s.concerns(c)) || self.taking.as_ref().is_some_and(|t| s.touches(t.size, t.at));
            let menu = self.shown.menu.as_ref().is_some_and(|p| p.monitor == id);
            // A screenshot preview can float above the pill while the other islands stay hidden.
            let shot = panel.is_some() && self.panel() == Some(&What::Shot);
            // Nor does the pill, while it is pointed at.
            let pointed = matches!(s.side, Side::Pill | Side::DockPill) && matches!(self.hover, Some((w, Slot::Bar(Island::Pill), _)) if w == s.input);
            let used = panel == Some(false) && !shot || panel.is_none() && menu;
            let dock_used = matches!(self.panel(), Some(What::Windows(_) | What::Widget(Island::Apps)))
                || b.floating_panels && matches!(self.panel(), Some(What::Start(_)))
                || self.shown.menu.as_ref().is_some_and(|m| matches!(m.what, What::Menu(Menu::App(_) | Menu::Icon(_) | Menu::Explorer | Menu::Power)));
            let side = Side::of(Scene {
                away: away(menu_edge),
                revealed: (!full && self.revealed == Some((id, menu_edge))) || (flying && !b.dual_bar()),
                used: used && (!b.dual_bar() || !dock_used),
                middle: panel == Some(true) || cargo || self.shown.picker.as_ref().is_some_and(|p| p.monitor == id),
                news: pointed || shot || self.news(full),
            });
            let side = if b.dual_bar() { side.split(flying || !away(dock_edge) || !full && self.revealed == Some((id, dock_edge)) || used && dock_used) } else { side };
            if s.side != side {
                let from = self.along(&self.screens[n]);
                self.screens[n].step_aside(&self.st, self.motion, side, from);
                self.dirty |= topic::CLOCK;
            }
            if pointed || self.revealed.is_some() {
                self.after(Tick::Look, 400);
            }
        }
    }
    /// Has the pill something to say that is worth coming out for? Over a video only the volume is.
    fn news(&self, full: bool) -> bool {
        let (st, now) = (&self.st, Instant::now());
        let secs = Duration::from_secs(st.cfg.alerts.seconds as u64);
        // A code is offered for longer than anyone wants the pill in the way.
        let code = st.code.as_ref().is_some_and(|c| c.until > now && (c.copied || c.until - now + secs > CODE));
        let shot = st.shot.is_some_and(|s| s.until > now);
        st.volume_until.is_some_and(|t| t > now) || !full && (shot || st.toast.as_ref().is_some_and(|t| t.until > now) || code)
    }
    /// Where the pointer is on the desktop. Automatic checks only pretend to have one.
    pub fn pointer(&self) -> (i32, i32) {
        if self.run.hands_off {
            self.last
        } else {
            util::cursor()
        }
    }
    /// How far the pointer is from the edge the bar is at, if it is on that screen.
    fn depth(&self, s: &Overlay, edge: Edge) -> Option<i32> {
        use smooth_core::config::DockEdge;
        let (x, y) = self.pointer();
        let m = &s.m;
        (util::monitor_at(x, y) == m.id).then(|| match (edge, self.st.cfg.bar.dock_edge) {
            (Edge::Top, _) => y - m.y,
            (_, DockEdge::Left) => x - m.x,
            (_, DockEdge::Right) => m.x + m.w - x,
            _ => m.y + m.h - y,
        })
    }
    /// Where along the bar the pointer is, if it is on that screen.
    fn along(&self, s: &Overlay) -> Option<f32> {
        let (x, y) = self.pointer();
        (util::monitor_at(x, y) == s.m.id).then(|| s.point(x - s.m.x, 0).0)
    }
    pub fn at_edge(&self, s: &Overlay, e: Edge) -> bool {
        self.depth(s, e).is_some_and(|d| (d as f32) <= (6.0 * s.scale).max(4.0))
    }
    pub fn hidden_edge(&self, s: &Overlay) -> Option<Edge> {
        if self.st.click_through || self.game || self.covered.contains(&s.m.id) {
            return None;
        }
        let b = &self.st.cfg.bar;
        b.edges().iter().copied().find(|e| !s.side.shows(if b.dock(*e) { Island::Apps } else { Island::Status }) && self.at_edge(s, *e))
    }
    fn near(&self, s: &Overlay, e: Edge) -> bool {
        self.depth(s, e).is_some_and(|d| (d as f32) < (crate::layout::strip(&self.st, s.m.id, e) + 22.0) * s.scale)
    }

    fn power(&mut self) -> bool {
        let before = self.st.battery;
        let b = power::battery();
        if b != before {
            self.st.battery = b;
            self.dirty |= topic::POWER;
        }
        power_source_changed(before, b)
    }
    fn refresh_power(&mut self) {
        let _ = self.to.power.send(power::Pick::Refresh);
        let _ = self.to.light.send(power::Cmd::Refresh);
    }
    /// Give the time since the last look to the app that was in front, unless nobody was there.
    fn screen_time(&mut self) {
        let now = util::now();
        let secs = now - self.used.1;
        self.used.1 = now;
        if self.visible && (1..=300).contains(&secs) && util::idle_seconds() < 180 && !self.used.0.is_empty() {
            let id = self.used.0.clone();
            self.st.screen.add(self.st.today(), &id, secs);
            self.unsaved.screen = true;
            self.after(Tick::Save, 60_000);
            self.dirty |= topic::SCREEN;
        }
    }

    // Panels.

    pub fn panel(&self) -> Option<&What> {
        self.shown.panel.as_ref().map(|p| &p.what)
    }
    /// The screen to open something on when nobody said which.
    pub fn here(&self) -> isize {
        let (x, y) = util::cursor();
        let m = util::monitor_at(x, y);
        if self.screens.iter().any(|s| s.m.id == m) {
            m
        } else {
            self.st.monitor
        }
    }
    pub fn screen(&self, id: isize) -> Option<&Overlay> {
        self.screens.iter().find(|s| s.m.id == id)
    }

    /// Open a panel. `from`: what it belongs to; found out when not given.
    pub fn open(&mut self, what: What, monitor: Option<isize>, from: Option<Rect>) {
        self.desktop.end_edit();
        if what != What::Settings(Page::ThemeEditor) {
            self.cancel_editor();
        }
        self.st.preview = None;
        self.clear_tray_menu();
        self.close_menu();
        self.cancel(Tick::Unhover);
        // A screen that has just lost its bar cannot show anything.
        let monitor = monitor.filter(|m| self.screen(*m).is_some()).unwrap_or_else(|| match &self.shown.panel {
            Some(p) => p.monitor,
            None => self.here(),
        });
        let island = match &what {
            What::Widget(i) => *i,
            What::Weather | What::Quick(_) => Island::Status,
            What::Start(_) if self.st.cfg.bar.floating_panels => Island::Apps,
            What::Windows(_) => Island::Apps,
            _ => Island::Pill,
        };
        let from = from.or_else(|| {
            let s = self.screen(monitor)?;
            let bar = s.panel_anchor(island)?;
            if !self.st.cfg.bar.floating_panels || crate::overlay::panel_owner(&what).is_none() {
                return Some(bar.rect);
            }
            // Keyboard shortcuts and deeper Quick settings pages use the same button as a click.
            let find = |target: &What| bar.page.out.spots.iter().find(|b| matches!(&b.act, Act::Toggle(w) if w == target));
            let button = find(&what).or_else(|| if matches!(what, What::Quick(_)) { find(&What::Quick(Quick::Main)) } else { None });
            Some(button.map_or(bar.rect, |b| b.r.offset(bar.rect.x, bar.rect.y)))
        });
        if self.game && matches!(what, What::Start(_) | What::Switcher) {
            if let Some(screen) = self.screen(monitor) {
                screen.vanish(false);
            }
        }
        let fresh = self.panel() != Some(&what);
        let was = std::mem::take(&mut self.soft);
        self.shown.panel = Some(Panel { what: what.clone(), monitor, from: from.unwrap_or(rect(0.0, 0.0, 0.0, 0.0)) });
        self.passing = None;
        self.shown.tip = None;
        self.st.monitor = monitor;
        self.focus = None;
        self.set_field(None);
        if fresh {
            self.switch_cursor = matches!(what, What::Switcher).then(|| self.pointer());
        }
        if fresh || was {
            self.prepare(&what);
        }
        self.dirty |= topic::VIEW;
        // A game can keep recentering the pointer until it loses foreground focus.
        let switcher = what == What::Switcher;
        if !self.run.hands_off && (!switcher || self.game || wins::fullscreen(wins::foreground()).is_some() || win::cursor_confined()) {
            if let Some(h) = self.screen(monitor).map(|s| s.input) {
                let front = wins::foreground();
                if front != h {
                    if !self.screens.iter().any(|s| s.input == front) {
                        self.before = front;
                    }
                    win::focus(h);
                }
                if switcher && wins::foreground() == h {
                    win::release_cursor();
                    self.switch_cursor = Some(self.pointer());
                }
            }
        }
    }
    /// Open by pointing: no keyboard, and it leaves with the pointer.
    pub fn open_soft(&mut self, what: What, monitor: isize, from: Rect) {
        self.shown.panel = Some(Panel { what, monitor, from });
        self.shown.tip = None;
        self.soft = true;
        self.dirty |= topic::VIEW;
    }
    /// Have ready what a panel is going to show.
    fn prepare(&mut self, w: &What) {
        self.st.mixer = false;
        let watch = matches!(w, What::Quick(Quick::Sound));
        let _ = self.to.audio.send(audio::Cmd::Watch(watch));
        match w {
            What::Start(mode) => {
                self.st.revision += 1;
                self.st.drafts.insert(Field::Search, TextBox::default());
                (self.st.results, self.st.selected) = (vec![], 0);
                self.set_field(Some(Field::Search));
                self.refresh_apps();
                if *mode == Launcher::Start && self.st.cfg.search.recent {
                    jobs::recent(&self.link);
                }
            }
            What::Clips => self.open_clips(),
            What::Home => {
                self.st.day = self.st.today();
                self.st.now = util::local_now();
            }
            What::Quick(q) => {
                let _ = self.to.power.send(power::Pick::Refresh);
                let _ = self.to.light.send(power::Cmd::Refresh);
                match q {
                    Quick::Wifi | Quick::Bluetooth => {
                        self.forget_password();
                        self.after(Tick::Rescan, 0);
                    }
                    Quick::Main => {
                        let _ = self.to.net.send(net::Cmd::Refresh);
                    }
                    _ => {}
                }
            }
            What::Update if self.st.update.release.is_none() => self.look_for_update(true),
            What::Widget(Island::Wallpaper) => jobs::wallpapers(&self.link),
            What::Widget(Island::Ai) => self.after(Tick::Limits, 0),
            What::Widget(Island::Notes) if matches!(self.st.memo_view, MemoView::Write(_)) => self.set_field(Some(Field::Memo)),
            What::Widget(Island::ScreenTime) => {
                self.st.screen_day = 0;
                self.screen_time();
            }
            What::Widget(Island::Memory | Island::Cpu | Island::Disk | Island::Network) => {
                self.st.top.clear();
                self.later(Tick::Stats, 0);
            }
            What::Settings(_) => {
                if *w == What::Settings(Page::ThemeEditor) && self.st.editor.is_none() {
                    self.st.editor = Some(smooth_core::themes::Session::new(&self.st.cfg));
                    self.st.drafts.remove(&Field::ThemeName);
                }
                let c = &self.st.cfg;
                for &i in &c.bar.order {
                    let label = c.menu.widgets.get(&i).map_or("", |style| style.label.as_str());
                    self.st.drafts.insert(Field::WidgetLabel(i), TextBox::new(label));
                }
                for (f, t) in [(Field::Name, &c.general.name), (Field::Font, &c.look.font), (Field::Github, &c.feeds.github)] {
                    self.st.drafts.insert(f, TextBox::new(t));
                }
                self.st.autostart = crate::install::autostart();
                self.st.blue_folders = crate::folder_icon::enabled();
                self.st.claude_ready = matches!(w, What::Settings(Page::Ai)) && c.ai.claude && crate::install::claude_ready();
            }
            _ => {}
        }
    }
    /// Close what is open. `back`: return the keyboard to whoever had it.
    pub fn close(&mut self, back: bool) {
        self.cancel_editor();
        self.st.preview = None;
        self.clear_tray_menu();
        self.close_menu();
        self.shown.tip = None;
        let Some(p) = self.shown.panel.take() else { return };
        if p.what == What::Switcher {
            self.clear_switch();
        }
        self.commit_field();
        self.set_field(None);
        self.forget_password();
        if matches!(p.what, What::Welcome(_)) && !self.st.cfg.general.welcomed {
            self.set(|c| c.general.welcomed = true);
        }
        let _ = self.to.audio.send(audio::Cmd::Watch(false));
        self.focus = None;
        self.soft = false;
        self.switch_cursor = None;
        self.dirty |= topic::VIEW;
        self.later(Tick::Trim, 5000);
        let mine = wins::foreground();
        if back && self.before != 0 && self.screens.iter().any(|s| s.input == mine) {
            // The window that was in front may be the one that was just closed.
            let next = Some(self.before).filter(|w| wins::exists(*w)).or_else(|| self.st.wins.iter().find(|w| !w.minimized && wins::exists(w.hwnd)).map(|w| w.hwnd));
            if let Some(w) = next {
                wins::activate(w);
            }
        }
        self.before = 0;
        if self.game {
            if let Some(screen) = self.screen(p.monitor) {
                screen.vanish(true);
            }
        }
    }
    pub fn forget_password(&mut self) {
        self.st.wifi_ask = None;
        self.st.drafts.remove(&Field::WifiPassword);
    }
    pub fn close_menu(&mut self) {
        if self.shown.menu.take().is_some() {
            self.focus = None;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_menu(&mut self, what: What, monitor: isize, x: f32, y: f32) {
        self.clear_tray_menu();
        self.shown.tip = None;
        self.cancel(Tick::Tip);
        self.focus = None;
        self.shown.menu = Some(Panel { what, monitor, from: rect(x, y, 0.0, 0.0) });
        self.dirty |= topic::VIEW;
        if !self.run.hands_off {
            if let Some(h) = self.screen(monitor).map(|s| s.input) {
                if wins::foreground() != h {
                    self.before = wins::foreground();
                    win::focus(h);
                }
            }
        }
    }
    /// Whether this is already open, in any of its variants.
    pub fn is_open(&self, w: &What, monitor: isize) -> bool {
        self.shown.panel.as_ref().is_some_and(|p| p.monitor == monitor && (p.what == *w || matches!((&p.what, w), (What::Quick(_), What::Quick(_)))))
    }

    // Things that happen to the user.

    fn notes(&mut self, e: notify::Event) {
        if self.to.notes.is_none() {
            // Read before they were switched off.
            return;
        }
        match e {
            notify::Event::Denied => self.st.notes_denied = true,
            notify::Event::All(v, new) => {
                self.st.notes_denied = false;
                self.st.notes = v;
                // Pictures of people go when their messages do.
                let notes = &self.st.notes;
                self.st.icons.borrow_mut().retain(|k, _| k.strip_prefix(FACE).is_none_or(|p| notes.iter().any(|n| n.face.as_ref().is_some_and(|f| f.path == p))));
                let fresh: Vec<_> = self.st.notes.iter().filter(|n| new.contains(&n.id) && !self.st.cfg.alerts.muted.contains(&n.aumid)).cloned().collect();
                for n in fresh.into_iter().rev() {
                    self.toast(n);
                }
            }
        }
        self.dirty |= topic::NOTES;
    }
    pub fn quiet(&self) -> bool {
        self.game || self.st.cfg.alerts.do_not_disturb || self.st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    /// Let the pill say something.
    pub fn toast(&mut self, n: notify::Note) {
        // The same thing said twice: by a program and by the phone, or as a balloon that Windows
        // turns into a notification.
        let text = format!("{}\n{}", n.title, n.body);
        let again = self.said.0 == text && self.said.1.elapsed() < Duration::from_secs(4);
        self.said = (text, Instant::now());
        if again || self.told_by_shot(&n.aumid) {
            return;
        }
        // The agents of T3 Code are told about by `agents`, which knows the thread.
        if self.st.cfg.alerts.agents != Agents::Off && self.st.t3().is_some_and(|a| a.id == self.st.sender(&n)) {
            return;
        }
        let secs = Duration::from_secs(self.st.cfg.alerts.seconds as u64);
        if self.st.cfg.alerts.codes {
            if let Some(d) = smooth_core::codes::find(&format!("{}\n{}", n.title, n.body)) {
                let from = if n.title.is_empty() { n.app.clone() } else { n.title.clone() };
                self.keep(StashKind::Code { code: d.clone(), from: from.clone() });
                self.st.code = Some(Code { digits: d, from, copied: false, until: Instant::now() + CODE });
                self.dirty |= topic::PILL;
                return;
            }
        }
        if self.st.cfg.alerts.in_pill && !self.quiet() {
            self.st.toast = Some(Toast { note: n, until: Instant::now() + secs, to: To::Sender });
            self.dirty |= topic::NOTES;
        }
    }
    /// A message of our own.
    pub fn say(&mut self, title: &str, body: &str) {
        let n = notify::Note { id: 0, app: smooth_core::APP.into(), aumid: String::new(), title: title.into(), body: body.into(), at: util::now(), face: None, link: None };
        self.st.toast = Some(Toast { note: n, until: Instant::now() + Duration::from_secs(self.st.cfg.alerts.seconds as u64), to: To::Sender });
        crate::uia::announce(self, &format!("{title} {body}"));
        self.dirty |= topic::NOTES;
    }
    /// Whether the tray icons are shown in a panel, which has the keyboard. On the bar they leave it where it is.
    fn tray_in_panel(&self) -> bool {
        matches!(self.panel(), Some(What::Quick(Quick::Main | Quick::Tray)))
    }
    /// A tray app can only take focus for its menu if the foreground app grants it. Until the menu is gone the bar stays
    /// below it.
    pub fn begin_tray_menu(&mut self, input: isize, window: isize, pid: u32) {
        if pid == 0 || self.run.hands_off {
            return;
        }
        let panel = self.tray_in_panel();
        if panel && wins::foreground() != input {
            win::focus(input);
        }
        self.tray_menu = Some(TrayMenu { window, pid, input, focus: MenuFocus::Waiting });
        // On the bar nothing waits to be closed, so a slow program may take its time.
        self.later(Tick::TrayMenu, if panel { 500 } else { 3000 });
    }

    pub fn resume_tray_input(&mut self, input: isize) {
        if !self.run.hands_off && self.tray_in_panel() && self.tray_menu.as_ref().is_some_and(|menu| menu.input == input) && wins::foreground() != input {
            win::focus(input);
        }
    }

    /// Is the menu of a tray icon open, or about to be? The bar does not leave from under it.
    fn in_tray_menu(&self) -> bool {
        self.tray_menu.as_ref().is_some_and(|m| matches!(m.focus, MenuFocus::Waiting) || wins::menu_of(m.pid, |h| self.st.wins.iter().any(|w| w.hwnd == h)))
    }
    fn clear_tray_menu(&mut self) {
        self.tray_menu = None;
        self.cancel(Tick::TrayMenu);
    }

    fn tray_foreground(&mut self, settled: bool) {
        let Some(menu) = &mut self.tray_menu else { return };
        let front = wins::foreground();
        let foreground = if front == menu.input {
            Foreground::Panel
        } else if wins::pid(util::hwnd(front)) == menu.pid {
            Foreground::Owner
        } else {
            Foreground::Elsewhere
        };
        match menu.focus.change(foreground, settled, wins::exists(menu.window)) {
            tray_menu::Action::KeepWaiting => {}
            tray_menu::Action::TrackOwner => {
                menu.focus = MenuFocus::App;
                self.cancel(Tick::TrayMenu);
            }
            tray_menu::Action::WaitForExit => self.later(Tick::TrayMenu, 120),
            tray_menu::Action::Clear => self.clear_tray_menu(),
            tray_menu::Action::Close => self.close(false),
            tray_menu::Action::Restore => {
                let input = menu.input;
                self.clear_tray_menu();
                if self.tray_in_panel() {
                    win::focus(input);
                }
            }
        }
    }

    fn tray(&mut self, e: tray::Event) {
        match e {
            tray::Event::Icons(v) => {
                let mut icons = self.st.icons.borrow_mut();
                icons.retain(|k, _| !k.starts_with("tray:"));
                for (i, t) in v.iter().enumerate() {
                    let b = t.image.as_ref().map(|p| Bitmap::new(p.w, p.h, p.bgra.clone()));
                    icons.insert(format!("tray:{i}"), b);
                }
                drop(icons);
                self.st.tray = v;
                self.dirty |= topic::TRAY;
            }
            tray::Event::Balloon { hwnd, title, body } => {
                let exe = self.st.tray.iter().find(|i| i.hwnd == hwnd).and_then(|i| util::process_path(tray::owner_pid(i))).unwrap_or_default();
                let id = self.st.apps.iter().find(|a| a.target.eq_ignore_ascii_case(&exe)).map_or(exe, |a| a.id.clone());
                if !self.st.cfg.alerts.muted.contains(&id) {
                    let app = self.st.app_name(&id);
                    self.toast(notify::Note { id: 0, app, aumid: id, title, body, at: util::now(), face: None, link: None });
                }
            }
        }
    }
    /// Say when a limit is nearly used up, and when it is back.
    fn limits(&mut self) {
        let now = util::now();
        let seats = usage::seats(&self.st.cfg.ai, &self.st.accounts);
        let mut news = vec![];
        for (p, seat) in self.st.accounts.iter().zip(seats) {
            for w in &p.windows {
                let is = w.current(now);
                let was = self.used_up.insert((p.id.clone(), w.label.clone(), w.length), is.used);
                if let Some(t) = was.and_then(|was| usage::turn(was, is.used)).filter(|_| seat != Seat::Hidden) {
                    news.push((p.name.clone(), t, is));
                }
            }
        }
        if self.st.cfg.ai.warn && !self.quiet() {
            for (name, t, w) in news {
                let what = crate::views::widgets::window_name(&w);
                let limit = |used| crate::views::bar::limit(&self.st.cfg.ai, used);
                match t {
                    Turn::NearlyOut if w.resets_at > now => self.say(
                        &format!("{name}: {}", tr("limit nearly used up")),
                        &format!("{what}: {}, {}", limit(w.used), tr("resets in {}").replace("{}", &smooth_core::i18n::span(w.resets_at - now))),
                    ),
                    Turn::NearlyOut => self.say(&format!("{name}: {}", tr("limit nearly used up")), &format!("{what}: {}", limit(w.used))),
                    Turn::Fresh => self.say(&format!("{name}: {}", tr("limit is back")), &what),
                }
            }
        }
    }
    /// Agents have moved on. What matters most is told, unless the user is looking at T3 Code anyway.
    fn agents(&mut self, now: Option<Vec<Agent>>) {
        let was = std::mem::replace(&mut self.st.agents, now);
        self.dirty |= topic::APPS | topic::PILL;
        let (Some(was), Some(now)) = (was, &self.st.agents) else { return };
        let mut news = smooth_core::agents::news(&was, now);
        news.retain(|a| a.phase.wanted(self.st.cfg.alerts.agents));
        let Some(a) = news.into_iter().max_by_key(|a| (a.phase.waits(), a.phase == Phase::Failed)).cloned() else { return };
        let app = self.st.t3().map_or(String::new(), |a| a.id.clone());
        let looking = !app.is_empty() && self.st.owner.get(&self.st.active) == Some(&app);
        if looking || self.quiet() {
            return;
        }
        let body = [crate::views::bar::doing(a.phase), a.project.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        self.say(&a.title, &body);
        if let Some(t) = &mut self.st.toast {
            (t.note.app, t.note.aumid, t.to) = ("T3 Code".into(), app, To::Thread(a.id));
        }
    }
    // New versions.

    /// The first moments of this copy. If it is an update, or one that had to be taken back, that is worth a word.
    fn arrived(&mut self) {
        let kept = file("timer.json");
        if kept.exists() {
            let t: KeptTimer = store::load(&kept);
            let _ = std::fs::remove_file(kept);
            if let Some(ms) = t.now(util::now()) {
                let left = Duration::from_millis(ms as u64);
                self.st.timer = Some(Timer { total: t.total, ends: Instant::now() + left, paused: t.paused.then_some(left), focus: t.focus });
            }
        }
        let was = self.memory.clone();
        let own = Version::own();
        let news = self.memory.begin(own);
        if self.memory != was {
            crate::install::refresh();
            let _ = store::save(&crate::update::memory_file(), &self.memory);
        }
        // Whoever has just updated may ask at once what is new. Otherwise there is no hurry, and maybe no network yet.
        if self.st.cfg.general.updates != UpdateMode::Off {
            self.after(Tick::Update, if news == Some(News::Updated) { 1000 } else { 40_000 });
        }
        // By then the old copy has seen that this one is well.
        self.after(Tick::Clean, 40_000);
        let own = own.to_string();
        match news {
            Some(News::Updated) => self.say_update(&tr("SmoothX is now {}").replace("{}", &own), tr("Click to see what is new")),
            Some(News::Failed(v)) => {
                self.st.update.stage = Stage::RolledBack;
                self.say_update(&tr("SmoothX {} did not start").replace("{}", &v), &tr("So this is {} again").replace("{}", &own))
            }
            None => {}
        }
    }
    /// A word about a version; a click on it shows more.
    fn say_update(&mut self, title: &str, body: &str) {
        self.say(title, body);
        if let Some(t) = &mut self.st.toast {
            t.to = To::Update;
            t.until += Duration::from_secs(6);
        }
    }
    fn can_restart_for_update(&self) -> bool {
        can_auto_restart(self.st.cfg.general.updates, self.quit, self.game, &self.covered) && !wins::game_running() && !self.known_game(wins::foreground())
    }
    pub fn fetch_update(&mut self, automatic: bool) {
        if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
            self.auto_pending = false;
            self.st.update.stage = Stage::Fetching(0.0);
            self.dirty |= topic::UPDATE;
            crate::update::fetch(&self.link, r, self.run.trial, automatic);
        }
    }
    pub fn look_for_update(&mut self, asked: bool) {
        if !self.st.update.busy() && self.st.update.stage != Stage::Looking {
            self.auto_pending = false;
            self.st.update.stage = Stage::Looking;
            self.dirty |= topic::UPDATE;
            crate::update::look(&self.link, asked);
        }
    }
    fn newest(&mut self, a: Answer, asked: bool) {
        let mode = self.st.cfg.general.updates;
        let u = &mut self.st.update;
        if u.stage != Stage::Looking {
            return;
        }
        u.stage = Stage::Rest;
        self.dirty |= topic::UPDATE;
        if mode == UpdateMode::Off && !asked {
            return;
        }
        match a {
            Answer::Newest(r) | Answer::Current(r) => (u.release, u.looked) = (Some(r), Some(util::local_now())),
            Answer::Nothing => {
                u.release = None;
                u.looked = Some(util::local_now());
                u.stage = Stage::Missing;
            }
            Answer::Silence => {
                u.release = None;
                u.stage = Stage::Failed(tr("GitHub does not answer").into());
                if mode != UpdateMode::Off {
                    self.later(Tick::Update, 30 * 60_000);
                }
                return;
            }
        }
        let Some(v) = self.st.update.newer().map(|r| r.version) else { return };
        if self.memory.auto_install(mode, v) {
            self.auto_pending = true;
            self.st.update.stage = Stage::Deferred;
            self.after(Tick::Look, 0);
            return;
        }
        // Told once for each version, and not while somebody wants quiet. A later look tells it then.
        let looking = asked || matches!(self.panel(), Some(What::Update));
        if (looking || !self.quiet() && !self.game) && self.memory.tell(v) {
            let _ = store::save(&crate::update::memory_file(), &self.memory);
            if looking {
                return;
            }
            self.say_update(&tr("SmoothX {} is here").replace("{}", &v.to_string()), tr("Click to see what is new"));
        }
    }
    /// A timer goes on in the next copy.
    fn keep_timer(&self) {
        if let Some(t) = &self.st.timer {
            let t = KeptTimer { total: t.total, left: t.left().as_millis() as i64, at: util::now(), paused: t.paused.is_some(), focus: t.focus };
            let _ = store::save(&file("timer.json"), &t);
        }
    }

    fn timer_done(&mut self) {
        let Some(t) = self.st.timer.take() else { return };
        unsafe {
            let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK);
        }
        let len = smooth_core::i18n::exact(t.total);
        self.say(if t.focus { tr("Focus is over") } else { tr("Time is up") }, &len);
        self.dirty |= topic::TIMER;
    }

    // Settings and files.

    /// Change the settings and do whatever follows from the change.
    pub fn set(&mut self, f: impl FnOnce(&mut Config)) {
        let was = self.st.cfg.clone();
        f(&mut self.st.cfg);
        // Once either policy is edited in split mode, preserve the other one independently.
        let b = &mut self.st.cfg.bar;
        if was.bar.dual_bar() && b.dual_bar() {
            if b.hide != was.bar.hide {
                b.dock_hide.get_or_insert(was.bar.hiding(Edge::Bottom));
            }
            if b.reserve_space != was.bar.reserve_space {
                b.dock_reserve_space.get_or_insert(was.bar.reserve_space);
            }
        }
        self.st.cfg.repair();
        if was == self.st.cfg {
            return;
        }
        self.unsaved.config = true;
        self.after(Tick::Save, 400);
        self.changed(was);
    }

    pub fn customize(&mut self, f: impl FnOnce(&mut Config)) {
        let Some(session) = self.st.editor.as_mut() else { return self.set(f) };
        let was = self.st.cfg.clone();
        session.edit(&mut self.st.cfg, f);
        if was != self.st.cfg {
            self.changed(was);
        }
    }

    fn cancel_editor(&mut self) {
        let Some(session) = self.st.editor.take() else { return };
        self.st.field = None;
        if matches!(self.grab, crate::input::Grab::Slide(..)) {
            win::capture(None);
            self.let_go();
        }
        let was = self.st.cfg.clone();
        session.cancel(&mut self.st.cfg);
        if was != self.st.cfg {
            self.changed(was);
        }
    }

    pub fn theme_command(&mut self, cmd: smooth_core::themes::Command) {
        use smooth_core::themes::Command;
        if matches!(cmd, Command::Cancel) {
            return self.close(true);
        }
        self.set_field(None);
        let name = self.st.draft(Field::ThemeName).to_string();
        let Some(session) = self.st.editor.as_mut() else { return };
        if matches!(cmd, Command::Apply) {
            if let Err(e) = session.apply(&self.st.cfg, &file("config.toml")) {
                self.dirty |= topic::VIEW;
                self.say(tr("That did not work"), &e.to_string());
                return;
            }
            self.unsaved.config = false;
            self.st.editor = None;
            return self.close(true);
        }
        let was = self.st.cfg.clone();
        session.command(&mut self.st.cfg, cmd, &name);
        self.st.drafts.insert(Field::Font, TextBox::new(&self.st.cfg.look.font));
        for &i in &self.st.cfg.bar.order {
            let label = self.st.cfg.menu.widgets.get(&i).map_or("", |style| style.label.as_str());
            self.st.drafts.insert(Field::WidgetLabel(i), TextBox::new(label));
        }
        self.changed(was);
    }

    fn changed(&mut self, was: Config) {
        let now = self.st.cfg.clone();
        let transitions = |c: &Config| (c.bar.animate_panels, c.bar.animate_content, c.bar.animate_notch, c.bar.press_feedback);
        if was.bar.visual_preset != now.bar.visual_preset || was.menu.active_app != now.menu.active_app {
            self.refresh_menu();
        }
        if !self.run.trial && was.general.known_icons != now.general.known_icons {
            if let Err(e) = crate::folder_icon::personal(now.general.known_icons) {
                self.st.cfg.general.known_icons = was.general.known_icons;
                self.say("File Explorer", &e.to_string());
            }
        }
        if was.general.explorer_icons != now.general.explorer_icons || was.general.language != now.general.language {
            self.explorer_menu();
        }
        if was.look.glass != now.look.glass || was.general.explorer_glass != now.general.explorer_glass || was.general.explorer_compact != now.general.explorer_compact {
            self.style_explorer();
        }
        if bounce_changed(&was, &now) {
            self.stop_hops();
        }
        if was.look != now.look || was.bar.visual_preset != now.bar.visual_preset || was.general.language != now.general.language || transitions(&was) != transitions(&now) {
            if was.look.font != now.look.font {
                self.gfx.shared.set_family(&now.look.font);
            }
            self.look();
            if was.look.glass != now.look.glass {
                self.wallpaper();
            }
            self.after(Tick::Restyle, 25);
        }
        if was.general.size != now.general.size || was.bar.edges() != now.bar.edges() || was.bar.dock_edge != now.bar.dock_edge || was.bar.all_screens != now.bar.all_screens {
            let open = self.shown.panel.clone().filter(|p| p.what != What::Settings(Page::ThemeEditor) || self.st.editor.is_some());
            self.start_over();
            // Stay in the settings while trying things out.
            if let Some(p) = open {
                self.open(p.what, Some(p.monitor), None);
            }
        }
        let g = |c: &Config| {
            let g = &c.general;
            (g.replace_taskbar, g.win_key, g.alt_tab, g.media_keys, g.clips_key && c.feeds.clipboard, c.home.notifications, c.bar.reserve_space, c.bar.hide, c.bar.dock_hide, c.bar.dock_reserve_space)
        };
        if g(&was) != g(&now) {
            self.take_over();
            self.look_around();
        }
        if !now.search.recent {
            self.st.recent.clear();
        }
        if was.search.files && !now.search.files {
            self.cancel(Tick::Files);
            self.st.revision += 1;
            self.st.results.retain(|h| !matches!(h.icon, IconRef::File(_)));
        }
        if !now.alerts.shots || !now.feeds.clipboard {
            self.drop_shot();
        }
        if was.weather.town != now.weather.town {
            self.st.weather = None;
            self.st.towns.clear();
            self.later(Tick::Weather, 0);
        }
        if was.home.lunar != now.home.lunar {
            self.dirty |= topic::AGENDA;
        }
        if was.feeds.calendars != now.feeds.calendars {
            self.st.events.clear();
            self.later(Tick::Calendars, 0);
        }
        if now.reads_notifications() != self.to.notes.is_some() {
            self.to.notes = now.reads_notifications().then(|| notify::start(self.link.post(Msg::Notes)));
            self.st.notes.clear();
            self.st.notes_denied = false;
        }
        if was.alerts.agents != now.alerts.agents {
            self.cancel(Tick::Agents);
            (self.agents_at, self.st.agents) = (None, None);
            self.dirty |= topic::APPS | topic::PILL;
            self.after(Tick::Agents, 0);
        }
        if !was.ai.same_sources(&now.ai) {
            self.cancel(Tick::Limits);
            self.st.accounts.clear();
            self.st.found = Default::default();
            self.used_up.clear();
            self.dirty |= topic::LIMITS;
            self.after(Tick::Limits, 0);
        } else if !was.bar.order.contains(&Island::Ai) && now.bar.order.contains(&Island::Ai) {
            self.after(Tick::Limits, 0);
        }
        if now.general.updates != was.general.updates {
            self.auto_pending = false;
            self.cancel(Tick::Update);
            if now.general.updates != UpdateMode::Off {
                self.after(Tick::Update, 0);
            }
        }
        if was.feeds.github != now.feeds.github {
            self.st.github.clear();
            self.later(Tick::Github, 0);
        }
        if was.bar.pins != now.bar.pins || was.bar.hidden_apps != now.bar.hidden_apps {
            self.windows();
        }
        if was.bar.pins != now.bar.pins || was.bar.start_pins != now.bar.start_pins {
            crate::search::pins_changed(&mut self.st);
        }
        if (was.bar.order != now.bar.order || was.bar.disk != now.bar.disk) && now.bar.order.contains(&Island::Disk) {
            self.later(Tick::Stats, 0);
        }
        if was.bar.dock_icon() != now.bar.dock_icon()
            || was.menu.thickness != now.menu.thickness
            || was.menu.per_monitor != now.menu.per_monitor
            || was.menu.displays != now.menu.displays
            || was.menu.height != now.menu.height
            || was.menu.notch != now.menu.notch
            || was.bar.visual_preset != now.bar.visual_preset
        {
            self.reserve();
        }
        if (was.menu.blur != now.menu.blur || was.bar.visual_preset != now.bar.visual_preset) && self.wallpaper_glass() {
            self.wallpaper();
        }
        if was.menu.highlight != now.menu.highlight
            || was.menu.blur != now.menu.blur
            || was.bar.visual_preset != now.bar.visual_preset
            || was.bar.icons != now.bar.icons
            || was.bar.magnify != now.bar.magnify
            || was.bar.magnify_scale != now.bar.magnify_scale
            || was.bar.dock_icon() != now.bar.dock_icon()
        {
            self.after(Tick::Restyle, 0);
        }
        self.dirty = topic::ALL;
    }

    pub fn save(&mut self) {
        let u = std::mem::take(&mut self.unsaved);
        let st = &self.st;
        let mut ok = true;
        if u.config {
            let committed = st.editor.as_ref().map(|s| s.committed(&st.cfg));
            ok &= committed.as_ref().unwrap_or(&st.cfg).save(&file("config.toml")).is_ok();
        }
        if u.todos {
            ok &= store::save(&file("todos.json"), &st.todos).is_ok();
        }
        if u.own {
            ok &= store::save(&file("events.json"), &st.own).is_ok();
        }
        if u.stash {
            ok &= store::save(&file("stash.json"), &st.stash).is_ok();
        }
        if u.screen {
            ok &= store::save(&file("screen.json"), &st.screen).is_ok();
        }
        if !ok {
            // The disk may be full or busy; what is not written yet is not forgotten.
            self.unsaved = u;
            self.later(Tick::Save, 30_000);
        }
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }
    fn leave(&mut self) {
        if self.st.through_key == Some(true) {
            win::unregister_through(self.host);
        }
        self.finish_genie();
        self.explorer.clear();
        if !self.run.trial && self.st.cfg.general.explorer_icons {
            let _ = crate::folder_icon::menu(false);
        }
        self.screen_time();
        self.save();
        audio::stop_listening();
        keys::stop();
        tray::stop();
        self.screens.clear();
        if !self.run.trial {
            taskbar::give_back(Duration::from_secs(2));
        }
    }

    // For the parts of the program that live in other files.

    pub fn link_host(&self) -> isize {
        self.host
    }
    /// Whose keyboard it was before a panel took it, or 0.
    pub fn before(&self) -> isize {
        self.before
    }
}

/// Whether SmoothX should step aside for a game.
/// While already stepped aside, keep hands off as long as a native Windows shell overlay (Start
/// menu, Search, Task View) holds foreground focus so a second `Win` press closes the native menu
/// instead of opening SmoothX's bar and Start menu underneath it.
fn step_aside_game(enabled: bool, was_game: bool, covered: bool, front_is_game: bool, front_is_shell_overlay: bool) -> bool {
    enabled && (covered && front_is_game || was_game && front_is_shell_overlay)
}

/// Start the interface and stay in it until the end.
pub fn start(run: Run) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    // Animations need it for as long as the thread runs.
    let _queue =
        unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    // For dragging things onto the bar.
    unsafe { windows::Win32::System::Ole::OleInitialize(None)? };
    App::new(run)?.main_loop();
    Ok(())
}

fn active_levels(listening: bool, playing: bool, incoming: [f32; os::audio::BANDS]) -> Option<[f32; os::audio::BANDS]> {
    (listening && playing).then_some(incoming)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_stops_on_window_replacement_close_unpin_drag_and_reduction() {
        use smooth_core::tasks::Task;
        let now = Instant::now();
        let cycle = Motion::default().launch_hop(true);
        let mut t = Task { pinned: true, ..Default::default() };
        let mut fresh = Launch::new(1, Some(&t), 8, now);
        assert_eq!(fresh.advance(now, cycle, true, true), Some(Poke::Launch(cycle)));
        assert_eq!(fresh.advance(now, cycle, true, true), None);
        assert!(!fresh.waiting(None));
        t.pinned = false;
        assert!(!fresh.waiting(Some(&t)));
        t.pinned = true;
        t.windows.push(1);
        assert!(!fresh.waiting(Some(&t)));
        let mut second = Launch::new(2, Some(&t), 8, now);
        assert_eq!(second.left, 2);
        t.windows[0] = 2;
        assert!(!second.waiting(Some(&t)));
        t.windows.clear();
        assert!(!second.waiting(Some(&t)));
        for (d, visible, waiting) in [(cycle, true, false), (cycle, false, true), (Duration::ZERO, true, true)] {
            assert_eq!(second.advance(now, d, visible, waiting), Some(Poke::Settle));
        }
        let old = Config::default();
        let mut cfg = old.clone();
        cfg.bar.launch_bounce = Some(false);
        assert!(bounce_changed(&old, &cfg));
        cfg = old.clone();
        cfg.switch_profile(smooth_core::profiles::Profile::Developer);
        assert!(bounce_changed(&old, &cfg));
    }
    #[test]
    fn repeated_launch_and_stale_failure_do_not_interrupt_another_app() {
        let now = Instant::now();
        let d = Duration::from_millis(520);
        let mut jobs = HashMap::new();
        for (id, ticket) in [("a", 1), ("b", 2), ("a", 3)] {
            let mut job = Launch::new(ticket, None, 2, now);
            assert_eq!(job.advance(now, d, true, true), Some(Poke::Launch(d)));
            jobs.insert(id, job);
        }
        assert_eq!(jobs.len(), 2);
        for ticket in [1, 3] {
            if jobs.get("a").is_some_and(|l| l.ticket == ticket) {
                jobs.remove("a");
            }
            assert_eq!(jobs.contains_key("a"), ticket == 1);
        }
        let b = jobs.get_mut("b").unwrap();
        assert_eq!(b.advance(now, d, true, true), None);
        assert_eq!(b.advance(now + d, d, true, true), Some(Poke::Launch(d)));
        assert_eq!(b.advance(now + 2 * d, d, true, true), Some(Poke::Settle));
    }
    #[test]
    fn auto_restart_waits_for_every_screen_and_game() {
        for mode in [UpdateMode::Automatic, UpdateMode::NotifyOnly, UpdateMode::Off] {
            assert_eq!(can_auto_restart(mode, false, false, &[]), mode == UpdateMode::Automatic);
            assert!(!can_auto_restart(mode, false, false, &[2]));
            assert!(!can_auto_restart(mode, false, true, &[]));
            assert!(!can_auto_restart(mode, true, false, &[]));
        }
    }
    #[test]
    fn explorer_restart_and_delayed_cover_respect_trial_and_opt_out() {
        let mut cfg = Config::default();
        cfg.general.replace_taskbar = true;
        let run = Run::default();
        assert!(run.replaces_taskbar(&cfg));
        assert!(!Run { trial: true, ..run }.replaces_taskbar(&cfg));
        cfg.general.replace_taskbar = false;
        assert!(!run.replaces_taskbar(&cfg));
    }
    #[test]
    fn disabled_ai_never_schedules_or_runs_a_pending_probe() {
        let mut c = Config::default();
        (c.ai.t3, c.ai.claude, c.ai.codex, c.alerts.agents) = (false, false, false, Agents::Off);
        let (link, rx) = jobs::Link::new(0);
        let sentinel = Some((u64::MAX, std::time::UNIX_EPOCH));
        let mut stamp = sentinel;
        for t in [Tick::Agents, Tick::Limits].into_iter().cycle().take(120) {
            assert!(!poll_enabled(&c, false, t));
            assert_eq!(poll_ai(&c, false, t, &link, &mut stamp), None);
        }
        assert_eq!(stamp, sentinel);
        drop(link);
        // A worker retains a sender until it posts its result.
        assert!(matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Disconnected)));
        c.ai.codex = true;
        assert!(poll_enabled(&c, false, Tick::Limits));
        assert!(!poll_enabled(&c, false, Tick::Agents));
        c.alerts.agents = Agents::Needed;
        assert!(poll_enabled(&c, false, Tick::Agents));
        for t in [Tick::Agents, Tick::Limits] {
            assert!(!poll_enabled(&c, true, t));
        }
    }
    #[test]
    fn settings_still_have_a_monitor_after_dpi_primary_and_hotplug_changes() {
        let monitor = |id, primary, scale| util::Monitor { id, name: format!("DISPLAY{id}"), primary, scale, x: 0, y: 0, w: 1920, h: 1080 };
        let one = monitor(1, true, 1.0);
        let two = monitor(2, false, 1.25);
        let all = select_monitors(vec![two.clone(), one.clone()], true, 0);
        assert_eq!(all, [one, two.clone()]);
        let primary = monitor(2, true, 2.0);
        assert_ne!(primary, two);
        assert_eq!(select_monitors(vec![monitor(1, false, 1.0), primary.clone()], false, 0), std::slice::from_ref(&primary));
        assert_eq!(select_monitors(vec![primary.clone()], true, 2), [primary]);
        assert!(select_monitors(vec![], false, 1).is_empty());
    }
    #[test]
    fn step_aside_survives_native_start_menu_until_focus_leaves() {
        // Enter game mode when a fullscreen game covers a screen.
        assert!(step_aside_game(true, false, true, true, false));
        // Native Start opens over a borderless fullscreen game (still covered) -> stay stepped aside.
        assert!(step_aside_game(true, true, true, false, true));
        // Native Start opens after an exclusive fullscreen game minimizes (not covered) -> stay stepped aside.
        assert!(step_aside_game(true, true, false, false, true));
        // Focus leaves native Start for the desktop or a regular app -> exit game mode.
        assert!(!step_aside_game(true, true, false, false, false));
        assert!(!step_aside_game(true, true, true, false, false));
        // Native Start opened outside a game (or over a non-game fullscreen video) -> never enter game mode.
        assert!(!step_aside_game(true, false, false, false, true));
        assert!(!step_aside_game(true, false, true, false, true));
        // Disabling the setting exits game mode immediately even while native Start is open.
        assert!(!step_aside_game(false, true, true, true, false));
        assert!(!step_aside_game(false, true, true, false, true));
    }
    #[test]
    fn stale_levels_after_pause_are_ignored() {
        let live = [0.7, 0.5, 0.9, 0.4, 0.6];
        assert_eq!(active_levels(true, true, live), Some(live));
        assert_eq!(active_levels(false, false, live), None);
        assert_eq!(active_levels(true, false, live), None);
        assert_eq!(active_levels(false, true, live), None);
    }
    fn bat(percent: u8, charging: bool, plugged: bool, saver: bool, minutes: Option<u32>) -> power::Battery {
        power::Battery { percent, charging, plugged, saver, minutes }
    }

    #[test]
    fn power_source_changed_tracks_ac_saver_and_presence() {
        let dc = Some(bat(80, false, false, false, Some(240)));
        let ac = Some(bat(80, false, true, false, Some(240)));
        assert!(power_source_changed(dc, ac));
        assert!(power_source_changed(ac, dc));

        let dc_saver = Some(bat(80, false, false, true, Some(240)));
        assert!(power_source_changed(dc, dc_saver));
        assert!(power_source_changed(dc_saver, dc));

        assert!(power_source_changed(None, dc));
        assert!(power_source_changed(dc, None));
    }

    #[test]
    fn power_source_changed_ignores_level_charging_or_none() {
        let base = Some(bat(80, false, false, false, Some(240)));
        assert!(!power_source_changed(base, Some(bat(79, false, false, false, Some(240)))));
        assert!(!power_source_changed(base, Some(bat(80, false, false, false, Some(230)))));
        assert!(!power_source_changed(base, Some(bat(80, true, false, false, Some(240)))));
        assert!(!power_source_changed(base, Some(bat(81, true, false, false, None))));
        assert!(!power_source_changed(None, None));
    }
}
