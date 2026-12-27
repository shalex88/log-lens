use super::*;
use log_lens::Progress;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct Session {
    source_name: String,
    filters: FilterList,
    sets: BTreeMap<String, Vec<Filter>>,
    bookmarks: BTreeSet<usize>,
    view: View,
    selected: usize,
}

pub(super) struct Opened {
    log: Log,
    session: Option<(Session, Rules, FilterMatches)>,
}

impl Opened {
    pub(super) fn clipboard(text: String, progress: &Progress) -> io::Result<Self> {
        let log = Log::index_clipboard(text, |n, total| progress.report(n, total))?;
        Ok(Self { log, session: None })
    }

    pub(super) fn read(path: &Path, progress: &Progress) -> io::Result<Self> {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("loglens"))
        {
            let log = Log::index(path, |n, total| progress.report(n, total))?;
            return Ok(Self { log, session: None });
        }
        Self::read_session(path, progress)
            .map_err(|error| io::Error::new(error.kind(), format!("Invalid session: {error}")))
    }

    fn read_session(path: &Path, progress: &Progress) -> io::Result<Self> {
        let (log, state): (Log, Session) = Log::load_session(path, progress)?;
        fn invalid(message: impl Into<String>) -> io::Error {
            io::Error::new(io::ErrorKind::InvalidData, message.into())
        }
        if state
            .bookmarks
            .iter()
            .any(|&line| line == 0 || line > log.len())
        {
            return Err(invalid("Bookmark outside the log"));
        }
        let names = state
            .filters
            .enabled_sets
            .iter()
            .chain(state.filters.rows.iter().flat_map(|row| row.sets.iter()));
        if names.into_iter().any(|name| !state.sets.contains_key(name)) {
            return Err(invalid("Missing filter set"));
        }
        for (name, filters) in &state.sets {
            if name.trim().is_empty() {
                return Err(invalid("Empty filter set name"));
            }
            Rules::compile(filters).map_err(invalid)?;
        }
        let rules = state.filters.compile().map_err(invalid)?;
        let matches = rules.scan_with_markers(&log, progress)?;
        let view = matches.projection(log.len(), state.view);
        if (view.is_empty() && state.selected != 0)
            || (!view.is_empty() && view.row(state.selected).is_none())
        {
            return Err(invalid("Selection outside the saved view"));
        }
        Ok(Self {
            log,
            session: Some((state, rules, matches)),
        })
    }
}

impl Viewer {
    pub(super) fn set_settings(&self) -> &Settings {
        self.session_settings.as_ref().unwrap_or(&self.settings)
    }

    pub(super) fn finish_open(&mut self, result: io::Result<Opened>) {
        let Opened { log, session } = match result {
            Ok(opened) => opened,
            Err(error) => {
                self.message = format!("Could not open log: {error}");
                return;
            }
        };
        let Some((state, rules, matches)) = session else {
            self.finish_load(Ok(log));
            return;
        };
        self.prepare_log(log);
        let mut settings = Settings::default();
        settings.sets = state.sets;
        self.session_settings = Some(settings);
        self.source_name = Some(state.source_name);
        self.filters = state.filters;
        self.rules = rules;
        self.matches = matches;
        self.view = state.view;
        self.selected = state.selected;
        self.bookmarks = state.bookmarks;
        self.query.clear();
        self.regex = false;
        self.case = false;
        self.rebuild_view();
    }

    pub(super) fn can_save_session(&self) -> bool {
        self.log.is_some()
            && !self.stale
            && self.pending.is_none()
            && self.load.progress().is_none()
            && self.saving.progress().is_none()
    }

    pub(super) fn pick_session_destination(&mut self) {
        let Some(log) = &self.log else { return };
        let suggested = log
            .file_path()
            .unwrap_or_else(|| Path::new("Clipboard"))
            .with_extension("loglens");
        let Some(path) = rfd::FileDialog::new()
            .add_filter(format!("{} session", crate::APP_NAME), &["loglens"])
            .set_file_name(suggested.file_name().unwrap_or_default().to_string_lossy())
            .save_file()
        else {
            return;
        };
        self.save_session(path);
    }

    pub(super) fn save_session(&mut self, mut path: PathBuf) {
        if !self.can_save_session() {
            return;
        }
        let Some(log) = self.log.clone() else { return };
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("loglens"))
        {
            path.as_mut_os_string().push(".loglens");
        }
        if self
            .settings_path
            .as_ref()
            .is_some_and(|settings| same_file::is_same_file(settings, &path).unwrap_or(false))
        {
            self.message = "Choose another session file".into();
            return;
        }
        let sets = self
            .set_settings()
            .sets
            .iter()
            .filter(|(name, _)| {
                self.filters.enabled_sets.contains(*name)
                    || self.filters.rows.iter().any(|row| row.sets.contains(*name))
            })
            .map(|(name, rules)| (name.clone(), rules.clone()))
            .collect();
        let state = Session {
            source_name: self.source_name.clone().unwrap_or_else(|| {
                log.file_path()
                    .and_then(Path::file_name)
                    .unwrap_or_else(|| "Clipboard".as_ref())
                    .to_string_lossy()
                    .into_owned()
            }),
            filters: self.filters.clone(),
            sets,
            bookmarks: self.bookmarks.clone(),
            view: self.view,
            selected: self.selected,
        };
        self.message.clear();
        self.saving.start(move |progress| {
            log.save_session(&path, &state, progress)?;
            Ok(path)
        });
    }
}
