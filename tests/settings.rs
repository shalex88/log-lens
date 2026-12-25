use log_lens::{Filter, Settings, Theme};
use tempfile::tempdir;

#[test]
fn legacy_bookmarks_are_ignored_and_omitted_from_settings_writes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, r#"{"version":1,"theme":"Dark","sets":{},"bookmarks":{"old.log":{"digest":"abc","lines":[1,2]}}}"#).unwrap();
    let settings = Settings::load(&path).unwrap();
    assert_eq!(settings.theme, Theme::Dark);
    settings.save(&path).unwrap();
    assert!(!std::fs::read_to_string(path).unwrap().contains("bookmarks"));
}

#[test]
fn legacy_sets_default_to_highlighting() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("old.json");
    std::fs::write(&path, r#"{"version":1,"sets":{"Web":[{"pattern":"error","regex":false,"case_sensitive":false,"enabled":true,"color":[0,0,0]}]}}"#).unwrap();
    let old = log_lens::FilterSets::read(&path).unwrap();
    let mut settings = Settings::default();
    settings
        .import_sets(old, &dir.path().join("settings.json"))
        .unwrap();
    assert!(!settings.sets["Web"][0].hide);
    assert!(!settings.sets["Web"][0].inverted);
}

#[test]
fn portable_sets_round_trip_without_private_settings() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("sets.json");
    let mut settings = Settings::default();
    let mut regex = Filter::new("status=[45]..");
    regex.regex = true;
    regex.hide = true;
    regex.inverted = true;
    regex.enabled = false;
    regex.case_sensitive = true;
    regex.color = [12, 34, 56];
    settings
        .sets
        .insert("Web".into(), vec![regex, Filter::new("retry")]);
    settings
        .sets
        .insert("App".into(), vec![Filter::new("error")]);
    settings.export_sets(&file, Some("Web")).unwrap();
    let single = log_lens::FilterSets::read(&file).unwrap();
    assert_eq!(single.names().collect::<Vec<_>>(), ["Web"]);
    let json = std::fs::read_to_string(&file).unwrap();
    assert!(!json.contains("theme") && !json.contains("bookmarks"));
    settings.export_sets(&file, None).unwrap();
    let all = log_lens::FilterSets::read(&file).unwrap();
    let mut target = Settings::default();
    target.sets.insert("Web".into(), vec![Filter::new("local")]);
    target
        .sets
        .insert("Other".into(), vec![Filter::new("keep")]);
    assert_eq!(all.conflicts(&target), ["Web"]);
    let path = dir.path().join("settings.json");
    target.import_sets(all, &path).unwrap();
    let restored = Settings::load(&path).unwrap();
    assert_eq!(restored.sets["Web"], settings.sets["Web"]);
    assert_eq!(restored.sets["App"], settings.sets["App"]);
    assert_eq!(restored.sets["Other"], [Filter::new("keep")]);
}

#[test]
fn invalid_import_and_failed_write_leave_existing_sets_intact() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("sets.json");
    let mut settings = Settings::default();
    settings
        .sets
        .insert("Local".into(), vec![Filter::new("keep")]);
    let mut broken = Filter::new("[");
    broken.regex = true;
    let json =
        serde_json::json!({"version":1,"sets":{"Good":[Filter::new("ok")],"Broken":[broken]}});
    std::fs::write(&file, json.to_string()).unwrap();
    assert!(log_lens::FilterSets::read(&file).is_err());
    std::fs::write(&file, r#"{"version":2,"sets":{}}"#).unwrap();
    assert!(log_lens::FilterSets::read(&file).is_err());
    settings.export_sets(&file, None).unwrap();
    let sets = log_lens::FilterSets::read(&file).unwrap();
    let mut target = Settings::default();
    assert!(target.import_sets(sets, dir.path()).is_err());
    assert!(target.sets.is_empty());
}

#[test]
fn saves_named_sets_and_validates_before_replacing() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut settings = Settings::default();
    let mut rule = Filter::new("fail");
    rule.case_sensitive = true;
    rule.enabled = false;
    rule.color = [12, 34, 56];
    settings.sets.insert("Errors".into(), vec![rule.clone()]);
    settings.theme = Theme::Dark;
    settings.save(&path).unwrap();
    let loaded = Settings::load(&path).unwrap();
    assert_eq!(loaded.sets["Errors"], [rule]);
    assert_eq!(loaded.theme, Theme::Dark);
    let mut invalid = Filter::new("[");
    invalid.regex = true;
    settings.sets.insert("Broken".into(), vec![invalid]);
    assert!(settings.save(&path).is_err());
    assert_eq!(Settings::load(&path).unwrap().sets, loaded.sets);
    std::fs::write(&path, b"not JSON").unwrap();
    assert!(Settings::load(&path).is_err());
}
