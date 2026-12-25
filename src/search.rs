use crate::{Filter, Log, Progress, Projection};
use regex::Regex;
use std::{io, ops::Range};

pub struct Search {
    pattern: Regex,
    // Cumulative occurrence counts avoid keeping every matched byte range.
    lines: Vec<(usize, usize)>,
    position: usize,
}

impl Search {
    pub fn find(
        log: &Log,
        view: &Projection,
        query: &str,
        case_sensitive: bool,
        progress: &Progress,
    ) -> io::Result<Self> {
        let mut filter = Filter::new(query);
        filter.case_sensitive = case_sensitive;
        Self::find_pattern(log, view, &filter, progress)
    }

    pub fn find_pattern(
        log: &Log,
        view: &Projection,
        filter: &Filter,
        progress: &Progress,
    ) -> io::Result<Self> {
        let pattern = filter
            .compile()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let mut lines = Vec::new();
        let mut total = 0;
        log.scan(view.lines(), view.len(), progress, |number, text| {
            let count = Self::matches(&pattern, text).count();
            if count > 0 {
                total += count;
                lines.push((number, total));
            }
        })?;
        Ok(Self {
            pattern,
            lines,
            position: 0,
        })
    }

    pub fn len(&self) -> usize {
        self.lines.last().map_or(0, |(_, count)| *count)
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn current(&self) -> Option<(usize, usize)> {
        let index = self
            .lines
            .partition_point(|(_, count)| *count <= self.position);
        let &(number, _) = self.lines.get(index)?;
        let previous = if index == 0 {
            0
        } else {
            self.lines[index - 1].1
        };
        Some((number, self.position - previous))
    }

    pub fn resume(&mut self, number: usize, occurrence: usize) {
        let index = self.lines.partition_point(|(line, _)| *line < number);
        let previous = if index == 0 {
            0
        } else {
            self.lines[index - 1].1
        };
        self.position = match self.lines.get(index) {
            Some(&(line, end)) if line == number => (previous + occurrence).min(end - 1),
            Some(_) => previous,
            None => 0,
        };
    }

    pub fn step(&mut self, backwards: bool) -> bool {
        if self.is_empty() {
            return false;
        }
        let last = self.len() - 1;
        let wrapped = if backwards {
            self.position == 0
        } else {
            self.position == last
        };
        self.position = match (backwards, wrapped) {
            (true, true) => last,
            (true, false) => self.position - 1,
            (false, true) => 0,
            (false, false) => self.position + 1,
        };
        wrapped
    }

    pub fn marker_pixels(&self, view: &Projection, height: usize) -> Vec<usize> {
        view.marker_pixels(&self.lines, height, |&(number, _)| number)
    }

    pub fn ranges<'a>(&'a self, text: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
        Self::matches(&self.pattern, text)
    }

    fn matches<'a>(pattern: &'a Regex, text: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
        pattern
            .find_iter(text)
            .filter(|hit| !hit.is_empty())
            .map(|hit| hit.range())
    }

    pub fn range(&self, text: &str) -> Option<Range<usize>> {
        let (_, occurrence) = self.current()?;
        self.ranges(text).nth(occurrence)
    }
}
