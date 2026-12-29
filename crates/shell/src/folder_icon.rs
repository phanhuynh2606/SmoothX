//! Explorer default icons and the per-folder verb. Keep the on-disk format compatible with earlier blue folders.
use smooth_core::i18n::tr;
use smooth_platform::{apps, util};
use std::fs;
use std::io::{self, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use windows::core::{Error, HSTRING};
use windows::Win32::System::Registry::{HKEY, HKEY_LOCAL_MACHINE};
use windows::Win32::{
    Foundation::E_FAIL,
    Storage::FileSystem::*,
    System::Registry::HKEY_CURRENT_USER,
    UI::{
        Shell::{SHChangeNotify, SHCNE_UPDATEITEM, SHCNF_PATHW},
        WindowsAndMessaging::*,
    },
};

const KEY: &str = r"Software\Classes\Directory\shell\SmoothX.FolderIcon";
const ICON: &str = ".smoothx-folder.ico";
const INI: &str = "desktop.ini";
const OLD_BLUE: &[u8] = include_bytes!("../res/folder.ico");
const BLUE: &[u8] = include_bytes!("../res/glass.ico");

const SHELL_ICONS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons";
const SLOTS: [&str; 2] = ["3", "4"];

fn shared_icon() -> windows::core::Result<std::path::PathBuf> {
    let dir = apps::known_dir(&windows::Win32::UI::Shell::FOLDERID_ProgramFiles).ok_or_else(|| Error::new(E_FAIL, "Program Files"))?;
    Ok(dir.join("SmoothX").join("folder-blue.ico"))
}

pub fn enabled() -> bool {
    shared_icon().is_ok_and(|p| SLOTS.iter().any(|k| util::reg_text(HKEY_LOCAL_MACHINE, SHELL_ICONS, k).is_some_and(|v| v.eq_ignore_ascii_case(&p.to_string_lossy()))))
}

pub fn request(on: bool) -> windows::core::Result<bool> {
    use windows::core::{w, PCWSTR};
    use windows::Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0},
        System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE},
        UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW},
    };
    let exe = HSTRING::from(std::env::current_exe()?.as_os_str());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: if on { w!("--blue-folders") } else { w!("--restore-folders") },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info)?;
        let mut code = 1;
        let ok = WaitForSingleObject(info.hProcess, INFINITE) == WAIT_OBJECT_0 && GetExitCodeProcess(info.hProcess, &mut code).is_ok();
        CloseHandle(info.hProcess)?;
        Ok(ok && code == 0)
    }
}

// The elevated command takes no supplied paths or data. Never replace someone else's icon.
pub fn apply_system(on: bool) -> windows::core::Result<()> {
    use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    set_default(HKEY_LOCAL_MACHINE, SHELL_ICONS, &shared_icon()?, on)?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    Ok(())
}

