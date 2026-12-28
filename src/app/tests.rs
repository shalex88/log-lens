use super::*;
use std::io::Write;

#[test]
fn add_filter_copies_the_current_find_text_and_case_setting() {
    for (query, case, regex) in [
        ("CPU", true, false),
        ("[retry].", false, false),
        ("", false, false),
        ("", true, false),
        (r"CPU\s+\d+", true, true),
    ] {
        let mut app = Viewer {
            sidebar: true,
            query: query.to_owned(),
            case,
            regex,
            ..Viewer::default()
        };
        let ctx = egui::Context::default();
        let mut draw = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 640.))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.draw(ui));
            output.textures_delta.clear();
            output
        };
        let output = draw(vec![]);
        let add = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "+ Add" => {
                    Some(text.pos + text.galley.size() / 2.)
                }
                _ => None,
            })
            .unwrap();
        let button = |pressed| egui::Event::PointerButton {
            pos: add,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        draw(vec![egui::Event::PointerMoved(add), button(true)]);
        draw(vec![button(false)]);
        let (index, draft) = app.draft.as_mut().unwrap();
        assert_eq!(*index, None);
        assert_eq!(draft.pattern, query);
        assert_eq!(draft.case_sensitive, case);
        assert_eq!(draft.regex, regex);
        assert!(!draft.inverted);
        draft.pattern.push('!');
        draft.case_sensitive = !case;
        assert_eq!(app.query, query);
        assert_eq!(app.case, case);
        assert!(app.filters.rows.is_empty());
    }
}

#[test]
#[cfg(target_os = "linux")]
fn empty_viewer_creates_a_launcher_only_after_clicking_enable_pin_to_dock() {
    let dir = tempfile::tempdir().unwrap();
    let launcher = dir.path().join("applications/LogLens.desktop");
    let mut app = Viewer {
        dock_launcher: Some(launcher.clone()),
        sidebar: true,
        ..Viewer::default()
    };
    let ctx = egui::Context::default();
    let mut draw = |events| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(860., 460.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Enable Pin to Dock" => {
                Some(text.pos + text.galley.size() / 2.)
            }
            _ => None,
        })
    };
    let pos = draw(vec![]).unwrap();
    assert!(!launcher.exists());
    let button = |pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    draw(vec![egui::Event::PointerMoved(pos), button(true)]);
    draw(vec![button(false)]);
    assert!(launcher.is_file());
    assert!(draw(vec![]).is_none());
    assert!(app.message.contains("Pin to Dock"));
}

#[test]
fn toolbar_shows_version_below_loglens_at_minimum_width() {
    let ctx = egui::Context::default();
    let mut app = Viewer::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(860., 460.))),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.draw(ui));
    output.textures_delta.clear();
    let label = |value: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == value => {
                    Some(Rect::from_min_size(text.pos, text.galley.size()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing toolbar label {value}"))
    };
    let name = label("LogLens");
    let version = label(concat!("v", env!("CARGO_PKG_VERSION")));
    let icon = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.fill_texture_id() != egui::TextureId::default() => {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("Missing toolbar icon");
    assert!(icon.right() <= name.left());
    assert!(icon.top() < name.bottom());
    assert!(icon.bottom() > version.top());
    assert!(version.top() >= name.bottom());
    assert_eq!(version.left(), name.left());
    assert!(label("Open…").left() > name.right());
    assert!(label("System").right() <= 846.);
}

#[test]
fn find_controls_fit_the_minimum_window() {
    let ctx = egui::Context::default();
    ctx.style_mut_of(egui::Theme::Light, |style| {
        style.spacing.item_spacing = vec2(8., 6.);
        style.spacing.button_padding = vec2(9., 5.);
    });
    let mut app = Viewer {
        regex: true,
        search_error: Some("Invalid expression".into()),
        ..Viewer::default()
    };
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(860., 460.))),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.draw(ui));
    output.textures_delta.clear();
    let end = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text.starts_with("Bookmarks") => {
                Some(text.pos.x + text.galley.size().x)
            }
            _ => None,
        })
        .unwrap();
    assert!(end <= 846., "Bookmark menu ends at {end}");
}

#[test]
fn regex_find_shows_errors_and_recovers_in_literal_mode() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "CPU 3 CPU 4\n[CPU]").unwrap();
    let mut app = Viewer {
        regex: true,
        query: r"CPU \d".into(),
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(app.search.as_ref().unwrap().len(), 2);
    let output = render(&mut app);
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Regex"
    )));
    app.query = "[".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert!(app.search.is_none());
    assert!(app.search_error.is_some());
    app.regex = false;
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert!(app.search_error.is_none());
    assert_eq!(app.search.as_ref().unwrap().current(), Some((2, 0)));
}

#[test]
fn sets_toggle_independently_and_restore_individual_choices() {
    let mut app = Viewer::default();
    let mut disabled = Filter::new("disabled");
    disabled.enabled = false;
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error"), disabled]);
    app.settings
        .sets
        .insert("Disk".into(), vec![Filter::new("io")]);
    app.apply_rules(vec![Filter::new("local")]);
    app.toggle_set("Web");
    app.toggle_set("Disk");
    assert_eq!(
        app.rules
            .matching("local error io disabled")
            .collect::<Vec<_>>(),
        [0, 1, 3]
    );
    app.move_rule(1, 4);
    assert!(app.filters.rows[3].sets.contains("Web"));
    app.toggle_set("Web");
    assert_eq!(
        app.rules
            .matching("local error io disabled")
            .collect::<Vec<_>>(),
        [0, 2]
    );
    app.toggle_set("Web");
    assert_eq!(app.filters.rows.len(), 4);
    assert_eq!(
        app.rules
            .matching("local error io disabled")
            .collect::<Vec<_>>(),
        [0, 2, 3]
    );
}

