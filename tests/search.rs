use log_lens::{Filter, Log, Progress, Projection, Search, View};
use std::io::Write;

#[test]
fn regex_search_counts_only_visible_nonempty_hits() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "status=503 STATUS=500\nstatus=501\nstatus=502").unwrap();
    let log = Log::open(file.path()).unwrap();
    let view = Projection::new(3, &[1, 3], View::Matches);
    let mut pattern = Filter::new(r"status=5\d{2}");
    pattern.regex = true;
    let mut search = Search::find_pattern(&log, &view, &pattern, &Progress::default()).unwrap();
    assert_eq!(search.len(), 3);
    assert_eq!(search.marker_pixels(&view, 20), [0, 19]);
    assert!(!search.step(false));
    assert_eq!(search.range("status=503 STATUS=500"), Some(11..21));
    assert!(!search.step(false));
    assert_eq!(search.current(), Some((3, 0)));
    assert!(search.step(false));
    pattern.case_sensitive = true;
    let search = Search::find_pattern(&log, &view, &pattern, &Progress::default()).unwrap();
    assert_eq!(search.len(), 2);
    pattern.pattern = "^|503".into();
    let search = Search::find_pattern(&log, &view, &pattern, &Progress::default()).unwrap();
    assert_eq!(search.len(), 1);
    assert_eq!(search.range("status=503 STATUS=500"), Some(7..10));
    pattern.pattern = "[".into();
    assert!(Search::find_pattern(&log, &view, &pattern, &Progress::default()).is_err());
    pattern.regex = false;
    assert!(
        Search::find_pattern(&log, &view, &pattern, &Progress::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn marker_positions_follow_filtered_order_and_coalesce_dense_hits() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    for i in 0..1000 {
        writeln!(file, "error {i}").unwrap();
    }
    let log = Log::open(file.path()).unwrap();
    let view = Projection::new(1000, &[99, 100, 900], View::Matches);
    let search = Search::find(&log, &view, "error", false, &Progress::default()).unwrap();
    assert_eq!(search.marker_pixels(&view, 101), [0, 50, 100]);
    let view = Projection::new(1000, &[], View::All);
    let dense = Search::find(&log, &view, "error", false, &Progress::default()).unwrap();
    assert_eq!(dense.marker_pixels(&view, 5), [0, 1, 2, 3, 4]);
    assert!(dense.marker_pixels(&view, 0).is_empty());
}

#[test]
fn searches_visible_occurrences_and_wraps_in_both_directions() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    write!(file, "retry RETRY\nretry\nretry").unwrap();
    let log = Log::open(file.path()).unwrap();
    let view = Projection::new(3, &[1, 3], View::Matches);
    let mut hits = Search::find(&log, &view, "retry", false, &Progress::default()).unwrap();
    assert_eq!(hits.len(), 3);
    assert_eq!(hits.current(), Some((1, 0)));
    assert!(!hits.step(false));
    assert_eq!(hits.current(), Some((1, 1)));
    assert_eq!(hits.range("retry RETRY"), Some(6..11));
    assert!(!hits.step(false));
    assert_eq!(hits.current(), Some((3, 0)));
    assert!(hits.step(false));
    assert!(hits.step(true));
    assert_eq!(hits.current(), Some((3, 0)));
    let mut next = Search::find(&log, &view, "retry", true, &Progress::default()).unwrap();
    assert_eq!(next.len(), 2);
    next.resume(2, 0);
    assert_eq!(next.current(), Some((3, 0)));
}
