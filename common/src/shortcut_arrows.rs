//! Per-user shortcut overlays shared by Settings, desktop and folder windows.
use std::{path::PathBuf, sync::OnceLock};
use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, RegisterWindowMessageW};

pub fn label() -> &'static str {
    crate::t!("Стрелки ярлыков", "Shortcut arrows", ar: "أسهم الاختصارات", ja: "ショートカットの矢印", pt: "Setas de atalho", zh: "快捷方式箭头", cs: "Šipky zástupců", es: "Flechas de acceso directo", de: "Verknüpfungspfeile", fr: "Flèches des raccourcis", tr: "Kısayol okları", tw: "捷徑箭頭", ko: "바로 가기 화살표", uk: "Стрілки ярликів", pl: "Strzałki skrótów")
}


fn marker() -> std::io::Result<PathBuf> {
    let dir = std::env::var_os("APPDATA").map(PathBuf::from).filter(|p| p.is_absolute())
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    Ok(dir.join(r"rust-explorer\hide-shortcut-arrows"))
}

pub fn visible() -> bool { marker().is_ok_and(|p| !p.is_file()) }

pub fn msg() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(windows_sys::core::w!("WinRustShortcutArrowsChanged")) })
}

pub fn toggle() -> std::io::Result<()> {
    let file = marker()?;
    save(&file, file.is_file())?;
    if msg() != 0 { unsafe { PostMessageW(HWND_BROADCAST, msg(), 0, 0); } }
    Ok(())
}

fn save(path: &std::path::Path, show: bool) -> std::io::Result<()> {
    use std::fs;
    if show {
        return match fs::remove_file(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        };
    }
    if let Some(dir) = path.parent() { fs::create_dir_all(dir)?; }
    fs::File::create_new(path).map(|_| ()).or_else(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists && path.is_file() { Ok(()) } else { Err(e) }
    })
}

#[test]
fn arrows_default_to_visible_and_can_be_restored() {
    let path = std::env::temp_dir().join(format!("rx-arrow-{}", std::process::id()));
    assert!(!path.exists());
    save(&path, false).unwrap();
    assert!(path.exists());
    save(&path, true).unwrap();
    assert!(!path.exists());
}