#[test]
fn canceled_set_scan_restores_the_last_completed_selection() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error")]);
    app.toggle_set("Web");
    app.cancel_filter();
    assert!(app.filters.rows.is_empty());
    assert!(!app.filters.enabled_sets.contains("Web"));
    app.toggle_set("Web");
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches.lines, [1]);
    assert!(app.filters.enabled_sets.contains("Web"));
}

#[test]
fn saves_only_checked_filters_and_updates_only_the_chosen_set() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut app = Viewer {
        settings_path: Some(path.clone()),
        ..Viewer::default()
    };
    let mut unchecked = Filter::new("unchecked");
    unchecked.enabled = false;
    app.apply_rules(vec![Filter::new("CPU"), unchecked]);
    app.save_set("Web");
    assert_eq!(app.settings.sets["Web"], [Filter::new("CPU")]);
    assert!(app.filters.rows[0].sets.contains("Web"));
    assert!(app.filters.rows[1].sets.is_empty());
    let mut filters = app.filters.clone();
    filters.rows.push(Filter::new("extra").into());
    app.apply_rules(filters);
    app.save_set("All");
    app.toggle_set("Web");
    assert_eq!(app.rules.matching("CPU").next(), Some(0));
    app.toggle_set("Web");
    let mut filters = app.filters.clone();
    filters.rows[0].rule.pattern = "Disk".into();
    app.apply_rules(filters);
    assert_eq!(
        Settings::load(&path).unwrap().sets["Web"],
        [Filter::new("CPU")]
    );
    app.save_set("Web");
    let saved = Settings::load(&path).unwrap();
    assert_eq!(
        saved.sets["Web"],
        [Filter::new("Disk"), Filter::new("extra")]
    );
    assert!(app.filters.rows[2].sets.contains("Web"));
    assert_eq!(
        saved.sets["All"],
        [Filter::new("CPU"), Filter::new("extra")]
    );
    app.settings_path = Some(dir.path().to_owned());
    app.save_set("All");
    assert_eq!(app.settings.sets["All"], saved.sets["All"]);
    assert!(app.message.contains("Could not save"));
}

#[test]
fn rename_preserves_shared_filters_and_rolls_back_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut app = Viewer {
        settings_path: Some(path.clone()),
        ..Viewer::default()
    };
    app.apply_rules(vec![Filter::new("error")]);
    app.save_set("Web");
    app.save_set("Other");
    app.filters.rows[0].rule.pattern = "edited".into();
    assert!(!app.rename_set("Web", "  "));
    assert!(!app.rename_set("Web", " Other "));
    app.settings_path = Some(dir.path().to_owned());
    assert!(!app.rename_set("Web", "API"));
    assert!(app.filters.rows[0].sets.contains("Web"));
    assert!(app.settings.sets.contains_key("Web"));
    app.settings_path = Some(path.clone());
    assert!(app.rename_set("Web", " API "));
    let saved = Settings::load(&path).unwrap();
    assert!(!saved.sets.contains_key("Web"));
    assert_eq!(saved.sets["API"], [Filter::new("error")]);
    assert_eq!(app.filters.rows[0].rule.pattern, "edited");
    assert_eq!(
        app.filters.rows[0].sets,
        BTreeSet::from(["API".into(), "Other".into()])
    );
    assert_eq!(app.filters.enabled_sets, app.filters.rows[0].sets);
}

#[test]
fn export_names_use_the_set_name_and_keep_paths_out_of_the_filename() {
    assert_eq!(filters::export_name(Some("Web")), "Web-set.json");
    assert_eq!(filters::export_name(Some("A/B: C")), "A_B_ C-set.json");
    assert_eq!(filters::export_name(None), "log-lens-filters.json");
}

