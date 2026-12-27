use crate::{Log, Progress};
use serde::{Serialize, de::DeserializeOwned};
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::path::Path;

const MAGIC: &[u8; 8] = b"LOGLENS\x01";
const MAX_METADATA: usize = 32 * 1024 * 1024;

fn checksum(metadata: &[u8], log: &Log) -> blake3::Hash {
    let mut hash = blake3::Hasher::new();
    hash.update(metadata);
    hash.update(log.digest().as_bytes());
    hash.finalize()
}

impl Log {
    /// Write a complete snapshot without changing the source log.
    pub fn save_session(
        &self,
        path: &Path,
        state: &impl Serialize,
        progress: &Progress,
    ) -> io::Result<()> {
        let replacing = self
            .file_path()
            .is_some_and(|source| same_file::is_same_file(source, path).unwrap_or(false));
        if replacing && (!self.embedded()? || path.canonicalize()? != self.path()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Choose another session file",
            ));
        }
        let metadata = serde_json::to_vec(state)?;
        if metadata.len() > MAX_METADATA {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Session metadata is too large",
            ));
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut output = tempfile::NamedTempFile::new_in(parent)?;
        output.write_all(MAGIC)?;
        output.write_all(&(metadata.len() as u32).to_le_bytes())?;
        output.write_all(checksum(&metadata, self).as_bytes())?;
        output.write_all(&metadata)?;
        let data_start = output.stream_position()?;
        self.copy_bytes(output.as_file_mut(), progress)?;
        output.as_file().sync_all()?;
        progress.report(1, 1)?;
        if replacing {
            return self.replace_session(output, data_start);
        }
        output.persist(path)?;
        Ok(())
    }

    /// Read the metadata, then index the embedded log in place.
    pub fn load_session<T: DeserializeOwned>(
        path: &Path,
        progress: &Progress,
    ) -> io::Result<(Self, T)> {
        let path = path.canonicalize()?;
        let mut file = File::open(&path)?;
        let mut magic = [0; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unsupported session format",
            ));
        }
        let mut size = [0; 4];
        file.read_exact(&mut size)?;
        let size = u32::from_le_bytes(size) as usize;
        if size > MAX_METADATA {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Session metadata is too large",
            ));
        }
        let mut expected = [0; 32];
        file.read_exact(&mut expected)?;
        let mut metadata = vec![0; size];
        file.read_exact(&mut metadata)?;
        let state = serde_json::from_slice(&metadata)?;
        let log = Self::index_file(path, file, |n, total| progress.report(n, total))?;
        if checksum(&metadata, &log).as_bytes() != &expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Session contents are damaged",
            ));
        }
        Ok((log, state))
    }
}
