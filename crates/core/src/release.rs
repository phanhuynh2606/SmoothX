//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use crate::config::UpdateMode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where releases come from.
pub const REPO: &str = "phanhuynh2606/SmoothX";
/// The file of a release that is the program.
pub const FILE: &str = "smoothx.exe";
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);
impl Version {
    /// `0.2.0`, also with a `v` in front. A beta has more after that and is not for everybody, so it is none.
    pub fn parse(s: &str) -> Option<Version> {
        let mut n = s.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: Vec<Note>,
    /// Where the program can be fetched, and the same for somebody who has signed in.
    pub url: String,
    pub api: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
    pub page: String,
}

/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the file is none.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    metadata(&v)
}
fn metadata(v: &Value) -> Option<Release> {
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if v.get("draft")?.as_bool()? || v.get("prerelease")?.as_bool()? {
        return None;
    }
    let file = v.get("assets")?.as_array()?.iter().find(|a| text(a, "name") == FILE)?;
    let digest = text(file, "digest").to_lowercase();
    let r = Release {
        version: Version::parse(&text(v, "tag_name"))?,
        notes: notes(&text(v, "body")),
        url: text(file, "browser_download_url"),
        api: text(file, "url"),
        size: file.get("size")?.as_u64()?,
        sum: digest.strip_prefix("sha256:")?.into(),
        page: text(v, "html_url"),
    };
    let ours = r.url.starts_with(&format!("https://github.com/{REPO}/releases/download/"))
        && r.api.starts_with(&format!("https://api.github.com/repos/{REPO}/releases/assets/"))
        && r.page.starts_with(&format!("https://github.com/{REPO}/releases/"));
    let whole = r.sum.len() == 64 && r.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=LARGEST).contains(&r.size);
    (ours && whole).then_some(r)
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    Newest(Release),
    Current(Release),
    Nothing,
    Silence,
}

