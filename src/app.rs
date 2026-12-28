use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Ui, pos2, vec2};
use log_lens::{
    Filter, FilterMatches, FilterSets, Job, Log, Projection, Rules, Search, Settings, View,
};
use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

mod filters;
use filters::FilterList;
#[cfg(target_os = "linux")]
mod dock;
mod navigation;
mod session;
use session::Opened;
#[cfg(target_os = "linux")]
mod linux_theme;
#[cfg(test)]
mod tests;

fn accent([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn contrast(background: Color32) -> Color32 {
    let linear = |byte: u8| {
        let v = f32::from(byte) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(background.r())
        + 0.7152 * linear(background.g())
        + 0.0722 * linear(background.b());
    if luminance > 0.179 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

const HIT: Color32 = Color32::from_rgb(255, 226, 103);
const ACTIVE_HIT: Color32 = Color32::from_rgb(255, 146, 47);
const ROW: f32 = 25.;
const GUTTER: f32 = 102.;
const BAR: f32 = 14.;
const TRACK: f32 = 9.;

fn bookmark_color(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(25, 175, 150)
    } else {
        Color32::from_rgb(0, 125, 105)
    }
}

#[derive(Default)]
pub struct Viewer {
    toolbar_icon: Option<egui::TextureHandle>,
    log: Option<Arc<Log>>,
    load: Job<Opened>,
    saving: Job<PathBuf>,
    session_settings: Option<Settings>,
    source_name: Option<String>,
    filter: Job<(Rules, FilterMatches)>,
    filters: FilterList,
    pending: Option<FilterList>,
    rules: Rules,
    matches: FilterMatches,
    view: View,
    projection: Projection,
    settings: Settings,
    #[cfg(target_os = "linux")]
    desktop_theme: Option<linux_theme::DesktopTheme>,
    #[cfg(target_os = "linux")]
    dock_launcher: Option<PathBuf>,
    settings_path: Option<PathBuf>,
    sidebar: bool,
    draft: Option<(Option<usize>, Filter)>,
    set_name: String,
    renaming: Option<(String, String)>,
    overwrite: Option<String>,
    pending_import: Option<FilterSets>,
    message: String,
    selected: usize,
    text_selection: Option<(usize, egui::text::CCursorRange)>,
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
    regex: bool,
    search_error: Option<String>,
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
    pub fn new(ctx: &egui::Context) -> Self {
        let mut app = Self {
            sidebar: true,
            settings_path: Settings::path(),
            #[cfg(target_os = "linux")]
            dock_launcher: dock::missing_launcher(),
            ..Self::default()
        };
        if let Some(path) = &app.settings_path {
            match Settings::load(path) {
                Ok(settings) => app.settings = settings,
                Err(error) => app.message = format!("Could not load settings: {error}"),
            }
        }
        app.configure_theme(ctx);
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
        self.start_load(move |progress| Opened::read(&path, progress));
    }

    fn start_load(
        &mut self,
        work: impl FnOnce(&log_lens::Progress) -> io::Result<Opened> + Send + 'static,
    ) {
        if self.saving.progress().is_some() {
            self.message = "Wait for the session to finish saving".into();
            return;
        }
        self.message.clear();
        self.load.start(work);
    }

    fn finish_load(&mut self, result: io::Result<Log>) {
        match result {
            Ok(log) => {
                if self.session_settings.take().is_some() {
                    self.filters = FilterList::default();
                    self.rules = Rules::default();
                }
                self.source_name = None;
                self.selected = usize::from(!log.is_empty());
                self.prepare_log(log);
                self.bookmarks.clear();
                self.matches = FilterMatches::default();
                self.view = View::All;
                self.rebuild_view();
                if !self.filters.rows.is_empty() {
                    self.apply_rules(self.filters.clone());
                }
            }
            Err(error) => self.message = format!("Could not open file: {error}"),
        }
    }

    fn prepare_log(&mut self, log: Log) {
        self.cancel_filter();
        self.stale = false;
        self.search = None;
        self.anchor = None;
        self.search_job.cancel();
        self.message.clear();
        self.log = Some(Arc::new(log));
        self.rows.clear();
        self.first = 0;
        self.horizontal = 0.;
        self.pending_import = None;
        self.overwrite = None;
        self.renaming = None;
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
            self.finish_open(result);
        }
        if let Some(result) = self.saving.poll() {
            self.message = match result {
                Ok(path) => format!("Session saved to {}", path.display()),
                Err(error) => format!("Could not save session: {error}"),
            };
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
                let icon = self.toolbar_icon.get_or_insert_with(|| {
                    let png = include_bytes!("../assets/log-viewer-app.png");
                    let icon = eframe::icon_data::from_png_bytes(png).expect("valid toolbar icon");
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width as usize, icon.height as usize],
                        &icon.rgba,
                    );
                    ui.ctx()
                        .load_texture("LogLens", image, egui::TextureOptions::LINEAR)
                });
                ui.image((icon.id(), vec2(32., 32.)));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.;
                    ui.heading(egui::RichText::new(crate::APP_NAME).strong().size(19.));
                    ui.label(
                        egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                            .small()
                            .weak(),
                    );
                });
                ui.separator();
                if ui
                    .button("Open…")
                    .on_hover_text("Open a log or session · Ctrl+O")
                    .clicked()
                {
                    self.pick_file();
                }
                if ui
                    .button("Paste")
                    .on_hover_text("Open clipboard text · Ctrl+V")
                    .clicked()
                {
                    self.start_load(|progress| {
                        let text = arboard::Clipboard::new()
                            .and_then(|mut clipboard| clipboard.get_text())
                            .map_err(|error| {
                                io::Error::other(format!("Cannot read clipboard text: {error}"))
                            })?;
                        Opened::clipboard(text, progress)
                    });
                }
                let save_label = if ui.max_rect().width() < 960. {
                    "Save…"
                } else {
                    "Save session…"
                };
                if ui
                    .add_enabled(self.can_save_session(), egui::Button::new(save_label))
                    .on_hover_text("Save the full log, filters and bookmarks · Ctrl+S")
                    .clicked()
                {
                    self.pick_session_destination();
                }
                ui.toggle_value(&mut self.sidebar, "Filters");
                ui.separator();
                self.view_controls(ui);
                ui.separator();
                self.theme(ui);
                if let Some(path) = self.log.as_ref().and_then(|log| log.file_path()) {
                    let mut tooltip = path.display().to_string();
                    if let Some(name) = &self.source_name {
                        tooltip.push_str(&format!("\nSnapshot of {name}"));
                    }
                    ui.add(
                        egui::Label::new(path.file_name().unwrap_or_default().to_string_lossy())
                            .truncate(),
                    )
                    .on_hover_text(tooltip);
                } else if self.log.is_some() {
                    ui.add(egui::Label::new("Clipboard").truncate());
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
                        self.matches.lines.len(),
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
                if let Some(percent) = self.saving.progress() {
                    ui.add(egui::ProgressBar::new(percent as f32 / 100.).text("Saving session"));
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
                .max_size(350.)
                .frame(egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin::same(14)))
                .show(ui, |ui| self.filter_panel(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(log) = self.log.clone() else {
                ui.vertical_centered(|ui| {
                    let height = ui.text_style_height(&egui::TextStyle::Body);
                    #[cfg(target_os = "linux")]
                    let height = if self.dock_launcher.is_some() {
                        height + ui.spacing().item_spacing.y + ui.spacing().interact_size.y
                    } else {
                        height
                    };
                    ui.add_space((ui.available_height() - height).max(0.) / 2.);
                    ui.label("Open or drop a log file, or paste text with Ctrl+V");
                    #[cfg(target_os = "linux")]
                    self.dock_button(ui);
                });
                return;
            };
            if self.stale {
                ui.label("This file changed. Reopen it to refresh the view.");
                if let Some(path) = log.file_path()
                    && ui.button("Reopen").clicked()
                {
                    self.open(path.to_owned());
                }
                return;
            }
            if log.is_empty() {
                ui.label("This file is empty.");
                return;
            }
            if self.projection.is_empty() && self.view == View::All {
                ui.label("All lines are hidden. Disable a hiding filter to show them.");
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
                if let Some(path) = log.file_path()
                    && ui.button("Reopen").clicked()
                {
                    self.open(path.to_owned());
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
        let filter_track = !self.matches.lines.is_empty();
        let search_track = self.search.as_ref().is_some_and(|s| !s.is_empty());
        let height = (bounds.height() - BAR).floor().max(1.) as usize;
        let mut bookmarks: Vec<_> = self
            .bookmarks
            .iter()
            .filter_map(|&line| self.projection.marker_pixel(line, height))
            .collect();
        bookmarks.dedup();
        let tracks =
            u8::from(filter_track) + u8::from(search_track) + u8::from(!bookmarks.is_empty());
        let markers = TRACK * f32::from(tracks);
        let area = Rect::from_min_max(bounds.min, bounds.max - vec2(BAR + markers, BAR));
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
            pos2(area.right() + markers, area.top()),
            pos2(bounds.right(), area.bottom()),
        );
        let mut track = Rect::from_min_size(area.right_top(), vec2(TRACK, area.height()));
        if filter_track {
            let painter = ui.painter_at(track);
            for (pixel, rule) in self.matches.markers(&self.projection, height) {
                let y = track.top() + pixel as f32;
                painter.rect_filled(
                    Rect::from_min_size(pos2(track.left() + 1., y), vec2(TRACK - 2., 2.)),
                    0.,
                    accent(self.filters.rows[rule].rule.color),
                );
            }
            track = track.translate(vec2(TRACK, 0.));
        }
        if let Some(search) = &self.search
            && search_track
        {
            paint_markers(ui, track, search, &self.projection);
            track = track.translate(vec2(TRACK, 0.));
        }
        if !bookmarks.is_empty() {
            let painter = ui.painter_at(track);
            let radius = 3_f32.min(track.height() / 2.);
            for pixel in bookmarks {
                let y = (track.top() + pixel as f32)
                    .clamp(track.top() + radius, track.bottom() - radius);
                painter.circle_filled(pos2(track.center().x, y), radius, bookmark_color(ui));
            }
        }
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
            .map(|(number, text)| {
                let fill = self
                    .rules
                    .matching(text)
                    .next()
                    .map(|first| accent(self.filters.rows[first].rule.color));
                let foreground = fill.map_or(ink, contrast);
                let galley = if let Some(search) = &self.search {
                    let job = highlight_line(search, *number, text, &font, foreground);
                    painter.layout_job(job)
                } else {
                    painter.layout_no_wrap(text.clone(), font.clone(), foreground)
                };
                (galley, fill, foreground)
            })
            .collect();
        let width = galleys
            .iter()
            .map(|(g, _, _)| g.size().x)
            .fold(0., f32::max);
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
        for (index, ((number, text), (galley, fill, foreground))) in
            self.rows.iter().zip(galleys).enumerate()
        {
            let rect = Rect::from_min_size(
                area.min + vec2(0., index as f32 * ROW),
                vec2(area.width(), ROW),
            );
            let origin = pos2(
                body.left() + 8. - self.horizontal,
                rect.center().y - galley.size().y / 2.,
            );
            let response = ui.interact(rect, ui.scope_id().with(*number), Sense::click_and_drag());
            if response.clicked() {
                self.selected = *number;
                self.text_selection = None;
            }
            if response.contains_pointer() && ui.rect_contains_pointer(body) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            }
            let cursor_at = |pointer: egui::Pos2| {
                galley.cursor_from_pos(vec2(pointer.x - origin.x, galley.size().y / 2.))
            };
            if response.drag_started_by(egui::PointerButton::Primary)
                && let Some(start) = ui.input(|input| input.pointer.press_origin())
                && body.contains(start)
            {
                self.selected = *number;
                ui.memory_mut(|memory| {
                    if let Some(id) = memory.focused() {
                        memory.surrender_focus(id);
                    }
                });
                self.text_selection =
                    Some((*number, egui::text::CCursorRange::one(cursor_at(start))));
            }
            if (response.dragged_by(egui::PointerButton::Primary)
                || response.drag_stopped_by(egui::PointerButton::Primary))
                && let Some(pointer) = response.interact_pointer_pos()
                && let Some((line, range)) = &mut self.text_selection
                && line == number
            {
                range.primary = cursor_at(pointer);
            }
            let background = if let Some(fill) = fill {
                fill
            } else if self.selected == *number {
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
            if fill.is_some() && self.selected == *number {
                ui.painter().rect_stroke(
                    rect,
                    0.,
                    egui::Stroke::new(1.5, foreground),
                    egui::StrokeKind::Inside,
                );
            }
            if fill.is_some() && response.hovered() {
                let labels = self
                    .rules
                    .matching(text)
                    .map(|index| self.filters.rows[index].rule.label())
                    .collect::<Vec<_>>()
                    .join(", ");
                response.on_hover_text(labels);
            }
            ui.painter().text(
                pos2(body.left() - 12., rect.center().y),
                Align2::RIGHT_CENTER,
                number,
                FontId::monospace(12.),
                fill.map_or(ui.visuals().weak_text_color(), contrast),
            );
            let marker = Rect::from_min_size(rect.min + vec2(6., 0.), vec2(20., ROW));
            let pin = ui.interact(marker, ui.scope_id().with(("pin", number)), Sense::click());
            if pin.clicked() {
                self.selected = *number;
                self.text_selection = None;
                toggle = Some(*number);
            }
            let hovered = pin.hovered();
            pin.on_hover_text("Toggle bookmark");
            if self.bookmarks.contains(number) || hovered {
                ui.painter().circle_filled(
                    marker.center(),
                    5.,
                    fill.map_or(bookmark_color(ui), contrast),
                );
            }
            if let Some((line, range)) = &self.text_selection
                && line == number
                && !range.is_empty()
            {
                let [start, end] = range.sorted_cursors();
                let left = galley.pos_from_cursor(start).left() + origin.x;
                let right = galley.pos_from_cursor(end).left() + origin.x;
                let selection = Rect::from_min_max(
                    pos2(left, rect.top() + 1.),
                    pos2(right, rect.bottom() - 1.),
                );
                painter.rect_filled(
                    selection,
                    1.,
                    Color32::from_rgba_unmultiplied(70, 155, 245, 65),
                );
                painter.rect_stroke(
                    selection,
                    1.,
                    egui::Stroke::new(1.5, Color32::from_rgb(65, 145, 235)),
                    egui::StrokeKind::Inside,
                );
            }
            painter.galley(origin, galley, foreground);
        }
        if let Some(number) = toggle {
            self.toggle_bookmark(number);
        }
        Ok(())
    }
}

fn paint_markers(ui: &Ui, track: Rect, search: &Search, view: &Projection) {
    let height = track.height().floor().max(1.) as usize;
    let color = if ui.visuals().dark_mode {
        HIT
    } else {
        Color32::from_rgb(185, 134, 0)
    };
    let painter = ui.painter_at(track);
    for pixel in search.marker_pixels(view, height) {
        let y = track.top() + pixel as f32;
        painter.rect_filled(
            Rect::from_min_size(pos2(track.left() + 2., y), vec2(5., 2.)),
            0.,
            color,
        );
    }
    if let Some((line, _)) = search.current()
        && let Some(pixel) = view.marker_pixel(line, height)
    {
        let y = (track.top() + pixel as f32 - 2.)
            .clamp(track.top(), (track.bottom() - 5.).max(track.top()));
        painter.rect_filled(
            Rect::from_min_size(pos2(track.left(), y), vec2(track.width(), 5.)),
            1.,
            ACTIVE_HIT,
        );
    }
}

fn highlight_line(
    search: &Search,
    number: usize,
    text: &str,
    font: &FontId,
    ink: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob {
        break_on_newline: false,
        ..Default::default()
    };
    let plain = egui::TextFormat::simple(font.clone(), ink);
    let current = search.current();
    let mut start = 0;
    for (occurrence, range) in search.ranges(text).enumerate() {
        if start < range.start {
            job.append(&text[start..range.start], 0., plain.clone());
        }
        let mut format = egui::TextFormat::simple(font.clone(), Color32::BLACK);
        format.background = if current == Some((number, occurrence)) {
            ACTIVE_HIT
        } else {
            HIT
        };
        job.append(&text[range.clone()], 0., format);
        start = range.end;
    }
    if start < text.len() {
        job.append(&text[start..], 0., plain);
    }
    job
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
