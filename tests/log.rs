use log_lens::Log;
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