/// Both metadata and the checksum list must belong to this release before it is offered.
pub fn check(status: u16, json: &str, own: Version, fetch: impl FnOnce(&str, &str) -> (u16, String)) -> Answer {
    use Answer::*;
    if status == 404 {
        return Nothing;
    }
    if status != 200 {
        return Silence;
    }
    let Ok(v) = serde_json::from_str::<Value>(json) else { return Silence };
    if v["draft"].as_bool().is_none() || v["prerelease"].as_bool().is_none() || !v["tag_name"].is_string() || !v["assets"].is_array() {
        return Silence;
    }
    let Some(r) = metadata(&v) else { return Nothing };
    let Some(sum) = v["assets"].as_array().and_then(|a| a.iter().find(|s| s["name"] == "SHA256SUMS.txt")) else { return Nothing };
    let Some(url) = sum["browser_download_url"].as_str() else { return Nothing };
    let api = sum["url"].as_str().unwrap_or("");
    let Some(dir) = r.url.strip_suffix(FILE) else { return Nothing };
    if url.strip_suffix("SHA256SUMS.txt") != Some(dir) || !api.starts_with(&format!("https://api.github.com/repos/{REPO}/releases/assets/")) {
        return Nothing;
    }
    let (status, body) = fetch(url, api);
    if status == 404 {
        return Nothing;
    }
    if status != 200 {
        return Silence;
    }
    let mut entries = body.lines().filter_map(|line| {
        let mut fields = line.split_whitespace();
        let hash = fields.next()?;
        let file = fields.next()?;
        (matches!(file, "smoothx.exe" | "*smoothx.exe") && fields.next().is_none()).then_some(hash)
    });
    if !entries.next().is_some_and(|s| s.eq_ignore_ascii_case(&r.sum)) || entries.next().is_some() {
        return Nothing;
    }
    if r.version > own {
        Newest(r)
    } else {
        Current(r)
    }
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            *t = format!("{t} {}", plain(l));
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v.truncate(60);
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some((b, c)) = rest[a..].find("](").and_then(|b| Some((a + b, a + b + rest[a + b..].find(')')?))) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
    /// Keep the highest rollback even after its one-time notice has been shown.
    pub blocked: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => {
                if Version::parse(&f) > Version::parse(&self.blocked) {
                    self.blocked.clone_from(&f);
                }
                Some(News::Failed(f))
            }
            _ => was.filter(|w| *w < own).map(|_| News::Updated),
        }
    }
    pub fn auto_install(&self, mode: UpdateMode, v: Version) -> bool {
        mode == UpdateMode::Automatic && v > Version::own() && Version::parse(&self.blocked).is_none_or(|blocked| v > blocked)
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: Version) -> bool {
        let new = Version::parse(&self.told).is_none_or(|t| t < v);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(change: impl Fn(&mut Value)) -> Value {
        let mut v = serde_json::json!({
            "tag_name": "v0.3.0", "draft": false, "prerelease": false, "html_url": "https://github.com/phanhuynh2606/SmoothX/releases/tag/v0.3.0",
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": "smoothx.exe", "size": 3000000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": "https://api.github.com/repos/phanhuynh2606/SmoothX/releases/assets/1",
                "browser_download_url": "https://github.com/phanhuynh2606/SmoothX/releases/download/v0.3.0/smoothx.exe",
            }],
        });
        change(&mut v);
        v
    }
    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        read(&sample(change).to_string())
    }

    #[test]
    fn latest_requires_a_matching_checksum_and_never_confuses_api_errors_with_current() {
        use Answer::*;
        let mut v = sample(|_| {});
        let own = Version(0, 3, 0);
        let run = |v: &Value, own, status, text: &str| check(200, &v.to_string(), own, |_, _| (status, text.into()));
        assert_eq!(run(&v, own, 200, ""), Nothing);
        let hash = read(&v.to_string()).unwrap().sum;
        let good = format!("{hash}  smoothx.exe\n");
        v["assets"].as_array_mut().unwrap().push(serde_json::json!({"name":"SHA256SUMS.txt","url":format!("https://api.github.com/repos/{REPO}/releases/assets/2"),"browser_download_url":format!("https://github.com/{REPO}/releases/download/v0.3.0/SHA256SUMS.txt")}));
        for k in ["draft", "prerelease"] {
            let mut hidden = v.clone();
            hidden[k] = true.into();
            assert_eq!(run(&hidden, own, 200, &good), Nothing);
        }
        for status in [0, 403, 429, 500, 503, 504] {
            assert_eq!(check(status, "", own, |_, _| unreachable!()), Silence);
            assert_eq!(run(&v, own, status, &good), Silence);
        }
        for bad in ["{", "null", "{}", "[]"] {
            assert_eq!(check(200, bad, own, |_, _| unreachable!()), Silence);
        }
        assert_eq!(check(404, "", own, |_, _| unreachable!()), Nothing);
        assert_eq!(run(&v, own, 404, ""), Nothing);
        for bad in ["", "abc  smoothx.exe", &format!("{hash}  wrong.exe"), &format!("{good}{good}"), &format!("{}  smoothx.exe", "0".repeat(64))] {
            assert_eq!(run(&v, own, 200, bad), Nothing);
        }
        assert!(matches!(run(&v, Version(0, 2, 0), 200, &good), Newest(_)));
        for version in [own, Version(1, 0, 0)] {
            assert!(matches!(run(&v, version, 200, &good), Current(_)));
        }
        v["assets"].as_array_mut().unwrap().remove(0);
        assert_eq!(run(&v, own, 200, &good), Nothing);
    }

    #[test]
    fn versions() {
        let v = |s| Version::parse(s);
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size), (Version(0, 3, 0), 3_000_000));
        assert!(r.sum.starts_with("ba7816bf"));
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["draft"] = true.into()), None);
        assert_eq!(answer(|v| v["prerelease"] = Value::Null), None);
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smoothx-arm64.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smooth.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "https://github.com/fursonek/smooth/releases/download/v0.3.0/smoothx.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/phanhuynh2606/SmoothX/releases/download/v0.3.0/smoothx.exe".into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn told_once() {
        let mut m = Memory::default();
        assert!(m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 2, 9)) && m.tell(Version(0, 3, 1)));
    }
    #[test]
    fn automatic_updates_skip_rolled_back_versions_even_after_restart() {
        let own = Version::own();
        let next = Version(own.0 + 1, 0, 0);
        let mut m = Memory::default();
        assert!(!m.auto_install(UpdateMode::Off, next));
        assert!(!m.auto_install(UpdateMode::NotifyOnly, next));
        assert!(!m.auto_install(UpdateMode::Automatic, own));
        assert!(m.auto_install(UpdateMode::Automatic, next));
        m.failed = next.to_string();
        assert_eq!(m.begin(own), Some(News::Failed(next.to_string())));
        let mut m: Memory = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(m.begin(own), None);
        assert!(!m.auto_install(UpdateMode::Automatic, next));
        assert!(m.auto_install(UpdateMode::Automatic, Version(next.0, 0, 1)));
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        assert_eq!(m.begin(Version(0, 3, 0)), Some(News::Updated));
        assert_eq!(m.begin(Version(0, 3, 0)), None);
        // Back to an old one by hand.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        m.failed = "0.3.1".into();
        assert_eq!(m.begin(Version(0, 2, 0)), Some(News::Failed("0.3.1".into())));
        assert_eq!(m.begin(Version(0, 2, 0)), None);
    }
}