#[test]
fn set_icons_allow_updating_all_checked_filters_and_renaming() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Viewer {
        sidebar: true,
        settings_path: Some(dir.path().join("settings.json")),
        ..Viewer::default()
    };
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error")]);
    let ctx = egui::Context::default();
    let draw = |app: &mut Viewer, events| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 640.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output
    };
    let click = |app: &mut Viewer, pos| {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        draw(app, vec![egui::Event::PointerMoved(pos), button(true)]);
        draw(app, vec![button(false)]);
    };
    let output = draw(&mut app, vec![]);
    let name = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Web" => {
                Some(text.pos + text.galley.size() / 2.)
            }
            _ => None,
        })
        .unwrap();
    click(&mut app, pos2(23., name.y));
    assert!(app.filters.enabled_sets.contains("Web"));
    let update = pos2(169., name.y);
    let reset = pos2(199., name.y);
    let delete = pos2(229., name.y);
    let icon_color = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::LineSegment { points, stroke }
                    if points.iter().all(|p| p.distance(update) < 10.) =>
                {
                    Some(stroke.color)
                }
                _ => None,
            })
            .unwrap()
    };
    let clean = draw(&mut app, vec![]);
    let disabled_color = icon_color(&clean);
    click(&mut app, update);
    assert!(!app.settings_path.as_ref().unwrap().exists());
    let mut filters = app.filters.clone();
    filters.rows[0].rule.pattern = "retry".into();
    app.apply_rules(filters);
    let output = draw(&mut app, vec![]);
    let labels: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(labels.iter().filter(|&&text| text == "Web").count(), 2);
    assert!(!labels.contains(&"Update") && !labels.contains(&"Delete"));
    assert_ne!(icon_color(&output), disabled_color);
    assert_eq!(app.settings.sets["Web"], [Filter::new("error")]);
    click(&mut app, reset);
    assert_eq!(app.filters.rows[0].rule.pattern, "error");
    assert!(!app.settings_path.as_ref().unwrap().exists());
    let mut filters = app.filters.clone();
    filters.rows[0].rule.pattern = "retry".into();
    app.apply_rules(filters);
    draw(&mut app, vec![]);
    click(&mut app, update);
    assert_eq!(app.settings.sets["Web"], [Filter::new("retry")]);
    let saved = draw(&mut app, vec![egui::Event::PointerMoved(pos2(500., 200.))]);
    assert_eq!(icon_color(&saved), disabled_color);
    let mut filters = app.filters.clone();
    filters.rows.push(Filter::new("standalone").into());
    app.apply_rules(filters);
    draw(&mut app, vec![]);
    click(&mut app, update);
    assert_eq!(
        app.settings.sets["Web"],
        [Filter::new("retry"), Filter::new("standalone")]
    );
    click(&mut app, pos2(139., name.y));
    draw(&mut app, vec![]);
    assert!(app.renaming.is_some());
    draw(&mut app, vec![egui::Event::Text("API".into())]);
    draw(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(app.renaming.is_none());
    assert!(app.settings.sets.contains_key("API"));
    draw(&mut app, vec![]);
    click(&mut app, delete);
    assert!(app.settings.sets.is_empty());
    assert!(app.filters.rows[0].sets.is_empty());
}

#[test]
fn resetting_a_set_restores_saved_members_without_overwriting_shared_edits() {
    let mut app = Viewer::default();
    app.settings.sets.insert(
        "Web".into(),
        vec![Filter::new("error"), Filter::new("retry")],
    );
    app.settings
        .sets
        .insert("Other".into(), vec![Filter::new("error")]);
    app.toggle_set("Web");
    let mut filters = app.filters.clone();
    filters.rows[0].sets.insert("Other".into());
    filters.enabled_sets.insert("Other".into());
    filters.rows[0].rule.pattern = "edited".into();
    filters.rows[1].rule.enabled = false;
    filters.rows.push(Filter::new("local").into());
    app.apply_rules(filters);
    app.move_rule(1, 0);
    app.reset_set("Web");
    let members = app
        .filters
        .rows
        .iter()
        .filter(|row| row.sets.contains("Web"))
        .map(|row| &row.rule)
        .collect::<Vec<_>>();
    assert_eq!(members, app.settings.sets["Web"].iter().collect::<Vec<_>>());
    assert!(
        app.filters
            .rows
            .iter()
            .any(|row| row.sets.contains("Other") && row.rule.pattern == "edited")
    );
    assert_eq!(app.rules.matching("local").count(), 1);
    assert_eq!(app.rules.matching("retry").count(), 1);
}

#[test]
fn set_names_align_to_the_right_of_filter_details() {
    let mut app = Viewer::default();
    let mut regex = Filter::new("retry");
    regex.regex = true;
    regex.case_sensitive = true;
    let long_name = "Long set name ".repeat(10);
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error")]);
    app.settings.sets.insert(long_name.clone(), vec![regex]);
    app.toggle_set("Web");
    app.toggle_set(&long_name);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.set_width(207.);
        app.filter_panel(ui);
    });
    output.textures_delta.clear();
    let label = |name: &str| {
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == name => Some(text),
                _ => None,
            })
            .min_by(|a, b| a.pos.y.total_cmp(&b.pos.y))
            .unwrap()
    };
    for name in ["Web", &long_name] {
        let text = label(name);
        let right = text.pos.x + text.galley.rect.right();
        assert!(
            (right - 207.).abs() < 1.,
            "right edge: {right}, position: {:?}",
            text.pos
        );
    }
    assert!(label(&long_name).galley.elided);
}

