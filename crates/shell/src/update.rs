//! Updating. The new version is fetched, checked and tried before anything is replaced. The old file
//! stays next to it, and that old program watches over the first seconds of the new one: if it does not
//! start, everything goes back to how it was.
use crate::jobs::{Link, Msg};
use crate::{guard, win};
use smooth_core::i18n::tr;
use smooth_core::release::{self, Memory, Release, LARGEST, REPO};
use smooth_core::store;
use smooth_platform::util::{sha256, thread};
use smooth_platform::web;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS};

pub use smooth_core::release::Answer;

/// What is remembered between two runs.
pub fn memory_file() -> PathBuf {
    crate::app::file("update.json")
}
fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
/// The files next to the program that updating needs: the one to come and the one before.
fn new(exe: &Path) -> PathBuf {
    exe.with_extension("new.exe")
}
fn old(exe: &Path) -> PathBuf {
    exe.with_extension("old.exe")
}
/// Once nobody needs them any more.
pub fn clean() {
    clean_beside(&exe());
}
pub fn clean_beside(exe: &Path) {
    for f in [new(exe), old(exe)] {
        let _ = std::fs::remove_file(f);
    }
}

/// GitHub shows a private repository only to those who have signed in, and `gh` has, if it is there.
/// SmoothX itself never sees a password or a token.
fn gh(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("gh").arg("api").args(args).stdin(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).output().ok()?;
    out.status.success().then_some(out.stdout)
}

pub fn look(link: &Link, asked: bool) {
    let link = link.clone();
    thread("update", move || {
        let path = format!("repos/{REPO}/releases/latest");
        let (status, json) = match web::get(&format!("https://api.github.com/{path}")) {
            Ok(s) => (200, s),
            Err(e) if web::missing(&e) => gh(&[&path]).map_or((404, String::new()), |b| (200, String::from_utf8_lossy(&b).into_owned())),
            Err(_) => (0, String::new()),
        };
        let answer = release::check(status, &json, release::Version::own(), |url, api| {
            let bytes = match web::fetch(url, 64 * 1024, |_| {}) {
                Ok(b) => b,
                Err(e) if web::missing(&e) => match gh(&["-H", "Accept: application/octet-stream", api.trim_start_matches("https://api.github.com/")]) {
                    Some(b) => b,
                    None => return (404, String::new()),
                },
                Err(_) => return (0, String::new()),
            };
            (200, String::from_utf8_lossy(&bytes).into_owned())
        });
        link.send(Msg::Release(answer, asked));
    });
}

/// Fetch it and put it in place. When that has worked, this program only has to end.
pub fn fetch(link: &Link, r: Release, trial: bool, automatic: bool) {
    let link = link.clone();
    thread("update", move || {
        let allowed = || {
            if !automatic {
                return true;
            }
            let (tx, rx) = std::sync::mpsc::channel();
            link.send(Msg::ConfirmUpdate(tx));
            rx.recv().unwrap_or(false)
        };
        let done = install_download(&exe(), bytes(&link, &r), &r, trial, allowed);
        link.send(Msg::Updated(done));
    });
}
fn install_download(exe: &Path, download: Result<Vec<u8>, String>, r: &Release, trial: bool, allowed: impl FnOnce() -> bool) -> Result<bool, String> {
    let bytes = verify_download(download?, r)?;
    replace(exe, &bytes, r, trial, allowed)
}

fn bytes(link: &Link, r: &Release) -> Result<Vec<u8>, String> {
    let mut told = 0;
    let part = |n: usize| {
        let p = (n as u64 * 100 / r.size.max(1)).min(100);
        if p >= told + 2 {
            told = p;
            link.send(Msg::Fetched(p as f32 / 100.0));
        }
    };
    let b = match web::fetch(&r.url, LARGEST as usize, part) {
        Err(e) if web::missing(&e) => {
            let path = r.api.strip_prefix("https://api.github.com/").unwrap_or(&r.api);
            gh(&["-H", "Accept: application/octet-stream", path]).ok_or(e.message())?
        }
        b => b.map_err(|e| e.message())?,
    };
    Ok(b)
}

fn verify_download(b: Vec<u8>, r: &Release) -> Result<Vec<u8>, String> {
    if b.len() as u64 != r.size || sha256(&b) != r.sum {
        return Err(tr("What arrived is not what was published").into());
    }
    Ok(b)
}

fn replace(exe: &Path, bytes: &[u8], r: &Release, trial: bool, allowed: impl FnOnce() -> bool) -> Result<bool, String> {
    let new = new(exe);
    let write = || {
        use std::io::Write;
        let mut f = std::fs::File::create(&new)?;
        f.write_all(bytes)?;
        f.sync_all()
    };
    // A folder that belongs to administrators, for example.
    write().map_err(|e| format!("{} {e}", tr("SmoothX cannot change its own file:")))?;
    if says(&new).as_deref() != Some(&format!("{} {}", smooth_core::APP, r.version)) {
        let _ = std::fs::remove_file(&new);
        return Err(tr("The new version does not start on this computer").into());
    }
    swap(exe, r.version, trial, allowed)
}

