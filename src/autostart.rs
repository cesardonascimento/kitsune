use std::fs;
use std::io;
use std::path::PathBuf;

const DESKTOP_FILE_NAME: &str = "kitsune.desktop";

fn autostart_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir).join("autostart"));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|home| PathBuf::from(home).join(".config/autostart"))
}

fn desktop_file_path() -> Option<PathBuf> {
    autostart_dir().map(|dir| dir.join(DESKTOP_FILE_NAME))
}

pub fn is_enabled() -> bool {
    desktop_file_path().is_some_and(|p| p.exists())
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let path = desktop_file_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no home directory"))?;

    if !enabled {
        if path.exists() {
            fs::remove_file(path)?;
        }
        return Ok(());
    }

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let exe = std::env::current_exe()?;
    let contents = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Kitsune\n\
         Comment=Start Kitsune minimized to the tray\n\
         Exec=\"{}\" --start-minimized\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        exe.display()
    );
    fs::write(path, contents)
}
