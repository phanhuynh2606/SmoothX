//! The Developer panel requests local snapshots on a worker thread.
use crate::util;
use smooth_core::developer::{git_status, projects, Project, Widget, MAX_BYTES, MAX_WIDGETS};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::os::windows::{fs::MetadataExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, FILE_ATTRIBUTE_REPARSE_POINT};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

#[derive(Default, PartialEq)]
pub struct Dashboard {
    pub projects: Vec<Status>,
    pub widgets: Vec<Widget>,
    pub invalid: bool,
    pub editor: bool,
}

#[derive(PartialEq)]
pub struct Status {
    pub project: Project,
    pub available: bool,
    pub git: Option<(String, usize)>,
    pub online: bool,
}

#[derive(Clone)]
pub enum Open {
    Configure,
    Folder(String),
    Editor(String),
}

fn installed(relative: &str) -> Option<PathBuf> {
    ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(|var| {
            let base = PathBuf::from(std::env::var_os(var)?);
            let dir = if var == "LOCALAPPDATA" { base.join("Programs") } else { base };
            Some(dir.join(relative))
        })
        .find(|p| p.is_absolute() && p.is_file())
}

const CODE: &str = r"Microsoft VS Code\Code.exe";
const CONFIG: &str = "projects.toml";

fn directory(path: &Path) -> bool {
    let Some(root) = path.ancestors().last() else { return false };
    const FIXED: u32 = 3;
    path.is_absolute()
        && unsafe { GetDriveTypeW(&HSTRING::from(root)) == FIXED }
        && path.ancestors().collect::<Vec<_>>().iter().rev().all(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0))
}

fn configure(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    match File::create_new(dir.join(CONFIG)) {
        Ok(mut f) => f.write_all(include_bytes!("../../../docs/widgets/projects.toml")),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

pub fn open(target: Open) -> bool {
    let (path, editor) = match target {
        Open::Configure => {
            let dir = util::data_dir().join("widgets");
            return configure(&dir).is_ok() && util::open(&dir.to_string_lossy());
        }
        Open::Folder(path) => (path, false),
        Open::Editor(path) => (path, true),
    };
    if !directory(Path::new(&path)) {
        return false;
    }
    if editor {
        installed(CODE).is_some_and(|exe| Command::new(exe).arg(path).spawn().is_ok())
    } else {
        util::open(&path)
    }
}

fn text(path: &Path) -> Option<String> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 || m.len() > MAX_BYTES {
        return None;
    }
    let mut s = String::new();
    (File::open(path).ok()?.take(MAX_BYTES + 1).read_to_string(&mut s).ok()? as u64 <= MAX_BYTES).then_some(s)
}

pub fn read() -> Dashboard {
    load(&util::data_dir().join("widgets"))
}

fn load(dir: &Path) -> Dashboard {
    let mut result = Dashboard::default();
    let files = match fs::read_dir(dir) {
        Ok(files) => files,
        Err(e) => {
            result.invalid = e.kind() != ErrorKind::NotFound;
            return result;
        }
    };
    let config = dir.join(CONFIG);
    if config.try_exists().unwrap_or(true) {
        match text(&config).and_then(|s| projects(&s)) {
            Some(list) => {
                result.editor = !list.is_empty() && installed(CODE).is_some();
                result.projects = list.into_iter().map(status).collect();
            }
            None => result.invalid = true,
        }
    }
    let mut paths = Vec::new();
    for entry in files.take(128) {
        let Ok(file) = entry else {
            result.invalid = true;
            continue;
        };
        if file.path().extension().is_some_and(|s| s.eq_ignore_ascii_case("json")) {
            paths.push(file.path());
        }
    }
    paths.sort();
    result.invalid |= paths.len() > MAX_WIDGETS;
    for path in paths.iter().take(MAX_WIDGETS) {
        match text(path).and_then(|s| Widget::parse(&s)) {
            Some(widget) => result.widgets.push(widget),
            None => result.invalid = true,
        }
    }
    result
}

fn status(project: Project) -> Status {
    let path = Path::new(&project.path);
    let available = directory(path);
    let online = project.port.is_some_and(|port| TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port.get()).into(), Duration::from_millis(150)).is_ok());
    let git = if available && project.git && path.join(".git").exists() { git(path) } else { None };
    Status { project, available, git, online }
}

fn git(path: &Path) -> Option<(String, usize)> {
    let exe = installed(r"Git\cmd\git.exe")?;
    let run = |args: &[&str]| {
        let mut cmd = Command::new(&exe);
        cmd.arg("-C")
            .arg(path)
            .args(["--no-pager", "--no-optional-locks", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=NUL"])
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "NUL")
            .env_remove("GIT_DIR")
            .env_remove("GIT_COMMON_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0);
        output(cmd)
    };
    // A clean filter can run another program even during a read-only status.
    let keys = run(&["config", "--name-only", "--list", "--includes"])?;
    if String::from_utf8_lossy(&keys).lines().any(|k| k.starts_with("filter.")) {
        return None;
    }
    let data = run(&["status", "--porcelain=v2", "--branch", "--no-ahead-behind", "--no-renames", "--untracked-files=all", "--ignore-submodules=all", "-z"])?;
    git_status(&data)
}

fn output(mut cmd: Command) -> Option<Vec<u8>> {
    const LIMIT: u64 = 256 * 1024;
    let mut child = cmd.spawn().ok()?;
    let mut pipe = child.stdout.take()?.take(LIMIT + 1);
    std::thread::scope(|scope| {
        let reader = scope.spawn(move || {
            let mut bytes = Vec::new();
            pipe.read_to_end(&mut bytes).ok()?;
            (bytes.len() as u64 <= LIMIT).then_some(bytes)
        });
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(exit)) if exit.success() => return reader.join().ok()?,
                Ok(None) if start.elapsed() < Duration::from_secs(2) => std::thread::sleep(Duration::from_millis(15)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_small_widgets_and_preserves_user_projects() {
        let dir = std::env::temp_dir().join(format!("smoothx-widgets-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        configure(&dir).unwrap();
        assert!(!load(&dir).invalid);
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let config = format!("[[project]]\nname = 'Test'\npath = '{}'\nport = {port}", dir.display());
        fs::write(dir.join(CONFIG), &config).unwrap();
        configure(&dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join(CONFIG)).unwrap(), config);
        fs::write(dir.join("valid.json"), include_bytes!("../../../docs/widgets/build.json")).unwrap();
        fs::write(dir.join("huge.json"), vec![b' '; MAX_BYTES as usize + 1]).unwrap();
        let data = load(&dir);
        assert!(data.invalid);
        assert_eq!(data.widgets.len(), 1);
        assert!(data.projects[0].online && data.projects[0].available);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn git_reports_untracked_files_and_refuses_repository_filters() {
        let Some(exe) = installed(r"Git\cmd\git.exe") else { return };
        let dir = std::env::temp_dir().join(format!("smoothx git-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut init = Command::new(exe);
        init.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_COMMON_DIR");
        assert!(init.args(["init", "-q", "-b", "main"]).arg(&dir).status().unwrap().success());
        fs::write(dir.join("new.txt"), "data").unwrap();
        assert_eq!(git(&dir), Some(("main".into(), 1)));
        let mut config = File::options().append(true).open(dir.join(".git/config")).unwrap();
        writeln!(config, "\n[filter \"custom\"]\n\tclean = unused").unwrap();
        drop(config);
        assert_eq!(git(&dir), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
