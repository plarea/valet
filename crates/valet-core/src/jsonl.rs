//! Turning source output (JSON Lines) into items, directives and diagnostics.
//!
//! [`LineParser`] holds the rules and the per-run state and does no I/O, so
//! the same rules apply to a synchronous reader ([`JsonLines`]) and to the
//! asynchronous process output read by the plugin protocol.

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufRead};

use serde_json::{Map, Value};

use crate::item::{self, Item, ItemId};

/// Lines longer than this many bytes (excluding the line ending) are rejected.
pub const MAX_LINE_BYTES: usize = 1024 * 1024;

/// The key that marks a line as a directive rather than an item.
pub const DIRECTIVE_KEY: &str = "$valet";

/// Why a line was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The bytes are not UTF-8.
    InvalidUtf8,
    /// The text is not one JSON value.
    InvalidJson,
    /// The JSON value is not an object.
    NotAnObject,
    /// The line exceeds [`MAX_LINE_BYTES`].
    TooLong,
    /// The object is not a valid item.
    InvalidField,
    /// The object has a `$valet` key whose value is not a non-empty string.
    InvalidDirective,
}

/// What a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// An item had a field that is not part of the item model; it was dropped.
    UnknownField,
    /// An item repeated an id seen earlier in the run; it was skipped.
    DuplicateId,
    /// A directive name that this protocol version does not define; ignored.
    UnknownDirective,
    /// A directive that is not allowed in this kind of run; ignored.
    DirectiveNotAllowed,
}

/// A rejected line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineError {
    /// 1-based line number.
    pub line: usize,
    /// The category of problem.
    pub kind: ErrorKind,
    /// The offending field, when the problem is in one field.
    pub field: Option<String>,
    /// What is wrong and what was expected.
    pub message: String,
    /// How to fix it, when there is a useful suggestion.
    pub hint: Option<String>,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)?;
        if let Some(hint) = &self.hint {
            write!(f, "; {hint}")?;
        }
        Ok(())
    }
}

impl std::error::Error for LineError {}

/// A problem that does not reject the line, or that skips it harmlessly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// 1-based line number.
    pub line: usize,
    /// The category of warning.
    pub kind: WarningKind,
    /// The field concerned.
    pub field: Option<String>,
    /// What happened.
    pub message: String,
    /// How to fix it, when there is a useful suggestion.
    pub hint: Option<String>,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: warning: {}", self.line, self.message)?;
        if let Some(hint) = &self.hint {
            write!(f, "; {hint}")?;
        }
        Ok(())
    }
}

/// A line with a `$valet` key. Its meaning is defined by the plugin protocol;
/// here it is only recognized and kept whole.
#[derive(Debug, Clone, PartialEq)]
pub struct Directive {
    /// The value of the `$valet` key, e.g. `notify`.
    pub name: String,
    /// The whole object, including the `$valet` key.
    pub body: Map<String, Value>,
}

/// What one line produced.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// A valid item, with warnings about dropped fields.
    Item {
        /// The item.
        item: Item,
        /// Warnings about this line (unknown fields).
        warnings: Vec<Warning>,
    },
    /// A directive line.
    Directive(Directive),
    /// A rejected line.
    Invalid(LineError),
    /// A valid item that was skipped (duplicate id).
    Skipped(Warning),
    /// An empty or whitespace-only line.
    Blank,
}

/// One line of output and what it produced.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// 1-based line number.
    pub number: usize,
    /// What the line produced.
    pub outcome: Outcome,
}

/// Parses the lines of one source run, in order.
///
/// It counts lines and remembers which ids it has produced, so use one
/// parser per run.
#[derive(Debug, Default)]
pub struct LineParser {
    line: usize,
    seen: HashMap<ItemId, usize>,
}

impl LineParser {
    /// A parser for a new run.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses the next line. `bytes` may include its `\n` or `\r\n` ending.
    pub fn parse_line(&mut self, bytes: &[u8]) -> Line {
        self.line += 1;
        let number = self.line;
        let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
        let outcome = if bytes.len() > MAX_LINE_BYTES {
            Outcome::Invalid(too_long(number))
        } else {
            self.outcome(number, bytes)
        };
        Line { number, outcome }
    }

    /// Records the next line as too long without its content, for readers
    /// that discard oversized lines instead of buffering them.
    pub fn too_long_line(&mut self) -> Line {
        self.line += 1;
        Line {
            number: self.line,
            outcome: Outcome::Invalid(too_long(self.line)),
        }
    }