#[test]
fn saved_sets_stay_at_the_bottom_as_filters_grow() {
    let mut app = Viewer::default();
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error")]);
    let ctx = egui::Context::default();
    let draw = |app: &mut Viewer, events| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(240., 400.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.filter_panel(ui));
        output.textures_delta.clear();
        output
    };
    let bounds = |output: &egui::FullOutput, name: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == name => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap()
    };
    draw(&mut app, vec![]);
    let before = draw(&mut app, vec![]);
    assert!(bounds(&before, "Web").bottom() > 380.);
    app.apply_rules(
        (0..25)
            .map(|i| Filter::new(i.to_string()))
            .collect::<Vec<_>>(),
    );
    let after = draw(&mut app, vec![]);
    assert_eq!(bounds(&before, "Saved sets"), bounds(&after, "Saved sets"));
    assert_eq!(bounds(&before, "Web"), bounds(&after, "Web"));
    for i in 0..20 {
        app.settings
            .sets
            .insert(format!("Set {i}"), vec![Filter::new("error")]);
    }
    let crowded = draw(&mut app, vec![]);
    let scroll = |app: &mut Viewer, y| {
        draw(
            app,
            vec![
                egui::Event::PointerMoved(pos2(100., y)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    source: egui::MouseWheelSource::Unknown,
                    phase: egui::TouchPhase::Move,
                    delta: vec2(0., -6.),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        draw(app, vec![])
    };
    let filter_scroll = scroll(&mut app, 100.);
    assert!(bounds(&filter_scroll, "2").top() < bounds(&crowded, "2").top());
    assert_eq!(bounds(&filter_scroll, "Set 0"), bounds(&crowded, "Set 0"));
    let set_scroll = scroll(&mut app, 320.);
    assert!(bounds(&set_scroll, "Set 0").top() < bounds(&filter_scroll, "Set 0").top());
    assert_eq!(bounds(&set_scroll, "2"), bounds(&filter_scroll, "2"));
}

#[test]
fn saved_set_names_leave_room_for_the_log() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error").unwrap();
    let mut app = Viewer {
        sidebar: true,
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    app.settings
        .sets
        .insert("A long name ".repeat(20), vec![Filter::new("error")]);
    let ctx = egui::Context::default();
    ctx.style_mut_of(egui::Theme::Light, |style| {
        style.spacing.item_spacing = vec2(8., 6.);
        style.spacing.button_padding = vec2(9., 5.);
    });
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 640.))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.job.text == "error" && text.pos.x < 450.
        )));
    }
}

#[test]
fn filter_and_search_markers_coexist_and_follow_rule_changes() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error retry").unwrap();
    for _ in 0..100 {
        writeln!(file, "idle").unwrap();
    }
    writeln!(file, "retry").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    let mut error = Filter::new("error");
    error.color = [220, 53, 64];
    let mut retry = Filter::new("retry");
    retry.color = [15, 180, 115];
    app.apply_rules(vec![error.clone(), retry.clone()]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    app.query = "retry".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    let markers = |app: &mut Viewer| {
        render(app)
            .shapes
            .into_iter()
            .filter_map(|shape| match shape.shape {
                egui::Shape::Rect(rect) if rect.rect.left() > 940. && rect.rect.height() <= 5. => {
                    Some((rect.fill, rect.rect.left(), rect.rect.top()))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for theme in [log_lens::Theme::Light, log_lens::Theme::Dark] {
        app.settings.theme = theme;
        let marks = markers(&mut app);
        let first = marks
            .iter()
            .find(|mark| mark.0 == accent(error.color))
            .unwrap();
        let last = marks
            .iter()
            .find(|mark| mark.0 == accent(retry.color))
            .unwrap();
        let current = marks.iter().find(|mark| mark.0 == ACTIVE_HIT).unwrap();
        assert!(last.2 - first.2 > 400.);
        assert!(first.1 < current.1);
        assert!(!app.rows.iter().any(|(line, _)| *line == 102));
    }
    app.move_rule(1, 0);
    let marks = markers(&mut app);
    assert_eq!(
        marks
            .iter()
            .filter(|mark| mark.0 == accent(retry.color))
            .count(),
        2
    );
    assert!(!marks.iter().any(|mark| mark.0 == accent(error.color)));
    app.query.clear();
    app.start_search(false);
    let marks = markers(&mut app);
    assert_eq!(
        marks
            .iter()
            .filter(|mark| mark.0 == accent(retry.color))
            .count(),
        2
    );
    assert!(!marks.iter().any(|mark| mark.0 == ACTIVE_HIT));
    retry.enabled = false;
    app.apply_rules(vec![retry.clone(), error.clone()]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert!(
        !markers(&mut app)
            .iter()
            .any(|mark| mark.0 == accent(retry.color))
    );
    error.enabled = false;
    app.apply_rules(vec![retry, error]);
    assert!(markers(&mut app).is_empty());
}

#[test]
fn bookmark_dots_follow_the_view_and_coexist_with_other_markers() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error").unwrap();
    for _ in 0..100 {
        writeln!(file, "idle").unwrap();
    }
    writeln!(file, "error").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    for line in [1, 2, 50, 102] {
        app.toggle_bookmark(line);
    }
    let rule = Filter::new("error");
    app.apply_rules(vec![rule.clone()]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    app.query = "error".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    let dots = |app: &mut Viewer| {
        let output = render(app);
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Circle(dot) if dot.center.x > 950. => Some(dot.center),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for theme in [log_lens::Theme::Light, log_lens::Theme::Dark] {
        app.settings.theme = theme;
        let marks = dots(&mut app);
        assert_eq!(marks.len(), 4);
        assert!(marks[3].y - marks[0].y > 400.);
        assert!(!app.rows.iter().any(|(line, _)| *line == 102));
        let output = render(&mut app);
        for color in [accent(rule.color), ACTIVE_HIT] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Rect(rect) if rect.fill == color && rect.rect.left() > 940.
                    && rect.rect.right() < marks[0].x && (rect.rect.top() - marks[0].y).abs() < 6.
            )));
        }
    }
    app.query.clear();
    app.view = View::Matches;
    app.rebuild_view();
    assert_eq!(dots(&mut app).len(), 2);
    app.view = View::Context {
        before: 1,
        after: 1,
    };
    app.rebuild_view();
    let context = dots(&mut app);
    assert_eq!(context.len(), 3);
    assert!((context[1].y - context[0].y) > 100.);
    app.toggle_bookmark(2);
    assert_eq!(dots(&mut app).len(), 2);
    app.view = View::All;
    app.rebuild_view();
    assert_eq!(dots(&mut app).len(), 3);
    let mut hide = Filter::new("idle");
    hide.hide = true;
    app.apply_rules(vec![hide]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(dots(&mut app).len(), 2);
    app.toggle_bookmark(1);
    app.toggle_bookmark(102);
    assert!(dots(&mut app).is_empty());
    assert!(app.bookmarks.contains(&50));
}

#[test]
fn scrollbar_marks_hits_outside_the_rendered_page() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error").unwrap();
    for _ in 0..100 {
        writeln!(file, "other").unwrap();
    }
    writeln!(file, "error").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.query = "error".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    for theme in [log_lens::Theme::Dark, log_lens::Theme::Light] {
        app.settings.theme = theme;
        let output = render(&mut app);
        assert!(!app.rows.iter().any(|(n, _)| *n == 102));
        let markers = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect)
                    if rect.rect.left() > 950.
                        && rect.rect.width() == 5.
                        && rect.rect.height() == 2. =>
                {
                    Some(rect.rect.top())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(markers.len(), 2);
        assert!(markers[1] - markers[0] > 400.);
    }
}

#[test]
fn highlights_all_occurrences_and_clears_them_with_the_query() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "éé Éé\nother éé").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.query = "éé".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    let highlights = |app: &mut Viewer| {
        let output = render(app);
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(&text.galley.job.sections),
                _ => None,
            })
            .flatten()
            .filter_map(|section| {
                let color = section.format.background;
                (color == HIT || color == ACTIVE_HIT).then_some(color)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(highlights(&mut app), [ACTIVE_HIT, HIT, HIT]);
    app.case = true;
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(highlights(&mut app), [ACTIVE_HIT, HIT]);
    app.query.clear();
    app.start_search(false);
    assert!(highlights(&mut app).is_empty());
}

#[test]
fn importing_conflicting_names_waits_for_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("portable.json");
    let mut source = Settings::default();
    source
        .sets
        .insert("Web".into(), vec![Filter::new("status")]);
    source.sets.insert("New".into(), vec![Filter::new("retry")]);
    source.export_sets(&path, None).unwrap();
    let mut app = Viewer {
        settings_path: Some(dir.path().join("settings.json")),
        ..Viewer::default()
    };
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("old")]);
    app.apply_rules(vec![Filter::new("active")]);
    app.toggle_set("Web");
    app.import_file(&path);
    assert!(app.pending_import.is_some());
    app.pending_import = None;
    assert_eq!(app.settings.sets["Web"][0].pattern, "old");
    assert!(!app.settings.sets.contains_key("New"));
    app.import_file(&path);
    app.confirm_import();
    assert_eq!(app.settings.sets, source.sets);
    assert_eq!(app.filters.rows[0].rule.pattern, "active");
    assert_eq!(app.filters.rows[1].rule.pattern, "old");
    assert!(app.filters.rows[1].sets.is_empty());
    assert!(!app.filters.enabled_sets.contains("Web"));
}

