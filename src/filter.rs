use crate::{Log, Progress};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::io;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub pattern: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub enabled: bool,
    #[serde(default)]
    pub inverted: bool,
    #[serde(default)]
    pub hide: bool,
    pub color: [u8; 3],
}

impl Filter {
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            regex: false,
            case_sensitive: false,
            enabled: true,
            inverted: false,
            hide: false,
            color: [40, 165, 155],
        }
    }

    pub fn label(&self) -> Cow<'_, str> {
        if self.inverted {
            format!("NOT {}", self.pattern).into()
        } else {
            self.pattern.as_str().into()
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

struct Predicate {
    regex: Regex,
    inverted: bool,
}

impl Predicate {
    fn matches(&self, line: &str) -> bool {
        self.regex.is_match(line) != self.inverted
    }
}

#[derive(Default)]
pub struct Rules {
    active: Vec<(usize, Predicate)>,
    exclusions: Vec<Predicate>,
    rule_count: usize,
}

impl Rules {
    pub fn compile(filters: &[Filter]) -> Result<Self, String> {
        let mut active = Vec::new();
        let mut exclusions = Vec::new();
        for (index, rule) in filters.iter().enumerate() {
            let predicate = Predicate {
                regex: rule.compile()?,
                inverted: rule.inverted,
            };
            if rule.enabled && rule.hide {
                exclusions.push(predicate);
            } else if rule.enabled {
                active.push((index, predicate));
            }
        }
        Ok(Self {
            active,
            exclusions,
            rule_count: filters.len(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty() && self.exclusions.is_empty()
    }

    pub fn has_highlights(&self) -> bool {
        !self.active.is_empty()
    }

    fn excludes(&self, line: &str) -> bool {
        self.exclusions.iter().any(|rule| rule.matches(line))
    }

    pub fn matching<'a>(&'a self, line: &'a str) -> impl Iterator<Item = usize> + 'a {
        let hidden = self.excludes(line);
        self.highlights(line).filter(move |_| !hidden)
    }

    fn highlights<'a>(&'a self, line: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.active
            .iter()
            .filter_map(move |(i, rule)| rule.matches(line).then_some(*i))
    }

    pub fn scan_with_markers(&self, log: &Log, progress: &Progress) -> io::Result<FilterMatches> {
        let mut hits = FilterMatches {
            lines: Vec::new(),
            hidden: Vec::new(),
            by_rule: vec![Vec::new(); self.rule_count],
        };
        if !self.is_empty() {
            log.scan(1..=log.len(), log.len(), progress, |number, text| {
                if self.excludes(text) {
                    hits.hidden.push(number);
                    return;
                }
                let mut matching = self.highlights(text).peekable();
                if matching.peek().is_some() {
                    hits.lines.push(number);
                    for index in matching {
                        hits.by_rule[index].push(number);
                    }
                }
            })?;
        }
        Ok(hits)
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

/// Sorted source positions for the current rules and their union.
#[derive(Default)]
pub struct FilterMatches {
    pub lines: Vec<usize>,
    hidden: Vec<usize>,
    by_rule: Vec<Vec<usize>>,
}

impl FilterMatches {
    pub fn is_hidden(&self, line: usize) -> bool {
        self.hidden.binary_search(&line).is_ok()
    }

    pub fn projection(&self, total: usize, view: View) -> Projection {
        let visible = Projection::new(total, &self.lines, view);
        if self.hidden.is_empty() || view == View::Matches {
            return visible;
        }

        let mut result = Projection::default();
        for span in visible.spans {
            let mut start = span.start;
            let first = self.hidden.partition_point(|&line| line < start);
            for &line in &self.hidden[first..] {
                if line > span.end {
                    break;
                }
                if start < line {
                    result.push(start, line - 1);
                }
                start = line + 1;
            }
            if start <= span.end {
                result.push(start, span.end);
            }
        }
        result
    }

    pub fn move_rule(&mut self, from: usize, to: usize) {
        if from < self.by_rule.len() && to < self.by_rule.len() {
            let positions = self.by_rule.remove(from);
            self.by_rule.insert(to, positions);
        }
    }

    pub fn markers(&self, view: &Projection, height: usize) -> Vec<(usize, usize)> {
        let mut pixels = vec![None; height];
        for (rule, lines) in self.by_rule.iter().enumerate() {
            for pixel in view.marker_pixels(lines, height, |&number| number) {
                pixels[pixel].get_or_insert(rule);
            }
        }
        pixels
            .into_iter()
            .enumerate()
            .filter_map(|(pixel, rule)| rule.map(|index| (pixel, index)))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

    /// Map a source line to a scrollbar pixel only when it belongs to this view.
    pub fn marker_pixel(&self, line: usize, height: usize) -> Option<usize> {
        if height == 0 {
            return None;
        }
        let row = self.row(line)?;
        Some(row * (height - 1) / (self.len() - 1).max(1))
    }

    /// Return one marker per occupied pixel, skipping dense runs by binary search.
    pub(crate) fn marker_pixels<T>(
        &self,
        lines: &[T],
        height: usize,
        line_number: impl Fn(&T) -> usize,
    ) -> Vec<usize> {
        if height == 0 || self.is_empty() || lines.is_empty() {
            return Vec::new();
        }
        if height == 1 || self.len() == 1 {
            return vec![0];
        }
        let last_row = self.len() - 1;
        let last_pixel = height - 1;
        let mut pixels = Vec::new();
        let mut remaining = lines;
        while let Some(line) = remaining.first() {
            let Some(row) = self.row(line_number(line)) else {
                remaining = &remaining[1..];
                continue;
            };
            let pixel = row * last_pixel / last_row;
            pixels.push(pixel);
            if pixel == last_pixel {
                break;
            }
            let next_row = ((pixel + 1) * last_row).div_ceil(last_pixel);
            let Some(next_line) = self.source(next_row) else {
                break;
            };
            let skip = remaining.partition_point(|entry| line_number(entry) < next_line);
            remaining = &remaining[skip..];
        }
        pixels
    }

    pub fn lines(&self) -> impl Iterator<Item = usize> + '_ {
        self.spans.iter().flat_map(|span| span.start..=span.end)
    }
}
