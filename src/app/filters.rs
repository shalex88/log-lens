use super::*;

fn drag_handle(ui: &mut Ui, index: usize) {
    let (rect, response) = ui.allocate_exact_size(vec2(18., 24.), Sense::drag());
    response.dnd_set_drag_payload(index);
    let color = if response.hovered() || response.dragged() {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    for x in [-3., 3.] {
        for y in [-6., 0., 6.] {
            ui.painter()
                .circle_filled(rect.center() + vec2(x, y), 1.6, color);
        }
    }
    response.on_hover_text("Drag to reorder");
}

fn drop_slot(cards: &[Rect], pointer: egui::Pos2) -> Option<(usize, f32)> {
    let first = cards.first()?;
    let last = cards.last()?;
    if pointer.x < first.left()
        || pointer.x > first.right()
        || pointer.y < first.top()
        || pointer.y > last.bottom()
    {
        return None;
    }
    let slot = cards.partition_point(|card| card.center().y < pointer.y);
    let y = cards.get(slot).map_or(last.bottom(), Rect::top);
    Some((slot, y))
}

const COLORS: [[u8; 3]; 5] = [
    [29, 169, 153],
    [240, 119, 80],
    [90, 143, 238],
    [202, 147, 45],
    [178, 112, 223],
];

impl Viewer {
    pub(super) fn apply_rules(&mut self, filters: Vec<Filter>) {
        let rules = match Rules::compile(&filters) {
            Ok(rules) => rules,
            Err(error) => {
                self.message = error;
                return;
            }
        };
        self.message.clear();
        self.cancel_filter();
        self.pending = Some(filters);
        if let Some(log) = self.log.clone()
            && !rules.is_empty()
        {
            self.filter.start(move |progress| {
                let matches = rules.scan_with_markers(&log, progress)?;
                Ok((rules, matches))
            });
        } else {
            self.finish_filter(Ok((rules, FilterMatches::default())));
        }
    }

    pub(super) fn cancel_filter(&mut self) {
        self.filter.cancel();
        self.pending = None;
        self.draft = None;
    }

    pub(super) fn finish_filter(&mut self, result: io::Result<(Rules, FilterMatches)>) {
        let Some(filters) = self.pending.take() else {
            return;
        };
        match result {
            Ok((rules, matches)) => {
                self.rules = rules;
                self.filters = filters;
                self.matches = matches;
                if !self.rules.has_highlights() {
                    self.view = View::All;
                }
                self.rebuild_view();
            }
            Err(error) => self.message = format!("Filtering failed: {error}"),
        }
    }

    pub(super) fn rebuild_view(&mut self) {
        self.text_selection = None;
        let total = self.log.as_ref().map_or(0, |log| log.len());
        self.projection = self.matches.projection(total, self.view);
        if self.projection.row(self.selected).is_none() {
            self.selected = self.projection.source(0).unwrap_or(0);
        }
        self.start_search(true);
        self.rows.clear();
        self.reveal = true;
    }

    pub(super) fn view_controls(&mut self, ui: &mut Ui) {
        let previous = self.view;
        ui.add_enabled_ui(self.rules.has_highlights(), |ui| {
            ui.selectable_value(&mut self.view, View::All, "All");
            ui.selectable_value(&mut self.view, View::Matches, "Matches");
            let mut context = matches!(self.view, View::Context { .. });
            if ui.selectable_label(context, "Context").clicked() && !context {
                self.view = View::Context {
                    before: 2,
                    after: 2,
                };
                context = true;
            }
            if context && let View::Context { before, after } = &mut self.view {
                ui.add(
                    egui::DragValue::new(before)
                        .range(0..=1_000_000)
                        .prefix("-"),
                );
                ui.add(egui::DragValue::new(after).range(0..=1_000_000).prefix("+"));
            }
        });
        if previous != self.view {
            self.rebuild_view();
        }
    }

    pub(super) fn move_rule(&mut self, from: usize, slot: usize) {
        let mut filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
        if from >= filters.len() || slot > filters.len() || slot == from || slot == from + 1 {
            return;
        }
        let rule = filters.remove(from);
        let to = slot - usize::from(slot > from);
        filters.insert(to, rule);
        self.draft = None;
        if self.pending.is_some() {
            self.apply_rules(filters);
        } else {
            // A pure reorder affects priority, never membership in the current view.
            match Rules::compile(&filters) {
                Ok(rules) => {
                    self.filters = filters;
                    self.rules = rules;
                    self.matches.move_rule(from, to);
                }
                Err(error) => self.message = error,
            }
        }
    }

    pub(super) fn filter_panel(&mut self, ui: &mut Ui) {
        let mut filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.strong("Filters");
            ui.add_space(8.);
            if ui.button("+ Add").clicked() {
                let mut draft = self.search_pattern();
                draft.color = COLORS[filters.len() % COLORS.len()];
                self.draft = Some((None, draft));
            }
        });
        ui.separator();
        if filters.is_empty() && self.draft.is_none() {
            ui.label("Add a text or regex filter to highlight or hide matching lines.");
        }
        let available = ui.available_width();
        egui::ScrollArea::vertical()
            .max_width(available)
            .show(ui, |ui| {
                let mut remove = None;
                let mut reorder = None;
                let mut cards = Vec::with_capacity(filters.len());
                for (index, rule) in filters.iter_mut().enumerate() {
                    let card = ui.push_id(index, |ui| {
                        ui.horizontal(|ui| {
                            drag_handle(ui, index);
                            changed |= ui.checkbox(&mut rule.enabled, "").changed();
                            if rule.hide {
                                ui.strong("Hide");
                            } else {
                                let color = accent(rule.color);
                                let (_, swatch) = ui.allocate_space(vec2(12., 12.));
                                ui.painter().rect_filled(swatch, 3., color);
                            }
                            let label = ui.add(
                                egui::Button::new(rule.label())
                                    .truncate()
                                    .sense(Sense::click_and_drag()),
                            );
                            label.dnd_set_drag_payload(index);
                            if label.clicked() {
                                self.draft = Some((Some(index), rule.clone()));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.small(if rule.regex { "Regex" } else { "Text" });
                            if rule.case_sensitive {
                                ui.small("Aa");
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.small_button("Edit").clicked() {
                                self.draft = Some((Some(index), rule.clone()));
                            }
                            if ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });
                        ui.separator();
                    });
                    let mut rect = card.response.rect;
                    rect.set_right(ui.clip_rect().right());
                    cards.push(rect);
                }
                if let Some(from) = egui::DragAndDrop::payload::<usize>(ui.ctx())
                    && let Some(pointer) = ui.ctx().pointer_interact_pos()
                    && let Some((slot, y)) = drop_slot(&cards, pointer)
                    && ui.clip_rect().contains(pointer)
                {
                    let stroke = egui::Stroke::new(2.5, ui.visuals().selection.stroke.color);
                    ui.painter().hline(ui.clip_rect().x_range(), y, stroke);
                    if ui.input(|i| i.pointer.primary_released()) {
                        egui::DragAndDrop::clear_payload(ui.ctx());
                        reorder = Some((*from, slot));
                    }
                }
                if let Some(index) = remove {
                    filters.remove(index);
                    changed = true;
                }
                if let Some((from, slot)) = reorder {
                    self.move_rule(from, slot);
                    filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
                }
                if changed {
                    self.draft = None;
                    self.apply_rules(filters.clone());
                }
                self.editor(ui, &mut filters);
                ui.add_space(12.);
                ui.strong("Saved sets");
                self.transfer_controls(ui);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.set_name)
                            .hint_text("Set name")
                            .desired_width(136.),
                    );
                    if ui
                        .add_enabled(
                            !self.set_name.trim().is_empty() && !filters.is_empty(),
                            egui::Button::new("Save"),
                        )
                        .clicked()
                    {
                        let name = self.set_name.trim().to_owned();
                        if self.settings.sets.contains_key(&name) {
                            self.overwrite = Some(name);
                        } else {
                            self.save_set(name, filters.clone());
                        }
                    }
                });
                if let Some(name) = self.overwrite.clone() {
                    ui.label(format!("Replace {name}?"));
                    ui.horizontal(|ui| {
                        if ui.button("Replace").clicked() {
                            self.save_set(name, filters.clone());
                        }
                        if ui.button("Cancel").clicked() {
                            self.overwrite = None;
                        }
                    });
                }
                let names: Vec<_> = self.settings.sets.keys().cloned().collect();
                for name in names {
                    ui.horizontal(|ui| {
                        let width = (available - 130.).max(36.);
                        if ui
                            .add_sized([width, 24.], egui::Button::new(&name).truncate())
                            .on_hover_text(&name)
                            .clicked()
                        {
                            self.draft = None;
                            self.apply_rules(self.settings.sets[&name].clone());
                        }
                        if ui.small_button("Export").clicked() {
                            self.export_file(Some(&name));
                        }
                        if ui.small_button("Delete").clicked() {
                            self.settings.sets.remove(&name);
                            self.save_settings();
                        }
                    });
                }
            });
    }

    fn transfer_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("Import…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Filter sets", &["json"])
                    .pick_file()
            {
                self.import_file(&path);
            }
            if ui
                .add_enabled(
                    !self.settings.sets.is_empty(),
                    egui::Button::new("Export all…"),
                )
                .clicked()
            {
                self.export_file(None);
            }
        });
        if let Some(incoming) = &self.pending_import {
            let names = incoming.conflicts(&self.settings).join(", ");
            ui.label(format!("Replace saved sets with the same name? {names}"));
            ui.horizontal(|ui| {
                if ui.button("Replace and import").clicked() {
                    self.confirm_import();
                }
                if ui.button("Cancel").clicked() {
                    self.pending_import = None;
                }
            });
        }
    }

    pub(super) fn import_file(&mut self, path: &std::path::Path) {
        self.pending_import = None;
        match FilterSets::read(path) {
            Ok(incoming) => {
                let can_import = incoming.conflicts(&self.settings).is_empty();
                self.pending_import = Some(incoming);
                if can_import {
                    self.confirm_import();
                }
            }
            Err(error) => self.message = format!("Import failed: {error}"),
        }
    }

    pub(super) fn confirm_import(&mut self) {
        let Some(incoming) = self.pending_import.take() else {
            return;
        };
        let count = incoming.names().count();
        let Some(path) = &self.settings_path else {
            self.message = "Settings directory unavailable".into();
            return;
        };
        self.message = match self.settings.import_sets(incoming, path) {
            Ok(()) => format!("Imported {count} filter set(s)"),
            Err(error) => format!("Import failed: {error}"),
        };
    }

    fn export_file(&mut self, name: Option<&str>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Filter sets", &["json"])
            .set_file_name("log-lens-filters.json")
            .save_file()
        else {
            return;
        };
        if self
            .log
            .as_ref()
            .is_some_and(|log| same_file::is_same_file(log.path(), &path).unwrap_or(false))
            || self
                .settings_path
                .as_ref()
                .is_some_and(|settings| same_file::is_same_file(settings, &path).unwrap_or(false))
        {
            self.message = "Choose another export destination".into();
            return;
        }
        self.message = match self.settings.export_sets(&path, name) {
            Ok(()) => format!("Exported to {}", path.display()),
            Err(error) => format!("Export failed: {error}"),
        };
    }

    fn save_set(&mut self, name: String, filters: Vec<Filter>) {
        self.settings.sets.insert(name, filters);
        self.overwrite = None;
        self.set_name.clear();
        self.save_settings();
    }

    fn editor(&mut self, ui: &mut Ui, filters: &mut Vec<Filter>) {
        let Some((index, mut draft)) = self.draft.take() else {
            return;
        };
        ui.add(
            egui::TextEdit::singleline(&mut draft.pattern)
                .hint_text("Pattern")
                .desired_width(180.),
        );
        ui.horizontal(|ui| {
            ui.checkbox(&mut draft.regex, "Regex");
            ui.checkbox(&mut draft.case_sensitive, "Match case");
        });
        ui.checkbox(&mut draft.inverted, "Invert match")
            .on_hover_text("Apply this filter to lines that do not contain the pattern.");
        ui.checkbox(&mut draft.hide, "Hide matching lines");
        if !draft.hide {
            ui.horizontal(|ui| {
                ui.label("Color");
                ui.color_edit_button_srgb(&mut draft.color);
            });
        }
        let error = draft.compile().err();
        if let Some(error) = &error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(error.is_none(), egui::Button::new("Apply"))
                .clicked()
            {
                if let Some(index) = index {
                    filters[index] = draft.clone();
                } else {
                    filters.push(draft.clone());
                }
                self.apply_rules(filters.clone());
                keep = false;
            }
            if ui.button("Cancel").clicked() {
                keep = false;
            }
        });
        if keep {
            self.draft = Some((index, draft));
        }
    }
}