#[test]
#[cfg(target_os = "linux")]
fn system_theme_follows_gnome_and_respects_manual_choices() {
    let mut app = Viewer::default();
    let ctx = egui::Context::default();
    app.apply_theme(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Light);

    let dark = Some(linux_theme::parse("color-scheme: 'prefer-dark'"));
    app.set_theme(&ctx, dark);
    assert_eq!(ctx.theme(), egui::Theme::Dark);

    app.settings.theme = log_lens::Theme::Light;
    app.set_theme(&ctx, dark);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    app.settings.theme = log_lens::Theme::System;
    app.set_theme(&ctx, dark);
    assert_eq!(ctx.theme(), egui::Theme::Dark);

    let light = Some(linux_theme::parse("color-scheme: 'prefer-light'"));
    app.set_theme(&ctx, light);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    app.settings.theme = log_lens::Theme::Dark;
    app.set_theme(&ctx, light);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
}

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
fn drag_text_then_find_uses_the_exact_selection() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    let prefix = "x".repeat(150);
    let word = "[CPU.é]";
    writeln!(file, "{prefix}{word} first\n{word} second\nother").unwrap();
    let mut app = Viewer {
        query: "old".into(),
        regex: true,
        case: true,
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    app.horizontal = 500.;
    let ctx = egui::Context::default();
    let draw = |app: &mut Viewer, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 640.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output
    };
    let output = draw(&mut app, vec![]);
    let row = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text.starts_with(&prefix) => Some(text),
            _ => None,
        })
        .unwrap();
    let point = |index| {
        let cursor = egui::text::CCursor::new(index);
        row.pos + row.galley.pos_from_cursor(cursor).center().to_vec2()
    };
    assert!(app.horizontal > 0.);
    let start = point(prefix.len() + word.chars().count());
    let end = point(prefix.len());
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    draw(
        &mut app,
        vec![egui::Event::PointerMoved(start), button(start, true)],
    );
    draw(&mut app, vec![egui::Event::PointerMoved(end)]);
    draw(&mut app, vec![button(end, false)]);
    let copy = draw(&mut app, vec![egui::Event::Copy]);
    assert_eq!(
        copy.platform_output.commands,
        [egui::OutputCommand::CopyText(word.into())]
    );
    assert_eq!(app.query, "old");
    let find = egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    };
    draw(&mut app, vec![find.clone()]);
    assert_eq!(app.query, word);
    assert!(!app.regex);
    assert!(app.case);
    assert!(ctx.memory(|m| m.has_focus(egui::Id::unique("find"))));
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(app.search.as_ref().unwrap().len(), 2);
    let selected = app.selected;
    draw(&mut app, vec![escape()]);
    assert!(app.query.is_empty());
    assert!(app.search.is_none());
    assert!(app.text_selection.is_none());
    assert!(!ctx.memory(|m| m.has_focus(egui::Id::unique("find"))));
    assert_eq!(app.selected, selected);
    assert!(app.case);
    app.query = "keep".into();
    draw(&mut app, vec![find]);
    assert_eq!(app.query, "keep");
    let empty = draw(&mut app, vec![egui::Event::Copy]);
    assert!(empty.platform_output.commands.is_empty());
}