fn swap(exe: &Path, version: release::Version, trial: bool, allowed: impl FnOnce() -> bool) -> Result<bool, String> {
    let (new, old) = (new(exe), old(exe));
    make_room(&old, Duration::from_secs(30));
    // A game may have started, or the user switched modes, while the file was being checked.
    if !allowed() {
        let _ = std::fs::remove_file(&new);
        return Ok(false);
    }
    // Windows lets a program that is running be renamed, but not overwritten.
    let swapped = std::fs::rename(exe, &old).and_then(|_| std::fs::rename(&new, exe).inspect_err(|_| drop(std::fs::rename(&old, exe))));
    swapped.map_err(|e| format!("{} {e}", tr("SmoothX cannot change its own file:")))?;
    let mut c = Command::new(&old);
    c.args(["--handover", &std::process::id().to_string(), &version.to_string()]).args(trial.then_some("--try"));
    c.creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn().map(|_| true).map_err(|e| {
        let _ = std::fs::rename(exe, &new);
        let _ = std::fs::rename(&old, exe);
        e.to_string()
    })
}
/// Right after an update the program before it still watches over this one, and Windows keeps the file of whatever is running.
fn make_room(old: &Path, time: Duration) {
    let since = Instant::now();
    while std::fs::remove_file(old).is_err() && old.exists() && since.elapsed() < time {
        std::thread::sleep(Duration::from_millis(200));
    }
}
/// What a program answers to `--version`, if it does so within a moment.
fn says(exe: &Path) -> Option<String> {
    let mut p = Command::new(exe).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().ok()?;
    // Whoever looks for viruses wants to see a new program first, and may take a while.
    let end = wait(&mut p, Duration::from_secs(20));
    if end.is_none() {
        let _ = p.kill();
    }
    let out = p.wait_with_output().ok()?;
    end.filter(|ok| *ok).map(|_| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
/// `Some(true)`: it has ended well. `None`: it is still running after that time.
fn wait(p: &mut Child, time: Duration) -> Option<bool> {
    let since = Instant::now();
    loop {
        if let Ok(Some(s)) = p.try_wait() {
            return Some(s.success());
        }
        if since.elapsed() > time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The old program, started under its new name: wait for the running copy to end, start the new one,
/// and take its place again if it ends badly or never gets anywhere.
pub fn hand_over(pid: u32, version: &str, args: &[String]) {
    if !guard::ended(pid, Duration::from_secs(20)) {
        smooth_platform::wins::end(pid);
    }
    let me = exe();
    // smoothx.old.exe → smoothx.exe
    let exe = me.with_extension("").with_extension("exe");
    if exe == me {
        return;
    }
    let start = || Command::new(&exe).args(args).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
    let ok = start().is_ok_and(|mut p| match wait(&mut p, Duration::from_secs(20)) {
        // Somebody may have closed it already.
        Some(ok) => ok,
        None if win::there() => true,
        None => {
            let _ = p.kill();
            false
        }
    });
    if ok {
        return;
    }
    // Its guard may still be busy with the taskbar, so the file can be renamed but not deleted.
    let _ = std::fs::remove_file(new(&exe));
    if std::fs::rename(&exe, new(&exe)).and_then(|_| std::fs::rename(&me, &exe)).is_ok() {
        let mut m: Memory = store::load(&memory_file());
        m.failed = version.into();
        let _ = store::save(&memory_file(), &m);
    }
    let _ = start();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_complete_matching_download_can_be_installed() {
        let r = Release {
            version: release::Version(1, 0, 0),
            size: 3,
            sum: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            url: String::new(),
            api: String::new(),
            page: String::new(),
            notes: vec![],
        };
        for bad in [b"ab".as_slice(), b"abd", b"abcd"] {
            assert!(verify_download(bad.to_vec(), &r).is_err());
        }
        assert_eq!(verify_download(b"abc".to_vec(), &r).unwrap(), b"abc");
    }
    #[test]
    fn names_of_the_files() {
        let exe = Path::new(r"C:\Some.folder\smoothx.exe");
        assert_eq!(new(exe), Path::new(r"C:\Some.folder\smoothx.new.exe"));
        assert_eq!(old(exe).with_extension("").with_extension("exe"), exe);
    }
    /// Two updates in a row: the second one waits for the watch of the first to end.
    #[test]
    fn waits_for_a_file_in_use() {
        use std::os::windows::fs::OpenOptionsExt;
        let old = std::env::temp_dir().join(format!("smooth-room-{}.exe", std::process::id()));
        std::fs::write(&old, "the one before").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&old).unwrap();
        make_room(&old, Duration::from_millis(100));
        assert!(old.exists());
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(held);
        });
        make_room(&old, Duration::from_secs(20));
        assert!(!old.exists());
        t.join().unwrap();
    }
    /// Something that is not the program must leave the running one alone.
    #[test]
    fn a_wrong_file_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("smooth-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("smoothx.exe");
        std::fs::write(&exe, "the old one").unwrap();
        let r = Release { version: release::Version(9, 9, 9), notes: vec![], url: String::new(), api: String::new(), size: 0, sum: String::new(), page: String::new() };
        for failed in [Err("timeout".into()), Ok(b"truncated".to_vec())] {
            assert!(install_download(&exe, failed, &r, false, || panic!("unverified")).is_err());
            assert_eq!(std::fs::read_to_string(&exe).unwrap(), "the old one");
            assert!(!new(&exe).exists() && !old(&exe).exists());
        }
        assert!(replace(&exe, b"not a program", &r, false, || panic!("not verified")).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "the old one");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_deferred_update_discards_the_download_and_keeps_the_running_copy() {
        let dir = std::env::temp_dir().join(format!("smooth-defer-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("smoothx.exe");
        std::fs::write(&exe, "running").unwrap();
        std::fs::write(new(&exe), "verified").unwrap();
        assert_eq!(swap(&exe, release::Version(9, 9, 9), false, || false), Ok(false));
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "running");
        assert!(!new(&exe).exists() && !old(&exe).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
