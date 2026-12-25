use super::*;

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
                let matches = rules.scan(&log, progress)?;
                Ok((rules, matches))
            });
        } else {
            self.finish_filter(Ok((rules, Vec::new())));
        }
    }

    pub(super) fn cancel_filter(&mut self) {
        self.filter.cancel();
        self.pending = None;
        self.draft = None;
    }

    pub(super) fn finish_filter(&mut self, result: io::Result<(Rules, Vec<usize>)>) {
        let Some(filters) = self.pending.take() else {
            return;
        };
        match result {
            Ok((rules, matches)) => {
                self.rules = rules;
                self.filters = filters;
                self.matches = matches;
                if self.rules.is_empty() {
                    self.view = View::All;
                }
                self.rebuild_view();
            }
            Err(error) => self.message = format!("Filtering failed: {error}"),
        }
    }

    pub(super) fn rebuild_view(&mut self) {
        let total = self.log.as_ref().map_or(0, |log| log.len());
        self.projection = Projection::new(total, &self.matches, self.view);
        if self.projection.row(self.selected).is_none() {
            self.selected = self.projection.source(0).unwrap_or(0);
        }
        self.start_search(true);
        self.rows.clear();
        self.reveal = true;
    }

    pub(super) fn view_controls(&mut self, ui: &mut Ui) {
        let previous = self.view;
        ui.add_enabled_ui(!self.rules.is_empty(), |ui| {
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

    pub(super) fn filter_panel(&mut self, ui: &mut Ui) {
        let mut filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.strong("Filters");
            ui.add_space(8.);
            if ui.button("+ Add").clicked() {
                let mut draft = Filter::new("");
                draft.color = COLORS[filters.len() % COLORS.len()];
                self.draft = Some((None, draft));
            }
        });
        ui.separator();
        if filters.is_empty() && self.draft.is_none() {
            ui.label("Add a text or regex filter to highlight matching lines.");
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut remove = None;
            let mut reorder = None;
            let count = filters.len();
            for (index, rule) in filters.iter_mut().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal(|ui| {
                        changed |= ui.checkbox(&mut rule.enabled, "").changed();
                        let color = accent(rule.color);
                        let (_, swatch) = ui.allocate_space(vec2(12., 12.));
                        ui.painter().rect_filled(swatch, 3., color);
                        if ui
                            .add(egui::Button::new(&rule.pattern).truncate())
                            .clicked()
                        {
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
                        if ui.add_enabled(index > 0, egui::Button::new("Up")).clicked() {
                            reorder = Some((index, index - 1));
                        }
                        if ui
                            .add_enabled(index + 1 < count, egui::Button::new("Down"))
                            .clicked()
                        {
                            reorder = Some((index, index + 1));
                        }
                        if ui.small_button("Edit").clicked() {
                            self.draft = Some((Some(index), rule.clone()));
                        }
                        if ui.small_button("Remove").clicked() {
                            remove = Some(index);
                        }
                    });
                    ui.separator();
                });
            }
            if let Some(index) = remove {
                filters.remove(index);
                changed = true;
            }
            if let Some((a, b)) = reorder {
                filters.swap(a, b);
                changed = true;
            }
            if changed {
                self.draft = None;
                self.apply_rules(filters.clone());
            }
            self.editor(ui, &mut filters);
            ui.add_space(12.);
            ui.strong("Saved sets");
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
                    if ui.button(&name).clicked() {
                        self.draft = None;
                        self.apply_rules(self.settings.sets[&name].clone());
                    }
                    if ui.small_button("Delete").clicked() {
                        self.settings.sets.remove(&name);
                        self.save_settings();
                    }
                });
            }
        });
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
                .desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            ui.checkbox(&mut draft.regex, "Regex");
            ui.checkbox(&mut draft.case_sensitive, "Match case");
        });
        ui.horizontal(|ui| {
            ui.label("Color");
            ui.color_edit_button_srgb(&mut draft.color);
        });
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
