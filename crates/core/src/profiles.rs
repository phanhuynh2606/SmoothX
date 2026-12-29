//! Profiles remember the desktop layout, never a second copy of accounts or shortcuts.
use crate::config::{Bar, Config, Edge, Glass, Hide, Island, Look, MotionStyle, Theme};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    #[default]
    Personal,
    Developer,
    Gaming,
    Media,
    Focus,
    Minimal,
}

impl Profile {
    pub const ALL: [Self; 6] = [Self::Personal, Self::Developer, Self::Gaming, Self::Media, Self::Focus, Self::Minimal];
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profiles {
    pub active: Profile,
    saved: BTreeMap<Profile, Desktop>,
}

// Only profile overrides belong here. Visual preset, launch bounce and privacy stay shared.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Desktop {
    look: Look,
    order: Vec<Island>,
    edge: Edge,
    dual: bool,
    radius: f32,
    icon_size: f32,
    mac_icon_size: Option<f32>,
    reserve_space: bool,
    hide: Hide,
    quiet: bool,
    step_aside: bool,
}

impl Desktop {
    fn preset(profile: Profile) -> Self {
        use Island::*;
        let bar = Bar::default();
        let mut look = Look::default();
        let order = match profile {
            Profile::Personal => bar.order,
            Profile::Developer => vec![Developer, Cpu, Memory, Status, Pill, Ai, Github, Apps],
            Profile::Gaming => {
                look.style = MotionStyle::Calm;
                look.glass = Glass::Solid;
                vec![Network, Cpu, Memory, Status, Pill, Apps]
            }
            Profile::Media => vec![Wallpaper, Pill, Apps, Status],
            Profile::Focus => vec![Status, Pill, Apps, ScreenTime],
            Profile::Minimal => vec![Status, Pill, Apps],
        };
        Self {
            look,
            order,
            edge: bar.edge,
            dual: profile == Profile::Developer,
            radius: bar.radius,
            icon_size: bar.icon_size,
            mac_icon_size: None,
            reserve_space: bar.reserve_space,
            hide: if profile == Profile::Gaming { Hide::Covered } else { Hide::Never },
            quiet: matches!(profile, Profile::Focus | Profile::Gaming),
            step_aside: true,
        }
    }
}

impl Config {
    pub fn switch_profile(&mut self, profile: Profile) {
        if self.profiles.active == profile {
            return;
        }
        let current = Desktop {
            look: self.look.clone(),
            order: self.bar.order.clone(),
            edge: self.bar.edge,
            dual: self.bar.dual,
            radius: self.bar.radius,
            icon_size: self.bar.icon_size,
            mac_icon_size: self.bar.mac_icon_size,
            reserve_space: self.bar.reserve_space,
            hide: self.bar.hide,
            quiet: self.alerts.do_not_disturb,
            step_aside: self.games.step_aside,
        };
        self.profiles.saved.insert(self.profiles.active, current);
        self.themes.active = None;
        self.profiles.active = profile;
        let next = self.profiles.saved.remove(&profile).unwrap_or_else(|| Desktop::preset(profile));
        self.look = next.look;
        self.bar.order = next.order;
        self.bar.edge = next.edge;
        self.bar.dual = next.dual;
        self.bar.radius = next.radius;
        self.bar.icon_size = next.icon_size;
        self.bar.mac_icon_size = next.mac_icon_size;
        self.bar.reserve_space = next.reserve_space;
        self.bar.hide = next.hide;
        self.alerts.do_not_disturb = next.quiet;
        self.games.step_aside = next.step_aside;
        self.repair();
    }
}

#[derive(Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub theme: Theme,
    pub glass: Glass,
    pub accent: &'static str,
    pub tint: f32,
}

