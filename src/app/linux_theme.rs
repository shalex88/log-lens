use eframe::egui::{Context, Theme};
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

const COLOR_SCHEME: [&str; 2] = ["org.gnome.desktop.interface", "color-scheme"];

pub(super) struct DesktopTheme {
    child: Child,
    updates: Receiver<Theme>,
    current: Theme,
}

impl DesktopTheme {
    pub(super) fn start(ctx: Context) -> io::Result<Self> {
        Self::start_with(ctx, Path::new("gsettings"))
    }

    fn start_with(ctx: Context, command: &Path) -> io::Result<Self> {
        let mut child = Command::new(command)
            .arg("monitor")
            .args(COLOR_SCHEME)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout = child.stdout.take().expect("piped stdout");
        let (sender, updates) = mpsc::channel();
        let monitor = Self {
            child,
            updates,
            current: Theme::Light,
        };
        let mut read = Command::new(command);
        read.arg("get").args(COLOR_SCHEME).stderr(Stdio::null());
        std::thread::Builder::new().spawn(move || {
            // The monitor can stay silent until the first desktop change.
            if let Ok(output) = read.output()
                && output.status.success()
            {
                let theme = parse(&String::from_utf8_lossy(&output.stdout));
                if sender.send(theme).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if sender.send(parse(&line)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        })?;
        Ok(monitor)
    }

    pub(super) fn current(&mut self) -> Theme {
        if let Some(theme) = self.updates.try_iter().last() {
            self.current = theme;
        }
        self.current
    }
}

pub(super) fn parse(line: &str) -> Theme {
    let value = line
        .trim()
        .strip_prefix("color-scheme: ")
        .unwrap_or(line.trim());
    match value {
        "'prefer-dark'" => Theme::Dark,
        _ => Theme::Light,
    }
}

impl Drop for DesktopTheme {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;

    #[test]
    fn reads_initial_theme_when_monitor_is_silent() {
        let directory = tempfile::tempdir().unwrap();
        let command = directory.path().join("gsettings");
        std::fs::write(
            &command,
            "#!/bin/sh\nif [ \"$1\" = get ]; then echo \"'prefer-dark'\"; fi\n",
        )
        .unwrap();
        std::fs::set_permissions(&command, std::fs::Permissions::from_mode(0o700)).unwrap();

        let monitor = DesktopTheme::start_with(Context::default(), &command).unwrap();
        assert_eq!(
            monitor.updates.recv_timeout(Duration::from_secs(2)),
            Ok(Theme::Dark)
        );
    }
}