fn escape() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn escape_clears_selected_text_and_cancels_pending_find() {
    let mut app = Viewer::default();
    app.finish_load(Log::index_clipboard("error".into(), |_, _| Ok(())));
    app.query = "error".into();
    app.start_search(false);
    app.text_selection = Some((1, egui::text::CCursorRange::select_all_str("error")));
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        events: vec![escape()],
        ..Default::default()
    };
    ctx.run_ui(input, |ui| app.draw(ui)).textures_delta.clear();
    assert!(app.text_selection.is_none());
    assert!(app.query.is_empty());
    assert!(app.search_job.progress().is_none());
    assert!(app.search.is_none());
}

#[test]
fn clipboard_paste_opens_a_log_and_round_trips_a_session() {
    let mut app = Viewer::default();
    let ctx = egui::Context::default();
    let paste = |app: &mut Viewer, text: &str| {
        let input = egui::RawInput {
            events: vec![egui::Event::Paste(text.into())],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| app.draw(ui)).textures_delta.clear();
    };
    paste(&mut app, "first\nsecond\n");
    if let Some(result) = app.load.wait() {
        app.finish_open(result);
    }
    assert_eq!(app.log.as_ref().unwrap().len(), 2);
    app.toggle_bookmark(2);
    paste(&mut app, "");
    if let Some(result) = app.load.wait() {
        app.finish_open(result);
    }
    assert!(app.bookmarks.contains(&2));
    ctx.memory_mut(|m| m.request_focus(egui::Id::unique("find")));
    paste(&mut app, "second");
    assert_eq!(app.query, "second");
    assert!(app.load.progress().is_none());
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(app.selected, 2);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("case.loglens");
    app.save_session(path.clone());
    app.saving.wait().unwrap().unwrap();
    app.open(path);
    let result = app.load.wait().unwrap();
    app.finish_open(result);
    assert_eq!(app.source_name.as_deref(), Some("Clipboard"));
    assert_eq!(app.log.as_ref().unwrap().line(2).unwrap(), "second");
    assert!(app.bookmarks.contains(&2));
}

#[test]
fn focused_editor_takes_priority_over_log_selection() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "log text").unwrap();
    let mut app = Viewer {
        query: "editor text".into(),
        ..Viewer::default()
    };
    app.finish_load(Log::open(file.path()));
    let ctx = egui::Context::default();
    let draw = |app: &mut Viewer, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output.platform_output.commands
    };
    draw(&mut app, vec![]);
    app.text_selection = Some((1, egui::text::CCursorRange::select_all_str("log text")));
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("find")));
    draw(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    let copy = draw(&mut app, vec![egui::Event::Copy]);
    assert_eq!(copy, [egui::OutputCommand::CopyText("editor text".into())]);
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
fn hiding_filters_remove_lines_from_search_and_block_jumps() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "debug retry\nretry\nfinished").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.toggle_bookmark(1);
    let mut hide = Filter::new("debug");
    hide.hide = true;
    app.apply_rules(vec![hide.clone()]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.projection.lines().collect::<Vec<_>>(), [2, 3]);
    app.query = "retry".into();
    app.start_search(false);
    let result = app.search_job.wait().unwrap();
    app.finish_search(result);
    assert_eq!(app.search.as_ref().unwrap().len(), 1);
    app.jump(1);
    assert_eq!(app.selected, 2);
    assert!(app.message.contains("hidden"));
    assert!(app.bookmarks.contains(&1));
    frame(&mut app);
    assert_eq!(app.rows[0].0, 2);
    hide.enabled = false;
    app.apply_rules(vec![hide]);
    app.jump(1);
    assert_eq!(app.selected, 1);
}

