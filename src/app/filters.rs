use super::*;

pub(super) fn export_name(name: Option<&str>) -> String {
    let Some(name) = name else {
        return "log-lens-filters.json".into();
    };
    let safe = name.replace(|c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c), "_");
    format!("{safe}-set.json")
}

fn action_button(
    ui: &mut Ui,
    label: &str,
    draw: impl FnOnce(&egui::Painter, egui::Pos2, egui::Stroke),
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(22., 22.), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, ui.is_enabled(), label)
    });
    let visuals = ui.style().interact(&response);
    if response.hovered() || response.has_focus() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 4., visuals.weak_bg_fill);
    }
    draw(
        ui.painter(),
        rect.center(),
        egui::Stroke::new(1.5, visuals.fg_stroke.color),
    );
    response
        .on_hover_text(label)
        .on_disabled_hover_text(label)
        .clicked()
}

fn save_icon(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    let point = |x, y| center + vec2(x, y);
    painter.add(egui::Shape::closed_line(
        vec![
            point(-6., -6.),
            point(3., -6.),
            point(6., -3.),
            point(6., 6.),
            point(-6., 6.),
        ],
        stroke,
    ));
    painter.line_segment([point(-3., -3.), point(2., -3.)], stroke);
    painter.add(egui::Shape::line(
        vec![point(-3., 6.), point(-3., 0.), point(3., 0.), point(3., 6.)],
        stroke,
    ));
}

fn export_icon(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    let point = |x, y| center + vec2(x, y);
    painter.add(egui::Shape::line(
        vec![point(-6., 1.), point(-6., 6.), point(6., 6.), point(6., 1.)],
        stroke,
    ));
    painter.line_segment([point(0., 2.), point(0., -6.)], stroke);
    painter.add(egui::Shape::line(
        vec![point(-4., -2.), point(0., -6.), point(4., -2.)],
        stroke,
    ));
}

fn reset_icon(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    let arc = (0..=18)
        .map(|step| {
            let angle = (202.5 + step as f32 * 15.).to_radians();
            center + vec2(angle.cos(), angle.sin()) * 5.5
        })
        .collect();
    painter.add(egui::Shape::line(arc, stroke));
    painter.add(egui::Shape::line(
        vec![
            center + vec2(-5., -6.),
            center + vec2(-5., -2.),
            center + vec2(-1., -2.),
        ],
        stroke,
    ));
}

fn pencil(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    painter.add(egui::Shape::closed_line(
        vec![
            center + vec2(-6., 6.),
            center + vec2(-5., 2.),
            center + vec2(3., -6.),
            center + vec2(6., -3.),
            center + vec2(-2., 5.),
        ],
        stroke,
    ));
    painter.line_segment([center + vec2(1., -4.), center + vec2(4., -1.)], stroke);
}

fn trash(painter: &egui::Painter, center: egui::Pos2, stroke: egui::Stroke) {
    let point = |x, y| center + vec2(x, y);
    painter.line_segment([point(-6., -4.), point(6., -4.)], stroke);
    painter.add(egui::Shape::line(
        vec![
            point(-2., -4.),
            point(-2., -6.),
            point(2., -6.),
            point(2., -4.),
        ],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![
            point(-5., -4.),
            point(-4., 6.),
            point(4., 6.),
            point(5., -4.),
        ],
        stroke,
    ));
    for x in [-1.5, 1.5] {
        painter.line_segment([point(x, -1.), point(x, 3.)], stroke);
    }
}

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

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct FilterRow {
    pub(super) rule: Filter,
    pub(super) sets: BTreeSet<String>,
}

impl From<Filter> for FilterRow {
    fn from(rule: Filter) -> Self {
        Self {
            rule,
            sets: BTreeSet::new(),
        }
    }
}

