use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Ui, pos2, vec2};
use log_lens::{Filter, Job, Log, Projection, Rules, Search, Settings, View};
use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

mod filters;
mod navigation;
#[cfg(test)]
mod tests;

fn accent([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const ROW: f32 = 25.;
const GUTTER: f32 = 102.;
const BAR: f32 = 14.;

#[derive(Default)]
pub struct Viewer {
    log: Option<Arc<Log>>,
    load: Job<Log>,
    filter: Job<(Rules, Vec<usize>)>,
    filters: Vec<Filter>,
    pending: Option<Vec<Filter>>,
    rules: Rules,
    matches: Vec<usize>,
    view: View,
    projection: Projection,
    settings: Settings,
    settings_path: Option<PathBuf>,
    sidebar: bool,
    draft: Option<(Option<usize>, Filter)>,
    set_name: String,
    overwrite: Option<String>,
    message: String,
    selected: usize,
    first: usize,
    horizontal: f32,
    horizontal_limit: f32,
    wheel: f32,
    rows: Vec<(usize, String)>,
    reveal: bool,
    reveal_horizontal: bool,
    bookmarks: BTreeSet<usize>,
    query: String,
    case: bool,
    search_job: Job<Search>,
    search: Option<Search>,
    anchor: Option<(usize, usize)>,
    line_input: String,
    stale: bool,
}

impl eframe::App for Viewer {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

fn first_for(row: usize, total: usize, page: usize) -> usize {
    row.saturating_sub(page / 2).min(total.saturating_sub(page))
}

impl Viewer {
    pub fn new() -> Self {
        let mut app = Self {
            sidebar: true,
            settings_path: Settings::path(),
            ..Self::default()
        };
        if let Some(path) = &app.settings_path {
            match Settings::load(path) {
                Ok(settings) => app.settings = settings,
                Err(error) => app.message = format!("Could not load settings: {error}"),
            }
        }
        app
    }

    fn save_settings(&mut self) {
        if let Some(path) = &self.settings_path
            && let Err(error) = self.settings.save(path)
        {
            self.message = format!("Could not save settings: {error}");
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        self.cancel_filter();
        self.message.clear();
        self.load
            .start(move |progress| Log::index(&path, |n, total| progress.report(n, total)));
    }

    fn finish_load(&mut self, result: io::Result<Log>) {
        match result {
            Ok(log) => {
                self.stale = false;
                self.search = None;
                self.anchor = None;
                self.search_job.cancel();
                self.message.clear();
                self.selected = usize::from(!log.is_empty());
                self.log = Some(Arc::new(log));
                self.matches.clear();
                self.view = View::All;
                self.rebuild_view();
                if !self.filters.is_empty() {
                    self.apply_rules(self.filters.clone());
                }
                self.rows.clear();
                self.first = 0;
                self.horizontal = 0.;
                self.restore_bookmarks();
            }
            Err(error) => self.message = format!("Could not open file: {error}"),
        }
    }

    fn draw(&mut self, ui: &mut Ui) {
        self.apply_theme(ui.ctx());
        self.shortcuts(ui);
        if let Some(result) = self.search_job.poll() {
            self.finish_search(result);
        }
        if let Some(result) = self.filter.poll() {
            self.finish_filter(result);
        }
        if let Some(result) = self.load.poll() {
            self.finish_load(result);
        }
        if let Some(path) = ui.input(|i| {
            let files = &i.raw.dropped_files;
            if files.len() == 1 {
                Some(files[0].path().to_owned())
            } else {
                None
            }
        }) {
            self.open(path);
        }
        let toolbar =
            egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin::symmetric(14, 8));
        egui::Panel::top("toolbar").frame(toolbar).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Log Lens").strong().size(19.));
                ui.separator();
                if ui.button("Open…").clicked() {
                    self.pick_file();
                }
                ui.toggle_value(&mut self.sidebar, "Filters");
                ui.separator();
                self.view_controls(ui);
                ui.separator();
                self.theme(ui);
                if let Some(log) = &self.log {
                    ui.add(
                        egui::Label::new(
                            log.path().file_name().unwrap_or_default().to_string_lossy(),
                        )
                        .truncate(),
                    )
                    .on_hover_text(log.path().display().to_string());
                }
            });
        });
        egui::Panel::top("navigation")
            .frame(toolbar)
            .show(ui, |ui| self.navigation(ui));
        egui::Panel::bottom("status").frame(toolbar).show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(log) = &self.log {
                    ui.label(format!(
                        "{} shown  ·  {} matched  ·  {} lines",
                        self.projection.len(),
                        self.matches.len(),
                        log.len()
                    ));
                }
                if let Some(percent) = self.load.progress() {
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.).text("Indexing"));
                    if ui.button("Cancel").clicked() {
                        self.load.cancel();
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(40));
                }
                if let Some(percent) = self.filter.progress() {
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.).text("Filtering"));
                    if ui.button("Cancel").clicked() {
                        self.cancel_filter();
                    }
                    ui.ctx().request_repaint_after(Duration::from_millis(40));
                }
                if let Some(percent) = self.search_job.progress() {
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.).text("Searching"));
                    ui.ctx().request_repaint_after(Duration::from_millis(40));
                }
                ui.label(&self.message);
            });
        });
        if self.sidebar {
            egui::Panel::left("filters")
                .default_size(254.)
                .min_size(235.)
                .frame(egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin::same(14)))
                .show(ui, |ui| self.filter_panel(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(log) = self.log.clone() else {
                ui.centered_and_justified(|ui| {
                    ui.label("Drop a log file here or choose Open");
                });
                return;
            };
            if self.stale {
                ui.label("This file changed. Reopen it to refresh the view.");
                if ui.button("Reopen").clicked() {
                    self.open(log.path().to_owned());
                }
                return;
            }
            if log.is_empty() {
                ui.label("This file is empty.");
                return;
            }
            if self.projection.is_empty() {
                ui.label("No matching lines");
                if ui.button("Show all lines").clicked() {
                    self.view = View::All;
                    self.rebuild_view();
                }
                return;
            }
            if let Err(error) = self.render_rows(ui, &log) {
                self.rows.clear();
                self.stale = true;
                self.cancel_filter();
                self.search_job.cancel();
                self.message = error.to_string();
                if ui.button("Reopen").clicked() {
                    self.open(log.path().to_owned());
                }
            }
        });
    }

    fn render_rows(&mut self, ui: &mut Ui, log: &Log) -> io::Result<()> {
        let bounds = ui.available_rect_before_wrap();
        log.check_current()?;
        let page = (((bounds.height() - BAR) / ROW).floor() as usize).max(1);
        let total = self.projection.len();
        let max_first = total.saturating_sub(page);
        if self.reveal {
            self.first = first_for(self.projection.row(self.selected).unwrap_or(0), total, page);
            self.reveal = false;
        }
        let area = Rect::from_min_max(bounds.min, bounds.max - vec2(BAR, BAR));
        let body = Rect::from_min_max(area.min + vec2(GUTTER, 0.), area.max);
        if ui.rect_contains_pointer(area) {
            let delta = ui.input(|i| i.smooth_scroll_delta);
            self.wheel -= delta.y / ROW;
            self.first = self
                .first
                .saturating_add_signed(self.wheel.trunc() as isize);
            self.wheel = self.wheel.fract();
            self.horizontal -= delta.x;
        }
        self.first = self.first.min(max_first);
        let vertical = Rect::from_min_max(
            pos2(area.right(), area.top()),
            pos2(bounds.right(), area.bottom()),
        );
        if max_first > 0 {
            let mut value = self.first as f64;
            scrollbar(
                ui,
                vertical,
                &mut value,
                max_first as f64,
                page as f64,
                true,
            );
            self.first = value.round() as usize;
        }
        let count = page.min(total - self.first);
        if self.rows.len() != count
            || self.rows.first().map(|r| r.0) != self.projection.source(self.first)
        {
            self.rows = log.window(
                (self.first..self.first + count).filter_map(|row| self.projection.source(row)),
            )?;
        }
        let font = FontId::monospace(14.);
        let painter = ui.painter_at(body);
        let ink = ui.visuals().text_color();
        let galleys: Vec<_> = self
            .rows
            .iter()
            .map(|(_, text)| painter.layout_no_wrap(text.clone(), font.clone(), ink))
            .collect();
        let width = galleys.iter().map(|g| g.size().x).fold(0., f32::max);
        self.horizontal_limit = (width + 20. - body.width()).max(0.);
        if self.reveal_horizontal {
            self.reveal_horizontal = false;
            if let Some(search) = &self.search
                && let Some((number, _)) = search.current()
                && let Some((_, text)) = self.rows.iter().find(|(line, _)| *line == number)
                && let Some(hit) = search.range(text)
            {
                let prefix =
                    painter.layout_no_wrap(text[..hit.start].to_owned(), font.clone(), ink);
                self.horizontal = (prefix.size().x - body.width() / 3.).max(0.);
            }
        }
        self.horizontal = self.horizontal.clamp(0., self.horizontal_limit);
        if self.horizontal_limit > 0. {
            let track = Rect::from_min_max(
                pos2(body.left(), body.bottom()),
                pos2(body.right(), bounds.bottom()),
            );
            let mut value = self.horizontal as f64;
            scrollbar(
                ui,
                track,
                &mut value,
                self.horizontal_limit as f64,
                body.width() as f64,
                false,
            );
            self.horizontal = value as f32;
        }
        let mut toggle = None;
        ui.painter().vline(
            body.left(),
            area.y_range(),
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
        for (index, ((number, text), galley)) in self.rows.iter().zip(galleys).enumerate() {
            let rect = Rect::from_min_size(
                area.min + vec2(0., index as f32 * ROW),
                vec2(area.width(), ROW),
            );
            let response = ui.interact(rect, ui.scope_id().with(*number), Sense::click());
            if response.clicked() {
                self.selected = *number;
            }
            let background = if self.selected == *number {
                if ui.visuals().dark_mode {
                    Color32::from_rgb(34, 70, 87)
                } else {
                    Color32::from_rgb(207, 232, 243)
                }
            } else if response.hovered() {
                ui.visuals().widgets.hovered.bg_fill
            } else if number % 2 == 0 {
                ui.visuals().faint_bg_color
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 0., background);
            let mut hits = self.rules.matching(text);
            if let Some(first) = hits.next() {
                let color = accent(self.filters[first].color);
                ui.painter()
                    .rect_filled(Rect::from_min_size(rect.min, vec2(4., ROW)), 1., color);
                let labels = std::iter::once(first)
                    .chain(hits)
                    .map(|index| self.filters[index].pattern.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                response.on_hover_text(labels);
            }
            ui.painter().text(
                pos2(body.left() - 12., rect.center().y),
                Align2::RIGHT_CENTER,
                number,
                FontId::monospace(12.),
                ui.visuals().weak_text_color(),
            );
            let marker = Rect::from_min_size(rect.min + vec2(6., 0.), vec2(20., ROW));
            let pin = ui.interact(marker, ui.scope_id().with(("pin", number)), Sense::click());
            if pin.clicked() {
                self.selected = *number;
                toggle = Some(*number);
            }
            let hovered = pin.hovered();
            pin.on_hover_text("Toggle bookmark");
            if self.bookmarks.contains(number) || hovered {
                ui.painter()
                    .circle_filled(marker.center(), 5., accent([25, 175, 150]));
            }
            if let Some(search) = &self.search
                && search.current().is_some_and(|(line, _)| line == *number)
                && let Some(hit) = search.range(text)
            {
                let prefix =
                    painter.layout_no_wrap(text[..hit.start].to_owned(), font.clone(), ink);
                let matched = painter.layout_no_wrap(text[hit].to_owned(), font.clone(), ink);
                let x = body.left() + 8. - self.horizontal + prefix.size().x;
                painter.rect_filled(
                    Rect::from_min_size(pos2(x, rect.top() + 2.), vec2(matched.size().x, ROW - 4.)),
                    2.,
                    ui.visuals().warn_fg_color.gamma_multiply(0.42),
                );
            }
            painter.galley(
                pos2(
                    body.left() + 8. - self.horizontal,
                    rect.center().y - galley.size().y / 2.,
                ),
                galley,
                ink,
            );
        }
        if let Some(number) = toggle {
            self.toggle_bookmark(number);
        }
        Ok(())
    }
}

fn scrollbar(ui: &mut Ui, rect: Rect, value: &mut f64, limit: f64, page: f64, vertical: bool) {
    let response = ui.interact(
        rect,
        ui.scope_id().with(("scroll", vertical)),
        Sense::click_and_drag(),
    );
    let length = if vertical {
        rect.height()
    } else {
        rect.width()
    };
    let thumb = (length * (page / (page + limit)) as f32)
        .max(24.)
        .min(length);
    let travel = (length - thumb).max(1.);
    let pos = (travel as f64 * *value / limit) as f32;
    if let Some(pointer) = response.interact_pointer_pos() {
        let offset = if vertical {
            pointer.y - rect.top()
        } else {
            pointer.x - rect.left()
        };
        *value = limit * ((offset - thumb / 2.) / travel).clamp(0., 1.) as f64;
    }
    let grip = if vertical {
        Rect::from_min_size(rect.min + vec2(0., pos), vec2(rect.width(), thumb))
    } else {
        Rect::from_min_size(rect.min + vec2(pos, 0.), vec2(thumb, rect.height()))
    };
    ui.painter().rect_filled(
        grip.shrink(3.),
        4.,
        ui.visuals().widgets.inactive.fg_stroke.color,
    );
}
