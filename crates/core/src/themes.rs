//! A theme only carries visual settings. In particular it cannot contain pins, activity history or account data.
use crate::config::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Menu,
    Dock,
    Notch,
    Glass,
    Colors,
    Animation,
    Widgets,
    Panels,
    Saved,
}

impl Section {
    pub const ALL: [Self; 9] = [Self::Menu, Self::Dock, Self::Notch, Self::Glass, Self::Colors, Self::Animation, Self::Widgets, Self::Panels, Self::Saved];
}

// The field list doubles as the allowlist for saving, applying and resetting a section.
macro_rules! appearance {
    ($($section:ident { $($parent:ident.$field:ident:$ty:ty),+ }),+) => {
        #[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
        #[serde(default)]
        pub struct Appearance {pub island_radius:f32, $( $(pub $field:$ty,)+ )+}
        impl Default for Appearance {
            fn default()->Self {Self::capture(&Config::default())}
        }
        impl Appearance {
            pub fn capture(c:&Config)->Self {
                Self {island_radius:c.bar.radius, $( $($field:c.$parent.$field.clone(),)+ )+}
            }
            fn put(self,c:&mut Config,only:Option<Section>) {
                if only.is_none() || only==Some(Section::Menu) {c.bar.radius=self.island_radius;}
                $(if only.is_none() || only==Some(Section::$section) {$(c.$parent.$field=self.$field;)+})+
            }
        }
    };
}

appearance! {
    Menu {bar.visual_preset:VisualPreset,menu.layout:MenuLayout,menu.thickness:u8,menu.margin:Option<u8>,menu.radius:Option<u8>,menu.active_app:bool},
    Dock {bar.icon_size:f32,bar.mac_icon_size:Option<f32>,bar.magnify:bool,bar.magnify_scale:f32,bar.magnify_range:u8,bar.indicator:Indicator,bar.active_color:String},
    Notch {menu.notch:Notch,menu.width:u16,menu.height:u8,menu.curve:u8,menu.music:bool,menu.timer:bool,menu.volume:bool,menu.calendar:bool,menu.notifications:bool,menu.downloads:bool},
    Glass {look.theme:Theme,look.glass:Glass,look.tint:f32,look.opacity:u8,look.rim:u8,look.shadow:String,look.spread:u8,look.offset:i8,menu.blur:u8,menu.highlight:bool},
    Colors {look.accent:String,look.text:String,look.font:String,look.bar_scale:u8,look.panel_scale:u8,look.bar_weight:u16,look.panel_weight:u16},
    Animation {look.style:MotionStyle,look.speed:MotionSpeed,bar.launch_bounce:Option<bool>,bar.bounce_height:u8,bar.bounce_speed:f32,bar.max_hops:u8},
    Widgets {menu.clock:Zone,menu.mac_clock:Option<Zone>,menu.sound:Option<Zone>,menu.battery:Zone,menu.zones:BTreeMap<Island,Zone>,menu.widgets:BTreeMap<Island,WidgetStyle>},
    Panels {bar.floating_panels:bool,bar.animate_panels:bool,bar.animate_content:bool,bar.animate_notch:bool,bar.press_feedback:bool}
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub active: Option<String>,
    pub saved: BTreeMap<String, Appearance>,
}

#[derive(Clone, Debug)]
pub enum Command {
    Section(Section),
    Reset,
    Undo,
    Redo,
    Apply,
    Cancel,
    Save,
    Duplicate(String),
    Rename(String),
    Select(String),
    Confirm(String),
    Delete(String),
}

#[derive(Clone, Debug, PartialEq)]
struct Frame(Appearance, Library);
impl Frame {
    fn capture(c: &Config) -> Self {
        Self(Appearance::capture(c), c.themes.clone())
    }
    fn restore(self, c: &mut Config) {
        self.0.put(c, None);
        c.themes = self.1;
    }
}

pub struct Session {
    pub section: Section,
    pub confirm: Option<String>,
    pub invalid: bool,
    pub error: Option<String>,
    // One drag contributes one undo frame, even when it crosses many values.
    dragging: Option<bool>,
    base: Frame,
    undo: Vec<Frame>,
    redo: Vec<Frame>,
}

