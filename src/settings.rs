use crate::{Filter, Rules};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct Bookmarks {
    pub digest: String,
    pub lines: BTreeSet<usize>,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilterSets {
    version: u8,
    sets: BTreeMap<String, Vec<Filter>>,
}

impl FilterSets {
    pub fn read(path: &Path) -> io::Result<Self> {
        let data: Self = serde_json::from_reader(std::fs::File::open(path)?)?;
        data.validate()?;
        Ok(data)
    }

    fn validate(&self) -> io::Result<()> {
        if self.version != 1 || self.sets.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Expected a version 1 file with at least one filter set",
            ));
        }
        validate_sets(&self.sets)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.sets.keys().map(String::as_str)
    }

    pub fn conflicts<'a>(&'a self, settings: &Settings) -> Vec<&'a str> {
        self.names()
            .filter(|name| settings.sets.contains_key(*name))
            .collect()
    }
}

#[derive(Serialize, Deserialize)]
pub struct Settings {
    version: u8,
    pub theme: Theme,
    #[serde(default)]
    pub bookmarks: BTreeMap<PathBuf, Bookmarks>,
    pub sets: BTreeMap<String, Vec<Filter>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            theme: Theme::System,
            bookmarks: BTreeMap::new(),
            sets: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn path() -> Option<PathBuf> {
        directories::ProjectDirs::from("", "", "Log Lens")
            .map(|dirs| dirs.data_local_dir().join("settings.json"))
    }

    fn validate(&self) -> io::Result<()> {
        if self.version != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unsupported settings version",
            ));
        }
        validate_sets(&self.sets)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let settings: Self = serde_json::from_reader(file)?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        self.validate()?;
        write_json(path, self)
    }

    pub fn export_sets(&self, path: &Path, name: Option<&str>) -> io::Result<()> {
        let sets = match name {
            Some(name) => {
                let rules = self.sets.get(name).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "Filter set not found")
                })?;
                BTreeMap::from([(name.to_owned(), rules.clone())])
            }
            None => self.sets.clone(),
        };
        let portable = FilterSets { version: 1, sets };
        portable.validate()?;
        write_json(path, &portable)
    }

    pub fn import_sets(&mut self, incoming: FilterSets, path: &Path) -> io::Result<()> {
        let previous = self.sets.clone();
        self.sets.extend(incoming.sets);
        if let Err(error) = self.save(path) {
            self.sets = previous;
            return Err(error);
        }
        Ok(())
    }
}

fn validate_sets(sets: &BTreeMap<String, Vec<Filter>>) -> io::Result<()> {
    for (name, filters) in sets {
        if name.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Empty filter set name",
            ));
        }
        Rules::compile(filters).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidData, format!("{name}: {error}"))
        })?;
    }
    Ok(())
}

fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid settings path"))?;
    std::fs::create_dir_all(parent)?;
    let mut output = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut output, value)?;
    output.flush()?;
    output.as_file().sync_all()?;
    output.persist(path)?;
    Ok(())
}
