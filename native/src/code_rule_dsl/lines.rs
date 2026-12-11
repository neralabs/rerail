//! A file's lines as the linter a port follows reads them: where each line starts and ends.

use crate::code_rule_dsl::language::Family;
use crate::code_rule_dsl::language::GrammarDialect;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::ops::Range;

/// The share of a file's bytes, in percent, its error regions must cover for the file to count as
/// not read at all. Below it, sound clauses run around the regions (`source-partial`); at it or
/// above, what the parser recovered is mostly guesswork (a tree-sitter grammar that gave up
/// returns one ERROR over the whole file), so no AST clause runs there.
const UNREAD_PERCENT: usize = 50;

/// The failure message an AST clause gets on a file the parser did not read; persisted results
/// store it, and `SyntaxReading::Unread` carries the detail reported in its place.
pub const UNREAD: &str = "file did not parse";
/// The `source-incomplete` failure of an AST clause a file's syntax errors kept out.
pub const SYNTAX_ERRORS: &str = "file has syntax errors";

/// How much of a file with syntax errors its AST clauses read, with the message to report.
pub enum SyntaxReading {
    /// Sound clauses ran outside the error regions (`source-partial`).
    Partial(String),
    /// The regions cover at least `UNREAD_PERCENT` of the file: no AST clause ran there
    /// (`source-incomplete`, `UNREAD`).
    Unread(String),
}

/// Merges overlapping or identical ERROR / MISSING byte ranges in sorted start order.
pub fn merge_error_ranges(mut found: Vec<Range<usize>>) -> Vec<Range<usize>> {
    found.sort_by_key(|range| (range.start, range.end));
    let mut regions: Vec<Range<usize>> = Vec::with_capacity(found.len());
    for range in found {
        match regions.last_mut() {
            Some(last) if range.start < last.end || *last == range => {
                last.end = last.end.max(range.end);
            }
            _ => regions.push(range),
        }
    }
    regions
}

/// Human-readable message for a partially read file with non-empty merged `regions`.
pub fn partial_syntax_message(regions: &[Range<usize>], lines: &LineTable) -> String {
    let (line, column) = lines.point(regions[0].start);
    format!(
        "file has syntax errors; AST clauses ran outside {} error region(s), first at line {}, column {}",
        regions.len(),
        line + 1,
        column + 1
    )
}

/// How a file of `source_len` bytes with non-empty merged error `regions` is read. An empty file's
/// regions (zero-width MISSING tokens) cover none of it.
pub fn syntax_reading(
    regions: &[Range<usize>],
    lines: &LineTable,
    source_len: usize,
) -> SyntaxReading {
    let covered: usize = regions.iter().map(|region| region.end - region.start).sum();
    if source_len == 0 || covered * 100 < source_len * UNREAD_PERCENT {
        return SyntaxReading::Partial(partial_syntax_message(regions, lines));
    }
    let (line, column) = lines.point(regions[0].start);
    SyntaxReading::Unread(format!(
        "{UNREAD}: error regions cover {}% of it, first at line {}, column {}",
        covered * 100 / source_len,
        line + 1,
        column + 1
    ))
}

/// A diagnostic span: the byte offsets of its start and end, and their 0-based lines and byte
/// columns. It serializes as the JSON object of those six fields, its fields declared in key
/// order so a direct serialization writes the bytes the object's would.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Span {
    pub end_byte: usize,
    pub end_column: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub start_column: usize,
    pub start_line: usize,
}

/// The line terminators of a linter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Terminators {
    /// ESLint's `\r\n|[\r\n  ]` (`astUtils.createGlobalLinebreakMatcher`).
    Eslint,
    /// Ruff's `\r\n`, `\r` and `\n` (`ruff_source_file`) and PHP's tokenizer.
    Newlines,
}

impl Terminators {
    /// The linter a language's ports follow (`Adapter::TERMINATORS`).
    pub fn of(language: GrammarDialect) -> Self {
        crate::code_rule_dsl::language::base(Family::of(language)).terminators()
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Eslint => 0,
            Self::Newlines => 1,
        }
    }
}

/// Where each line of a file starts, and where its text ends before its terminator.
#[derive(Debug)]
pub struct LineTable {
    /// Byte offset of each line's first byte; the first is 0.
    starts: Vec<usize>,
    /// Byte offset where each line's terminator starts, or the file's end on the last line.
    ends: Vec<usize>,
}

