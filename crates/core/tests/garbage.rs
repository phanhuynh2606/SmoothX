//! Every parser gets damaged versions of what it expects. None may panic or run for long: what
//! they read comes from the network, from other programs and from people.
use smooth_core::date::Date;
use smooth_core::*;

/// Small and repeatable (xorshift).
struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

fn damage(seed: &str, d: &mut Dice) -> String {
    const BITS: &[&str] = &["€", "ż", "😀", "\u{0}", "\u{301}", "-", "9999999999999999999", "\"", ":", ";", "=", ",", "\n", "", " ", "0", "{", "[", "(", "^", "e", "."];
    let mut c: Vec<char> = seed.chars().collect();
    for _ in 0..1 + d.roll(4) {
        let at = d.roll(c.len() + 1);
        match d.roll(4) {
            0 => c.truncate(at),
            1 if at < c.len() => drop(c.remove(at)),
            2 if at < c.len() => {
                let to = (at + d.roll(12)).min(c.len());
                let piece: Vec<char> = c[at..to].to_vec();
                c.splice(at..at, piece);
            }
            _ => drop(c.splice(at..at, BITS[d.roll(BITS.len())].chars())),
        }
    }
    c.into_iter().collect()
}

fn feed(seeds: &[&str], mut f: impl FnMut(&str)) {
    let mut d = Dice(0x9E37_79B9_7F4A_7C15);
    for s in seeds {
        f(s);
        for _ in 0..4000 {
            f(&damage(s, &mut d));
        }
    }
}

#[test]
fn calendars() {
    let (from, to) = (Date::new(2026, 12, 1), Date::new(2027, 2, 1));
    feed(
        &[
            "BEGIN:VEVENT\nUID:a\nSUMMARY:Stand\\, up\nDTSTART;TZID=Europe/Warsaw:20261130T093000\nDTEND:20261130T100000Z\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,-1FR;UNTIL=20270101\nEXDATE:20261225T093000\nEND:VEVENT",
            "BEGIN:VEVENT\nSUMMARY:x\nDTSTART;VALUE=DATE:19900315\nDURATION:P1DT2H\nRRULE:FREQ=MONTHLY;COUNT=400;BYDAY=2TU\nRECURRENCE-ID:20261223T093000\nEND:VEVENT",
            "BEGIN:VEVENT\nDTSTART:20260101\nRRULE:FREQ=DAILY\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20240229\nRRULE:FREQ=YEARLY\nEND:VEVENT",
            "BEGIN:VCALENDAR\nBEGIN:VTIMEZONE\nTZID:A\nBEGIN:STANDARD\nDTSTART:16010101T020000\nTZOFFSETFROM:-0400\nTZOFFSETTO:-0500\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\nEND:STANDARD\nBEGIN:DAYLIGHT\nDTSTART:19700308T020000\nTZOFFSETFROM:-0500\nTZOFFSETTO:-0400\nRDATE:20260308T020000\nEND:DAYLIGHT\nEND:VTIMEZONE\nBEGIN:VEVENT\nDTSTART;TZID=\"A\":20261130T093000\nRRULE:FREQ=WEEKLY;UNTIL=20270101T000000Z\nEND:VEVENT",
        ],
        |t| drop(ics::events(t, from, to, &|x| x + 3600)),
    );
}