    fn outcome(&mut self, line: usize, bytes: &[u8]) -> Outcome {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return invalid(
                line,
                ErrorKind::InvalidUtf8,
                "the line is not valid UTF-8".to_owned(),
                Some("make the source print UTF-8 text"),
            );
        };
        if text.trim().is_empty() {
            return Outcome::Blank;
        }
        let value: Value = match serde_json::from_str(text) {
            Ok(value) => value,
            Err(err) => {
                return invalid(
                    line,
                    ErrorKind::InvalidJson,
                    format!("invalid JSON: {err}"),
                    Some("each line must be one complete JSON object; `jq -c` prints compact JSON"),
                );
            }
        };
        let Value::Object(map) = value else {
            return invalid(
                line,
                ErrorKind::NotAnObject,
                format!(
                    "each line must be a JSON object, not {}",
                    item::type_name(&value)
                ),
                Some("print one item per line, e.g. with `jq -c '.[]'`"),
            );
        };
        if map.contains_key(DIRECTIVE_KEY) {
            return directive(line, map);
        }
        match item::item_from_object(map) {
            Err(err) => Outcome::Invalid(LineError {
                line,
                kind: ErrorKind::InvalidField,
                field: err.field,
                message: err.message,
                hint: err.hint,
            }),
            Ok((item, unknown)) => {
                if let Some(first) = self.seen.get(&item.id) {
                    return Outcome::Skipped(Warning {
                        line,
                        kind: WarningKind::DuplicateId,
                        field: Some("id".to_owned()),
                        message: format!(
                            "id `{}` duplicates line {first}; this item is skipped",
                            item.id
                        ),
                        hint: Some("ids must be unique within one run of a source".to_owned()),
                    });
                }
                self.seen.insert(item.id.clone(), line);
                let warnings = unknown
                    .into_iter()
                    .map(|field| Warning {
                        line,
                        kind: WarningKind::UnknownField,
                        message: format!("unknown field `{}` is ignored", field.name),
                        hint: field
                            .suggestion
                            .map(|known| format!("did you mean `{known}`?")),
                        field: Some(field.name),
                    })
                    .collect();
                Outcome::Item { item, warnings }
            }
        }
    }
}

fn directive(line: usize, body: Map<String, Value>) -> Outcome {
    match body.get(DIRECTIVE_KEY) {
        Some(Value::String(name)) if !name.trim().is_empty() => Outcome::Directive(Directive {
            name: name.clone(),
            body,
        }),
        _ => Outcome::Invalid(LineError {
            line,
            kind: ErrorKind::InvalidDirective,
            field: Some(DIRECTIVE_KEY.to_owned()),
            message: format!("`{DIRECTIVE_KEY}` must be a non-empty string"),
            hint: Some(r#"for example {"$valet": "notify", "message": "Copied"}"#.to_owned()),
        }),
    }
}

fn invalid(line: usize, kind: ErrorKind, message: String, hint: Option<&str>) -> Outcome {
    Outcome::Invalid(LineError {
        line,
        kind,
        field: None,
        message,
        hint: hint.map(str::to_owned),
    })
}

fn too_long(line: usize) -> LineError {
    LineError {
        line,
        kind: ErrorKind::TooLong,
        field: None,
        message: format!("the line is longer than {MAX_LINE_BYTES} bytes"),
        hint: Some("keep large payloads out of item JSON, e.g. store a file path in `data`".into()),
    }
}

/// Splits a byte stream into lines for a [`LineParser`].
///
/// It keeps at most [`MAX_LINE_BYTES`] plus a `\r\n` of the current line;
/// the rest of an oversized line is dropped as it is fed, never buffered.
/// Both [`JsonLines`] and the asynchronous plugin reader use it.
#[derive(Debug, Default)]
pub struct LineAccumulator {
    buf: Vec<u8>,
    too_long: bool,
}

impl LineAccumulator {
    /// An empty accumulator.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes bytes from `available` up to and including the first `\n`.
    /// Returns how many bytes were taken and whether a line is now complete.
    pub fn feed(&mut self, available: &[u8]) -> (usize, bool) {
        let (len, complete) = match available.iter().position(|&b| b == b'\n') {
            Some(index) => (index + 1, true),
            None => (available.len(), false),
        };
        if !self.too_long {
            if self.buf.len() + len > MAX_LINE_BYTES + 2 {
                self.too_long = true;
                self.buf = Vec::new();
            } else {
                self.buf.extend_from_slice(&available[..len]);
            }
        }
        (len, complete)
    }

    /// Parses the line accumulated so far and starts a new one.
    pub fn take_line(&mut self, parser: &mut LineParser) -> Line {
        let line = if self.too_long {
            parser.too_long_line()
        } else {
            parser.parse_line(&self.buf)
        };
        self.buf.clear();
        self.too_long = false;
        line
    }

    /// At end of input: parses a final line that had no line ending, if any.
    pub fn finish(&mut self, parser: &mut LineParser) -> Option<Line> {
        (self.too_long || !self.buf.is_empty()).then(|| self.take_line(parser))
    }
}

/// Reads JSON Lines from a reader, producing one [`Line`] per input line as
/// soon as the line is complete.
///
/// Oversized lines are consumed and discarded in pieces, never buffered whole.
#[derive(Debug)]
pub struct JsonLines<R> {
    reader: R,
    parser: LineParser,
    lines: LineAccumulator,
    done: bool,
}

impl<R: BufRead> JsonLines<R> {
    /// Starts a new run over `reader`.
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            parser: LineParser::new(),
            lines: LineAccumulator::new(),
            done: false,
        }
    }
}

