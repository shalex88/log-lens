use log_lens::{Log, Progress, Projection, Search, View};
use std::io::Write;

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
