use log_lens::{Filter, Log, Progress, Projection, Rules, View};
use std::io::Write;

#[test]
fn inverted_rules_highlight_absences_and_hide_nonmatching_lines() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "CPU 1\ncpu 2\nDisk 3\n\nCPU 4").unwrap();
    let log = Log::open(file.path()).unwrap();
    let mut highlight = Filter::new("CPU");
    highlight.inverted = true;
    let rules = Rules::compile(&[highlight.clone()]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert_eq!(hits.lines, [3, 4]);
    assert_eq!(
        hits.markers(&hits.projection(5, View::All), 5),
        [(2, 0), (3, 0)]
    );

    let mut keep = Filter::new(r"^[A-Z]+ \d$");
    keep.regex = true;
    keep.case_sensitive = true;
    keep.inverted = true;
    keep.hide = true;
    let rules = Rules::compile(&[highlight, keep]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert!(hits.lines.is_empty());
    assert_eq!(
        hits.projection(5, View::All).lines().collect::<Vec<_>>(),
        [1, 5]
    );
}

#[test]
fn hiding_wins_over_highlighting_in_every_view() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "start\nerror\ndebug\nERROR DEBUG\nend").unwrap();
    let log = Log::open(file.path()).unwrap();
    let mut hide = Filter::new("debug");
    hide.hide = true;
    let highlight = Filter::new("error");
    let rules = Rules::compile(&[highlight.clone(), hide.clone()]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert_eq!(hits.lines, [2]);
    assert_eq!(rules.scan(&log, &Progress::default()).unwrap(), [2]);
    let all = hits.projection(log.len(), View::All);
    assert_eq!(all.lines().collect::<Vec<_>>(), [1, 2, 5]);
    assert_eq!(all.row(4), None);
    assert_eq!(all.row(5), Some(2));
    assert_eq!(hits.markers(&all, 9), [(4, 0)]);
    let context = hits.projection(
        log.len(),
        View::Context {
            before: 1,
            after: 2,
        },
    );
    assert_eq!(context.lines().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        hits.projection(log.len(), View::Matches)
            .lines()
            .collect::<Vec<_>>(),
        [2]
    );
    hide.enabled = false;
    let rules = Rules::compile(&[hide, highlight]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert_eq!(hits.lines, [2, 4]);
    assert_eq!(hits.projection(log.len(), View::All).len(), 5);
}

#[test]
fn regex_exclusions_preserve_case_and_can_hide_the_entire_file() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "CPU 1\ncpu 2\nCPU 3").unwrap();
    let log = Log::open(file.path()).unwrap();
    let mut hide = Filter::new("^CPU [0-9]");
    hide.hide = true;
    hide.regex = true;
    hide.case_sensitive = true;
    let rules = Rules::compile(&[hide.clone()]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert_eq!(
        hits.projection(3, View::All).lines().collect::<Vec<_>>(),
        [2]
    );
    hide.case_sensitive = false;
    let rules = Rules::compile(&[hide]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert!(hits.projection(3, View::All).is_empty());
}

#[test]
fn filter_markers_follow_priority_and_projection() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "idle\nred blue\nidle\nidle\nidle\nblue\nidle").unwrap();
    let log = Log::open(file.path()).unwrap();
    let mut disabled = Filter::new("idle");
    disabled.enabled = false;
    let rules = Rules::compile(&[disabled, Filter::new("red"), Filter::new("blue")]).unwrap();
    let mut hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    assert_eq!(hits.lines, [2, 6]);
    let all = Projection::new(7, &hits.lines, View::All);
    assert_eq!(hits.markers(&all, 7), [(1, 1), (5, 2)]);
    let context = Projection::new(
        7,
        &hits.lines,
        View::Context {
            before: 1,
            after: 1,
        },
    );
    assert_eq!(hits.markers(&context, 6), [(1, 1), (4, 2)]);
    let matches = Projection::new(7, &hits.lines, View::Matches);
    assert_eq!(hits.markers(&matches, 11), [(0, 1), (10, 2)]);
    hits.move_rule(2, 1);
    assert_eq!(hits.markers(&matches, 11), [(0, 1), (10, 1)]);
    assert_eq!(hits.markers(&all, 1), [(0, 1)]);
}

#[test]
fn dense_filter_markers_are_bounded_by_track_height() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&b"error\n".repeat(1000)).unwrap();
    let log = Log::open(file.path()).unwrap();
    let rules = Rules::compile(&[Filter::new("error")]).unwrap();
    let hits = rules.scan_with_markers(&log, &Progress::default()).unwrap();
    let view = Projection::new(1000, &hits.lines, View::All);
    assert_eq!(hits.markers(&view, 3), [(0, 0), (1, 0), (2, 0)]);
    assert!(hits.markers(&view, 0).is_empty());
}

#[test]
fn ordered_rules_combine_and_respect_case() {
    let mut error = Filter::new("error");
    let mut status = Filter::new("status=5[0-9]{2}");
    status.regex = true;
    let rules = Rules::compile(&[error.clone(), status.clone()]).unwrap();
    assert_eq!(
        rules.matching("ERROR status=503").collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(rules.matching("status=503").collect::<Vec<_>>(), [1]);
    error.case_sensitive = true;
    status.enabled = false;
    let rules = Rules::compile(&[error, status]).unwrap();
    assert_eq!(rules.matching("ERROR status=503").count(), 0);
}

#[test]
fn literal_metacharacters_and_invalid_edits() {
    let mut literal = Filter::new("[");
    let valid = Rules::compile(&[literal.clone()]).unwrap();
    assert_eq!(valid.matching("[").next(), Some(0));
    literal.regex = true;
    assert!(Rules::compile(&[literal]).is_err());
    assert!(Rules::compile(&[Filter::new("")]).is_err());
    assert_eq!(valid.matching("[").next(), Some(0));
}

#[test]
fn context_merges_and_clips_ranges() {
    let view = Projection::new(
        10,
        &[1, 3, 10],
        View::Context {
            before: 2,
            after: 2,
        },
    );
    assert_eq!(view.len(), 8);
    assert_eq!(
        (0..view.len())
            .map(|i| view.source(i).unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 8, 9, 10]
    );
    assert_eq!(view.row(8), Some(5));
    assert_eq!(view.row(6), None);
    assert_eq!(view.source(8), None);
}

#[test]
fn views_preserve_source_numbers() {
    let all = Projection::new(10, &[], View::All);
    assert_eq!(all.source(9), Some(10));
    let matches = Projection::new(10, &[2, 9], View::Matches);
    assert_eq!(matches.source(1), Some(9));
    assert_eq!(matches.row(9), Some(1));
    assert!(Projection::new(10, &[], View::Matches).is_empty());
}