impl<R: BufRead> Iterator for JsonLines<R> {
    type Item = io::Result<Line>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        loop {
            let available = match self.reader.fill_buf() {
                Ok(available) => available,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => {
                    self.done = true;
                    return Some(Err(err));
                }
            };
            if available.is_empty() {
                self.done = true;
                return self.lines.finish(&mut self.parser).map(Ok);
            }
            let (len, complete) = self.lines.feed(available);
            self.reader.consume(len);
            if complete {
                return Some(Ok(self.lines.take_line(&mut self.parser)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::io::{BufReader, Read};
    use std::rc::Rc;

    use super::*;

    fn outcomes(input: &[u8]) -> Vec<Line> {
        JsonLines::new(input).map(Result::unwrap).collect()
    }

    fn one(input: &str) -> Outcome {
        LineParser::new().parse_line(input.as_bytes()).outcome
    }

    fn title(outcome: &Outcome) -> &str {
        match outcome {
            Outcome::Item { item, .. } => &item.title,
            other => panic!("expected an item, got {other:?}"),
        }
    }

    fn error(outcome: Outcome) -> LineError {
        match outcome {
            Outcome::Invalid(err) => err,
            other => panic!("expected an error, got {other:?}"),
        }
    }

    /// A reader that returns one chunk per `read` and counts the reads.
    struct Chunks {
        chunks: VecDeque<Vec<u8>>,
        reads: Rc<Cell<usize>>,
    }

    impl Read for Chunks {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            self.reads.set(self.reads.get() + 1);
            let Some(chunk) = self.chunks.pop_front() else {
                return Ok(0);
            };
            out[..chunk.len()].copy_from_slice(&chunk);
            Ok(chunk.len())
        }
    }

    #[test]
    fn items_stream_in_order() {
        let reads = Rc::new(Cell::new(0));
        let chunks = Chunks {
            chunks: [
                "{\"id\": \"a\", \"title\": \"A\"}\n",
                "{\"id\": \"b\", \"title\": \"B\"}\n",
                "{\"id\": \"c\", \"title\": \"C\"}\n",
            ]
            .map(|line| line.as_bytes().to_vec())
            .into(),
            reads: Rc::clone(&reads),
        };
        let mut lines = JsonLines::new(BufReader::new(chunks));
        for (expected, reads_so_far) in [("A", 1), ("B", 2), ("C", 3)] {
            let line = lines.next().unwrap().unwrap();
            assert_eq!(title(&line.outcome), expected);
            assert_eq!(reads.get(), reads_so_far, "read ahead of line {expected}");
        }
        assert!(lines.next().is_none());
    }

    #[test]
    fn blank_lines() {
        let lines = outcomes(b"\n   \n\t\n");
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| line.outcome == Outcome::Blank));
    }

    #[test]
    fn crlf_line_endings() {
        let lines =
            outcomes(b"{\"id\": \"a\", \"title\": \"A\"}\r\n{\"id\": \"b\", \"title\": \"B\"}\r\n");
        assert_eq!(title(&lines[0].outcome), "A");
        assert_eq!(title(&lines[1].outcome), "B");
    }

    #[test]
    fn last_line_without_newline() {
        let lines =
            outcomes(b"{\"id\": \"a\", \"title\": \"A\"}\n{\"id\": \"b\", \"title\": \"B\"}");
        assert_eq!(lines.len(), 2);
        assert_eq!(title(&lines[1].outcome), "B");
    }

    #[test]
    fn malformed_json_in_the_middle() {
        let mut lines = outcomes(
            b"{\"id\": \"a\", \"title\": \"A\"}\n{\"id\": \"b\", \"title\":\n{\"id\": \"c\", \"title\": \"C\"}\n",
        );
        assert_eq!(title(&lines[0].outcome), "A");
        assert_eq!(title(&lines[2].outcome), "C");
        let err = error(lines.remove(1).outcome);
        assert_eq!((err.line, err.kind), (2, ErrorKind::InvalidJson));
        assert!(err.to_string().starts_with("line 2: invalid JSON"), "{err}");
    }

    #[test]
    fn json_that_is_not_an_object() {
        let err = error(one(r#"["a", "b"]"#));
        assert_eq!(err.kind, ErrorKind::NotAnObject);
        assert_eq!(err.message, "each line must be a JSON object, not an array");
    }

    #[test]
    fn invalid_utf8() {
        let err = error(LineParser::new().parse_line(b"{\"id\": \"\xff\"}").outcome);
        assert_eq!(err.kind, ErrorKind::InvalidUtf8);
    }

    #[test]
    fn invalid_field_keeps_field_and_line() {
        let mut parser = LineParser::new();
        parser.parse_line(b"");
        let line = parser.parse_line(br#"{"id": 42, "title": "A"}"#);
        let err = error(line.outcome);
        assert_eq!(err.line, 2);
        assert_eq!(err.kind, ErrorKind::InvalidField);
        assert_eq!(err.field.as_deref(), Some("id"));
    }

    #[test]
    fn oversized_line() {
        let mut input = b"{\"id\": \"a\", \"title\": \"".to_vec();
        input.extend(std::iter::repeat_n(b'x', MAX_LINE_BYTES + 10));
        input.extend_from_slice(b"\"}\n{\"id\": \"b\", \"title\": \"B\"}\n");
        // A small buffer shows the line is consumed in pieces.
        let mut lines = JsonLines::new(BufReader::with_capacity(4096, input.as_slice()));
        let first = lines.next().unwrap().unwrap();
        assert!(lines.lines.buf.capacity() <= MAX_LINE_BYTES + 4096 + 2);
        let err = error(first.outcome);
        assert_eq!((err.line, err.kind), (1, ErrorKind::TooLong));
        assert_eq!(title(&lines.next().unwrap().unwrap().outcome), "B");
    }

    #[test]
    fn line_at_the_limit_is_parsed() {
        let mut parser = LineParser::new();
        let exactly = vec![b' '; MAX_LINE_BYTES];
        assert_eq!(parser.parse_line(&exactly).outcome, Outcome::Blank);
        let over = vec![b' '; MAX_LINE_BYTES + 1];
        assert_eq!(
            error(parser.parse_line(&over).outcome).kind,
            ErrorKind::TooLong
        );
    }

    #[test]
    fn repeated_id() {
        let lines = outcomes(
            b"{\"id\": \"a\", \"title\": \"A\"}\n{\"id\": \"b\", \"title\": \"B\"}\n\n{\"id\": \"a\", \"title\": \"A2\"}\n",
        );
        match &lines[3].outcome {
            Outcome::Skipped(warning) => {
                assert_eq!(warning.kind, WarningKind::DuplicateId);
                assert_eq!(warning.line, 4);
                assert!(warning.message.contains("duplicates line 1"), "{warning}");
            }
            other => panic!("expected a skipped line, got {other:?}"),
        }
    }

    #[test]
    fn misspelled_field_warning() {
        match one(r#"{"id": "a", "title": "Alpha", "subtitel": "x"}"#) {
            Outcome::Item { item, warnings } => {
                assert_eq!(item.subtitle, None);
                assert_eq!(warnings.len(), 1);
                assert_eq!(warnings[0].kind, WarningKind::UnknownField);
                assert_eq!(
                    warnings[0].hint.as_deref(),
                    Some("did you mean `subtitle`?")
                );
                assert_eq!(
                    warnings[0].to_string(),
                    "line 1: warning: unknown field `subtitel` is ignored; did you mean `subtitle`?"
                );
            }
            other => panic!("expected an item, got {other:?}"),
        }
    }

    #[test]
    fn notify_directive() {
        match one(r#"{"$valet": "notify", "message": "Copied"}"#) {
            Outcome::Directive(directive) => {
                assert_eq!(directive.name, "notify");
                assert_eq!(directive.body.get("message"), Some(&Value::from("Copied")));
                assert!(directive.body.contains_key(DIRECTIVE_KEY));
            }
            other => panic!("expected a directive, got {other:?}"),
        }
    }

    #[test]
    fn invalid_directive_name() {
        let err = error(one(r#"{"$valet": 1}"#));
        assert_eq!(err.kind, ErrorKind::InvalidDirective);
        assert_eq!(err.message, "`$valet` must be a non-empty string");
    }

    #[test]
    fn io_errors_end_the_iteration() {
        struct Failing;
        impl Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("boom"))
            }
        }
        let mut lines = JsonLines::new(BufReader::new(Failing));
        assert!(lines.next().unwrap().is_err());
        assert!(lines.next().is_none());
    }
}