#[test]
fn hide_and_invert_options_are_available_in_the_filter_editor() {
    let mut app = Viewer {
        sidebar: true,
        draft: Some((None, Filter::new("debug"))),
        ..Viewer::default()
    };
    let output = render(&mut app);
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Invert match"
    )));
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Hide matching lines"
    )));
    let (_, mut rule) = app.draft.take().unwrap();
    rule.inverted = true;
    app.apply_rules(vec![rule]);
    let output = render(&mut app);
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
        egui::Shape::Text(text) if text.galley.job.text == "NOT debug"
    )));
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
    assert_eq!(app.filters.rows.len(), 1);
    app.toggle_bookmark(3);
    app.toggle_bookmark(1);
    assert_eq!(app.bookmarks.iter().copied().collect::<Vec<_>>(), [1, 3]);
    assert!(!settings_path.exists());
    app.finish_load(Log::open(file.path()));
    assert!(app.bookmarks.is_empty());
    app.toggle_bookmark(3);
    std::fs::write(file.path(), b"new\nlog\nfile").unwrap();
    app.finish_load(Log::open(file.path()));
    assert!(app.bookmarks.is_empty());
}

#[test]
fn portable_session_restores_each_view_and_keeps_sets_local() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.log");
    let path = dir.path().join("case.loglens");
    std::fs::write(&source, b"one\ntwo\nerror\nfour\nfive\nsix\n").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(&source));
    app.settings
        .sets
        .insert("Web".into(), vec![Filter::new("error")]);
    app.settings
        .sets
        .insert("Other".into(), vec![Filter::new("unused")]);
    app.toggle_set("Web");
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    app.toggle_bookmark(1);
    app.toggle_bookmark(3);
    app.selected = 3;
    for mode in [
        View::All,
        View::Matches,
        View::Context {
            before: 1,
            after: 2,
        },
    ] {
        app.view = mode;
        app.rebuild_view();
        app.save_session(path.clone());
        app.saving.wait().unwrap().unwrap();
        let mut restored = Viewer::default();
        restored
            .settings
            .sets
            .insert("Web".into(), vec![Filter::new("local")]);
        restored.open(path.clone());
        let result = restored.load.wait().unwrap();
        restored.finish_open(result);
        assert_eq!(restored.view, mode);
        assert_eq!(restored.selected, 3);
        assert_eq!(restored.bookmarks, app.bookmarks);
        assert_eq!(
            restored.projection.lines().collect::<Vec<_>>(),
            app.projection.lines().collect::<Vec<_>>()
        );
        assert_eq!(restored.settings.sets["Web"], [Filter::new("local")]);
        assert_eq!(restored.set_settings().sets["Web"], [Filter::new("error")]);
        assert!(!restored.set_settings().sets.contains_key("Other"));
        assert!(restored.filters.rows[0].sets.contains("Web"));
        assert!(restored.rename_set("Web", "Session"));
        assert_eq!(restored.settings.sets["Web"], [Filter::new("local")]);
        assert!(restored.filters.enabled_sets.contains("Session"));
        assert!(restored.filters.rows[0].sets.contains("Session"));
        assert!(restored.set_settings().sets.contains_key("Session"));
        assert_eq!(restored.log.as_ref().unwrap().line(3).unwrap(), "error");
    }
    std::fs::write(&source, b"changed").unwrap();
    let mut restored = Viewer::default();
    restored.open(path);
    let result = restored.load.wait().unwrap();
    restored.finish_open(result);
    assert_eq!(restored.log.as_ref().unwrap().line(3).unwrap(), "error");
    let bad = dir.path().join("bad.loglens");
    std::fs::write(&bad, b"incomplete").unwrap();
    restored.open(bad);
    let result = restored.load.wait().unwrap();
    restored.finish_open(result);
    assert_eq!(restored.selected, 3);
    assert_eq!(restored.bookmarks, app.bookmarks);
    assert!(restored.message.contains("session"));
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
    assert_eq!(app.matches.lines, [1]);
    let mut broken = Filter::new("[");
    broken.regex = true;
    app.apply_rules(vec![broken]);
    assert_eq!(app.filters.rows[0].rule.pattern, "error");
    app.apply_rules(vec![Filter::new("fail")]);
    app.cancel_filter();
    assert_eq!(app.matches.lines, [1]);
    assert_eq!(app.filters.rows[0].rule.pattern, "error");
    app.apply_rules(vec![Filter::new("error")]);
    app.apply_rules(vec![Filter::new("fail")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches.lines, [3]);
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
    app.finish_open(result);
    assert_eq!(app.projection.len(), 464);
    app.apply_rules(vec![Filter::new("error"), Filter::new("fail")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.matches.lines.len(), 16);
    let log = app.log.as_ref().unwrap();
    let mut overlap = 0;
    for &line in &app.matches.lines {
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
    let mut cpu = Filter::new("CPU");
    cpu.case_sensitive = true;
    cpu.hide = true;
    app.apply_rules(vec![cpu]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    assert_eq!(app.view, View::All);
    assert_eq!(app.projection.len(), 453);
    assert_eq!(app.projection.row(232), None);
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("sample.loglens");
    app.toggle_bookmark(232);
    app.save_session(session.clone());
    app.saving.wait().unwrap().unwrap();
    app.open(session);
    let result = app.load.wait().unwrap();
    app.finish_open(result);
    assert_eq!(app.projection.len(), 453);
    assert!(app.bookmarks.contains(&232));
    assert!(app.matches.is_hidden(232));
    assert_eq!(std::fs::read(path).unwrap(), original);
    println!(
        "464 lines, 16 matches, 4 overlaps, 36 context rows, 4 hits, session restored, source unchanged"
    );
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
    assert!(app.filters.rows.is_empty());
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("large.loglens");
    app.toggle_bookmark(LINES);
    app.save_session(session.clone());
    app.saving.wait().unwrap().unwrap();
    drop(app);
    let mut app = Viewer::default();
    app.open(session);
    let result = app.load.wait().unwrap();
    app.finish_open(result);
    assert_eq!(app.projection.len(), LINES);
    assert!(app.bookmarks.contains(&LINES));
    assert_eq!(app.selected, LINES);
    frame(&mut app);
    assert_eq!(app.rows.last().unwrap().0, LINES);
    println!("Final row visible, canceled scan preserved the view, 1 GiB session restored");
}

#[test]
fn filter_actions_fit_beside_a_long_pattern_and_target_the_correct_rule() {
    let mut app = Viewer::default();
    let mut long = Filter::new("message ".repeat(40));
    long.hide = true;
    app.apply_rules(vec![Filter::new("CPU"), long.clone()]);
    let ctx = egui::Context::default();
    let draw = |app: &mut Viewer, events: Vec<egui::Event>| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                ui.set_width(207.);
                ui.spacing_mut().item_spacing = vec2(8., 6.);
                app.filter_panel(ui);
            },
        );
        output.textures_delta.clear();
        output
    };
    let output = draw(&mut app, vec![]);
    let second_row = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Hide" => {
                Some(text.pos.y + text.galley.size().y / 2.)
            }
            _ => None,
        })
        .unwrap();
    let click = |app: &mut Viewer, x| {
        let pos = pos2(x, second_row);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        draw(app, vec![egui::Event::PointerMoved(pos), button(true)]);
        draw(app, vec![button(false)]);
    };
    click(&mut app, 167.);
    assert_eq!(app.draft, Some((Some(1), long)));
    click(&mut app, 196.);
    assert!(app.draft.is_none());
    assert_eq!(app.filters.rows[0].rule, Filter::new("CPU"));
}