impl FilterRow {
    fn available(&self, enabled_sets: &BTreeSet<String>) -> bool {
        self.sets.is_empty() || !self.sets.is_disjoint(enabled_sets)
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct FilterList {
    pub(super) rows: Vec<FilterRow>,
    pub(super) enabled_sets: BTreeSet<String>,
}

impl From<Vec<Filter>> for FilterList {
    fn from(filters: Vec<Filter>) -> Self {
        Self {
            rows: filters.into_iter().map(FilterRow::from).collect(),
            ..Self::default()
        }
    }
}

impl FilterList {
    fn set_rows<'a>(name: &'a str, saved: &'a [Filter]) -> impl Iterator<Item = FilterRow> + 'a {
        saved.iter().cloned().map(|rule| FilterRow {
            rule,
            sets: BTreeSet::from([name.to_owned()]),
        })
    }

    pub(super) fn compile(&self) -> Result<Rules, String> {
        let rules: Vec<_> = self
            .rows
            .iter()
            .map(|row| {
                let mut rule = row.rule.clone();
                rule.enabled &= row.available(&self.enabled_sets);
                rule
            })
            .collect();
        Rules::compile(&rules)
    }

    fn enable_set(&mut self, name: &str, saved: &[Filter]) {
        if !self.rows.iter().any(|row| row.sets.contains(name)) {
            self.rows.extend(Self::set_rows(name, saved));
        }
        self.enabled_sets.insert(name.to_owned());
    }

    fn detach_set(&mut self, name: &str) -> bool {
        let mut changed = false;
        for row in &mut self.rows {
            let available = row.available(&self.enabled_sets);
            if !row.sets.remove(name) {
                continue;
            }
            if row.sets.is_empty() {
                row.rule.enabled &= available;
            } else if available && row.rule.enabled && !row.available(&self.enabled_sets) {
                changed = true;
            }
        }
        self.enabled_sets.remove(name);
        changed
    }

    fn checked(&self, row: &FilterRow) -> bool {
        row.rule.enabled && row.available(&self.enabled_sets)
    }

    fn checked_rules(&self) -> impl Iterator<Item = &Filter> {
        self.rows
            .iter()
            .filter(|row| self.checked(row))
            .map(|row| &row.rule)
    }

    fn changed_set(&self, name: &str, saved: &[Filter]) -> bool {
        self.rows
            .iter()
            .filter(|row| row.sets.contains(name))
            .map(|row| &row.rule)
            .ne(saved.iter())
    }
}

impl Viewer {
    pub(super) fn toggle_set(&mut self, name: &str) {
        let mut filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
        if !filters.enabled_sets.remove(name) {
            filters.enable_set(name, &self.set_settings().sets[name]);
        }
        self.apply_rules(filters);
    }

    fn load_set(&mut self, name: &str) {
        let mut filters = FilterList::default();
        filters.enable_set(name, &self.set_settings().sets[name]);
        self.apply_rules(filters);
    }

    pub(super) fn reset_set(&mut self, name: &str) {
        let mut filters = self.filters.clone();
        let mut saved = FilterList::set_rows(name, &self.set_settings().sets[name]);
        let mut rows = Vec::with_capacity(filters.rows.len());
        let mut insert_at = None;
        for mut row in filters.rows {
            if !row.sets.remove(name) {
                rows.push(row);
                continue;
            }
            if let Some(mut restored) = saved.next() {
                if row.rule == restored.rule {
                    restored.sets.append(&mut row.sets);
                }
                rows.push(restored);
            }
            // A changed shared row still belongs to its other sets.
            if !row.sets.is_empty() {
                rows.push(row);
            }
            insert_at = Some(rows.len());
        }
        let index = insert_at.unwrap_or(rows.len());
        rows.splice(index..index, saved);
        filters.rows = rows;
        self.apply_rules(filters);
    }

    pub(super) fn apply_rules(&mut self, filters: impl Into<FilterList>) {
        let filters = filters.into();
        let rules = match filters.compile() {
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
        if from >= filters.rows.len()
            || slot > filters.rows.len()
            || slot == from
            || slot == from + 1
        {
            return;
        }
        let rule = filters.rows.remove(from);
        let to = slot - usize::from(slot > from);
        filters.rows.insert(to, rule);
        self.draft = None;
        if self.pending.is_some() {
            self.apply_rules(filters);
        } else {
            // A pure reorder affects priority, never membership in the current view.
            match filters.compile() {
                Ok(rules) => {
                    self.filters = filters;
                    self.rules = rules;
                    self.matches.move_rule(from, to);
                }
                Err(error) => self.message = error,
            }
        }
    }

    fn filter_actions(&mut self, ui: &mut Ui, index: usize, rule: &Filter) -> bool {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let remove = action_button(ui, "Remove", trash);
            let edit = action_button(ui, "Edit", pencil);
            let pattern = egui::Button::new(rule.label())
                .truncate()
                .sense(Sense::click_and_drag());
            let label = ui
                .with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(pattern)
                })
                .inner;
            label.dnd_set_drag_payload(index);
            if edit || label.clicked() {
                self.draft = Some((Some(index), rule.clone()));
            }
            remove
        })
        .inner
    }

    pub(super) fn filter_panel(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.strong("Filters");
            ui.add_space(8.);
            if ui.button("+ Add").clicked() {
                let mut draft = self.search_pattern();
                let count = self.pending.as_ref().unwrap_or(&self.filters).rows.len();
                draft.color = COLORS[count % COLORS.len()];
                self.draft = Some((None, draft));
            }
        });
        ui.separator();
        self.saved_sets(ui);
        let mut filters = self.pending.as_ref().unwrap_or(&self.filters).clone();
        if filters.rows.is_empty() && self.draft.is_none() {
            ui.label("Add a text or regex filter to highlight or hide matching lines.");
        }
        let available = ui.available_width();
        egui::ScrollArea::vertical()
            .id_salt("filter_list")
            .max_width(available)
            .show(ui, |ui| {
                let mut remove = None;
                let mut reorder = None;
                let mut cards = Vec::with_capacity(filters.rows.len());
                for (index, row) in filters.rows.iter_mut().enumerate() {
                    let available = row.available(&filters.enabled_sets);
                    let rule = &mut row.rule;
                    let card = ui.push_id(index, |ui| {
                        ui.horizontal(|ui| {
                            drag_handle(ui, index);
                            let mut checked = available && rule.enabled;
                            if ui
                                .add_enabled(available, egui::Checkbox::new(&mut checked, ""))
                                .changed()
                            {
                                rule.enabled = checked;
                                changed = true;
                            }
                            if rule.hide {
                                ui.strong("Hide");
                            } else {
                                let color = accent(rule.color);
                                let (_, swatch) = ui.allocate_space(vec2(12., 12.));
                                ui.painter().rect_filled(swatch, 3., color);
                            }
                            if self.filter_actions(ui, index, rule) {
                                remove = Some(index);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.small(if rule.regex { "Regex" } else { "Text" });
                            if rule.case_sensitive {
                                ui.small("Aa");
                            }
                            if !row.sets.is_empty() {
                                let names = row.sets.iter().cloned().collect::<Vec<_>>().join(", ");
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let label =
                                            egui::Label::new(egui::RichText::new(&names).small());
                                        ui.add(label.truncate()).on_hover_text(names);
                                    },
                                );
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
                    filters.rows.remove(index);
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
            });
    }

    fn saved_sets(&mut self, ui: &mut Ui) {
        let max_height = ui.available_height() * 0.5;
        let bottom = ui.max_rect().bottom();
        let panel = egui::Panel::bottom("saved_sets")
            .frame(egui::Frame::NONE)
            .resizable(false)
            .show_separator_line(false)
            .min_size(0.)
            .max_size(max_height)
            .default_size(max_height)
            .show(ui, |ui| {
                ui.set_max_height(max_height);
                egui::ScrollArea::vertical()
                    .id_salt("set_list")
                    .show(ui, |ui| {
                        ui.separator();
                        ui.strong("Saved sets");
                        self.transfer_controls(ui);
                        let checked = self.filters.checked_rules().count();
                        let can_save = self.pending.is_none() && checked > 0;
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.set_name)
                                    .hint_text("Set name")
                                    .desired_width(136.),
                            );
                            if ui
                                .add_enabled(
                                    !self.set_name.trim().is_empty() && can_save,
                                    egui::Button::new("Save"),
                                )
                                .clicked()
                            {
                                let name = self.set_name.trim().to_owned();
                                if self.set_settings().sets.contains_key(&name) {
                                    self.overwrite = Some(name);
                                } else {
                                    self.save_named_set(&name);
                                }
                            }
                        });
                        if let Some(name) = self.overwrite.clone() {
                            ui.label(format!("Replace {name}?"));
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(can_save, egui::Button::new("Replace"))
                                    .clicked()
                                {
                                    self.save_named_set(&name);
                                }
                                if ui.button("Cancel").clicked() {
                                    self.overwrite = None;
                                }
                            });
                        }
                        let names: Vec<_> = self.set_settings().sets.keys().cloned().collect();
                        for name in names {
                            self.set_controls(ui, &name, checked);
                        }
                    });
            });
        if (panel.response.rect.bottom() - bottom).abs() > 1. {
            ui.ctx().request_discard("Fit saved sets to their contents");
        }
    }

    fn set_controls(&mut self, ui: &mut Ui, name: &str, checked: usize) {
        if self.renaming.as_ref().is_some_and(|(old, _)| old == name) {
            self.rename_editor(ui, name);
            return;
        }
        let filters = self.pending.as_ref().unwrap_or(&self.filters);
        let mut enabled = filters.enabled_sets.contains(name);
        let saved = &self.set_settings().sets[name];
        let changed = (enabled || filters.rows.iter().any(|row| row.sets.contains(name)))
            && filters.changed_set(name, saved);
        let can_reset = changed && self.pending.is_none();
        let can_update = self.pending.is_none()
            && enabled
            && checked > 0
            && (changed || filters.checked_rules().ne(saved.iter()));
        ui.push_id(name, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .checkbox(&mut enabled, "")
                    .on_hover_text(format!("Enable or disable {name}"))
                    .changed()
                {
                    self.toggle_set(name);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if action_button(ui, "Delete", trash) && self.persist_set(name, None) {
                        self.detach_set(name);
                    }
                    let reset =
                        ui.add_enabled_ui(can_reset, |ui| action_button(ui, "Reset", reset_icon));
                    if reset.inner {
                        self.reset_set(name);
                    }
                    let update = ui.add_enabled_ui(can_update, |ui| {
                        action_button(
                            ui,
                            &format!("Update {name} with all checked filters ({checked})"),
                            save_icon,
                        )
                    });
                    if update.inner {
                        self.save_set(name);
                    }
                    if action_button(ui, "Rename set", pencil) {
                        self.renaming = Some((name.to_owned(), name.to_owned()));
                        let id = egui::Id::unique("rename_set");
                        let mut state = egui::text_edit::TextEditState::default();
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::select_all_str(name)));
                        state.store(ui.ctx(), id);
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    if action_button(ui, "Export", export_icon) {
                        self.export_file(Some(name));
                    }
                    if ui
                        .add_sized(
                            [ui.available_width(), 24.],
                            egui::Button::new(name).truncate(),
                        )
                        .on_hover_text(format!("Load only {name}"))
                        .clicked()
                    {
                        self.load_set(name);
                    }
                });
            });
        });
    }

    fn rename_editor(&mut self, ui: &mut Ui, name: &str) {
        let Some((_, draft)) = &mut self.renaming else {
            return;
        };
        let (submit, cancel) = ui
            .horizontal(|ui| {
                let field = ui.add(
                    egui::TextEdit::singleline(draft)
                        .id(egui::Id::unique("rename_set"))
                        .desired_width(80.),
                );
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let rename = ui.add_enabled(self.pending.is_none(), egui::Button::new("Rename"));
                (
                    rename.clicked() || (enter && rename.enabled()),
                    ui.button("Cancel").clicked(),
                )
            })
            .inner;
        let new = submit.then(|| draft.clone());
        if cancel || new.is_some_and(|new| self.rename_set(name, &new)) {
            self.renaming = None;
        }
    }

    pub(super) fn rename_set(&mut self, old: &str, new: &str) -> bool {
        let new = new.trim();
        if self.pending.is_some() {
            return false;
        }
        if new.is_empty() {
            self.message = "Enter a set name".into();
            return false;
        }
        if old == new {
            return true;
        }
        if self.set_settings().sets.contains_key(new) {
            self.message = format!("A set named {new} already exists");
            return false;
        }
        let rules = self.set_settings().sets[old].clone();
        if !self.persist_set(old, Some((new, rules))) {
            return false;
        }
        self.overwrite = None;
        if self.filters.enabled_sets.remove(old) {
            self.filters.enabled_sets.insert(new.to_owned());
        }
        for row in &mut self.filters.rows {
            if row.sets.remove(old) {
                row.sets.insert(new.to_owned());
            }
        }
        self.message = format!("Renamed {old} to {new}");
        true
    }

    fn detach_set(&mut self, name: &str) {
        if self.renaming.as_ref().is_some_and(|(old, _)| old == name) {
            self.renaming = None;
        }
        let mut changed = self.filters.detach_set(name);
        if let Some(pending) = &mut self.pending {
            changed |= pending.detach_set(name);
        }
        self.draft = None;
        if changed {
            self.apply_rules(self.pending.as_ref().unwrap_or(&self.filters).clone());
        }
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
                    !self.set_settings().sets.is_empty(),
                    egui::Button::new("Export all…"),
                )
                .clicked()
            {
                self.export_file(None);
            }
        });
        if let Some(incoming) = &self.pending_import {
            let names = incoming.conflicts(self.set_settings()).join(", ");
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
                let can_import = incoming.conflicts(self.set_settings()).is_empty();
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
        let conflicts: Vec<_> = incoming
            .conflicts(self.set_settings())
            .into_iter()
            .map(str::to_owned)
            .collect();
        let result = if let Some(settings) = &mut self.session_settings {
            settings.sets.extend(incoming.into_sets());
            Ok(())
        } else if let Some(path) = &self.settings_path {
            self.settings.import_sets(incoming, path)
        } else {
            self.message = "Settings directory unavailable".into();
            return;
        };
        self.message = match result {
            Ok(()) => {
                for name in conflicts {
                    self.detach_set(&name);
                }
                format!("Imported {count} filter set(s)")
            }
            Err(error) => format!("Import failed: {error}"),
        };
    }

    fn export_file(&mut self, name: Option<&str>) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Filter sets", &["json"])
            .set_file_name(export_name(name))
            .save_file()
        else {
            return;
        };
        if self
            .log
            .as_ref()
            .and_then(|log| log.file_path())
            .is_some_and(|source| same_file::is_same_file(source, &path).unwrap_or(false))
            || self
                .settings_path
                .as_ref()
                .is_some_and(|settings| same_file::is_same_file(settings, &path).unwrap_or(false))
        {
            self.message = "Choose another export destination".into();
            return;
        }
        self.message = match self.set_settings().export_sets(&path, name) {
            Ok(()) => format!("Exported to {}", path.display()),
            Err(error) => format!("Export failed: {error}"),
        };
    }

    fn persist_set(&mut self, name: &str, replacement: Option<(&str, Vec<Filter>)>) -> bool {
        if self.session_settings.is_none() && self.settings_path.is_none() {
            self.message = "Settings directory unavailable".into();
            return false;
        }
        let settings = self.session_settings.as_mut().unwrap_or(&mut self.settings);
        let previous = settings.sets.remove(name);
        let mut inserted = None;
        if let Some((new, rules)) = replacement {
            settings.sets.insert(new.to_owned(), rules);
            inserted = Some(new);
        }
        if self.session_settings.is_none()
            && let Some(path) = &self.settings_path
            && let Err(error) = self.settings.save(path)
        {
            if let Some(new) = inserted {
                self.settings.sets.remove(new);
            }
            if let Some(previous) = previous {
                self.settings.sets.insert(name.to_owned(), previous);
            }
            self.message = format!("Could not save settings: {error}");
            return false;
        }
        true
    }

    fn save_named_set(&mut self, name: &str) {
        if self.save_set(name) {
            self.overwrite = None;
            self.set_name.clear();
        }
    }

    pub(super) fn save_set(&mut self, name: &str) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let mut next = self.filters.clone();
        next.detach_set(name);
        let mut saved = Vec::new();
        for (row, original) in next.rows.iter_mut().zip(&self.filters.rows) {
            if self.filters.checked(original) {
                row.sets.insert(name.to_owned());
                saved.push(row.rule.clone());
            }
        }
        if saved.is_empty() {
            self.message = "Check at least one filter to save this set".into();
            return false;
        }
        next.enabled_sets.insert(name.to_owned());
        if !self.persist_set(name, Some((name, saved))) {
            return false;
        }
        self.filters = next;
        self.message = format!("Saved {name}");
        true
    }

    fn editor(&mut self, ui: &mut Ui, filters: &mut FilterList) {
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
                    filters.rows[index].rule = draft.clone();
                } else {
                    filters.rows.push(draft.clone().into());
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