#[test]
fn network_answers() {
    feed(&[r#"{"results":[{"name":"London","latitude":51.5,"longitude":-0.1,"country":"UK","admin1":"England"}]}"#], |t| drop(feeds::towns(t)));
    feed(
        &[
            r#"{"current":{"temperature_2m":1.5,"apparent_temperature":-2,"relative_humidity_2m":80,"wind_speed_10m":12,"weather_code":3,"is_day":1},"hourly":{"time":["2026-12-24T00:00"],"temperature_2m":[1],"weather_code":[61],"precipitation_probability":[40]},"daily":{"time":["2026-12-24"],"temperature_2m_min":[0],"temperature_2m_max":[4],"weather_code":[0]}}"#,
        ],
        |t| drop(feeds::weather(t)),
    );
    feed(&[r#"<td data-date="2026-12-24" id="c-1" data-level="2"></td><tool-tip for="c-1">13 contributions on December 24th.</tool-tip>"#], |t| drop(feeds::contributions(t)));
    feed(&["\"libraryfolders\"\n{\n \"0\"\n {\n  \"path\"\t\t\"C:\\\\Games\"\n }\n}"], |t| assert!(feeds::vdf(t, "path").len() < 100));
}

#[test]
fn releases() {
    feed(
        &[
            r##"{"tag_name":"v0.3.0","draft":false,"prerelease":false,"html_url":"https://github.com/phanhuynh2606/SmoothX/releases/tag/v0.3.0","body":"Hi\n## New\n- **a** [b](c) `d`\n  e","assets":[{"name":"smoothx.exe","size":3000000,"digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","url":"https://api.github.com/repos/phanhuynh2606/SmoothX/releases/assets/1","browser_download_url":"https://github.com/phanhuynh2606/SmoothX/releases/download/v0.3.0/smoothx.exe"}]}"##,
        ],
        |t| drop(release::read(t)),
    );
}

#[test]
fn plan_limits() {
    let look = |p: usage::Plan| {
        for w in &p.windows {
            let _ = (w.current(1_782_290_000), w.runs_out(1_782_290_000), w.gone(1_782_290_000));
        }
        let _ = p.main(Default::default(), 1_782_290_000);
    };
    feed(&[r#"{"rate_limits":{"five_hour":{"used_percentage":58.2,"resets_at":1782300000},"seven_day":{"used_percentage":34,"resets_at":1782900000}},"model":{"display_name":"x"}}"#], |t| {
        usage::claude(t, 1_782_290_000).into_iter().for_each(look)
    });
    feed(&[r#"{"version":2,"samples":[{"t":1782280000000,"org":"x","u":{"fh":9,"sd":28}},{"t":1782289000000,"org":"x","u":{"fh":12,"sd":28}}]}"#], |t| {
        usage::claude_app(t, 1_782_290_000).into_iter().for_each(look)
    });
    feed(
        &[
            r#"{"displayName":"Work","driver":"cursor","instanceId":"cursor_work","enabled":true,"usageLimits":{"checkedAt":"2026-12-24T21:05:33.309Z","windows":[{"label":"Overall","usedPercent":66.6,"resetsAt":"2027-01-16T12:10:54.000Z","windowDurationMins":44640}],"resetCredits":{"availableCount":1}}}"#,
            r#"[{"name":"Budget","windows":[{"label":"Tokens","used":40,"of":200,"resets_at":"2027-02-01T00:00:00+02:00","minutes":43200}]}]"#,
        ],
        |t| usage::own(t, "file", 0).into_iter().for_each(look),
    );
    feed(&[r#"<toast><visual><image placement="appLogoOverride" hint-crop="circle" src="file:///C%3A/a%C4%85.png"/></visual></toast>"#], |t| drop(smooth_core::toast::face(t)));
    feed(&[r#"<toast activationType="protocol" launch="ms-settings:a&amp;b"><visual/></toast>"#], |t| drop(smooth_core::toast::link(t)));
    feed(
        &[
            r#"{"timestamp":"2026-12-24T10:00:00Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":81.0,"window_minutes":300,"resets_at":1782300000},"secondary":{"used_percent":61.0,"window_minutes":10080,"resets_in_seconds":4000},"plan_type":"plus"}}}"#,
        ],
        |t| drop(usage::codex(t, 0)),
    );
}

#[test]
fn menu_values_recover_individually_and_clamp_to_the_monitor() {
    use config::{Config, Notch, VisualPreset};
    let c = Config::parse("[menu]\nthickness=80\nmargin=200\nradius=29\nwidth=99\nheight=200\ncurve=99\nblur=250\nnotch='bad'\ntimer=false\nmusic=3");
    let m = &c.menu;
    assert_eq!((m.thickness, m.margin, m.radius, m.width, m.height, m.curve, m.blur), (52, Some(120), Some(24), 120, 90, 22, 24));
    assert_eq!(m.notch, Notch::Always);
    assert!(m.music && !m.timer);
    assert!(m.margin(VisualPreset::LiquidGlass, 720.) < 120.);
    assert_eq!(Config::parse(&toml::to_string(&c).unwrap()), c);
}

#[test]
fn legacy_layout_and_invalid_appearance_fields_are_independent() {
    use config::{Config, MotionStyle, VisualPreset};
    let legacy = r##"
[general]
language = "vi"
welcomed = true
[look]
style = "calm"
accent = "#BE4075"
[alerts]
agents = "off"
[ai]
t3 = false
claude = false
codex = false
[bar]
order = ["notes", "status", "pill", "apps"]
hide_idle_pill = true
magnify = false
dual = false
radius = 9.0
"##;
    let mut old = Config::parse(legacy);
    assert_eq!(old.bar.visual_preset, VisualPreset::SmoothX);
    assert!(!old.bar.dual_bar() && !old.launch_bounce());
    assert_eq!(old.bar.corner_radius(), 9.0);
    assert!(old.bar.hide_idle_pill && !old.ai.has_sources());
    for bad in ["visual_preset = 7", "visual_preset = 'future'", "launch_bounce = 'yes'", "launch_bounce = 1"] {
        assert_eq!(Config::parse(&format!("{legacy}{bad}")), old);
    }
    let c = Config::parse(&format!("{legacy}visual_preset = 'liquid-glass'\nlaunch_bounce = 'bad'\nicon_size = 999.0"));
    assert!(c.bar.dual_bar() && !c.launch_bounce());
    assert_eq!(c.bar.icon_size, config::Bar::ICON_SIZE_MAX);
    let c = Config::parse(&format!("{legacy}visual_preset = false\nlaunch_bounce = true"));
    assert!(c.launch_bounce() && !c.bar.magnify);
    old.look.style = MotionStyle::Springy;
    assert!(old.launch_bounce());
    old.bar.launch_bounce = Some(false);
    old.bar.magnify = true;
    assert!(!old.launch_bounce());
}

#[test]
fn dock_values_are_independent_and_bounded() {
    use config::{Bar, Config, DockEdge, Edge, Hide, Indicator};
    let legacy = "[bar]\ndual=true\nhide='covered'\nreserve_space=false\norder=['notes','status','pill','apps']\nhide_idle_pill=true\n";
    let old = Config::parse(legacy);
    assert_eq!((old.bar.dock_edge, old.bar.icon_size, old.bar.hiding(Edge::Bottom)), (DockEdge::Bottom, 26.0, Hide::Covered));
    assert!(!old.bar.reserves(Edge::Bottom));
    for bad in [
        "dock_edge='top'",
        "dock_hide=3",
        "dock_reserve_space=[]",
        "reveal_delay_ms=-1",
        "magnify_scale=nan",
        "magnify_range=-1",
        "indicator='star'",
        "attention=2",
        "active_color='bad'",
        "recycle_bin='on'",
        "show_recent=7",
        "recent=[7]",
        "icons={bad=9}",
    ] {
        assert_eq!(Config::parse(&format!("{legacy}{bad}")), old, "{bad}");
    }
    let c = Config::parse(&format!(
        "{legacy}{}",
        r##"
dock_edge="right"
dock_hide="never"
dock_reserve_space=true
reveal_delay_ms=65000
icon_size=999.0
magnify_scale=3.0
magnify_range=50
indicator="pill"
attention=false
active_color="#cc5588"
recycle_bin=true
show_recent=true
recent=["a","a","","b","c","d","e","f"]
icons={app="monochrome"}
"##
    ));
    let b = &c.bar;
    assert!(b.reserves(Edge::Bottom) && !b.reserves(Edge::Top));
    assert_eq!((b.reveal_delay_ms, b.icon_size, b.magnify_scale, b.magnify_range), (Bar::MAX_DELAY, 80.0, 2.0, 5));
    assert_eq!(b.recent, ["a", "b", "c", "d", "e"]);
    assert_eq!(b.indicator, Indicator::Pill);
    assert!(b.recycle_bin && !b.attention && b.hide_idle_pill);
    assert_eq!(b.icons["app"], Bar::MONO);
    assert_eq!(Config::parse(&toml::to_string(&c).unwrap()), c);
}

#[test]
fn bounce_transitions_and_display_overrides_survive_bad_fields() {
    use config::{Config, Island, WidgetIcon, Zone};
    let base = "[bar]\norder=['notes','status','apps','pill']\nhide_idle_pill=true\n";
    let old = Config::parse(base);
    let b = &old.bar;
    assert_eq!((b.bounce_height, b.bounce_speed, b.max_hops), (15, 1.0, 8));
    assert!(b.animate_content && b.animate_panels && b.animate_notch && b.press_feedback && !old.menu.per_monitor);
    for key in [
        "bounce_height=-1",
        "bounce_speed=nan",
        "bounce_speed=inf",
        "max_hops='12'",
        "animate_content=0",
        "animate_panels=[]",
        "animate_notch='on'",
        "press_feedback=1",
        "[menu]\nwidgets=9",
        "[menu]\nper_monitor=[]",
        "[menu]\ndisplays='none'",
    ] {
        assert_eq!(Config::parse(&format!("{base}{key}")), old, "{key}");
    }
    for (n, k, h, s, count) in [(0, 0.1, 6, 0.5, 1), (200, 7.5, 36, 2.0, 12)] {
        let cfg = Config::parse(&format!("{base}bounce_height={n}\nbounce_speed={k}\nmax_hops={n}"));
        assert_eq!((cfg.bar.bounce_height, cfg.bar.bounce_speed, cfg.bar.max_hops), (h, s, count));
    }
    let mut cfg = Config::parse(&format!(
        "{base}{}",
        r#"
dual=true
[menu]
per_monitor=true
[menu.widgets.notes]
label=" My work "
icon="star"
color="invalid"
compact=true
[menu.displays.D1]
thickness=200
"#
    ));
    let w = &cfg.menu.widgets[&Island::Notes];
    assert!(w.color.is_empty() && w.compact && w.label == "My work" && w.icon == WidgetIcon::Star);
    assert_eq!(cfg.menu.displays["D1"].thickness, Some(52));
    cfg.menu.set_zone(Some("D1"), Island::Notes, Zone::Right);
    assert_eq!(cfg.menu.zone(Island::Notes), Zone::Left);
    cfg.bar.dual = false;
    let saved = Config::parse(&toml::to_string(&cfg).unwrap());
    assert_eq!(saved.bar.order, old.bar.order);
    assert_eq!(saved.menu, cfg.menu);
    assert!(saved.bar.hide_idle_pill);
}

#[test]
fn typed_text() {
    let today = Date::new(2026, 12, 24);
    feed(&["Dentist at 3 pm tomorrow", "Dentysta jutro o 15:30", "Obiad w czwartek 12.00", "1h 30m"], |t| {
        let _ = (quickadd::parse(t, today, today), quickadd::duration(t));
    });
    feed(&["2*(3+4)^2/sqrt(2)", "15% of 80", "-2^-3^2", "1,234.5+1,00,000"], |t| drop((calc::eval(t, false).map(calc::show), calc::eval(t, true))));
    feed(&["Your code is 482 913", "Kod: 4829-13, ważny 5 minut", "G-482913 is your verification code"], |t| drop(codes::find(t)));
    feed(&["yt lo fi", "github.com/x?a=b", "wiki Łódź"], |t| {
        let _ = (search::score(t, "Visual Studio Code"), search::score("code", t), search::shortcut(t), search::as_url(t), search::encode(t));
    });
    let text = toml_of(&config::Config::default());
    feed(&[&text], |t| {
        let c = config::Config::parse(t);
        assert!(c.bar.order.contains(&config::Island::Apps) && (0.3..=0.95).contains(&c.look.tint));
    });
}

fn toml_of(c: &config::Config) -> String {
    let p = std::env::temp_dir().join(format!("smooth-garbage-{}.toml", std::process::id()));
    c.save(&p).unwrap();
    let t = std::fs::read_to_string(&p).unwrap();
    let _ = std::fs::remove_file(p);
    t
}

#[test]
fn text_fields() {
    use edit::{Move, TextBox};
    let mut d = Dice(7);
    let mut t = TextBox::new("zażółć 😀 gęślą\u{301} jaźń");
    for _ in 0..20_000 {
        let m = [Move::Left, Move::Right, Move::WordLeft, Move::WordRight, Move::Start, Move::End][d.roll(6)];
        match d.roll(6) {
            0 => t.insert(["a", "", "😀\u{301}", "x y\nz", "ż"][d.roll(5)]),
            1 => t.delete(m),
            2 => t.place(d.roll(60), d.roll(2) == 0),
            3 => t.select_all(),
            _ => t.go(m, d.roll(2) == 0),
        }
        let (a, b) = t.selection();
        assert!(a <= b && b <= t.len());
        let _ = (t.selected(), t.before(b));
    }
}

#[test]
fn control_tiles_and_launcher_choices_recover_independently() {
    use config::{Config, Launcher, Tile};
    let mut c = Config::parse(
        r#"[menu]
control_center=true
tiles=["media","sound","media"]
[search]
button="launchpad"
win="nonsense"
shortcut="spotlight"
files=false"#,
    );
    assert!(c.menu.control_center);
    assert_eq!(c.menu.tiles, [Tile::Media, Tile::Sound]);
    assert_eq!((c.search.button, c.search.win, c.search.shortcut), (Launcher::Launchpad, Launcher::Start, Launcher::Spotlight));
    assert!(!c.search.files);
    assert!(c.general.system_shortcuts());
    c.general.restore_shortcuts();
    assert!(!c.general.system_shortcuts());
    let c = Config::parse("[menu]\ncontrol_center=true\ntiles=[42]");
    assert!(c.menu.control_center);
    assert_eq!(c.menu.tiles, Tile::ALL);
    assert!(!Config::default().menu.control_center);
}
