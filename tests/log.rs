use log_lens::{Log, Progress};
use std::io::Write;
use tempfile::NamedTempFile;

fn lines(bytes: &[u8]) -> Vec<String> {
    let mut input = NamedTempFile::new().unwrap();
    input.write_all(bytes).unwrap();
    let log = Log::open(input.path()).unwrap();
    assert!(log.line(0).is_err());
    assert!(log.line(log.len() + 1).is_err());
    (1..=log.len()).map(|n| log.line(n).unwrap()).collect()
}

#[test]
fn clipboard_uses_file_line_semantics_and_supports_cancellation() {
    let text = "\u{feff}α\r\n\nlast";
    let log = Log::index_clipboard(text.into(), |_, _| Ok(())).unwrap();
    assert_eq!(log.len(), 3);
    assert_eq!(
        log.window([3, 1, 2].into_iter()).unwrap(),
        [(3, "last".into()), (1, "α".into()), (2, String::new())]
    );
    assert_eq!(log.digest(), blake3::hash(text.as_bytes()));
    assert!(Log::index_clipboard(String::new(), |_, _| Ok(())).is_err());
    let result = Log::index_clipboard("x".repeat(300_000), |_, _| {
        Err(std::io::ErrorKind::Interrupted.into())
    });
    assert!(matches!(result, Err(error) if error.kind() == std::io::ErrorKind::Interrupted));
}

#[test]
fn empty_file_has_no_rows() {
    assert!(lines(b"").is_empty());
}

#[test]
fn preserves_empty_and_unterminated_lines() {
    assert_eq!(lines(b"\xef\xbb\xbfa\r\n\nb"), ["a", "", "b"]);
    assert_eq!(lines(b"\n\n"), ["", ""]);
    assert_eq!(lines(b"\xef\xbb\xbf"), [""]);
}

#[test]
fn replaces_invalid_utf8_without_losing_valid_bytes() {
    assert_eq!(lines(b"ok\xff!\nend\r"), ["ok\u{fffd}!", "end\r"]);
}

#[test]
fn reads_across_buffer_boundaries() {
    let long = "x".repeat(131_071);
    assert_eq!(
        lines(format!("{long}\r\nlast\n").as_bytes()),
        [long, "last".to_owned()]
    );
}

#[test]
fn portable_snapshot_preserves_bytes_and_rejects_corruption() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.log");
    let path = dir.path().join("case.loglens");
    let bytes = b"\xef\xbb\xbfalpha\r\n\n\xfflast";
    std::fs::write(&source, bytes).unwrap();
    let log = Log::open(&source).unwrap();
    let progress = Progress::default();
    log.save_session(&path, &vec![1, 3], &progress).unwrap();
    let saved = std::fs::read(&path).unwrap();
    assert!(saved.ends_with(bytes));
    assert!(log.save_session(&source, &(), &progress).is_err());
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    std::fs::write(&source, b"changed").unwrap();
    assert!(log.save_session(&path, &(), &progress).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    let (restored, bookmarks): (Log, Vec<usize>) = Log::load_session(&path, &progress).unwrap();
    assert_eq!(bookmarks, [1, 3]);
    assert_eq!(restored.line(1).unwrap(), "alpha");
    assert_eq!(restored.line(3).unwrap(), "�last");
    restored.save_session(&path, &vec![2], &progress).unwrap();
    assert_eq!(restored.line(2).unwrap(), "");
    let mut damaged = std::fs::read(&path).unwrap();
    *damaged.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &damaged).unwrap();
    assert!(Log::load_session::<Vec<usize>>(&path, &progress).is_err());
    std::fs::write(&path, &saved[..saved.len() - 1]).unwrap();
    assert!(Log::load_session::<Vec<usize>>(&path, &progress).is_err());
}
