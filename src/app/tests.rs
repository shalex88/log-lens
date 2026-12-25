use super::*;
use std::io::Write;

#[test]
fn theme_change_preserves_search_and_selection() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "alpha\nerror\nerror").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.query = "error".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    app.settings.theme = log_lens::Theme::Dark;
    let ctx = egui::Context::default();
    app.apply_theme(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    app.settings.theme = log_lens::Theme::Light;
    app.apply_theme(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert_eq!(app.selected, 2);
    assert_eq!(app.search.as_ref().unwrap().current(), Some((2, 0)));
}

#[test]
fn find_shortcut_moves_focus_from_a_rule_editor() {
    let mut app = Viewer {
        sidebar: true,
        draft: Some((None, Filter::new("test"))),
        ..Viewer::default()
    };
    let ctx = egui::Context::default();
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    });
    ctx.run_ui(input, |ui| app.draw(ui)).textures_delta.clear();
    assert!(ctx.memory(|m| m.has_focus(egui::Id::unique("find"))));
}

#[test]
fn hidden_jump_opens_all_without_removing_the_filters() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "first\nsecond\nthird").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let mut app = Viewer {
        settings_path: Some(settings_path.clone()),
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    app.apply_rules(vec![Filter::new("first")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    app.view = View::Matches;
    app.rebuild_view();
    app.jump(0);
    assert_eq!(app.selected, 1);
    assert_eq!(app.view, View::Matches);
    app.jump(3);
    assert_eq!(app.selected, 3);
    assert_eq!(app.view, View::All);
    assert_eq!(app.filters.len(), 1);
    app.toggle_bookmark(3);
    app.toggle_bookmark(1);
    assert_eq!(app.bookmarks.iter().copied().collect::<Vec<_>>(), [1, 3]);
    let mut app = Viewer {
        settings: Settings::load(&settings_path).unwrap(),
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    assert!(app.bookmarks.contains(&3));
    std::fs::write(file.path(), b"new\nlog\nfile").unwrap();
    app.finish_load(Log::open(file.path()));
    assert!(app.bookmarks.is_empty());
}

#[test]
fn invalid_edit_and_cancellation_keep_the_previous_rules() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "Error\nother\nFAIL").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.apply_rules(vec![Filter::new("error")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches, [1]);
    let mut broken = Filter::new("[");
    broken.regex = true;
    app.apply_rules(vec![broken]);
    assert_eq!(app.filters[0].pattern, "error");
    app.apply_rules(vec![Filter::new("fail")]);
    app.cancel_filter();
    assert_eq!(app.matches, [1]);
    assert_eq!(app.filters[0].pattern, "error");
    app.apply_rules(vec![Filter::new("error")]);
    app.apply_rules(vec![Filter::new("fail")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches, [3]);
    app.apply_rules(vec![]);
    assert_eq!(app.view, View::All);
    assert_eq!(app.projection.len(), 3);
}

#[test]
#[ignore = "requires the local test.log sample"]
fn sample_log() {
    let mut app = Viewer::default();
    let path = std::path::Path::new("test.log");
    let original = std::fs::read(path).unwrap();
    app.open(path.to_owned());
    let result = app.load.wait().unwrap();
    app.finish_load(result);
    assert_eq!(app.projection.len(), 464);
    app.apply_rules(vec![Filter::new("error"), Filter::new("fail")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches.len(), 16);
    let log = app.log.as_ref().unwrap();
    let mut overlap = 0;
    for &line in &app.matches {
        let text = log.line(line).unwrap();
        if app.rules.matching(&text).count() == 2 {
            assert_eq!(app.rules.matching(&text).next(), Some(0));
            overlap += 1;
        }
    }
    assert_eq!(overlap, 4);
    app.view = View::Context {
        before: 2,
        after: 2,
    };
    app.rebuild_view();
    assert_eq!(app.projection.len(), 36);
    app.query = "error".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(app.search.as_ref().unwrap().len(), 4);
    frame(&mut app);
    assert!(app.rows.iter().any(|(number, _)| *number == app.selected));
    assert_eq!(std::fs::read(path).unwrap(), original);
    println!("464 lines, 16 matches, 4 overlaps, 36 context rows, 4 hits, source unchanged");
}

#[test]
#[ignore = "generates a temporary 1 GiB file"]
fn large_log() {
    const LINES: usize = 10_000_000;
    const SIZE: usize = 1 << 30;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    let mut writer = std::io::BufWriter::with_capacity(1024 * 1024, &mut file);
    let mut row = [b'x'; 108];
    row[106] = b'\n';
    row[107] = b'\n';
    for index in 0..LINES {
        let size = SIZE / LINES + usize::from(index < SIZE % LINES);
        row[size - 2] = b'x';
        row[size - 1] = b'\n';
        writer.write_all(&row[..size]).unwrap();
    }
    writer.flush().unwrap();
    drop(writer);
    assert_eq!(file.as_file().metadata().unwrap().len(), SIZE as u64);
    let mut app = Viewer::default();
    let start = std::time::Instant::now();
    app.open(file.path().to_owned());
    let mut frames = 0;
    while app.load.progress().is_some() {
        frame(&mut app);
        frames += 1;
        std::thread::sleep(Duration::from_millis(10));
    }
    println!(
        "Indexed 1 GiB in {:?} with {frames} UI frames",
        start.elapsed()
    );
    assert_eq!(app.projection.len(), LINES);
    app.jump(LINES);
    frame(&mut app);
    assert_eq!(app.rows.last().unwrap().0, LINES);
    app.apply_rules(vec![Filter::new("missing")]);
    while app.filter.progress() == Some(0) {
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(app.filter.progress().is_some());
    app.cancel_filter();
    frame(&mut app);
    assert_eq!(app.rows.last().unwrap().0, LINES);
    assert!(app.filters.is_empty());
    println!("Final row visible, canceled scan preserved the view");
}

fn frame(app: &mut Viewer) {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000., 640.),
        )),
        ..Default::default()
    };
    ctx.run_ui(input, |ui| app.draw(ui)).textures_delta.clear();
}

#[test]
fn opens_unicode_path_and_keeps_the_gutter_fixed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ログ sample.log");
    let mut file = std::fs::File::create(&path).unwrap();
    writeln!(file, "{}", "a".repeat(320)).unwrap();
    let mut app = Viewer::default();
    app.open(path);
    let loaded = app.load.wait().unwrap();
    app.finish_load(loaded);
    frame(&mut app);
    assert_eq!(app.rows.len(), 1);
    assert!(app.horizontal_limit > 0.);
    assert_eq!(app.first, 0);
}

#[test]
fn large_jump_uses_integer_rows() {
    assert_eq!(first_for(9_999_999, 10_000_000, 25), 9_999_975);
    assert_eq!(first_for(2, 3, 25), 0);
}