impl Preset {
    pub const ALL: [Self; 4] = [
        Self { name: "Aurora", theme: Theme::Dark, glass: Glass::Live, accent: "#8C97FF", tint: 0.58 },
        Self { name: "Glacier", theme: Theme::Light, glass: Glass::Wallpaper, accent: "#2276CD", tint: 0.76 },
        Self { name: "Rose", theme: Theme::Light, glass: Glass::Live, accent: "#BE4075", tint: 0.70 },
        Self { name: "Onyx", theme: Theme::Dark, glass: Glass::Solid, accent: "#56D6AE", tint: 0.95 },
    ];

    pub fn apply(self, look: &mut Look) {
        look.theme = self.theme;
        look.glass = self.glass;
        look.accent = self.accent.into();
        look.tint = self.tint;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_appearance_keeps_profile_layout_and_privacy_after_reload() {
        use crate::config::{Agents, VisualPreset};
        let mut c = Config::default();
        c.bar.order = vec![Island::Notes, Island::Status, Island::Pill, Island::Apps];
        c.bar.hide_idle_pill = true;
        c.bar.launch_bounce = Some(true);
        c.bar.magnify = false;
        c.ai.t3 = false;
        c.ai.claude = false;
        c.ai.codex = false;
        Preset::ALL[2].apply(&mut c.look);
        let personal = c.clone();
        for &preset in VisualPreset::ALL {
            c.bar.visual_preset = preset;
            let _ = (c.bar.edges(), c.bar.island_radius(48.0));
            let mut expected = personal.clone();
            expected.bar.visual_preset = preset;
            assert_eq!(c, expected);
        }
        c.bar.visual_preset = VisualPreset::LiquidGlass;
        c.switch_profile(Profile::Gaming);
        assert!(c.alerts.do_not_disturb && c.launch_bounce() && !c.bar.magnify);
        assert_eq!(c.bar.visual_preset, VisualPreset::LiquidGlass);
        assert!(c.bar.dual_bar() && !c.bar.dual);
        assert!(c.bar.hide_idle_pill && !c.ai.has_sources());
        assert_eq!(c.alerts.agents, Agents::Off);
        Preset::ALL[3].apply(&mut c.look);
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.switch_profile(Profile::Personal);
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(c.look, personal.look);
        assert_eq!(c.bar.visual_preset, VisualPreset::LiquidGlass);
        assert_eq!(c.bar.corner_radius(), 21.0);
        c.bar.visual_preset = VisualPreset::SmoothX;
        assert_eq!(c.bar, personal.bar);
        assert_eq!(c.ai, personal.ai);
        assert_eq!(c.alerts, personal.alerts);
        c.switch_profile(Profile::Gaming);
        assert_eq!(c.look.accent, "#56D6AE");
        assert_eq!(c.bar.visual_preset, VisualPreset::SmoothX);
    }

    #[test]
    fn profiles_remember_tweaks_across_restarts_but_keep_shared_settings() {
        let mut c = Config::default();
        c.bar.radius = 7.0;
        c.bar.edge = Edge::Top;
        c.bar.reserve_space = false;
        c.switch_profile(Profile::Developer);
        assert!(c.bar.reserve_space);
        assert!(c.bar.dual && c.bar.order.contains(&Island::Developer));
        Preset::ALL[2].apply(&mut c.look);
        c.switch_profile(Profile::Gaming);
        assert!(c.alerts.do_not_disturb && c.games.step_aside);
        c.general.language = "vi".into();
        c.bar.pins = Some(vec!["editor".into()]);
        let mut restored = Config::parse(&toml::to_string_pretty(&c).unwrap());
        restored.switch_profile(Profile::Developer);
        assert_eq!(restored.look.accent, "#BE4075");
        restored.switch_profile(Profile::Personal);
        assert_eq!(restored.look, Look::default());
        assert_eq!(restored.bar.radius, 7.0);
        assert_eq!(restored.bar.edge, Edge::Top);
        assert!(!restored.bar.reserve_space);
        assert!(!restored.alerts.do_not_disturb);
        assert_eq!(restored.general.language, "vi");
        assert_eq!(restored.bar.pins.unwrap(), ["editor"]);
    }
}
