use anyhow::{Result, ensure};
use std::collections::HashSet;
use std::path::Path;
use winreg::{RegKey, enums::*};
const ID: &str = "{B6178600-33E1-43FB-A747-ED054590AD1F}";
const THUMB: &str = "{E357FCCD-A995-4576-B01F-234630154E96}";
fn class() -> String {
    format!(r"Software\Classes\CLSID\{ID}")
}
fn slot(ext: &str) -> String {
    format!(r"Software\Classes\.{ext}\shellex\{THUMB}")
}
pub fn enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(slot("mkv"))
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|s| s.eq_ignore_ascii_case(ID))
}
pub fn register(dir: &Path, on: bool) -> Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let dll = dir.join("GlassThumb.dll");
    if on {
        ensure!(dll.is_file(), "缺少 GlassThumb.dll");
        let server = root
            .create_subkey(format!(r"{}\InprocServer32", class()))?
            .0;
        server.set_value("", &dll.to_string_lossy().as_ref())?;
        server.set_value("ThreadingModel", &"Apartment")?;
    }
    for ext in crate::VIDEO {
        let name = slot(ext);
        if on {
            let k = root.create_subkey(&name)?.0;
            if let Ok(old) = k.get_value::<String, _>("")
                && !old.eq_ignore_ascii_case(ID)
            {
                k.set_value("GlassPlayerPrevious", &old)?;
            }
            k.set_value("", &ID)?;
        } else if let Ok(k) = root.open_subkey_with_flags(&name, KEY_READ | KEY_WRITE)
            && k.get_value::<String, _>("")
                .is_ok_and(|s| s.eq_ignore_ascii_case(ID))
        {
            if let Ok(old) = k.get_value::<String, _>("GlassPlayerPrevious") {
                k.set_value("", &old)?;
                k.delete_value("GlassPlayerPrevious")?;
            } else {
                k.delete_value("")?;
            }
            let empty = k.enum_values().next().is_none() && k.enum_keys().next().is_none();
            drop(k);
            if empty {
                let _ = root.delete_subkey(&name);
            }
        }
    }
    if !on && root.open_subkey(class()).is_ok() {
        root.delete_subkey_all(class())?;
    }
    unsafe {
        windows_sys::Win32::UI::Shell::SHChangeNotify(
            0x08000000,
            0,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
    Ok(())
}

pub fn unregister_owned(dir: &Path) -> Result<()> {
    associations_selected(&RegKey::predef(HKEY_CURRENT_USER), dir, &HashSet::new())?;
    notify();
    let server =
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(format!(r"{}\InprocServer32", class()));
    if let Ok(k) = server
        && let Ok(path) = k.get_value::<String, _>("")
        && path.eq_ignore_ascii_case(&dir.join("GlassThumb.dll").to_string_lossy())
    {
        register(dir, false)?;
    }
    Ok(())
}

const CAP: &str = r"Software\GlassPlayer\Capabilities";
const APPS: &str = r"Software\RegisteredApplications";
const PROG_ID: &str = "GlassPlayer.Video";
const PLAYLIST_PROG_ID: &str = "GlassPlayer.Playlist";
const PROG: &str = r"Software\Classes\GlassPlayer.Video";
const PLAYLIST_PROG: &str = r"Software\Classes\GlassPlayer.Playlist";
const APP: &str = r"Software\Classes\Applications\GlassPlayer.exe";
fn supported_extensions() -> impl Iterator<Item = &'static str> {
    crate::VIDEO.iter().chain(crate::PLAYLIST.iter()).copied()
}
fn is_supported(ext: &str) -> bool {
    supported_extensions().any(|candidate| candidate == ext)
}
fn prog_id(ext: &str) -> &'static str {
    if crate::PLAYLIST.contains(&ext) {
        PLAYLIST_PROG_ID
    } else {
        PROG_ID
    }
}
fn prog_key(ext: &str) -> &'static str {
    if crate::PLAYLIST.contains(&ext) {
        PLAYLIST_PROG
    } else {
        PROG
    }
}
fn verb(ext: &str) -> String {
    format!(r"Software\Classes\SystemFileAssociations\.{ext}\shell\GlassPlayer")
}
fn open_command(dir: &Path) -> String {
    format!(r#""{}" "%1""#, dir.join("GlassPlayer.exe").display())
}
fn owns(root: &RegKey, key: &str, dir: &Path) -> bool {
    root.open_subkey(key)
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|v| v.eq_ignore_ascii_case(&open_command(dir)))
}
pub fn registered_extensions(dir: &Path) -> Vec<String> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let cap = root.open_subkey(format!(r"{CAP}\FileAssociations")).ok();
    supported_extensions()
        .filter(|ext| {
            let cap_match = cap.as_ref().is_some_and(|k| {
                k.get_value::<String, _>(&format!(".{ext}"))
                    .is_ok_and(|v| v.eq_ignore_ascii_case(prog_id(ext)))
            });
            cap_match || owns(&root, &format!(r"{}\command", verb(ext)), dir)
        })
        .map(str::to_owned)
        .collect()
}
pub fn apply_associations(dir: &Path, selected: &[String]) -> Result<()> {
    let chosen: HashSet<String> = selected
        .iter()
        .map(|ext| ext.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|ext| is_supported(ext))
        .collect();
    associations_selected(&RegKey::predef(HKEY_CURRENT_USER), dir, &chosen)?;
    notify();
    Ok(())
}
pub fn default_apps() -> Result<()> {
    let rc = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            windows_sys::w!("open"),
            windows_sys::w!("ms-settings:defaultapps?registeredAppUser=GlassPlayer"),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    ensure!(rc as isize > 32, "请打开 Windows 设置 → 应用 → 默认应用");
    Ok(())
}
pub fn install(dir: &Path) -> Result<()> {
    let current = registered_extensions(dir);
    let selected: Vec<String> = if current.is_empty() {
        supported_extensions().map(str::to_owned).collect()
    } else {
        current
    };
    apply_associations(dir, &selected)
}
fn notify() {
    unsafe {
        windows_sys::Win32::UI::Shell::SHChangeNotify(
            0x08000000,
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    }
}
// Only publish candidate handlers for the selected types. Windows retains the
// user's chosen default and other applications' registrations.
fn associations_selected(root: &RegKey, dir: &Path, selected: &HashSet<String>) -> Result<()> {
    let cmd = open_command(dir);
    let icon = format!(r#""{}",0"#, dir.join("GlassPlayer.exe").display());
    let set =
        |path: &str, name: &str, value: &str| root.create_subkey(path)?.0.set_value(name, &value);
    let ours = owns(root, &format!(r"{PROG}\shell\open\command"), dir)
        || owns(root, &format!(r"{PLAYLIST_PROG}\shell\open\command"), dir);
    let any = !selected.is_empty();
    if !any && !ours {
        return Ok(());
    }
    if any {
        set(&format!(r"{APP}\shell\open\command"), "", &cmd)?;
        set(APP, "FriendlyAppName", "GlassPlayer")?;
        set(CAP, "ApplicationName", "GlassPlayer")?;
        set(CAP, "ApplicationDescription", "本地视频播放器")?;
        set(CAP, "ApplicationIcon", &icon)?;
        set(APPS, "GlassPlayer", CAP)?;
    } else {
        if let Ok(k) = root.open_subkey_with_flags(APPS, KEY_READ | KEY_WRITE)
            && k.get_value::<String, _>("GlassPlayer")
                .is_ok_and(|v| v == CAP)
        {
            k.delete_value("GlassPlayer")?;
        }
        if owns(root, &format!(r"{APP}\shell\open\command"), dir) {
            root.delete_subkey_all(APP)?;
        }
        if root.open_subkey(CAP).is_ok() {
            root.delete_subkey_all(CAP)?;
        }
    }
    for (key, label) in [
        (PROG, "GlassPlayer 视频"),
        (PLAYLIST_PROG, "GlassPlayer 播放列表"),
    ] {
        let kind_selected =
            supported_extensions().any(|ext| prog_key(ext) == key && selected.contains(ext));
        if kind_selected {
            set(key, "", label)?;
            set(&format!(r"{key}\DefaultIcon"), "", &icon)?;
            set(&format!(r"{key}\shell\open\command"), "", &cmd)?;
        } else if owns(root, &format!(r"{key}\shell\open\command"), dir) {
            root.delete_subkey_all(key)?;
        }
    }
    for ext in supported_extensions() {
        let id = prog_id(ext);
        let key = verb(ext);
        let list = format!(r"Software\Classes\.{ext}\OpenWithProgids");
        if selected.contains(ext) {
            set(&key, "", "在 GlassPlayer 中打开")?;
            set(&key, "Icon", &icon)?;
            set(&format!(r"{key}\command"), "", &cmd)?;
            set(&format!(r"{CAP}\FileAssociations"), &format!(".{ext}"), id)?;
            set(&format!(r"{APP}\SupportedTypes"), &format!(".{ext}"), "")?;
            set(&list, id, "")?;
        } else {
            if owns(root, &format!(r"{key}\command"), dir) {
                root.delete_subkey_all(&key)?;
            }
            for (path, value) in [
                (format!(r"{CAP}\FileAssociations"), format!(".{ext}")),
                (format!(r"{APP}\SupportedTypes"), format!(".{ext}")),
            ] {
                if let Ok(k) = root.open_subkey_with_flags(&path, KEY_READ | KEY_WRITE) {
                    let _ = k.delete_value(&value);
                }
            }
            if ours && let Ok(k) = root.open_subkey_with_flags(&list, KEY_WRITE) {
                let _ = k.delete_value(id);
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn chosen(exts: &[&str]) -> HashSet<String> {
        exts.iter().map(|ext| (*ext).to_owned()).collect()
    }
    #[test]
    fn respects_other_associations_and_installations() {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let name = format!(r"Software\GlassPlayerTest-{}", std::process::id());
        let root = user.create_subkey(&name).unwrap().0;
        let ext = root.create_subkey(r"Software\Classes\.webm").unwrap().0;
        ext.set_value("", &"existing").unwrap();
        let dpl = root.create_subkey(r"Software\Classes\.dpl").unwrap().0;
        dpl.set_value("", &"existing-dpl").unwrap();
        let dir = Path::new(r"D:\Player 测试");
        associations_selected(&root, dir, &chosen(&["mp4", "webm", "dpl", "m3u"])).unwrap();
        let cap = root
            .open_subkey(format!(r"{CAP}\FileAssociations"))
            .unwrap();
        let supported = root.open_subkey(format!(r"{APP}\SupportedTypes")).unwrap();
        for ext in ["mp4", "webm"] {
            let dotted = format!(".{ext}");
            assert!(owns(&root, &format!(r"{}\command", verb(ext)), dir));
            assert_eq!(
                cap.get_value::<String, _>(&dotted).unwrap(),
                "GlassPlayer.Video"
            );
            assert_eq!(supported.get_value::<String, _>(&dotted).unwrap(), "");
            assert!(
                root.open_subkey(format!(r"Software\Classes\.{ext}\OpenWithProgids"))
                    .unwrap()
                    .get_value::<String, _>("GlassPlayer.Video")
                    .is_ok()
            );
        }
        for ext in ["dpl", "m3u"] {
            let dotted = format!(".{ext}");
            assert!(owns(&root, &format!(r"{}\command", verb(ext)), dir));
            assert_eq!(
                cap.get_value::<String, _>(&dotted).unwrap(),
                "GlassPlayer.Playlist"
            );
            assert_eq!(supported.get_value::<String, _>(&dotted).unwrap(), "");
            assert!(
                root.open_subkey(format!(r"Software\Classes\.{ext}\OpenWithProgids"))
                    .unwrap()
                    .get_value::<String, _>("GlassPlayer.Playlist")
                    .is_ok()
            );
        }
        assert!(!owns(&root, &format!(r"{}\command", verb("mkv")), dir));
        assert!(cap.get_value::<String, _>(".mkv").is_err());
        assert!(root.open_subkey(PROG).is_ok());
        assert!(root.open_subkey(PLAYLIST_PROG).is_ok());

        associations_selected(&root, Path::new(r"D:\Other"), &HashSet::new()).unwrap();
        assert!(owns(&root, &format!(r"{}\command", verb("webm")), dir));
        assert!(owns(&root, &format!(r"{}\command", verb("dpl")), dir));
        assert!(root.open_subkey(PROG).is_ok());
        assert!(root.open_subkey(PLAYLIST_PROG).is_ok());

        associations_selected(&root, dir, &chosen(&["mp4", "m3u"])).unwrap();
        let cap = root
            .open_subkey(format!(r"{CAP}\FileAssociations"))
            .unwrap();
        let supported = root.open_subkey(format!(r"{APP}\SupportedTypes")).unwrap();
        for ext in ["mp4", "m3u"] {
            assert!(owns(&root, &format!(r"{}\command", verb(ext)), dir));
        }
        for ext in ["webm", "dpl", "mkv"] {
            assert!(!owns(&root, &format!(r"{}\command", verb(ext)), dir));
            assert!(cap.get_value::<String, _>(&format!(".{ext}")).is_err());
            assert!(
                supported
                    .get_value::<String, _>(&format!(".{ext}"))
                    .is_err()
            );
        }
        assert_eq!(
            cap.get_value::<String, _>(".mp4").unwrap(),
            "GlassPlayer.Video"
        );
        assert_eq!(
            cap.get_value::<String, _>(".m3u").unwrap(),
            "GlassPlayer.Playlist"
        );
        for ext in ["webm", "dpl"] {
            assert!(
                root.open_subkey(format!(r"Software\Classes\.{ext}\OpenWithProgids"))
                    .unwrap()
                    .get_value::<String, _>(if ext == "webm" {
                        "GlassPlayer.Video"
                    } else {
                        "GlassPlayer.Playlist"
                    })
                    .is_err()
            );
        }
        assert!(root.open_subkey(PROG).is_ok());
        assert!(root.open_subkey(PLAYLIST_PROG).is_ok());

        associations_selected(&root, dir, &chosen(&["m3u"])).unwrap();
        assert!(owns(&root, &format!(r"{}\command", verb("m3u")), dir));
        assert!(!owns(&root, &format!(r"{}\command", verb("mp4")), dir));
        assert!(root.open_subkey(PROG).is_err());
        assert!(root.open_subkey(PLAYLIST_PROG).is_ok());
        let cap = root
            .open_subkey(format!(r"{CAP}\FileAssociations"))
            .unwrap();
        assert!(cap.get_value::<String, _>(".mp4").is_err());
        assert_eq!(
            cap.get_value::<String, _>(".m3u").unwrap(),
            "GlassPlayer.Playlist"
        );

        associations_selected(&root, dir, &HashSet::new()).unwrap();
        assert!(root.open_subkey(CAP).is_err());
        assert!(root.open_subkey(APP).is_err());
        assert!(root.open_subkey(PROG).is_err());
        assert!(root.open_subkey(PLAYLIST_PROG).is_err());
        assert!(
            root.open_subkey(APPS)
                .map_or(true, |k| k.get_value::<String, _>("GlassPlayer").is_err())
        );
        assert_eq!(ext.get_value::<String, _>("").unwrap(), "existing");
        assert_eq!(dpl.get_value::<String, _>("").unwrap(), "existing-dpl");
        user.delete_subkey_all(&name).unwrap();
    }
}
