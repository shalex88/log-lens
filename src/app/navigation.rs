use super::*;
use log_lens::{Search, Theme};

impl Viewer {
    pub(super) fn jump(&mut self, number: usize) {
        let total = self.log.as_ref().map_or(0, |log| log.len());
        if number == 0 || number > total {
            self.message = format!("Enter a line from 1 to {total}");
            return;
        }
        if self.matches.is_hidden(number) {
            self.message = format!(
                "Line {number} is hidden by a filter. Disable the hiding filter to show it."
            );
            return;
        }
        self.message.clear();
        self.selected = number;
        if self.projection.row(number).is_none() {
            self.view = View::All;
            self.rebuild_view();
        }
        self.reveal = true;
        self.horizontal = 0.;
    }

    pub(super) fn toggle_bookmark(&mut self, number: usize) {
        let Some(log) = &self.log else { return };
        if number == 0 || number > log.len() {
            return;
        }
        if !self.bookmarks.remove(&number) {
            self.bookmarks.insert(number);
        }
    }

    pub(super) fn search_pattern(&self) -> Filter {
        let mut filter = Filter::new(&self.query);
        filter.regex = self.regex;
        filter.case_sensitive = self.case;
        filter
    }

    pub(super) fn start_search(&mut self, resume: bool) {
        self.search_error = None;
        self.search_job.cancel();
        self.anchor = if resume {
            self.search
                .as_ref()
                .and_then(Search::current)
                .or(self.anchor)
        } else {
            None
        };
        self.search = None;
        if self.query.is_empty() {
            return;
        }
        let Some(log) = self.log.clone() else { return };
        let pattern = self.search_pattern();
        let projection = self.projection.clone();
        self.search_job
            .start(move |progress| Search::find_pattern(&log, &projection, &pattern, progress));
    }

