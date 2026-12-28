//! Data-only developer widgets. The JSON format cannot name a path or an action.
use serde::Deserialize;
use std::num::NonZeroU16;

pub const MAX_WIDGETS: usize = 16;
pub const MAX_BYTES: u64 = 16 * 1024;

#[derive(Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    #[default]
    Accent,
    Good,
    Warn,
    Bad,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Widget {
    pub version: u8,
    pub title: String,
    pub value: String,
    #[serde(default)]
    pub detail: String,
    pub progress: Option<u8>,
    #[serde(default)]
    pub tone: Tone,
}

fn label(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(|c| c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
}

impl Widget {
    pub fn parse(text: &str) -> Option<Self> {
        let w: Self = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        (w.version == 1 && label(&w.title, 48) && label(&w.value, 48) && (w.detail.is_empty() || label(&w.detail, 96)) && w.progress.is_none_or(|p| p <= 100)).then_some(w)
    }
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub path: String,
    pub port: Option<NonZeroU16>,
    #[serde(default)]
    pub git: bool,
}

pub fn projects(text: &str) -> Option<Vec<Project>> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct File {
        #[serde(default)]
        project: Vec<Project>,
    }
    let list = toml::from_str::<File>(text.trim_start_matches('\u{feff}')).ok()?.project;
    (list.len() <= 8 && list.iter().all(|p| label(&p.name, 48) && local_path(&p.path))).then_some(list)
}

/// Require a drive and plain directory components, excluding UNC, device and shell paths.
fn local_path(path: &str) -> bool {
    matches!(path.as_bytes(), [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic())
        && label(path, 512)
        && path[3..].trim_end_matches(['/', '\\']).split(['/', '\\']).all(|s| !s.is_empty() && !s.ends_with(['.', ' ']) && !s.contains([':', '"', '<', '>', '|', '*', '?']))
}

/// Porcelain v2 with -z and --no-renames. Paths may contain newlines and need not be UTF-8.
pub fn git_status(data: &[u8]) -> Option<(String, usize)> {
    let mut name = None;
    let mut oid = None;
    let mut changed = 0;
    for line in data.strip_suffix(&[0])?.split(|b| *b == 0) {
        if let Some(branch) = line.strip_prefix(b"# branch.head ") {
            name = Some(std::str::from_utf8(branch).ok()?);
        } else if let Some(id) = line.strip_prefix(b"# branch.oid ") {
            oid = std::str::from_utf8(id).ok()?.get(..8);
        } else if matches!(line, [b'1' | b'u' | b'?', b' ', ..]) {
            changed += 1;
        } else if !line.starts_with(b"# ") {
            return None;
        }
    }
    let name = match name? {
        "(detached)" => oid?,
        s => s,
    };
    label(name, 255).then(|| (name.into(), changed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_schema_has_no_commands_or_urls() {
        let widget = Widget::parse(include_str!("../../../docs/widgets/build.json")).unwrap();
        assert_eq!(widget.progress, Some(85));
        assert_eq!(widget.tone, Tone::Good);
        let base = r#""version":1,"title":"Build","value":"12""#;
        assert!(Widget::parse(&format!("\u{feff}{{{base}}}")).is_some());
        for extra in [r#""command":"calc""#, r#""url":"file://local""#, r#""progress":101"#, r#""detail":"bad\ntext""#, r#""tone":"unknown""#] {
            assert!(Widget::parse(&format!("{{{base},{extra}}}")).is_none());
        }
        assert!(Widget::parse(r#"{"version":2,"title":"A","value":"B"}"#).is_none());
        assert!(Widget::parse(&format!(r#"{{"version":1,"title":"A","value":"{}"}}"#, "x".repeat(49))).is_none());
    }

    #[test]
    fn only_local_projects_and_valid_ports() {
        let entry = "[[project]]\nname = 'App'\npath = 'C:\\Dev Tools\\App'\n";
        let list = projects(&format!("{entry}port = 5173\ngit = true")).unwrap();
        assert_eq!(list[0].port.unwrap().get(), 5173);
        assert!(list[0].git);
        assert!(projects(&entry.repeat(9)).is_none());
        for extra in ["port = 0", "port = 65536", "exe = 'calc'"] {
            assert!(projects(&format!("{entry}{extra}")).is_none());
        }
        for path in [r"\\host\share", r"\\?\C:\app", "C:dir", "D:/../windows", "D:/abc:ads", "file:///C:/Dir", "https://site", "C:/\"app"] {
            assert!(!local_path(path));
        }
    }

    #[test]
    fn git_counts_records_and_handles_detached_head() {
        let status = b"# branch.head feat/ui\0# branch.upstream origin/feat/ui\x001 M. changed\0? new\nfile\0u UU merge\0";
        assert_eq!(git_status(status), Some(("feat/ui".into(), 3)));
        assert_eq!(git_status(b"# branch.oid 12345678abcd\0# branch.head (detached)\0"), Some(("12345678".into(), 0)));
        assert_eq!(git_status(b"# branch.head main\0? truncated"), None);
        assert_eq!(git_status(b"?? unknown\0"), None);
    }
}
