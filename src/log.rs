use same_file::Handle;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const BUFFER_SIZE: usize = 128 * 1024;

/// Byte offsets refer to the original file, including its line terminators.
pub struct Log {
    path: PathBuf,
    offsets: Vec<u64>,
    modified: SystemTime,
    identity: Handle,
    digest: blake3::Hash,
}

impl Log {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::index(path.as_ref(), |_, _| Ok(()))
    }

    pub fn index(
        path: &Path,
        mut progress: impl FnMut(u64, u64) -> io::Result<()>,
    ) -> io::Result<Self> {
        let path = path.canonicalize()?;
        let file = File::open(&path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Choose a regular file",
            ));
        }
        let modified = metadata.modified()?;
        let identity = Handle::from_file(file.try_clone()?)?;
        let mut reader = BufReader::with_capacity(BUFFER_SIZE, file);
        let mut offsets = vec![0];
        let mut hash = blake3::Hasher::new();
        let mut position = 0;
        loop {
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() {
                break;
            }
            hash.update(chunk);
            for (index, byte) in chunk.iter().enumerate() {
                if *byte == b'\n' {
                    offsets.push(position + index as u64 + 1);
                }
            }
            let size = chunk.len();
            reader.consume(size);
            position += size as u64;
            progress(position, metadata.len())?;
        }
        if offsets.last() != Some(&position) {
            offsets.push(position);
        }
        let log = Self {
            path,
            offsets,
            modified,
            identity,
            digest: hash.finalize(),
        };
        log.check_current()?;
        Ok(log)
    }

    pub fn path(&self) -> &Path {
        &self.path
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
        self.checked_file().map(drop)
    }

    fn checked_file(&self) -> io::Result<File> {
        let file = File::open(&self.path)?;
        let current = Handle::from_file(file.try_clone()?)?;
        let metadata = file.metadata()?;
        if current != self.identity
            || metadata.len() != self.offsets[self.len()]
            || metadata.modified()? != self.modified
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The file changed. Reopen it to refresh the view.",
            ));
        }
        Ok(file)
    }

    pub fn scan(
        &self,
        numbers: impl Iterator<Item = usize>,
        total: usize,
        progress: &crate::Progress,
        mut visit: impl FnMut(usize, &str),
    ) -> io::Result<()> {
        let mut reader = self.reader()?;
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
            if number != previous + 1 {
                reader.seek(SeekFrom::Start(self.offsets[number - 1]))?;
            }
            let text = self.read_line(&mut reader, number, &mut bytes)?;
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

    pub(crate) fn reader(&self) -> io::Result<BufReader<File>> {
        Ok(BufReader::with_capacity(BUFFER_SIZE, self.checked_file()?))
    }

    pub(crate) fn read_line<'a>(
        &self,
        reader: &mut BufReader<File>,
        number: usize,
        bytes: &'a mut Vec<u8>,
    ) -> io::Result<std::borrow::Cow<'a, str>> {
        let start = self.offsets[number - 1];
        let size = (self.offsets[number] - start) as usize;
        bytes.resize(size, 0);
        reader.read_exact(bytes)?;
        let mut line = bytes.as_slice();
        if number == 1 {
            line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(line);
        }
        if let Some(body) = line.strip_suffix(b"\n") {
            line = body.strip_suffix(b"\r").unwrap_or(body);
        }
        Ok(String::from_utf8_lossy(line))
    }
}