impl LineTable {
    pub fn new(source: &str, terminators: Terminators) -> Self {
        let bytes = source.as_bytes();
        let mut starts = vec![0];
        let mut ends = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let length = match bytes[at] {
                b'\n' => 1,
                b'\r' if bytes.get(at + 1) == Some(&b'\n') => 2,
                b'\r' => 1,
                // U+2028 and U+2029: E2 80 A8 and E2 80 A9.
                0xE2 if terminators == Terminators::Eslint
                    && bytes.get(at + 1) == Some(&0x80)
                    && matches!(bytes.get(at + 2), Some(0xA8 | 0xA9)) =>
                {
                    3
                }
                _ => {
                    at += 1;
                    continue;
                }
            };
            ends.push(at);
            at += length;
            starts.push(at);
        }
        ends.push(bytes.len());
        Self { starts, ends }
    }

    /// Tree-sitter's rows (`TSPoint`): only `\n` ends one. A lone `\r`, U+2028 and U+2029 stay
    /// inside a row, where the linters' lines end at them.
    pub(crate) fn tree_sitter(source: &str) -> Self {
        let mut starts = vec![0];
        let mut ends = Vec::new();
        for (at, _) in source
            .bytes()
            .enumerate()
            .filter(|&(_, byte)| byte == b'\n')
        {
            ends.push(at);
            starts.push(at + 1);
        }
        ends.push(source.len());
        Self { starts, ends }
    }

    /// Byte offset of each line's first byte.
    pub fn starts(&self) -> &[usize] {
        &self.starts
    }

    /// The 0-based line holding `byte`; a terminator's bytes belong to the line they end.
    pub fn line(&self, byte: usize) -> usize {
        self.starts.partition_point(|start| *start <= byte) - 1
    }

    /// The 0-based line and byte column holding `byte`.
    pub fn point(&self, byte: usize) -> (usize, usize) {
        let line = self.line(byte);
        (line, byte - self.start(line))
    }

    /// The diagnostic span at two byte offsets.
    pub fn span(&self, start: usize, end: usize) -> Span {
        let (start_line, start_column) = self.point(start);
        let (end_line, end_column) = self.point(end);
        Span {
            end_byte: end,
            end_column,
            end_line,
            start_byte: start,
            start_column,
            start_line,
        }
    }

    #[cfg(feature = "code-rule-profile")]
    pub fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.starts.capacity() * std::mem::size_of::<usize>()
            + self.ends.capacity() * std::mem::size_of::<usize>()
    }

    /// The first byte of `line`.
    pub fn start(&self, line: usize) -> usize {
        self.starts[line]
    }

    /// Where `line`'s text ends: its terminator's first byte, or the file's end.
    pub fn end(&self, line: usize) -> usize {
        self.ends[line]
    }

    /// Where the line after `line` starts, or the file's end on the last line (Ruff's
    /// `full_line_end`).
    pub fn full_end(&self, line: usize) -> usize {
        self.starts
            .get(line + 1)
            .copied()
            .unwrap_or_else(|| self.ends[line])
    }

    /// The number of lines: one more than the terminators.
    #[cfg(any(test, feature = "test-hooks"))]
    pub(crate) fn len(&self) -> usize {
        self.starts.len()
    }
}

/// Longest capture text a message interpolates before it is cut with an ellipsis: a JSON rule's `$NAME` and a
/// `.rerail` finding's `{c}` of a node's text alike.
pub const MESSAGE_CAPTURE_CHARS: usize = 80;

/// A capture's text as a message shows it: the first line, at most `MESSAGE_CAPTURE_CHARS`
/// characters, with `…` marking anything cut. A message steers an agent, and a capture is the checkout's text.
pub fn message_capture(text: &str) -> Cow<'_, str> {
    let first = text.split('\n').next().unwrap_or("");
    let cut_line = first.len() < text.len();
    if !cut_line && first.chars().count() <= MESSAGE_CAPTURE_CHARS {
        return Cow::Borrowed(text);
    }
    let kept = first
        .chars()
        .take(MESSAGE_CAPTURE_CHARS - 1)
        .collect::<String>();
    Cow::Owned(format!("{}…", kept.trim_end()))
}

/// A rule's own text as a message interpolates it (a `.rerail` finding's value that is one of its program's literals
/// whole: an advice): its first line, `…` marking anything cut, however long. No value adds a line of its own to a
/// message; the steer caps each line's length.
pub fn message_line(text: &str) -> Cow<'_, str> {
    match text.split_once('\n') {
        None => Cow::Borrowed(text),
        Some((first, _)) => Cow::Owned(format!("{}…", first.trim_end())),
    }
}

// cratify: `eslint` is rerail-w's (it mounts it)

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn lines_end_at_each_linter_s_terminators() {
        let source = "a\r\nb\rc\nd\u{2028}e\u{2029}f";
        let eslint = LineTable::new(source, Terminators::Eslint);
        let python = LineTable::new(source, Terminators::Newlines);
        assert_eq!(eslint.len(), 6);
        assert_eq!(python.len(), 4);
        let texts = |table: &LineTable| {
            (0..table.len())
                .map(|line| &source[table.start(line)..table.end(line)])
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(&eslint), ["a", "b", "c", "d", "e", "f"]);
        assert_eq!(texts(&python), ["a", "b", "c", "d\u{2028}e\u{2029}f"]);
        // A terminator belongs to the line it ends.
        assert_eq!(eslint.line(0), 0);
        assert_eq!(eslint.line(1), 0);
        assert_eq!(eslint.line(2), 0);
        assert_eq!(eslint.line(3), 1);
        assert_eq!(eslint.line(source.len()), 5);
        assert_eq!(python.line(source.len()), 3);
        assert_eq!(eslint.full_end(0), 3);
        assert_eq!(eslint.full_end(5), source.len());
        let empty = LineTable::new("", Terminators::Newlines);
        assert_eq!((empty.len(), empty.line(0), empty.end(0)), (1, 0, 0));
        let trailing = LineTable::new("x\n", Terminators::Newlines);
        assert_eq!(
            (trailing.len(), trailing.line(2), trailing.end(1)),
            (2, 1, 2)
        );
    }
}