fn set_default(root: HKEY, key: &str, path: &Path, on: bool) -> windows::core::Result<()> {
    let dir = path.parent().unwrap();
    let value = path.to_string_lossy();
    let owns = |k: &str| util::reg_text(root, key, k).is_some_and(|v| v.eq_ignore_ascii_case(&value));
    let occupied = || Error::new(E_FAIL, format!("{}\n{key}\n{value}", tr("That did not work")));
    if on {
        let missing = SLOTS.map(|k| util::reg_bytes(root, key, k).is_none());
        if SLOTS.iter().enumerate().any(|(i, k)| !missing[i] && !owns(k)) {
            return Err(occupied());
        }
        if !dir.try_exists()? {
            fs::create_dir(dir)?;
        }
        if fs::symlink_metadata(dir)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            return Err(occupied());
        }
        let created = !path.try_exists()?;
        if created {
            let mut file = fs::File::create_new(path)?;
            if let Err(e) = file.write_all(BLUE) {
                drop(file);
                let _ = fs::remove_file(path);
                return Err(e.into());
            }
        }
        if matches(path, OLD_BLUE) {
            let tmp = path.with_extension("upgrade");
            let mut f = fs::File::create_new(&tmp)?;
            let result = (|| {
                f.write_all(BLUE)?;
                f.sync_all()?;
                drop(f);
                fs::rename(&tmp, path)
            })();
            if let Err(e) = result {
                let _ = fs::remove_file(tmp);
                return Err(e.into());
            }
        }
        if !matches(path, BLUE) {
            return Err(occupied());
        }
        for (i, k) in SLOTS.iter().enumerate() {
            if !missing[i] {
                continue;
            }
            if let Err(e) = util::reg_set_text(root, key, k, &value) {
                for j in 0..i {
                    if missing[j] && owns(SLOTS[j]) {
                        util::reg_delete(root, key, SLOTS[j]);
                    }
                }
                if created && missing.iter().all(|x| *x) {
                    let _ = fs::remove_file(path);
                }
                return Err(e);
            }
        }
    } else {
        let mut changed = false;
        for k in SLOTS {
            if owns(k) {
                util::reg_delete(root, key, k);
                if owns(k) {
                    return Err(occupied());
                }
                changed = true;
            }
        }
        if changed && dir.try_exists()? && fs::symlink_metadata(dir)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 && (matches(path, BLUE) || matches(path, OLD_BLUE)) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

// Only switch the exact Windows default or our own entry. Keep localized names and custom icons.
fn replace_resource(ini: &Path, from: &str, to: &str) -> io::Result<Option<bool>> {
    let m = fs::symlink_metadata(ini)?;
    if !m.is_file() || m.len() > 65536 || m.file_attributes() & (FILE_ATTRIBUTE_REPARSE_POINT.0 | FILE_ATTRIBUTE_READONLY.0) != 0 {
        return Ok(None);
    }
    let bytes = fs::read(ini)?;
    if !bytes.starts_with(&[255, 254]) || bytes.len() % 2 != 0 {
        return Ok(None);
    }
    let wide: Vec<_> = bytes.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    let Ok(text) = String::from_utf16(&wide) else { return Ok(None) };
    let target = format!("IconResource={to}");
    if text.lines().any(|l| l == target) {
        return Ok(Some(false));
    }
    let line = format!("IconResource={from}");
    if !text.lines().any(|l| l == line) || text.matches(&line).count() != 1 {
        return Ok(None);
    }
    let changed = text.replacen(&line, &target, 1);
    let data: Vec<_> = changed.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let tmp = ini.with_file_name(format!(".smoothx-{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new().create_new(true).write(true).attributes(m.file_attributes()).open(&tmp)?;
    let result = (|| {
        f.write_all(&data)?;
        f.sync_all()?;
        drop(f);
        if fs::read(ini)? != bytes {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        fs::rename(&tmp, ini)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map(|_| Some(true))
}

// Quick access resolves a shell class instead of the folder's desktop.ini.
fn pin_icon(key: &str, value: &str, on: bool) -> io::Result<bool> {
    let root = HKEY_CURRENT_USER;
    let current = util::reg_text(root, key, "");
    if on && current.is_none() {
        util::reg_set_text(root, key, "", value).map_err(io::Error::other)?;
    } else if !on && current.as_deref() == Some(value) {
        util::reg_delete(root, key, "");
        if util::reg_text(root, key, "").as_deref() == Some(value) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}

fn stock_icon(key: &str, value: &str, stock: &str, on: bool) -> io::Result<bool> {
    let root = HKEY_CURRENT_USER;
    let current = util::reg_text(root, key, "").unwrap_or_default();
    if on && current.eq_ignore_ascii_case(stock) {
        util::reg_set_text(root, key, "SmoothX.OriginalIcon", &current).map_err(io::Error::other)?;
        util::reg_set_text(root, key, "", value).map_err(io::Error::other)?;
    } else if !on && current == value {
        let saved = util::reg_text(root, key, "SmoothX.OriginalIcon").filter(|s| s.eq_ignore_ascii_case(stock));
        util::reg_set_text(root, key, "", saved.as_deref().unwrap_or(stock)).map_err(io::Error::other)?;
        util::reg_delete(root, key, "SmoothX.OriginalIcon");
    } else {
        return Ok(false);
    }
    Ok(true)
}

// Local themes stay outside the executable and the elevated system-icon command.
fn sync_icon(file: &Path, fallback: &[u8]) -> io::Result<bool> {
    let custom = file.parent().unwrap().join("custom").join(file.file_name().unwrap());
    let data = fs::symlink_metadata(&custom).ok().filter(|m| m.is_file() && m.len() <= 1_048_576 && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0).and_then(|_| fs::read(custom).ok());
    let icon = data
        .as_deref()
        .filter(|v| {
            if v.len() < 22 || !v.starts_with(&[0, 0, 1, 0]) {
                return false;
            }
            let count = u16::from_le_bytes([v[4], v[5]]) as usize;
            let end = 6 + count * 16;
            count > 0
                && end <= v.len()
                && v[6..end].as_chunks::<16>().0.iter().all(|entry| {
                    let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
                    let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
                    size > 0 && offset >= end && offset.saturating_add(size) <= v.len()
                })
        })
        .unwrap_or(fallback);
    if matches(file, icon) {
        return Ok(false);
    }
    smooth_core::store::write_atomic(file, icon)?;
    Ok(true)
}

pub fn personal(on: bool) -> io::Result<()> {
    use windows::Win32::UI::Shell::*;
    if std::env::var_os("SMOOTHX_TEST").is_some() || std::env::var_os("SMOOTHX_HOME").is_some() {
        return Ok(());
    }
    let base = util::data_dir().join("folder-icons");
    let mut refresh = false;
    let system = std::env::var("SystemRoot").unwrap_or_default();
    let extra: [(_, _, _, &[u8]); 6] = [
        // Windows 11 uses separate Home classes for the navigation pane and the tab.
        ("F874310E-B6B7-47DC-BC84-B9E6B38F5903", "home", "shell32.dll,-51380", include_bytes!("../res/home.ico")),
        ("679F85CB-0220-4080-B29B-5540CC05AAB6", "home", "shell32.dll,-51380", include_bytes!("../res/home.ico")),
        ("E88865EA-0E1C-4E20-9AA6-EDCD0212C87C", "gallery", "shell32.dll,-51586", include_bytes!("../res/gallery.ico")),
        ("20D04FE0-3AEA-1069-A2D8-08002B30309D", "pc", "imageres.dll,-109", include_bytes!("../res/pc.ico")),
        ("F02C1A0D-BE21-4350-88B0-7367FC96EF3C", "network", "imageres.dll,-25", include_bytes!("../res/network.ico")),
        ("018D5C66-4533-4307-9B53-224DE2ED1FE6", "cloud", "", include_bytes!("../res/cloud.ico")),
    ];
    for (class, name, resource, icon) in extra {
        let key = format!(r"Software\Classes\CLSID\{{{class}}}\DefaultIcon");
        let file = base.join(format!("{name}.ico"));
        if on {
            refresh |= sync_icon(&file, icon)?;
        }
        let value = format!("{},0", file.display());
        if name == "cloud" {
            let stock = format!(r"{}\Microsoft\OneDrive\OneDrive.exe,5", std::env::var("LOCALAPPDATA").unwrap_or_default());
            refresh |= stock_icon(&key, &value, &stock, on)?;
        } else if !on || util::reg_text(HKEY_LOCAL_MACHINE, &key, "").is_some_and(|v| v.eq_ignore_ascii_case(&format!(r"{system}\system32\{resource}"))) {
            refresh |= pin_icon(&key, &value, on)?;
            if matches!(name, "pc" | "network") {
                let desktop = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID\{{{class}}}\DefaultIcon");
                let stock = format!(r"{system}\system32\{resource}");
                refresh |= stock_icon(&desktop, &value, &stock, on)?;
            }
        }
    }
    let disk = base.join("disk.ico");
    let icon = include_bytes!("../res/disk.ico");
    if on {
        refresh |= sync_icon(&disk, icon)?;
    }
    // Also clean up letters of disconnected drives when disabling.
    let letters = if on { smooth_platform::stats::fixed() } else { ('A'..='Z').collect() };
    for letter in letters {
        let key = format!(r"Software\Classes\Applications\Explorer.exe\Drives\{letter}\DefaultIcon");
        let other = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\DriveIcons\{letter}\DefaultIcon");
        if !on || (util::reg_bytes(HKEY_LOCAL_MACHINE, &key, "").is_none() && [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER].iter().all(|&root| util::reg_bytes(root, &other, "").is_none())) {
            refresh |= pin_icon(&key, &format!("{},0", disk.display()), on)?;
        }
    }
    let folders: [(_, _, _, _, &[u8]); 6] = [
        (FOLDERID_Desktop, 183, "B4BFCC3A-DB2C-424C-B029-7FE99A87C641", "desktop", include_bytes!("../res/desktop.ico")),
        (FOLDERID_Downloads, 184, "374DE290-123F-4565-9164-39C4925E467B", "downloads", include_bytes!("../res/downloads.ico")),
        (FOLDERID_Documents, 112, "A8CDFF1C-4878-43BE-B5FD-F8091C1C60D0", "documents", include_bytes!("../res/documents.ico")),
        (FOLDERID_Pictures, 113, "3ADD1653-EB32-4CB0-BBD7-DFA0ABB5ACCA", "pictures", include_bytes!("../res/pictures.ico")),
        (FOLDERID_Music, 108, "1CF1260C-4DD0-4EBB-811F-33C572699FDE", "music", include_bytes!("../res/music.ico")),
        (FOLDERID_Videos, 189, "A0953C92-50DC-43BF-BE83-3742FED03C9C", "videos", include_bytes!("../res/videos.ico")),
    ];
    for (id, index, class, name, icon) in folders {
        let key = format!(r"Software\Classes\CLSID\{{{class}}}\DefaultIcon");
        let file = base.join(format!("{name}.ico"));
        let value = format!("{},0", file.display());
        if !on {
            refresh |= pin_icon(&key, &value, false)?;
        }
        let Some(dir) = apps::known_dir(&id) else { continue };
        let ini = dir.join(INI);
        if dir.starts_with(r"\\") || !ini.is_file() || fs::symlink_metadata(&dir)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            continue;
        }
        if on {
            refresh |= sync_icon(&file, icon)?;
        }
        let original = format!(r"%SystemRoot%\system32\imageres.dll,-{index}");
        let blue = format!(r"%LOCALAPPDATA%\SmoothX\folder-icons\{name}.ico,0");
        let (from, to) = if on { (&original, &blue) } else { (&blue, &original) };
        let Some(changed) = replace_resource(&ini, from, to)? else { continue };
        if on {
            let stock = format!(r"{system}\system32\imageres.dll,-{index}");
            if util::reg_text(HKEY_LOCAL_MACHINE, &key, "").is_some_and(|s| s.eq_ignore_ascii_case(&stock)) {
                refresh |= pin_icon(&key, &value, true)?;
            }
        }
        if changed {
            let path = HSTRING::from(dir.as_os_str());
            unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(path.as_ptr().cast()), None) };
        }
    }
    if refresh {
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }
    Ok(())
}

pub fn menu(enabled: bool) -> windows::core::Result<()> {
    if std::env::var_os("SMOOTHX_TEST").is_some() || std::env::var_os("SMOOTHX_HOME").is_some() {
        return Ok(());
    }
    let user = HKEY_CURRENT_USER;
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    let command = format!(r#""{exe}" --folder-icon "%1""#);
    let sub = format!(r"{KEY}\command");
    if !enabled {
        if util::reg_text(user, &sub, "").as_deref() == Some(&command) {
            util::reg_delete_tree(user, KEY);
        }
        return Ok(());
    }
    util::reg_set_text(user, KEY, "MultiSelectModel", "Single")?;
    util::reg_set_text(user, KEY, "MUIVerb", &format!("SmoothX · {}", tr("Change icon…")))?;
    util::reg_set_text(user, &sub, "", &command)
}

fn settings(readonly: bool) -> Vec<u8> {
    format!("\u{feff}[.ShellClassInfo]\r\nIconResource={ICON},0\r\n; SmoothX ReadOnly={}\r\n", u8::from(readonly)).encode_utf16().flat_map(u16::to_le_bytes).collect()
}
#[derive(PartialEq, Debug, Clone, Copy)]
enum Action {
    Apply,
    Restore(bool),
}

fn matches(path: &Path, bytes: &[u8]) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 && m.len() == bytes.len() as u64) && fs::read(path).is_ok_and(|v| v == bytes)
}
fn action(dir: &Path) -> io::Result<Action> {
    let meta = fs::symlink_metadata(dir)?;
    if dir.is_absolute() && dir.parent().is_some() && meta.is_dir() && meta.file_attributes() & (FILE_ATTRIBUTE_REPARSE_POINT.0 | FILE_ATTRIBUTE_SYSTEM.0) == 0 {
        let ini = dir.join(INI);
        let icon = dir.join(ICON);
        if !ini.try_exists()? && !icon.try_exists()? {
            return Ok(Action::Apply);
        }
        if matches(&icon, BLUE) || matches(&icon, OLD_BLUE) {
            for ro in [true, false] {
                if matches(&ini, &settings(ro)) {
                    return Ok(Action::Restore(ro));
                }
            }
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}
fn create(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).attributes(FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0).open(path)?;
    if let Err(e) = f.write_all(data) {
        drop(f);
        let _ = fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}
fn change(dir: &Path, requested: Action) -> io::Result<()> {
    // Recheck after the confirmation dialog in case the user or a sync client edited the folder.
    if action(dir)? != requested {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let ini = dir.join(INI);
    let icon = dir.join(ICON);
    let mut perms = fs::metadata(dir)?.permissions();
    let readonly = perms.readonly();
    let set_readonly = |p: &mut fs::Permissions, value: bool| {
        if p.readonly() == value {
            return Ok(());
        }
        p.set_readonly(value);
        fs::set_permissions(dir, p.clone())
    };
    match requested {
        Action::Apply => {
            let data = settings(readonly);
            create(&icon, BLUE)?;
            if let Err(e) = create(&ini, &data) {
                if matches(&icon, BLUE) {
                    let _ = fs::remove_file(&icon);
                }
                return Err(e);
            }
            if let Err(e) = set_readonly(&mut perms, true) {
                if matches(&ini, &data) {
                    let _ = fs::remove_file(&ini);
                }
                if matches(&icon, BLUE) {
                    let _ = fs::remove_file(&icon);
                }
                return Err(e);
            }
        }
        Action::Restore(original) => {
            fs::remove_file(&ini)?;
            if let Err(e) = fs::remove_file(&icon) {
                let _ = create(&ini, &settings(original));
                return Err(e);
            }
            if !original {
                set_readonly(&mut perms, false)?;
            }
        }
    }
    let path = HSTRING::from(dir.as_os_str());
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(path.as_ptr().cast()), None) };
    Ok(())
}

pub fn choose(dir: &Path) -> windows::core::Result<()> {
    let fail = |e: io::Error| Error::new(E_FAIL, format!("{}\n\n{e}\n{}", tr("That did not work"), dir.display()));
    let requested = action(dir).map_err(fail)?;
    let label = match requested {
        Action::Apply => tr("Use blue folder icon in Explorer"),
        Action::Restore(_) => tr("Original icon"),
    };
    let text = HSTRING::from(format!("{label}?\n\n{}\n\n{INI}  ·  {ICON}", dir.display()));
    if unsafe { MessageBoxW(None, &text, &HSTRING::from("SmoothX · File Explorer"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND) } == IDYES {
        change(dir, requested).map_err(fail)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn personal_icon_roundtrip_preserves_other_entries() {
        let dir = std::env::temp_dir().join(format!("SmoothX Ini {}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let ini = dir.join(INI);
        let bytes: Vec<_> = "\u{feff}\r\n[.ShellClassInfo]\r\nIconResource=default\r\nInfoTip=Âm nhạc\r\n".encode_utf16().flat_map(u16::to_le_bytes).collect();
        create(&ini, &bytes).unwrap();
        assert_eq!(replace_resource(&ini, "custom", "blue").unwrap(), None);
        assert_eq!(replace_resource(&ini, "default", "blue").unwrap(), Some(true));
        assert_eq!(replace_resource(&ini, "default", "blue").unwrap(), Some(false));
        assert_eq!(replace_resource(&ini, "blue", "default").unwrap(), Some(true));
        assert!(matches(&ini, &bytes));
        fs::remove_file(ini).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn stock_only_restores_its_own_override() {
        let key = format!(r"Software\SmoothXTests\Cloud-{}", std::process::id());
        let root = HKEY_CURRENT_USER;
        util::reg_set_text(root, &key, "", "Stock").unwrap();
        assert!(stock_icon(&key, "new", "stock", true).unwrap());
        assert!(stock_icon(&key, "new", "stock", false).unwrap());
        assert_eq!(util::reg_text(root, &key, "").as_deref(), Some("Stock"));
        util::reg_set_text(root, &key, "", "custom").unwrap();
        for on in [true, false] {
            assert!(!stock_icon(&key, "new", "stock", on).unwrap());
        }
        util::reg_delete_tree(root, &key);
    }

    #[test]
    fn theme_icon_falls_back_when_truncated() {
        let base = std::env::temp_dir().join(format!("SmoothXTheme-{}", std::process::id()));
        let custom = base.join("custom");
        fs::create_dir(&base).unwrap();
        fs::create_dir(&custom).unwrap();
        let icon = base.join("home.ico");
        let source = custom.join("home.ico");
        fs::write(&source, BLUE).unwrap();
        assert!(sync_icon(&icon, OLD_BLUE).unwrap() && matches(&icon, BLUE));
        assert!(!sync_icon(&icon, OLD_BLUE).unwrap());
        fs::write(&source, &BLUE[..22]).unwrap();
        assert!(sync_icon(&icon, OLD_BLUE).unwrap() && matches(&icon, OLD_BLUE));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn pin_preserves_overrides() {
        let key = format!(r"Software\SmoothXTests\Pin-{}", std::process::id());
        assert!(pin_icon(&key, "ours", true).unwrap());
        assert!(pin_icon(&key, "ours", false).unwrap());
        util::reg_set_text(HKEY_CURRENT_USER, &key, "", "custom").unwrap();
        for on in [true, false] {
            assert!(!pin_icon(&key, "ours", on).unwrap());
            assert_eq!(util::reg_text(HKEY_CURRENT_USER, &key, "").as_deref(), Some("custom"));
        }
        util::reg_delete_tree(HKEY_CURRENT_USER, &key);
    }

    #[test]
    fn shared_icons_only_change_owned_slots() {
        let root = HKEY_CURRENT_USER;
        let key = format!(r"Software\SmoothXTests\FolderIcon-{}", std::process::id());
        let icon = std::env::temp_dir().join(format!("SmoothX icons {}", std::process::id())).join("folder-blue.ico");
        assert!(!icon.exists());
        util::reg_set_text(root, &key, "4", "custom.ico").unwrap();
        assert!(set_default(root, &key, &icon, true).is_err());
        assert!(!icon.exists() && util::reg_text(root, &key, "3").is_none());
        util::reg_delete(root, &key, "4");
        set_default(root, &key, &icon, true).unwrap();
        fs::write(&icon, OLD_BLUE).unwrap();
        set_default(root, &key, &icon, true).unwrap();
        assert!(matches(&icon, BLUE));
        for k in SLOTS {
            assert_eq!(util::reg_text(root, &key, k).as_deref(), icon.to_str());
        }
        util::reg_set_text(root, &key, "3", "another.ico").unwrap();
        set_default(root, &key, &icon, false).unwrap();
        assert_eq!(util::reg_text(root, &key, "3").as_deref(), Some("another.ico"));
        assert!(!icon.exists() && util::reg_text(root, &key, "4").is_none());
        util::reg_delete_tree(root, &key);
        fs::remove_dir(icon.parent().unwrap()).unwrap();
    }

    #[test]
    fn preserve_custom_icons_and_directory_attributes() {
        let dir = std::env::temp_dir().join(format!("SmoothX Thư mục {}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let ini = dir.join(INI);
        let icon = dir.join(ICON);
        let initial = fs::metadata(&dir).unwrap().permissions();
        for ro in [false, true] {
            let mut perms = fs::metadata(&dir).unwrap().permissions();
            perms.set_readonly(ro);
            fs::set_permissions(&dir, perms).unwrap();
            change(&dir, Action::Apply).unwrap();
            assert_eq!(action(&dir).unwrap(), Action::Restore(ro));
            assert!(fs::metadata(&dir).unwrap().permissions().readonly());
            change(&dir, Action::Restore(ro)).unwrap();
            assert_eq!(fs::metadata(&dir).unwrap().permissions().readonly(), ro);
            assert!(!ini.exists() && !icon.exists());
        }
        change(&dir, Action::Apply).unwrap();
        let restore = action(&dir).unwrap();
        fs::OpenOptions::new().append(true).open(&ini).unwrap().write_all(b";custom").unwrap();
        assert!(change(&dir, restore).is_err());
        assert!(icon.exists() && fs::read(&ini).unwrap().ends_with(b";custom"));
        fs::remove_file(&icon).unwrap();
        assert!(change(&dir, Action::Apply).is_err());
        fs::remove_file(&ini).unwrap();
        fs::set_permissions(&dir, initial).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
