use std::io::{self, Write};
use std::path::{Path, PathBuf};

impl super::Viewer {
    pub(super) fn dock_button(&mut self, ui: &mut eframe::egui::Ui) {
        let Some(launcher) = &self.dock_launcher else {
            return;
        };
        if ui
            .button("Enable Pin to Dock")
            .on_hover_text("Create a LogLens launcher in your applications menu")
            .clicked()
        {
            match std::env::current_exe().and_then(|exe| install(launcher, &exe)) {
                Ok(()) => {
                    self.dock_launcher = None;
                    self.message = "Right-click LogLens in the dock and choose Pin to Dock.".into();
                }
                Err(error) => self.message = format!("Could not create launcher: {error}"),
            }
        }
    }
}

pub(super) fn missing_launcher() -> Option<PathBuf> {
    let path = directories::BaseDirs::new()?
        .data_dir()
        .join("applications/LogLens.desktop");
    (!path.exists()).then_some(path)
}

fn install(launcher: &Path, executable: &Path) -> io::Result<()> {
    let path = executable
        .to_str()
        .filter(|path| !path.chars().any(char::is_control))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid executable path"))?;
    // GIO checks the first command before expanding %% in arguments.
    // Pass the executable path to env so filenames containing % work too.
    let path = path
        .replace('\\', r"\\\\")
        .replace('%', "%%")
        .replace('"', r#"\\""#)
        .replace('$', r"\\$")
        .replace('`', r"\\`");
    let directory = launcher
        .parent()
        .ok_or_else(|| io::Error::other("Missing applications directory"))?;
    std::fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    write!(
        file,
        "\
[Desktop Entry]
Type=Application
Name=LogLens
Comment=View and search local logs
Exec=/usr/bin/env \"{path}\" %f
Icon=gnome-logs
Terminal=false
Categories=Utility;
StartupWMClass=LogLens
"
    )?;
    file.persist_noclobber(launcher)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_a_quoted_executable_and_preserves_existing_launchers() {
        let dir = tempfile::tempdir().unwrap();
        let launcher = dir.path().join("applications/LogLens.desktop");
        let executable = Path::new("/home/user/ログ 100%/log-lens");
        install(&launcher, executable).unwrap();
        let entry = std::fs::read_to_string(&launcher).unwrap();
        assert!(entry.contains("Exec=/usr/bin/env \"/home/user/ログ 100%%/log-lens\" %f\n"));
        assert!(entry.contains("StartupWMClass=LogLens\n"));
        assert!(entry.contains("Icon=gnome-logs\n"));
        assert!(install(&launcher, Path::new("/another/log-lens")).is_err());
        assert_eq!(std::fs::read_to_string(launcher).unwrap(), entry);
    }
}