    pub(super) fn finish_search(&mut self, result: io::Result<Search>) {
        match result {
            Ok(mut search) => {
                if let Some((line, offset)) = self.anchor.take() {
                    search.resume(line, offset);
                }
                self.search = Some(search);
                self.reveal_hit();
            }
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                self.search_error = Some(error.to_string());
            }
            Err(error) => self.message = format!("Search failed: {error}"),
        }
    }

    fn reveal_hit(&mut self) {
        if let Some((line, _)) = self.search.as_ref().and_then(Search::current) {
            self.selected = line;
            self.reveal = true;
            self.reveal_horizontal = true;
        }
    }

    fn step(&mut self, backwards: bool) {
        if let Some(search) = &mut self.search {
            self.message = if search.step(backwards) {
                "Search wrapped".into()
            } else {
                String::new()
            };
            self.reveal_hit();
        }
    }

    pub(super) fn navigation(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let width = if ui.available_width() < 900. {
                115.
            } else {
                165.
            };
            let query = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .id(egui::Id::unique("find"))
                    .desired_width(width)
                    .hint_text("Find in view"),
            );
            let regex = ui.checkbox(&mut self.regex, "Regex");
            let case = ui.checkbox(&mut self.case, "Match case");
            if query.changed() || regex.changed() || case.changed() {
                self.start_search(false);
            }
            if let Some(error) = &self.search_error {
                ui.colored_label(ui.visuals().error_fg_color, "Invalid regex")
                    .on_hover_text(error);
            }
            if let Some(search) = &self.search {
                let count = search.len();
                ui.label(if count == 0 {
                    "No hits".to_owned()
                } else {
                    format!("{} / {count}", search.position() + 1)
                });
            }
            if ui
                .button("Previous")
                .on_hover_text("Previous hit · Shift+F3")
                .clicked()
            {
                self.step(true);
            }
            if ui.button("Next").on_hover_text("Next hit · F3").clicked() {
                self.step(false);
            }
            ui.separator();
            let line = ui.add(
                egui::TextEdit::singleline(&mut self.line_input)
                    .id(egui::Id::unique("line"))
                    .desired_width(80.)
                    .hint_text("Line"),
            );
            if ui.button("Go").clicked()
                || (line.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                self.jump(self.line_input.trim().parse().unwrap_or(0));
            }
            if ui
                .button("Mark line")
                .on_hover_text("Toggle bookmark · Ctrl+B")
                .clicked()
            {
                self.toggle_bookmark(self.selected);
            }
            ui.menu_button(format!("Bookmarks ({})", self.bookmarks.len()), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.)
                    .show(ui, |ui| {
                        for n in self.bookmarks.clone() {
                            if ui.button(format!("Line {n}")).clicked() {
                                self.jump(n);
                                ui.close();
                            }
                        }
                    });
            });
        });
    }

    pub(super) fn theme(&mut self, ui: &mut Ui) {
        let old = self.settings.theme;
        egui::ComboBox::from_id_salt("theme")
            .selected_text(format!("{old:?}"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.settings.theme, Theme::System, "System");
                ui.selectable_value(&mut self.settings.theme, Theme::Light, "Light");
                ui.selectable_value(&mut self.settings.theme, Theme::Dark, "Dark");
            });
        if old != self.settings.theme {
            self.save_settings();
            self.configure_theme(ui.ctx());
        }
    }

    pub(super) fn configure_theme(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "linux")]
        {
            self.desktop_theme =
                if self.settings.theme == Theme::System && ctx.system_theme().is_none() {
                    linux_theme::DesktopTheme::start(ctx.clone()).ok()
                } else {
                    None
                };
        }
        self.apply_theme(ctx);
    }

    pub(super) fn apply_theme(&mut self, ctx: &egui::Context) {
        let system = ctx.system_theme();
        #[cfg(target_os = "linux")]
        let system = system.or_else(|| self.desktop_theme.as_mut().map(|theme| theme.current()));
        self.set_theme(ctx, system);
    }

    pub(super) fn set_theme(&self, ctx: &egui::Context, system: Option<egui::Theme>) {
        let theme = match self.settings.theme {
            Theme::Light => egui::Theme::Light,
            Theme::Dark => egui::Theme::Dark,
            Theme::System => system.unwrap_or(egui::Theme::Light),
        };
        if ctx.theme() != theme {
            ctx.set_theme(theme);
            ctx.request_repaint();
        }
    }

    fn selected_text(&mut self) -> Option<String> {
        let (line, range) = self.text_selection?;
        if range.is_empty() {
            return None;
        }
        let text = if let Some((_, text)) = self.rows.iter().find(|(number, _)| *number == line) {
            range.slice_str(text).to_owned()
        } else if let Some(log) = &self.log {
            match log.line(line) {
                Ok(text) => range.slice_str(&text).to_owned(),
                Err(error) => {
                    self.message = error.to_string();
                    return None;
                }
            }
        } else {
            return None;
        };
        Some(text)
    }

    pub(super) fn shortcuts(&mut self, ui: &mut Ui) {
        use egui::{Key, Modifiers};
        let shortcut = |key| ui.input_mut(|i| i.consume_key(Modifiers::CTRL, key));
        if !egui::Popup::is_any_open(ui.ctx())
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            && self.renaming.take().is_none()
        {
            self.text_selection = None;
            self.query.clear();
            self.start_search(false);
        }
        if shortcut(Key::O) {
            self.pick_file();
        }
        if shortcut(Key::S) && self.can_save_session() {
            self.pick_session_destination();
        }
        if ui.memory(|memory| memory.focused().is_none()) {
            if ui.input(|input| input.events.contains(&egui::Event::Copy))
                && let Some(text) = self.selected_text()
            {
                ui.copy_text(text);
            }
            let paste = ui.input_mut(|input| {
                let index = input
                    .events
                    .iter()
                    .rposition(|event| matches!(event, egui::Event::Paste(_)))?;
                Some(input.events.remove(index))
            });
            if let Some(egui::Event::Paste(text)) = paste {
                self.start_load(move |progress| Opened::clipboard(text, progress));
            }
        }
        if shortcut(Key::F) {
            if let Some(text) = self.selected_text() {
                self.text_selection = None;
                self.query = text;
                self.regex = false;
                self.start_search(false);
            }
            ui.memory_mut(|m| m.request_focus(egui::Id::unique("find")));
        }
        if shortcut(Key::G) {
            ui.memory_mut(|m| m.request_focus(egui::Id::unique("line")));
        }
        if shortcut(Key::B) {
            self.toggle_bookmark(self.selected);
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F3)) {
            self.step(true);
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F3)) {
            self.step(false);
        }
    }

    pub(super) fn pick_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            self.open(path);
        }
    }
}
