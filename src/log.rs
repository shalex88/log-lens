use same_file::Handle;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

const BUFFER_SIZE: usize = 128 * 1024;

/// Byte offsets include the original line terminators.
pub struct Log {
    source: Source,
    offsets: Vec<u64>,
    digest: blake3::Hash,
}

enum Source {
    File {
        path: PathBuf,
        backing: Mutex<Backing>,
    },
    Clipboard(String),
}

enum LineReader<'a> {
    File(BufReader<File>, u64),
    Clipboard(&'a [u8]),
}

struct Backing {
    data_start: u64,
    modified: SystemTime,
    identity: Option<Handle>,
}

impl Log {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::index(path.as_ref(), |_, _| Ok(()))
    }

    pub fn index(
        path: &Path,
        progress: impl FnMut(u64, u64) -> io::Result<()>,
    ) -> io::Result<Self> {
        let path = path.canonicalize()?;
        let file = File::open(&path)?;
        Self::index_file(path, file, progress)
    }

    pub(crate) fn index_file(
        path: PathBuf,
        mut file: File,
        progress: impl FnMut(u64, u64) -> io::Result<()>,
    ) -> io::Result<Self> {
        let data_start = file.stream_position()?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Choose a regular file",
            ));
        }
        let modified = metadata.modified()?;
        let identity = Handle::from_file(file.try_clone()?)?;
        let source = Source::File {
            path,
            backing: Mutex::new(Backing {
                data_start,
                modified,
                identity: Some(identity),
            }),
        };
        let (offsets, digest) = Self::index_bytes(
            BufReader::with_capacity(BUFFER_SIZE, file),
            metadata.len().saturating_sub(data_start),
            progress,
        )?;
        let log = Self {
            source,
            offsets,
            digest,
        };
        log.check_current()?;
        Ok(log)
    }

    pub fn index_clipboard(
        text: String,
        progress: impl FnMut(u64, u64) -> io::Result<()>,
    ) -> io::Result<Self> {
        if text.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Clipboard is empty",
            ));
        }
        let total = text.len() as u64;
        let (offsets, digest) = Self::index_bytes(text.as_bytes(), total, progress)?;
        Ok(Self {
            source: Source::Clipboard(text),
            offsets,
            digest,
        })
    }

    fn index_bytes(
        mut reader: impl BufRead,
        total: u64,
        mut progress: impl FnMut(u64, u64) -> io::Result<()>,
    ) -> io::Result<(Vec<u64>, blake3::Hash)> {
        let mut offsets = vec![0];
        let mut hash = blake3::Hasher::new();
        let mut position = 0;
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            let chunk = &chunk[..chunk.len().min(BUFFER_SIZE)];
            hash.update(chunk);
            for (index, byte) in chunk.iter().enumerate() {
                if *byte == b'\n' {
                    offsets.push(position + index as u64 + 1);
                }
            }
            let size = chunk.len();
            reader.consume(size);
            position += size as u64;
            progress(position, total)?;
        }
        if offsets.last() != Some(&position) {
            offsets.push(position);
        }
        Ok((offsets, hash.finalize()))
    }

    /// The source file, or an empty path for a clipboard snapshot.
    pub fn path(&self) -> &Path {
        self.file_path().unwrap_or_else(|| Path::new(""))
    }

    pub fn file_path(&self) -> Option<&Path> {
        match &self.source {
            Source::File { path, .. } => Some(path),
            Source::Clipboard(_) => None,
        }
    }

    pub fn digest(&self) -> blake3::Hash {
        self.digest
    }

    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn check_current(&self) -> io::Result<()> {
        match &self.source {
            Source::File { .. } => self.checked_file().map(drop),
            Source::Clipboard(_) => Ok(()),
        }
    }

    fn backing(&self) -> io::Result<MutexGuard<'_, Backing>> {
        let Source::File { backing, .. } = &self.source else {
            return Err(io::Error::other("Clipboard has no backing file"));
        };
        backing
            .lock()
            .map_err(|_| io::Error::other("Log file unavailable"))
    }

    fn checked_file(&self) -> io::Result<(File, u64)> {
        let backing = self.backing()?;
        let file = File::open(self.path())?;
        let current = Handle::from_file(file.try_clone()?)?;
        let metadata = file.metadata()?;
        if backing.identity.as_ref() != Some(&current)
            || metadata.len() != backing.data_start + self.offsets[self.len()]
            || metadata.modified()? != backing.modified
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The file changed. Reopen it to refresh the view.",
            ));
        }
        Ok((file, backing.data_start))
    }

    pub fn scan(
        &self,
        numbers: impl Iterator<Item = usize>,
        total: usize,
        progress: &crate::Progress,
        mut visit: impl FnMut(usize, &str),
    ) -> io::Result<()> {
        let mut reader = match &self.source {
            Source::File { .. } => {
                let (file, start) = self.reader()?;
                LineReader::File(file, start)
            }
            Source::Clipboard(text) => LineReader::Clipboard(text.as_bytes()),
        };
        let mut bytes = Vec::new();
        let mut previous = 0;
        for (index, number) in numbers.enumerate() {
            if index % 1024 == 0 {
                progress.report(index as u64, total as u64)?;
            }
            if number == 0 || number > self.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Line outside the file",
                ));
            }
            let start = self.offsets[number - 1];
            let end = self.offsets[number];
            let line = match &mut reader {
                LineReader::File(reader, data_start) => {
                    if number != previous + 1 {
                        reader.seek(SeekFrom::Start(*data_start + start))?;
                    }
                    bytes.resize((end - start) as usize, 0);
                    reader.read_exact(&mut bytes)?;
                    bytes.as_slice()
                }
                LineReader::Clipboard(text) => &text[start as usize..end as usize],
            };
            let text = Self::decode_line(number, line);
            visit(number, &text);
            previous = number;
        }
        self.check_current()
    }

    pub fn window(&self, numbers: impl Iterator<Item = usize>) -> io::Result<Vec<(usize, String)>> {
        let mut rows = Vec::new();
        self.scan(numbers, 0, &crate::Progress::default(), |number, text| {
            rows.push((number, text.to_owned()));
        })?;
        Ok(rows)
    }

    pub fn line(&self, number: usize) -> io::Result<String> {
        let mut rows = self.window(std::iter::once(number))?;
        Ok(rows.remove(0).1)
    }

    fn reader(&self) -> io::Result<(BufReader<File>, u64)> {
        let (mut file, data_start) = self.checked_file()?;
        if data_start != 0 {
            file.seek(SeekFrom::Start(data_start))?;
        }
        Ok((BufReader::with_capacity(BUFFER_SIZE, file), data_start))
    }

    pub(crate) fn copy_bytes(
        &self,
        output: &mut File,
        progress: &crate::Progress,
    ) -> io::Result<()> {
        if let Source::Clipboard(text) = &self.source {
            let mut copied = 0;
            for chunk in text.as_bytes().chunks(BUFFER_SIZE) {
                output.write_all(chunk)?;
                copied += chunk.len() as u64;
                progress.report(copied, text.len() as u64)?;
            }
            return Ok(());
        }
        let (mut reader, _) = self.reader()?;
        let mut hash = blake3::Hasher::new();
        let mut copied = 0;
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            output.write_all(chunk)?;
            hash.update(chunk);
            let len = chunk.len();
            reader.consume(len);
            copied += len as u64;
            progress.report(copied, self.offsets[self.len()])?;
        }
        self.check_current()?;
        if hash.finalize() != self.digest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The log changed while saving",
            ));
        }
        Ok(())
    }

    pub(crate) fn replace_session(
        &self,
        output: tempfile::NamedTempFile,
        data_start: u64,
    ) -> io::Result<()> {
        let mut backing = self.backing()?;
        let replacement = Backing {
            data_start,
            modified: output.as_file().metadata()?.modified()?,
            identity: Some(Handle::from_file(output.as_file().try_clone()?)?),
        };
        // Windows requires the old handle to be closed before replacing the file.
        backing.identity = None;
        if let Err(error) = output.persist(self.path()) {
            backing.identity = Handle::from_path(self.path()).ok();
            return Err(error.error);
        }
        *backing = replacement;
        Ok(())
    }

    pub(crate) fn embedded(&self) -> io::Result<bool> {
        Ok(self.backing()?.data_start != 0)
    }

    fn decode_line(number: usize, mut line: &[u8]) -> std::borrow::Cow<'_, str> {
        if number == 1 {
            line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(line);
        }
        if let Some(body) = line.strip_suffix(b"\n") {
            line = body.strip_suffix(b"\r").unwrap_or(body);
        }
        String::from_utf8_lossy(line)
    }
}
