use crate::{Log, Progress};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub pattern: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub enabled: bool,
    pub color: [u8; 3],
}

impl Filter {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            regex: false,
            case_sensitive: false,
            enabled: true,
            color: [40, 165, 155],
        }
    }

    pub fn compile(&self) -> Result<Regex, String> {
        if self.pattern.is_empty() {
            return Err("Enter a pattern".into());
        }
        let pattern = if self.regex {
            self.pattern.clone()
        } else {
            regex::escape(&self.pattern)
        };
        RegexBuilder::new(&pattern)
            .case_insensitive(!self.case_sensitive)
            .build()
            .map_err(|error| error.to_string())
    }
}

#[derive(Default)]
pub struct Rules {
    active: Vec<(usize, Regex)>,
}

impl Rules {
    pub fn compile(filters: &[Filter]) -> Result<Self, String> {
        let mut active = Vec::new();
        for (index, rule) in filters.iter().enumerate() {
            let regex = rule.compile()?;
            if rule.enabled {
                active.push((index, regex));
            }
        }
        Ok(Self { active })
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    pub fn matching<'a>(&'a self, line: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.active
            .iter()
            .filter_map(move |(i, regex)| regex.is_match(line).then_some(*i))
    }

    pub fn scan(&self, log: &Log, progress: &Progress) -> io::Result<Vec<usize>> {
        let mut matches = Vec::new();
        if !self.is_empty() {
            log.scan(1..=log.len(), log.len(), progress, |number, text| {
                if self.matching(text).next().is_some() {
                    matches.push(number);
                }
            })?;
        }
        Ok(matches)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    All,
    Matches,
    Context {
        before: usize,
        after: usize,
    },
}

#[derive(Clone)]
struct Span {
    start: usize,
    end: usize,
    row: usize,
}

/// A compact mapping between zero-based display rows and one-based source lines.
#[derive(Default, Clone)]
pub struct Projection {
    spans: Vec<Span>,
    len: usize,
}

impl Projection {
    pub fn new(total: usize, matches: &[usize], view: View) -> Self {
        let mut projection = Self::default();
        let (before, after) = match view {
            View::All => {
                if total > 0 {
                    projection.push(1, total);
                }
                return projection;
            }
            View::Matches => (0, 0),
            View::Context { before, after } => (before, after),
        };
        for &number in matches {
            let start = number.saturating_sub(before).max(1);
            let end = number.saturating_add(after).min(total);
            projection.push(start, end);
        }
        projection
    }

    fn push(&mut self, start: usize, end: usize) {
        if let Some(last) = self.spans.last_mut()
            && start <= last.end.saturating_add(1)
        {
            self.len += end.saturating_sub(last.end);
            last.end = last.end.max(end);
            return;
        }
        self.spans.push(Span {
            start,
            end,
            row: self.len,
        });
        self.len += end - start + 1;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn source(&self, row: usize) -> Option<usize> {
        if row >= self.len {
            return None;
        }
        let index = self.spans.partition_point(|span| span.row <= row);
        let span = &self.spans[index - 1];
        Some(span.start + (row - span.row))
    }

    pub fn row(&self, source: usize) -> Option<usize> {
        let span = self
            .spans
            .get(self.spans.partition_point(|span| span.end < source))?;
        (span.start <= source).then(|| span.row + (source - span.start))
    }

    pub fn lines(&self) -> impl Iterator<Item = usize> + '_ {
        self.spans.iter().flat_map(|span| span.start..=span.end)
    }
}
