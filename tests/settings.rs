use log_lens::{Filter, Settings, Theme};
use tempfile::tempdir;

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