#[test]
fn dragging_the_handle_reorders_only_on_a_valid_drop() {
    let mut app = Viewer {
        sidebar: true,
        ..Viewer::default()
    };
    app.apply_rules(
        ["one", "two", "three"]
            .into_iter()
            .map(Filter::new)
            .collect::<Vec<_>>(),
    );
    let ctx = egui::Context::default();
    let mut draw = |events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1000., 640.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output
    };
    let output = draw(vec![]);
    let handles: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Circle(dot) if dot.radius == 1.6 => Some(dot.center),
            _ => None,
        })
        .collect();
    assert_eq!(handles.len(), 18);
    let start = handles[0];
    let end = handles[12] + vec2(0., 48.);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    draw(vec![egui::Event::PointerMoved(start), button(start, true)]);
    let outside = pos2(650., 300.);
    draw(vec![egui::Event::PointerMoved(outside)]);
    draw(vec![button(outside, false)]);
    draw(vec![egui::Event::PointerMoved(start), button(start, true)]);
    draw(vec![egui::Event::PointerMoved(end)]);
    draw(vec![button(end, false)]);
    assert_eq!(
        app.filters
            .rows
            .iter()
            .map(|f| f.rule.pattern.as_str())
            .collect::<Vec<_>>(),
        ["two", "three", "one"]
    );
}

#[test]
fn drag_moves_a_rule_without_rescanning_or_swapping_neighbors() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "alpha beta gamma").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    app.apply_rules(
        ["alpha", "beta", "gamma"]
            .into_iter()
            .map(Filter::new)
            .collect::<Vec<_>>(),
    );
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    app.move_rule(0, 3);
    assert_eq!(
        app.filters
            .rows
            .iter()
            .map(|f| f.rule.pattern.as_str())
            .collect::<Vec<_>>(),
        ["beta", "gamma", "alpha"]
    );
    assert_eq!(app.matches.lines, [1]);
    assert_eq!(app.rules.matching("alpha gamma").next(), Some(1));
    assert!(app.filter.progress().is_none());
    app.move_rule(2, 0);
    app.move_rule(0, 1);
    assert_eq!(app.filters.rows[0].rule.pattern, "alpha");
}

#[test]
fn matching_background_spans_the_row_in_both_themes() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "error fail").unwrap();
    let mut app = Viewer::default();
    app.finish_load(Log::open(file.path()));
    let mut rule = Filter::new("error");
    rule.color = [12, 24, 36];
    app.apply_rules(vec![rule, Filter::new("fail")]);
    let result = app.filter.wait().unwrap();
    app.finish_filter(result);
    for theme in [log_lens::Theme::Light, log_lens::Theme::Dark] {
        app.settings.theme = theme;
        let output = render(&mut app);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape, egui::Shape::Rect(rect)
            if rect.fill == accent([12, 24, 36]) && rect.rect.width() > 900. && rect.rect.height() == ROW
        )));
    }
}

fn frame(app: &mut Viewer) {
    render(app);
}

fn render(app: &mut Viewer) -> egui::FullOutput {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000., 640.),
        )),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.draw(ui));
    output.textures_delta.clear();
    output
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
    app.finish_open(loaded);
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