impl Session {
    pub fn new(c: &Config) -> Self {
        Self { base: Frame::capture(c), section: Section::default(), confirm: None, invalid: false, error: None, dragging: None, undo: vec![], redo: vec![] }
    }
    pub fn cancel(self, c: &mut Config) {
        self.base.restore(c);
    }
    pub fn committed(&self, c: &Config) -> Config {
        let mut old = c.clone();
        self.base.clone().restore(&mut old);
        old
    }
    pub fn apply(&mut self, c: &Config, path: &Path) -> std::io::Result<()> {
        c.save(path).inspect_err(|e| self.error = Some(e.to_string()))?;
        self.error = None;
        self.base = Frame::capture(c);
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
    pub fn drag(&mut self, active: bool) {
        self.dragging = active.then_some(false);
    }
    pub fn edit(&mut self, c: &mut Config, f: impl FnOnce(&mut Config)) {
        let before = (self.dragging != Some(true)).then(|| Frame::capture(c));
        f(c);
        c.repair();
        let Some(before) = before else { return };
        if before.0 != Appearance::capture(c) || before.1 != c.themes {
            if let Some(active) = &mut self.dragging {
                *active = true;
            }
            if self.undo.len() >= 48 {
                self.undo.remove(0);
            }
            self.undo.push(before);
            self.redo.clear();
        }
    }
    pub fn command(&mut self, c: &mut Config, cmd: Command, name: &str) {
        let confirm = self.confirm.take();
        self.invalid = false;
        self.error = None;
        match cmd {
            Command::Section(section) => self.section = section,
            Command::Confirm(id) => self.confirm = Some(id),
            Command::Undo | Command::Redo => {
                let (from, to) = if matches!(cmd, Command::Undo) { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
                if let Some(frame) = from.pop() {
                    to.push(Frame::capture(c));
                    frame.restore(c);
                }
            }
            Command::Reset => {
                let section = self.section;
                self.edit(c, |c| Appearance::default().put(c, Some(section)));
            }
            Command::Select(id) => self.edit(c, |c| {
                if let Some(theme) = c.themes.saved.get(&id).cloned() {
                    theme.put(c, None);
                    c.themes.active = Some(id);
                }
            }),
            Command::Delete(id) if confirm.as_ref() == Some(&id) => self.edit(c, |c| {
                c.themes.saved.remove(&id);
                if c.themes.active.as_ref() == Some(&id) {
                    c.themes.active = None;
                    c.bar.visual_preset = VisualPreset::Custom;
                }
            }),
            Command::Save | Command::Duplicate(_) | Command::Rename(_) => {
                let name = name.trim();
                if name.is_empty()
                    || name.chars().count() > 40
                    || name.chars().any(|ch| ch.is_control() || r#"<>:"/\|?*"#.contains(ch))
                    || c.themes.saved.keys().any(|s| s.to_lowercase() == name.to_lowercase())
                {
                    self.invalid = true;
                    return;
                }
                self.edit(c, |c| {
                    let theme = match cmd {
                        Command::Rename(id) => {
                            let Some(t) = c.themes.saved.remove(&id) else { return };
                            if c.themes.active.as_ref() == Some(&id) {
                                c.themes.active = Some(name.into());
                            }
                            t
                        }
                        Command::Duplicate(id) => {
                            let Some(t) = c.themes.saved.get(&id) else { return };
                            t.clone()
                        }
                        _ => {
                            c.themes.active = Some(name.into());
                            Appearance::capture(c)
                        }
                    };
                    c.themes.saved.insert(name.into(), theme);
                });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::Profile;
    #[test]
    fn one_drag_one_undo_and_cancel_mid_drag() {
        let mut c = Config::default();
        let old = c.clone();
        let mut s = Session::new(&c);
        s.drag(true);
        for x in 30..100 {
            s.edit(&mut c, |c| c.look.opacity = x);
        }
        s.drag(false);
        s.command(&mut c, Command::Undo, "");
        assert_eq!(c, old);
        s.command(&mut c, Command::Redo, "");
        assert_eq!(c.look.opacity, 99);
        s.drag(true);
        s.edit(&mut c, |c| c.look.opacity = 55);
        s.edit(&mut c, |c| c.bar.radius = 3.);
        assert_eq!(s.committed(&c), old);
        s.cancel(&mut c);
        assert_eq!(c, old);
    }
    #[test]
    fn switch_every_preset_and_cancel_slider_before_profile_change() {
        let mut c = Config::parse("[bar]\nhide_idle_pill=true\n[ai]\nt3=false\nclaude=false\ncodex=false\n[menu]\nmargin=117\n[general]\nwin_key=false\n[search]\nfiles=false");
        c.bar.visual_preset = VisualPreset::Custom;
        let original = c.clone();
        for &p in VisualPreset::ALL {
            c.bar.visual_preset = p;
            c = Config::parse(&toml::to_string(&c).unwrap());
            c.bar.visual_preset = VisualPreset::Custom;
            assert_eq!(original, c);
        }
        assert_eq!(VisualPreset::ALL.len(), 6);
        let mut session = Session::new(&c);
        session.edit(&mut c, |c| c.look.tint = 0.83);
        session.edit(&mut c, |c| c.menu.margin = Some(22));
        session.command(&mut c, Command::Reset, "");
        assert_eq!(c.menu.margin, None);
        assert_eq!(c.look.tint, 0.83);
        session.command(&mut c, Command::Undo, "");
        assert_eq!(c.menu.margin, Some(22));
        session.command(&mut c, Command::Redo, "");
        assert_eq!(c.menu.margin, None);
        assert_eq!(session.committed(&c), original);
        session.cancel(&mut c);
        assert_eq!(c, original);
        c.switch_profile(Profile::Gaming);
        c.switch_profile(Profile::Personal);
        assert_eq!(c.look, original.look);
        assert_eq!(c.menu, original.menu);
    }
    #[test]
    fn library_has_only_visual_fields_and_delete_needs_confirmation() {
        let mut c = Config::default();
        let mut s = Session::new(&c);
        for bad in ["", "  ", "a/b", "a\nb"] {
            s.command(&mut c, Command::Save, bad);
            assert!(s.invalid);
        }
        s.command(&mut c, Command::Save, "Hà Nội");
        s.command(&mut c, Command::Save, "hà nội");
        assert!(s.invalid);
        s.command(&mut c, Command::Duplicate("Hà Nội".into()), "A");
        s.command(&mut c, Command::Rename("A".into()), "B");
        c.menu.width = 399;
        s.command(&mut c, Command::Select("B".into()), "");
        assert_eq!(c.menu.width, MenuBar::default().width);
        let data = toml::to_string(&c.themes).unwrap();
        for key in ["pins", "hide_idle_pill", "codex", "agents", "win_key", "clipboard", "notes.json"] {
            assert!(!data.contains(key));
        }
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()).themes, c.themes);
        s.command(&mut c, Command::Delete("B".into()), "");
        assert_eq!(c.themes.saved.len(), 2);
        s.command(&mut c, Command::Confirm("B".into()), "");
        s.command(&mut c, Command::Delete("B".into()), "");
        assert_eq!(c.bar.visual_preset, VisualPreset::Custom);
        assert!(c.themes.active.is_none());
        assert_eq!(c.themes.saved.len(), 1);
    }
    #[cfg(windows)]
    #[test]
    fn locked_apply_keeps_the_original_and_draft() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = std::env::temp_dir().join(format!("smooth-theme-{}.toml", std::process::id()));
        let mut c = Config::default();
        c.save(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        let mut s = Session::new(&c);
        s.edit(&mut c, |c| c.menu.width = 333);
        let lock = std::fs::OpenOptions::new().read(true).share_mode(1).open(&path).unwrap();
        assert!(s.apply(&c, &path).is_err());
        assert!(s.error.is_some());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(s.committed(&c), Config::default());
        drop(lock);
        s.apply(&c, &path).unwrap();
        assert_eq!(Config::load(&path), c);
        std::fs::remove_file(path).unwrap();
    }
}
