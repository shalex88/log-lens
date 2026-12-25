use log_lens::{Job, Log};
use std::io::{self, Write};
use std::sync::mpsc;
use tempfile::NamedTempFile;

#[test]
fn superseded_job_cannot_replace_the_new_result() {
    let (release, wait) = mpsc::channel();
    let mut job = Job::default();
    job.start(move |_| {
        wait.recv().unwrap();
        Ok(1)
    });
    job.start(|_| Ok(2));
    release.send(()).unwrap();
    assert_eq!(job.wait().unwrap().unwrap(), 2);
}

#[test]
fn cancel_discards_a_pending_result() {
    let mut job = Job::default();
    job.start(|_| Ok(42));
    job.cancel();
    assert!(job.wait().is_none());
}

#[test]
fn indexing_reports_progress_and_can_be_interrupted() {
    let mut input = NamedTempFile::new().unwrap();
    input.write_all(&vec![b'x'; 300_000]).unwrap();
    let result = Log::index(input.path(), |bytes, total| {
        assert!(bytes > 0 && bytes < total);
        Err(io::ErrorKind::Interrupted.into())
    });
    assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::Interrupted));
}

#[test]
fn replacement_with_the_same_size_and_time_invalidates_offsets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("log");
    std::fs::write(&path, b"one\ntwo").unwrap();
    let log = Log::open(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    std::fs::rename(&path, dir.path().join("old")).unwrap();
    std::fs::write(&path, b"one-two").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    assert_eq!(log.line(1).unwrap_err().kind(), io::ErrorKind::InvalidData);
}

#[test]
fn truncation_invalidates_offsets() {
    let mut input = NamedTempFile::new().unwrap();
    input.write_all(b"first\nsecond\n").unwrap();
    let log = Log::open(input.path()).unwrap();
    input.as_file().set_len(1).unwrap();
    assert_eq!(log.line(1).unwrap_err().kind(), io::ErrorKind::InvalidData);
}

#[test]
fn failed_replacement_preserves_the_committed_log() {
    let input = NamedTempFile::new().unwrap();
    let mut committed = Log::open(input.path()).unwrap();
    let mut job = Job::default();
    let missing = input.path().with_extension("missing");
    job.start(move |progress| Log::index(&missing, |n, total| progress.report(n, total)));
    let result = job.wait().unwrap();
    assert!(result.is_err());
    if let Ok(next) = result {
        committed = next;
    }
    assert_eq!(committed.path(), input.path().canonicalize().unwrap());
}
