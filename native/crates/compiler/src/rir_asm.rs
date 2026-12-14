//! The transducer's assembler, the part of it a parser's program uses: a `rir` line's tokens
//! (`tokens`, `Line`), the opcodes' mnemonics, the rows of the word program (`word_row`: the
//! words, strings, labels, longs, tier 1's block programs and tier 2's tables), and a parser's
//! program assembled and verified (`assemble`). The engine's assembler (`rir`) reads the
//! matcher's rows beside these and the grammars' names.

use crate::Error;
use crate::rir_text::{quote, reading_rows, switch_rows};
use std::fmt::Write as _;
use crate::program::*;

/// The format's version: the program digest's (`rerail-program-v7`).
pub const IR: u32 = 7;

/// The opcodes' mnemonics.
pub const OPCODES: &[(u8, &str)] = &[
    (STOP, "STOP"),
    (KIND, "KIND"),
    (FIELD, "FIELD"),
    (FLAGS, "FLAGS"),
    (TEXT, "TEXT"),
    (SIZE, "SIZE"),
    (ASSERT, "ASSERT"),
    (FIRST, "FIRST"),
    (LAST, "LAST"),
    (ABSENT_FIELD, "ABSENT_FIELD"),
    (SUPERTYPE, "SUPERTYPE"),
    (CHILD, "CHILD"),
    (NEXT, "NEXT"),
    (PARENT, "PARENT"),
    (DESCEND, "DESCEND"),
    (FOLLOWING, "FOLLOWING"),
    (SAVE_CURSOR, "SAVE_CURSOR"),
    (RESTORE_CURSOR, "RESTORE_CURSOR"),
    (CAPTURE, "CAPTURE"),
    (REPEAT_BEGIN, "REPEAT_BEGIN"),
    (REPEAT_BUMP, "REPEAT_BUMP"),
    (REPEAT_END, "REPEAT_END"),
    (FORK, "FORK"),
    (GOTO, "GOTO"),
    (EMIT, "EMIT"),
    (TOKEN, "TOKEN"),
    (SWITCH, "SWITCH"),
    (WORD_IS, "WORD"),
    (OPEN, "OPEN"),
    (CLOSE, "CLOSE"),
    (LEAF, "LEAF"),
    (NODE_FIELD, "NODE_FIELD"),
    (NODE_SUPER, "NODE_SUPER"),
    (PUSH, "PUSH"),
    (RETURN, "RETURN"),
    (ACCEPT, "ACCEPT"),
    (SPAN, "SPAN"),
    (EMPTY, "EMPTY"),
    (MARK, "MARK"),
    (ROW, "ROW"),
    (RETAG, "RETAG"),
    (MERGE, "MERGE"),
    (WRAP, "WRAP"),
    (REMEMBER, "REMEMBER"),
    (FLAG, "FLAG"),
    (INDENT, "INDENT"),
    (COUNT, "COUNT"),
    (CHECK, "CHECK"),
    (SETTLE, "SETTLE"),
    (STATEMENT, "STATEMENT"),
    (READ, "READ"),
    (LINE, "LINE"),
    (IS, "IS"),
    (PEEK, "PEEK"),
    (LOOKUP, "LOOKUP"),
    (MACRO, "MACRO"),
    (PAINT, "PAINT"),
    (PUT, "PUT"),
    (FRAME, "FRAME"),
    (ARG, "ARG"),
    (PRE, "PRE"),
    (KEEP, "KEEP"),
    (DEFINE, "DEFINE"),
    (UNDEF, "UNDEF"),
    (SKIPLINE, "SKIPLINE"),
    (SKIP, "SKIP"),
    (COND, "COND"),
    (IF, "IF"),
    (DEFINED, "DEFINED"),
    (INCLUDE, "INCLUDE"),
    (PRAGMA, "PRAGMA"),
    (BUILTIN, "BUILTIN"),
    (LINEDIR, "LINEDIR"),
    (EMBED, "EMBED"),
    (SUB, "SUB"),
    (STR, "STR"),
    (GLUE, "GLUE"),
    (EXPR, "EXPR"),
];

/// How an opcode's operand prints.
#[derive(Clone, Copy, PartialEq)]
pub enum Operand {
    Number,
    Target,
    Label,
    Predicate,
    Assert,
    Kind,
    Field,
    /// A string: `sN`.
    String,
    /// A switch table: `TN`.
    Switch,
}

/// An operand's shape by opcode and mode: `RETAG m=3`'s is a reading's index.
pub fn operand(opcode: u8, mode: u8) -> Operand {
    match opcode {
        RETAG if mode == 3 => Operand::Number,
        FORK | GOTO | PUSH => Operand::Target,
        WORD_IS | PEEK => Operand::String,
        IS if mode == 1 => Operand::String,
        SWITCH => Operand::Switch,
        OPEN | LEAF | NODE_SUPER | RETAG | MERGE | WRAP | REMEMBER => Operand::Kind,
        NODE_FIELD => Operand::Field,
        CAPTURE | EMIT => Operand::Label,
        TEXT => Operand::Predicate,
        ASSERT => Operand::Assert,
        KIND | SUPERTYPE => Operand::Kind,
        FIELD | ABSENT_FIELD => Operand::Field,
        _ => Operand::Number,
    }
}

/// A token of a `rir` line: a word, a quoted string, a parenthesis or a bracket.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Word(String),
    Quoted(Vec<u8>),
    Open,
    Close,
    OpenList,
    CloseList,
}

pub fn tokens(line: &str) -> Result<Vec<Token>, String> {
    let bytes = line.as_bytes();
    let (mut out, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        let single = match bytes[at] {
            b';' => break,
            b' ' | b'\t' => {
                at += 1;
                continue;
            }
            b'(' => Some(Token::Open),
            b')' => Some(Token::Close),
            b'[' => Some(Token::OpenList),
            b']' => Some(Token::CloseList),
            _ => None,
        };
        if let Some(token) = single {
            out.push(token);
            at += 1;
            continue;
        }
        if bytes[at] == b'"' {
            at += 1;
            let mut text = Vec::new();
            loop {
                match bytes.get(at) {
                    None => return Err("an unterminated string".into()),
                    Some(b'"') => {
                        at += 1;
                        break;
                    }
                    Some(b'\\') => {
                        match bytes.get(at + 1) {
                            Some(b'"') => text.push(b'"'),
                            Some(b'\\') => text.push(b'\\'),
                            Some(b'x') => {
                                let hex = line.get(at + 2..at + 4).ok_or("a short \\x escape")?;
                                text.push(u8::from_str_radix(hex, 16).map_err(|_| "a bad \\x escape")?);
                                at += 2;
                            }
                            _ => return Err("an unknown escape".into()),
                        }
                        at += 2;
                    }
                    Some(&byte) => {
                        text.push(byte);
                        at += 1;
                    }
                }
            }
            out.push(Token::Quoted(text));
            continue;
        }
        let start = at;
        while at < bytes.len() && !matches!(bytes[at], b' ' | b'\t' | b'(' | b')' | b'[' | b']' | b'"' | b';') {
            at += 1;
        }
        out.push(Token::Word(line.get(start..at).ok_or("a word splits a character")?.to_owned()));
    }
    Ok(out)
}

/// A grammar's kind and field names, as a line reads them (the engine's `Names`).
pub trait NameTable {
    fn kind_id(&self, name: &str, named: bool) -> Result<u16, String>;
    fn field_id(&self, name: &str) -> Result<u16, String>;
}

/// A line's tokens, read in order, with the grammar's names.
pub struct Line<'a> {
    pub tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
    pub names: Option<&'a dyn NameTable>,
}

impl Line<'_> {
    // A missing operand is an error, not the end of a sequence: no `Iterator`.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Token, String> {
        self.tokens.next().ok_or_else(|| "a missing operand".to_owned())
    }

    /// The next token, if it is a word, without reading it.
    pub fn peek_word(&mut self) -> Option<String> {
        match self.tokens.peek() {
            Some(Token::Word(word)) => Some(word.clone()),
            _ => None,
        }
    }

    pub fn word(&mut self) -> Result<String, String> {
        match self.next()? {
            Token::Word(word) => Ok(word),
            other => Err(format!("expected a word, found {other:?}")),
        }
    }

    pub fn quoted(&mut self) -> Result<Vec<u8>, String> {
        match self.next()? {
            Token::Quoted(text) => Ok(text),
            other => Err(format!("expected a string, found {other:?}")),
        }
    }

    pub fn number<T: std::str::FromStr>(&mut self, prefix: &str) -> Result<T, String> {
        let word = self.word()?;
        word.strip_prefix(prefix).ok_or_else(|| format!("expected `{prefix}…`, found `{word}`"))?.parse().map_err(|_| format!("a bad number `{word}`"))
    }

    pub fn keyed(&mut self, key: &str) -> Result<bool, String> {
        match self.number::<u8>(&format!("{key}="))? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(format!("`{key}=` is 0 or 1")),
        }
    }

    pub fn optional(&mut self, prefix: &str) -> Result<Option<u16>, String> {
        let word = self.word()?;
        if word == "-" {
            return Ok(None);
        }
        word.strip_prefix(prefix).and_then(|number| number.parse().ok()).map(Some).ok_or_else(|| format!("a bad operand `{word}`"))
    }

    /// A kind: `#id`, a named kind's name, or an anonymous kind's quoted name.
    pub fn kind(&mut self) -> Result<u16, String> {
        match self.next()? {
            Token::Word(word) if word.starts_with('#') => word[1..].parse().map_err(|_| format!("a bad kind `{word}`")),
            Token::Word(word) => self.lookup(&word, true),
            Token::Quoted(text) => self.lookup(&String::from_utf8(text).map_err(|_| "a kind's name is UTF-8")?, false),
            other => Err(format!("expected a kind, found {other:?}")),
        }
    }

    pub fn lookup(&self, name: &str, named: bool) -> Result<u16, String> {
        let names = self.names.ok_or_else(|| format!("kind `{name}` without a grammar"))?;
        names.kind_id(name, named)
    }

    pub fn field(&mut self) -> Result<u16, String> {
        let word = self.word()?;
        if let Some(id) = word.strip_prefix('#') {
            return id.parse().map_err(|_| format!("a bad field `{word}`"));
        }
        let names = self.names.ok_or_else(|| format!("field `{word}` without a grammar"))?;
        names.field_id(&word)
    }

    /// A bracketed list of items read by `item`.
    pub fn list<C: Default + Extend<u16>>(&mut self, mut item: impl FnMut(&mut Self) -> Result<u16, String>) -> Result<C, String> {
        if self.next()? != Token::OpenList {
            return Err("a list opens with `[`".into());
        }
        let mut out = C::default();
        while self.tokens.peek() != Some(&Token::CloseList) {
            if self.tokens.peek().is_none() {
                return Err("a list closes with `]`".into());
            }
            out.extend([item(self)?]);
        }
        self.next()?;
        Ok(out)
    }

    /// The next word, which must be `key`.
    pub fn want(&mut self, key: &str) -> Result<(), String> {
        let word = self.word()?;
        if word == key { Ok(()) } else { Err(format!("expected `{key}`, found `{word}`")) }
    }

    pub fn end(&mut self) -> Result<(), String> {
        match self.tokens.next() {
            None => Ok(()),
            Some(extra) => Err(format!("unexpected {extra:?}")),
        }
    }
}

/// Checks a table row's index: the rows are in order from 0.
pub fn index(line: &mut Line<'_>, count: usize, what: &str) -> Result<(), String> {
    let at: usize = line.number("")?;
    if at != count {
        return Err(format!("{what} {at} out of order (expected {count})"));
    }
    Ok(())
}

/// A class table's half, `lo=HEX` or `hi=HEX`: 16 bytes of hex.
fn table_half(line: &mut Line<'_>, key: &str) -> Result<[u8; 16], String> {
    let word = line.word()?;
    let hex = word.strip_prefix(key).ok_or_else(|| format!("expected `{key}…`, found `{word}`"))?;
    let mut out = [0u8; 16];
    if hex.len() != 32 {
        return Err(format!("a table half is 16 bytes of hex, not `{hex}`"));
    }
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| format!("bad hex `{hex}`"))?;
    }
    Ok(out)
}

fn reading_row(parts: &mut Words, line: &mut Line<'_>) -> Result<(), String> {
    let at: usize = line.number("")?;
    let maps = &mut parts.readings.maps;
    if at == maps.len() {
        maps.push(crate::stream_ir::Reading::default());
    } else if at + 1 != maps.len() {
        return Err(format!("reading {at} out of order (expected {})", maps.len()));
    }
    let r = &mut maps[at];
    if line.peek_word().as_deref() == Some("root") {
        line.next()?;
        if r.root.is_some() {
            return Err(format!("reading {at}: two roots"));
        }
        r.root = Some(match line.word()?.as_str() {
            "gone" => crate::stream_ir::GONE,
            "as" => line.number("#")?,
            w => return Err(format!("a reading's root row is `reading N root gone` or `root as #M`, not `{w}`")),
        });
        return Ok(());
    }
    if line.peek_word().as_deref() == Some("field") {
        line.next()?;
        let f: u16 = line.number("#")?;
        if line.word()? != "as" {
            return Err("a reading's field row is `reading N field #F as #G`".into());
        }
        r.fields.push((f, line.number("#")?));
        return Ok(());
    }
    let k: u16 = line.number("#")?;
    let m = match line.word()?.as_str() {
        "keep" => crate::stream_ir::KEEP,
        "gone" => crate::stream_ir::GONE,
        "as" => line.number("#")?,
        w => return Err(format!("a reading's row is `#K as #M`, `#K gone` or `#K keep`, not `{w}`")),
    };
    r.kinds.push((k, m));
    Ok(())
}

fn switch_row(parts: &mut Words, line: &mut Line<'_>) -> Result<(), String> {
    let at: usize = line.number("")?;
    let target = |line: &mut Line<'_>| -> Result<u16, String> {
        match line.peek_word().as_deref() {
            Some("refuse") => {
                line.next()?;
                Ok(crate::stream_ir::REFUSE)
            }
            _ => line.number("@"),
        }
    };
    if line.peek_word().as_deref() == Some("at") {
        if at != parts.switches.len() {
            return Err(format!("switch {at} out of order (expected {})", parts.switches.len()));
        }
        line.next()?;
        let offset: u8 = line.number("")?;
        if line.word()? != "end" {
            return Err("a switch is `switch N at OFFSET end TARGET`".into());
        }
        let end = target(line)?;
        parts.switches.push(crate::stream_ir::ByteSwitch { end, ..crate::stream_ir::ByteSwitch::refusing(offset) });
        return Ok(());
    }
    if at + 1 != parts.switches.len() {
        return Err(format!("switch {at}'s bytes before its header"));
    }
    if line.peek_word().as_deref() == Some("word") {
        line.next()?;
        let w: u16 = line.number("s")?;
        let t = target(line)?;
        let words = &mut parts.switches[at].words;
        if words.last().is_some_and(|&(x, _)| x >= w) {
            return Err(format!("switch {at}'s words out of order at s{w}"));
        }
        words.push((w, t));
        return Ok(());
    }
    let range = line.word()?;
    let (lo, hi) = range.split_once('-').ok_or_else(|| format!("a byte range is `0xLO-0xHI`, not `{range}`"))?;
    let byte = |x: &str| x.strip_prefix("0x").and_then(|h| u8::from_str_radix(h, 16).ok()).ok_or_else(|| format!("a bad byte `{x}`"));
    let (lo, hi) = (byte(lo)?, byte(hi)?);
    let t = target(line)?;
    for b in lo..=hi {
        parts.switches[at].targets[usize::from(b)] = t;
    }
    Ok(())
}

/// A row of the word program (`Words`): the mode, a string, a label, a long, a switch's or a
/// reading's row, a block program's row, or a word. The matcher's rows (predicates, assertions,
/// directives, the pattern) are the engine's assembler's.
pub fn word_row(parts: &mut Words, line: &mut Line<'_>, keyword: &str) -> Result<(), String> {
    match keyword {
        "mode" => {
            parts.set_mode = line.keyed("set")?;
            parts.tree_sitter_query = line.keyed("query")?;
        }
        "string" => {
            index(line, parts.strings.len(), "string")?;
            parts.strings.push(line.quoted()?);
        }
        "label" => {
            index(line, parts.labels.len(), "label")?;
            parts.labels.push(line.number("s")?);
        }
        "switch" => switch_row(parts, line)?,
        "reading" => reading_row(parts, line)?,
        "ppop" => {
            let s = line.number("s")?;
            if line.peek_word().as_deref() == Some("cpp") {
                line.word()?;
                parts.pp.cpp_ops.push(s);
            } else {
                parts.pp.ops.push(s);
            }
        }
        "ppsuffix" => parts.pp.suffix = true,
        "ppcpp" => parts.pp.cpp = true,
        "rule" => {
            index(line, parts.rules.len(), "rule")?;
            parts.rules.push(line.number("@")?);
        }
        "trial" => {
            index(line, parts.trials.len(), "trial")?;
            parts.trials.push(line.number("@")?);
        }
        "name" => {
            let what = line.word()?;
            match what.as_str() {
                "rule" => {
                    let r = line.number("")?;
                    let n = String::from_utf8(line.quoted()?).map_err(|_| "a name is UTF-8")?;
                    parts.names.rules.push((r, n));
                }
                "kind" => {
                    let k = line.number("#")?;
                    let n = String::from_utf8(line.quoted()?).map_err(|_| "a name is UTF-8")?;
                    parts.names.kinds.push((k, n));
                }
                "field" => {
                    let f = line.number("")?;
                    let n = String::from_utf8(line.quoted()?).map_err(|_| "a name is UTF-8")?;
                    parts.names.fields.push((f, n));
                }
                "token" => {
                    let k = line.number("")?;
                    let n = String::from_utf8(line.quoted()?).map_err(|_| "a name is UTF-8")?;
                    parts.names.tokens.push((k, n));
                }
                "mark" => {
                    let k = line.number("")?;
                    let n = String::from_utf8(line.quoted()?).map_err(|_| "a name is UTF-8")?;
                    parts.names.marks.push((k, n));
                }
                w => return Err(format!("`name {w}`: a name is a rule's, a kind's, a field's, a token's or a mark's")),
            }
        }
        "markword" => {
            let k: u8 = line.number("")?;
            let s: u16 = line.number("s")?;
            if parts.mark_words.last().is_some_and(|&(x, _)| x >= k) {
                return Err(format!("markword {k} out of order"));
            }
            parts.mark_words.push((k, s));
        }
        "markpasses" => {
            let k: u8 = line.number("")?;
            let m: u64 = line.number("")?;
            if parts.mark_passes.last().is_some_and(|&(x, _)| x >= k) {
                return Err(format!("markpasses {k} out of order"));
            }
            parts.mark_passes.push((k, m));
        }
        "markcolumn" => {
            let k: u8 = line.number("")?;
            let c: u8 = line.number("")?;
            if parts.mark_columns.last().is_some_and(|&(x, _)| x >= k) {
                return Err(format!("markcolumn {k} out of order"));
            }
            if !(1..=2).contains(&c) {
                return Err(format!("markcolumn {k} {c}: 1 (deeper) or 2 (shallower)"));
            }
            parts.mark_columns.push((k, c));
        }
        "superclass" => {
            let (s, k) = (line.kind()?, line.kind()?);
            let mut cs = Vec::new();
            while line.tokens.peek().is_some() {
                cs.push(line.kind()?);
            }
            if parts.super_classes.last().is_some_and(|x| (x.0, x.1) >= (s, k)) {
                return Err(format!("superclass #{s} #{k} out of order"));
            }
            if s == 0 || cs.is_empty() || cs.windows(2).any(|w| w[0] >= w[1]) {
                return Err(format!("superclass #{s} #{k}: a slot, then its classes, rising"));
            }
            parts.super_classes.push((s, k, cs));
        }
        "wordkind" => {
            let s: u16 = line.number("s")?;
            let k = line.kind()?;
            if parts.word_kinds.last().is_some_and(|&(x, _)| x >= s) {
                return Err(format!("wordkind s{s} out of order"));
            }
            parts.word_kinds.push((s, k));
        }
        "localcheck" => {
            parts.local_checks.push(local_check(line)?);
        }
        "tokencount" => {
            let at: usize = line.number("")?;
            if at != parts.counts.len() {
                return Err(format!("tokencount {at} out of order"));
            }
            if line.word()? != "max" {
                return Err("tokencount N max M".into());
            }
            parts.counts.push(line.number("")?);
        }
        "tokenmark" | "gappattern" | "recover" => {
            // `recover at|past [first]`: a resume point's pattern (`Words::recover`), its elements a token mark's.
            let recover = keyword == "recover";
            let (order, past, first): (u8, bool, bool) = if recover {
                let past = match line.word()?.as_str() {
                    "at" => false,
                    "past" => true,
                    w => return Err(format!("recover at|past, not `{w}`")),
                };
                let first = line.peek_word().as_deref() == Some("first");
                if first {
                    line.word()?;
                }
                (0, past, first)
            } else {
                (line.number("")?, false, false)
            };
            let gap = keyword == "gappattern";
            let list = if gap { &parts.gap_patterns } else { &parts.token_marks };
            // A mark's entries share its order (`program::patterns_hold`).
            if !recover && list.last().is_some_and(|m| m.order > order) {
                return Err(format!("{keyword} {order} out of order"));
            }
            let mut elems: Vec<crate::program::TokenElem> = Vec::new();
            // Whose words and keywords follow: the element's (0), a run's depth's side's
            // (`program::Nest`, 1), a run's `ending`'s (2).
            let mut part = 0u8;
            let refuses = line.peek_word().as_deref() == Some("refuses");
            if refuses {
                line.word()?;
            }
            let unless = line.peek_word().as_deref() == Some("unless");
            if unless {
                line.word()?;
            }
            while let Some(w) = line.peek_word() {
                line.word()?;
                // `o` and an offset; `open…` is a depth's side.
                if let Some(o) = w.strip_prefix('o').filter(|_| !w.starts_with("open")) {
                    let offset = o.parse().map_err(|_| format!("a bad offset `{w}`"))?;
                    let k = line.word()?;
                    let kinds = k.strip_prefix('k').and_then(|h| u64::from_str_radix(h, 16).ok()).ok_or_else(|| format!("a bad kind set `{k}`"))?;
                    elems.push(crate::program::TokenElem { offset, kinds, ..Default::default() });
                    part = 0;
                } else if w == "ending" {
                    let k = line.word()?;
                    let kinds = k.strip_prefix('k').and_then(|h| u64::from_str_radix(h, 16).ok()).ok_or_else(|| format!("a bad kind set `{k}`"))?;
                    let el = elems.last_mut().ok_or("an `ending` before its run")?;
                    el.ending = Some(Box::new(crate::program::TokenElem { offset: el.offset, kinds, ..Default::default() }));
                    part = 2;
                } else if let Some((open, c)) = w.strip_prefix("open").map(|c| (true, c)).or_else(|| w.strip_prefix("close").map(|c| (false, c))) {
                    let counter: u8 = c.parse().map_err(|_| format!("a bad depth `{w}`"))?;
                    let k = line.word()?;
                    let kinds = k.strip_prefix('k').and_then(|h| u64::from_str_radix(h, 16).ok()).ok_or_else(|| format!("a bad kind set `{k}`"))?;
                    let el = elems.last_mut().ok_or("a depth before its run")?;
                    let test = crate::program::TokenElem { offset: el.offset, kinds, ..Default::default() };
                    el.nests.push(crate::program::Nest { counter, open, test });
                    part = 1;
                } else if w == "not" {
                    elems.last_mut().ok_or("a `not` before its element")?.not = true;
                } else if w == "end" {
                    elems.last_mut().ok_or("an `end` before its element")?.end = true;
                } else if w == "run" {
                    elems.last_mut().ok_or("a `run` before its element")?.run = true;
                } else if w == "since" {
                    elems.last_mut().ok_or("a `since` before its element")?.since = true;
                } else if let Some(t) = w.strip_prefix("reads") {
                    let t: u16 = t.parse().map_err(|_| format!("a bad trial read `{w}`"))?;
                    elems.last_mut().ok_or("a trial read before its element")?.reads = t;
                } else if let Some(t) = w.strip_prefix("keeps") {
                    let t: u8 = t.parse().map_err(|_| format!("a bad kept mark `{w}`"))?;
                    elems.last_mut().ok_or("a kept mark before its element")?.keeps = t;
                } else if let Some(h) = w.strip_prefix('r') {
                    // A kind of a shared first byte: its rows' start's mark bits (`TokenElem::rows`).
                    let bits = u32::from_str_radix(h, 16).map_err(|_| format!("a bad row mark set `{w}`"))?;
                    let el = elems.last_mut().ok_or("a row mark set before its element")?;
                    match part {
                        1 => el.nests.last_mut().ok_or("a depth's row marks")?.test.rows = bits,
                        2 => el.ending.as_mut().ok_or("an ending's row marks")?.rows = bits,
                        _ => el.rows = bits,
                    }
                } else if let Some(h) = w.strip_prefix("whole") {
                    let bits = u8::from_str_radix(h, 16).map_err(|_| format!("a bad `whole` `{w}`"))?;
                    elems.last_mut().ok_or("a `whole` before its run")?.whole = bits;
                } else if let Some(h) = w.strip_prefix('w') {
                    let bits = u32::from_str_radix(h, 16).map_err(|_| format!("a bad `without` `{w}`"))?;
                    elems.last_mut().ok_or("a `without` before its element")?.without = bits;
                } else if let Some(h) = w.strip_prefix('h') {
                    let bits = u32::from_str_radix(h, 16).map_err(|_| format!("a bad `with` `{w}`"))?;
                    elems.last_mut().ok_or("a `with` before its element")?.with = bits;
                } else if let Some(h) = w.strip_prefix('f') {
                    let words: Vec<u64> = h.split('.').map(|x| u64::from_str_radix(x, 16)).collect::<Result<_, _>>().map_err(|_| format!("a bad `starting` `{w}`"))?;
                    let first: [u64; 4] = words.try_into().map_err(|_| format!("a bad `starting` `{w}`"))?;
                    elems.last_mut().ok_or("a `starting` before its element")?.first = first;
                } else if let Some(s) = w.strip_prefix('s') {
                    let s: u16 = s.parse().map_err(|_| format!("a bad word `{w}`"))?;
                    let el = elems.last_mut().ok_or("a word before its element")?;
                    match part {
                        1 => el.nests.last_mut().ok_or("a depth's word")?.test.words.push(s),
                        2 => el.ending.as_mut().ok_or("an ending's word")?.words.push(s),
                        _ => el.words.push(s),
                    }
                } else if let Some(s) = w.strip_prefix('x') {
                    let s: u16 = s.parse().map_err(|_| format!("a bad keyword `{w}`"))?;
                    let el = elems.last_mut().ok_or("a keyword before its element")?;
                    match part {
                        1 => el.nests.last_mut().ok_or("a depth's keyword")?.test.except.push(s),
                        2 => el.ending.as_mut().ok_or("an ending's keyword")?.except.push(s),
                        _ => el.except.push(s),
                    }
                } else {
                    return Err(format!("a bad token mark's part `{w}`"));
                }
            }
            if recover {
                if refuses || unless {
                    return Err("recover: no `refuses` or `unless`".into());
                }
                parts.recover.push(crate::program::Recover { past, first, elems });
                return Ok(());
            }
            let m = crate::program::TokenMark { order, elems, refuses, unless };
            if gap {
                parts.gap_patterns.push(m);
            } else {
                parts.token_marks.push(m);
            }
        }
        "tokenextra" => {
            let b: u8 = line.number("b")?;
            let k = line.kind()?;
            if parts.extras.last().is_some_and(|&(x, _)| x >= b) {
                return Err(format!("tokenextra b{b} out of order"));
            }
            parts.extras.push((b, k));
        }
        "extra" => {
            let k: u16 = line.number("#")?;
            parts.readings.extras.push(k);
        }
        "long" => {
            index(line, parts.longs.len(), "long")?;
            parts.longs.push(line.number("")?);
        }
        "block" => {
            // `block N %i = op …`, `block N output %v` or `block N extract %v`: program N's rows
            // in order (tables, operations, outputs, extracts), a new
            // program at the next index.
            let at: usize = line.number("")?;
            if at == parts.block_programs.len() {
                parts.block_programs.push(crate::block::BlockProgram::default());
            } else if at + 1 != parts.block_programs.len() {
                return Err(format!("block {at} out of order (expected {})", parts.block_programs.len()));
            }
            let program = parts.block_programs.last_mut().expect("pushed");
            let first = line.word()?;
            if first == "output" {
                if !program.extracts.is_empty() || !program.totals.is_empty() || !program.masks.is_empty() {
                    return Err(format!("block {at} output after an extract or a total"));
                }
                program.outputs.push(line.number("%")?);
                // `output %v delay d`: its own delay; recorded for every output once one has one
                // (`u8::MAX` until the program's delay is read).
                let own = if line.peek_word().as_deref() == Some("delay") {
                    line.word()?;
                    let d: u64 = line.number("")?;
                    Some(u8::try_from(d).map_err(|_| format!("block {at} output delay {d} is more than 63"))?)
                } else {
                    None
                };
                if own.is_some() || !program.output_delays.is_empty() {
                    let k = program.outputs.len() - 1;
                    program.output_delays.resize(k, u8::MAX);
                    program.output_delays.push(own.unwrap_or(u8::MAX));
                }
            } else if first == "rows" {
                // `block N rows C P S`: a row program, before its operations.
                if !program.ops.is_empty() || program.rows.is_some() {
                    return Err(format!("block {at} rows after the operations"));
                }
                let (columns, params, sets): (u16, u16, u16) = (line.number("")?, line.number("")?, line.number("")?);
                program.rows = Some(crate::block::RowShape { columns, params, sets });
            } else if first == "delay" {
                // `block N delay D`: the outputs are D bytes late (`crate::block::BlockProgram::delay`).
                let d: u64 = line.number("")?;
                program.delay = u8::try_from(d).map_err(|_| format!("block {at} delay {d} is more than 63"))?;
            } else if first == "rounds" {
                // `block N rounds %c %n …`: a fixed point's carries, each with its next, after
                // the operations.
                if !program.outputs.is_empty() {
                    return Err(format!("block {at} rounds after an output"));
                }
                let mut group = Vec::new();
                while line.peek_word().is_some() {
                    let c: u64 = line.number("%")?;
                    let x: u64 = line.number("%")?;
                    let value = |v: u64| u16::try_from(v).map_err(|_| format!("block {at} rounds value %{v} too large"));
                    group.push((value(c)?, value(x)?));
                }
                if group.is_empty() {
                    return Err(format!("block {at} rounds with no carry"));
                }
                program.rounds.push(group);
            } else if first == "region" {
                // `block N region G %opener %closer %open %fill B [outside] [else %e M] [or %c M]
                // [after MASK]`: a
                // kind of a walk of rounds group G (`crate::block::Walk`), kinds in order.
                let group: u16 = line.number("")?;
                let (opener, closer, open, fill): (u16, u16, u16, u16) = (line.number("%")?, line.number("%")?, line.number("%")?, line.number("%")?);
                let bytes: u8 = line.number("")?;
                let (mut outside, mut empty, mut or, mut after, mut resumes, mut opens) = (false, None, None, 0u32, false, 1u8);
                while let Some(w) = line.peek_word() {
                    if w == "outside" {
                        line.word()?;
                        outside = true;
                    } else if w == "else" {
                        line.word()?;
                        empty = Some((line.number("%")?, line.number("")?));
                    } else if w == "or" {
                        line.word()?;
                        or = Some((line.number("%")?, line.number("")?));
                    } else if w == "after" {
                        line.word()?;
                        after = line.number("")?;
                    } else if w == "resumes" {
                        line.word()?;
                        resumes = true;
                    } else if w == "opens" {
                        line.word()?;
                        opens = line.number("")?;
                    } else {
                        return Err(format!("block {at} region: `outside`, `else %e M`, `or %c M`, `after MASK [resumes]` or `opens N`, not {w}"));
                    }
                }
                let kind = crate::block::WalkKind { opener, opens, closer, open, fill, bytes, outside, empty, or, after, resumes };
                match program.walks.last_mut() {
                    Some(w) if w.group == group => w.kinds.push(kind),
                    _ => {
                        let hidden = program.rounds.get(usize::from(group)).and_then(|g| g.first()).ok_or(format!("block {at} region of no rounds group {group}"))?.0;
                        program.walks.push(crate::block::Walk { group, hidden, kinds: vec![kind], level: None })
                    }
                }
            } else if first == "level" {
                // `block N level G %opens %closes MAX %deep [nest N %d0 %d1]`: the level of rounds
                // group G's walk (`crate::block::Level`), after its kinds.
                let group: u16 = line.number("")?;
                let (opens, closes): (u16, u16) = (line.number("%")?, line.number("%")?);
                let max: u8 = line.number("")?;
                let deep: u16 = line.number("%")?;
                let (mut nest, mut depths) = (1u8, None);
                if line.peek_word().as_deref() == Some("nest") {
                    line.word()?;
                    nest = line.number("")?;
                    depths = Some((line.number("%")?, line.number("%")?));
                }
                match program.walks.last_mut() {
                    Some(w) if w.group == group && w.level.is_none() => w.level = Some(crate::block::Level { opens, closes, max, deep, nest, depths }),
                    _ => return Err(format!("block {at} level of no walk of group {group} before it")),
                }
            } else if first == "extract" {
                program.extracts.push(line.number("%")?);
            } else if first == "total" {
                program.totals.push(line.number("%")?);
            } else if first == "mask" {
                program.masks.push(line.number("%")?);
            } else if first == "newlines" {
                let (v, k): (u16, usize) = (line.number("%")?, line.number("")?);
                program.newlines = Some((v, rerail_tape_format::newlines::Terminators::of_index(k).ok_or(format!("block {at} line ends of no terminators {k}"))?));
            } else if first == "records" {
                let (starts, lasts): (u16, u16) = (line.number("")?, line.number("")?);
                let kinds = line.word()?;
                let hex = kinds.strip_prefix("kinds=").ok_or("`records S L kinds=…`")?;
                let kinds: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)).collect::<Result<_, _>>().map_err(|_| "a bad kind")?;
                program.records = Some(crate::records::Records { starts, lasts, kinds, words: Vec::new(), marks: Vec::new(), ends: Vec::new(), rules: Vec::new(), skip: None, gaps: 0, extra: None, kind_rows: None, untaken: rerail_blocks::vector::Vector::new(), unless: Vec::new(), unplaced: 0, checks: Vec::new(), readers: Vec::new(), retags: Vec::new(), nexts: Vec::new(), tested_only: 0, alone: 0, read: 0, blanks: Vec::new(), own: 0, check_masks: rerail_blocks::vector::Vector::new(), prefix: Vec::new(), gap: None });
            } else if first == "word" {
                let r = program.records.as_mut().ok_or(format!("block {at} word before its records"))?;
                r.words.push(line.quoted()?);
            } else if first == "recgap" {
                let r = program
                    .records
                    .as_mut()
                    .ok_or(format!("block {at} recgap before its records"))?;
                r.gap = Some(line.number("")?);
            } else if first == "recends" {
                let r = program.records.as_mut().ok_or(format!("block {at} recends before its records"))?;
                let hex = line.word()?;
                r.ends = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)).collect::<Result<_, _>>().map_err(|_| "a bad end rule")?;
            } else if first == "recrule" {
                let r = program.records.as_mut().ok_or(format!("block {at} recrule before its records"))?;
                let how = line.word()?;
                let o: u16 = line.number("")?;
                r.rules.push(match how.as_str() {
                    "run" => crate::records::EndRule::Run(o),
                    "pair" => crate::records::EndRule::Pair(o),
                    "last" => crate::records::EndRule::Last(o),
                    "read" => crate::records::EndRule::Read(o),
                    "next" => crate::records::EndRule::Next(o),
                    w => return Err(format!("block {at} recrule: `run`, `pair`, `last`, `read` or `next`, not {w}")),
                });
            } else if first == "recnext" {
                // `recnext ROWS`: an `EndRule::Next`'s table's rows, a byte a first byte.
                let r = program.records.as_mut().ok_or(format!("block {at} recnext before its records"))?;
                let hex = line.word()?;
                let row = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)).collect::<Result<Vec<u8>, _>>().map_err(|_| "a bad pair row")?;
                r.nexts.push(crate::records::PairTable { row, sets: rerail_blocks::vector::Vector::new(), thirds: rerail_blocks::vector::Vector::new() });
            } else if first == "recpairs" {
                // `recpairs W0 W1 W2 W3`: a set of the last table's (`PairTable::sets`).
                let r = program.records.as_mut().ok_or(format!("block {at} recpairs before its records"))?;
                let set = [line.number("")?, line.number("")?, line.number("")?, line.number("")?];
                r.nexts.last_mut().ok_or(format!("block {at} recpairs before its table"))?.sets.push(set);
            } else if first == "recthird" {
                // `recthird ABC`: a triple of the last table's (`PairTable::thirds`), in hex.
                let r = program.records.as_mut().ok_or(format!("block {at} recthird before its records"))?;
                let hex = line.word()?;
                let b = |i: usize| hex.get(2 * i..2 * i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).ok_or("a bad triple");
                let t = [b(0)?, b(1)?, b(2)?];
                r.nexts.last_mut().ok_or(format!("block {at} recthird before its table"))?.thirds.push(t);
            } else if first == "recreader" {
                let r = program.records.as_mut().ok_or(format!("block {at} recreader before its records"))?;
                let other: u8 = line.number("")?;
                let retag = match line.word() {
                    Ok(w) if w == "retag" => Some((line.number("")?, line.number("")?)),
                    _ => None,
                };
                r.readers.push(crate::records::Reader { arms: Vec::new(), other, retag, parts: Vec::new(), content: None, closers: Vec::new(), split: crate::records::Split::Tier1, quiet: false, resumes: false, nest: None, open_last: None });
            } else if first == "recretag" {
                let r = program.records.as_mut().ok_or(format!("block {at} recretag before its records"))?;
                let (o, kind, marks): (u16, u8, u32) = (line.number("")?, line.number("")?, line.number("")?);
                let (mut part, mut first) = (false, [0u64; 4]);
                while let Ok(w) = line.word() {
                    match w.as_str() {
                        "part" => part = true,
                        "first" => {
                            for x in &mut first {
                                *x = u64::from_str_radix(&line.word()?, 16).map_err(|e| format!("block {at} recretag first: {e}"))?;
                            }
                        }
                        w => return Err(format!("block {at} recretag: `part` or `first`, not {w}")),
                    }
                }
                r.retags.push(crate::records::Retag { o, kind, marks, part, first });
            } else if first == "recarm" {
                let r = program.records.as_mut().ok_or(format!("block {at} recarm before its records"))?;
                let k: usize = line.number("")?;
                let (opener, closer): (u16, u16) = (line.number("")?, line.number("")?);
                let off: i8 = line.number("")?;
                let none = match line.word()?.as_str() {
                    "refuse" => crate::records::ReadNone::Refuse,
                    "end" => crate::records::ReadNone::End,
                    w if w.starts_with("bad") => crate::records::ReadNone::Bad(w["bad".len()..].parse().map_err(|_| format!("block {at} recarm: `badK`, not {w}"))?),
                    w => crate::records::ReadNone::Bytes(w.strip_prefix("bytes").and_then(|m| m.parse().ok()).ok_or(format!("block {at} recarm: `refuse`, `end`, `bytesM` or `badK`, not {w}"))?),
                };
                let (mut retag, mut last, mut template) = (None, None, None);
                while let Ok(w) = line.word() {
                    match w.as_str() {
                        "retag" => retag = Some((line.number("")?, line.number("")?)),
                        "last" => last = Some(line.number("")?),
                        "template" => template = Some(line.number("")?),
                        w => return Err(format!("block {at} recarm: `retag`, `last` or `template`, not {w}")),
                    }
                }
                let rd = r.readers.get_mut(k).ok_or(format!("block {at} recarm {k}: no such reader"))?;
                rd.arms.push(crate::records::ReadArm { opener, closer, off, last, none, retag, template });
            } else if first == "recpart" {
                // `recpart K START BYTES [last O] [kind K]`: a part of reader K's region (`Reader::parts`).
                let r = program.records.as_mut().ok_or(format!("block {at} recpart before its records"))?;
                let k: usize = line.number("")?;
                let (start, bytes): (u16, u8) = (line.number("")?, line.number("")?);
                let (mut last, mut kind) = (None, None);
                while let Ok(w) = line.word() {
                    match w.as_str() {
                        "last" => last = Some(line.number("")?),
                        "kind" => kind = Some(line.number("")?),
                        w => return Err(format!("block {at} recpart: `last` or `kind`, not {w}")),
                    }
                }
                let rd = r.readers.get_mut(k).ok_or(format!("block {at} recpart {k}: no such reader"))?;
                rd.parts.push(crate::records::ReadPart { start, bytes, last, kind });
            } else if first == "reccontent" {
                // `reccontent K KIND`: reader K's content's own kind (`Reader::content`).
                let r = program.records.as_mut().ok_or(format!("block {at} reccontent before its records"))?;
                let k: usize = line.number("")?;
                let kind: u8 = line.number("")?;
                r.readers.get_mut(k).ok_or(format!("block {at} reccontent {k}: no such reader"))?.content = Some(kind);
            } else if first == "recclose" {
                // `recclose K BYTE KIND`: reader K's closer at BYTE has its own kind (`Reader::closers`).
                let r = program.records.as_mut().ok_or(format!("block {at} recclose before its records"))?;
                let k: usize = line.number("")?;
                let (b, kind): (u8, u8) = (line.number("")?, line.number("")?);
                r.readers.get_mut(k).ok_or(format!("block {at} recclose {k}: no such reader"))?.closers.push((b, kind));
            } else if first == "recresumes" {
                // `recresumes K`: reader K's regions resume a token's (`Reader::resumes`).
                let r = program.records.as_mut().ok_or(format!("block {at} recresumes before its records"))?;
                let k: usize = line.number("")?;
                r.readers.get_mut(k).ok_or(format!("block {at} recresumes {k}: no such reader"))?.resumes = true;
            } else if first == "recnest" {
                // `recnest K O0 O1 M`: reader K's depth bits' outputs and how deep templates nest
                // (`Reader::nest`).
                let r = program.records.as_mut().ok_or(format!("block {at} recnest before its records"))?;
                let k: usize = line.number("")?;
                let nest = (line.number("")?, line.number("")?, line.number("")?);
                r.readers.get_mut(k).ok_or(format!("block {at} recnest {k}: no such reader"))?.nest = Some(nest);
            } else if first == "recopen" {
                // `recopen K O`: reader K's opener past its prefix, its first piece's last (`Reader::open_last`).
                let r = program.records.as_mut().ok_or(format!("block {at} recopen before its records"))?;
                let k: usize = line.number("")?;
                let o = line.number("")?;
                r.readers.get_mut(k).ok_or(format!("block {at} recopen {k}: no such reader"))?.open_last = Some(o);
            } else if first == "recquiet" {
                // `recquiet K`: reader K's region holds no mask mark (`Reader::quiet`).
                let r = program.records.as_mut().ok_or(format!("block {at} recquiet before its records"))?;
                let k: usize = line.number("")?;
                r.readers.get_mut(k).ok_or(format!("block {at} recquiet {k}: no such reader"))?.quiet = true;
            } else if first == "recsplit" {
                // `recsplit K tier2`: reader K's parts split by tier 2's token fetch.
                let r = program.records.as_mut().ok_or(format!("block {at} recsplit before its records"))?;
                let k: usize = line.number("")?;
                let rd = r.readers.get_mut(k).ok_or(format!("block {at} recsplit {k}: no such reader"))?;
                rd.split = match line.word()?.as_str() {
                    "tier1" => crate::records::Split::Tier1,
                    "tier2" => crate::records::Split::Tier2,
                    w => return Err(format!("block {at} recsplit: `tier1` or `tier2`, not {w}")),
                };
            } else if first == "recuntaken" {
                let r = program.records.as_mut().ok_or(format!("block {at} recuntaken before its records"))?;
                r.untaken.push(line.number("")?);
            } else if first == "reccheck" {
                let r = program.records.as_mut().ok_or(format!("block {at} reccheck before its records"))?;
                let rule: u8 = line.number("")?;
                let (count, all) = match line.word()?.as_str() {
                    "count" => (true, false),
                    "run" => (false, false),
                    "all" => (false, true),
                    w => return Err(format!("block {at} reccheck: `count`, `run` or `all`, not {w}")),
                };
                let (o, least): (u16, u32) = (line.number("")?, line.number("")?);
                let then = match line.word() {
                    Ok(w) if w == "at" => crate::records::CheckThen::At(line.number("")?),
                    Ok(w) if w == "after" => crate::records::CheckThen::After(line.number("")?),
                    Ok(w) if w == "cut" => crate::records::CheckThen::Cut,
                    _ => crate::records::CheckThen::Escape,
                };
                r.checks.push(crate::records::TokenCheck { rule, count, o, least, then, all });
            } else if first == "recchecked" {
                let r = program.records.as_mut().ok_or(format!("block {at} recchecked before its records"))?;
                r.check_masks.push(line.number("")?);
            } else if first == "rectested" {
                let r = program.records.as_mut().ok_or(format!("block {at} rectested before its records"))?;
                r.tested_only = line.number("")?;
            } else if first == "recalone" {
                let r = program.records.as_mut().ok_or(format!("block {at} recalone before its records"))?;
                r.alone = line.number("")?;
            } else if first == "recread" {
                let r = program.records.as_mut().ok_or(format!("block {at} recread before its records"))?;
                r.read = line.number("")?;
            } else if first == "recown" {
                let r = program.records.as_mut().ok_or(format!("block {at} recown before its records"))?;
                r.own = line.number("")?;
            } else if first == "recblank" {
                let r = program.records.as_mut().ok_or(format!("block {at} recblank before its records"))?;
                let k: u8 = line.number("")?;
                let o: u16 = line.number("")?;
                r.blanks.push((k, o));
            } else if first == "recunplaced" {
                let r = program.records.as_mut().ok_or(format!("block {at} recunplaced before its records"))?;
                r.unplaced = line.number("")?;
            } else if first == "recunless" {
                let r = program.records.as_mut().ok_or(format!("block {at} recunless before its records"))?;
                let (k, w): (u8, u16) = (line.number("")?, line.number("")?);
                r.unless.push((k, w));
            } else if first == "recgaps" {
                let r = program.records.as_mut().ok_or(format!("block {at} recgaps before its records"))?;
                r.gaps = line.number("")?;
            } else if first == "recextra" {
                let r = program.records.as_mut().ok_or(format!("block {at} recextra before its records"))?;
                r.extra = Some(line.number("")?);
            } else if first == "reckindrows" {
                let r = program.records.as_mut().ok_or(format!("block {at} reckindrows before its records"))?;
                r.kind_rows = Some(line.number("")?);
            } else if first == "recskip" {
                let r = program.records.as_mut().ok_or(format!("block {at} recskip before its records"))?;
                r.skip = Some(line.number("")?);
            } else if first == "recprefix" {
                let r = program.records.as_mut().ok_or(format!("block {at} recprefix before its records"))?;
                let k: usize = line.number("")?;
                if !(1..=8).contains(&k) {
                    return Err(format!("block {at} recprefix of {k} bytes: one to eight"));
                }
                r.prefix = (0..k).map(|_| line.number("")).collect::<Result<_, _>>()?;
            } else if first == "recmark" {
                let r = program.records.as_mut().ok_or(format!("block {at} recmark before its records"))?;
                let (o, w): (u16, u16) = (line.number("")?, line.number("")?);
                r.marks.push((o, w));
            } else if first == "table" {
                let t: usize = line.number("")?;
                if t != program.tables.len() || !program.ops.is_empty() {
                    return Err(format!("block {at} table {t} out of order (expected {}, before the operations)", program.tables.len()));
                }
                let lo = table_half(line, "lo=")?;
                let hi = table_half(line, "hi=")?;
                program.tables.push(crate::block::ClassTable { lo, hi });
            } else {
                let value: usize = first.strip_prefix('%').and_then(|v| v.parse().ok()).ok_or_else(|| format!("a bad value `{first}`"))?;
                if value != program.ops.len() || !program.outputs.is_empty() || !program.rounds.is_empty() {
                    return Err(format!("block {at} value %{value} out of order (expected %{})", program.ops.len()));
                }
                if line.word()? != "=" {
                    return Err("a block row is `%i = op …`".into());
                }
                let mut words = Vec::new();
                while line.tokens.peek().is_some() {
                    words.push(line.word()?);
                }
                program.ops.push(crate::block::BlockOp::parse(&words)?);
            }
        }
        pc => {
            let pc: usize = pc.parse().map_err(|_| format!("an unknown row `{pc}`"))?;
            if pc != parts.words.len() {
                return Err(format!("word {pc} out of order (expected {})", parts.words.len()));
            }
            let name = line.word()?;
            let opcode = match OPCODES.iter().find(|(_, mnemonic)| *mnemonic == name) {
                Some((opcode, _)) => *opcode,
                None => name
                    .strip_prefix("OP_")
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                    .ok_or_else(|| format!("an unknown opcode `{name}`"))?,
            };
            let mut mode = 0_u8;
            if let Some(Token::Word(word)) = line.tokens.peek()
                && let Some(value) = word.strip_prefix("m=")
            {
                mode = value.parse().map_err(|_| format!("a bad mode `{word}`"))?;
                line.next()?;
            }
            let prefixed = |line: &mut Line<'_>, prefix: &str| line.number::<u16>(prefix);
            let arg = match operand(opcode, mode) {
                Operand::Target => prefixed(line, "@")?,
                Operand::Label => prefixed(line, "L")?,
                Operand::Predicate => prefixed(line, "P")?,
                Operand::Assert => prefixed(line, "A")?,
                Operand::Kind => line.kind()?,
                Operand::Field => line.field()?,
                Operand::Number => prefixed(line, "")?,
                Operand::String => prefixed(line, "s")?,
                Operand::Switch => prefixed(line, "T")?,
            };
            parts.words.push(word(opcode, mode, arg));
        }
    }
    Ok(())
}

/// A parser's program from `rir` (a Bitlex file's, `bitlex_masks::Compiled::text`), through the
/// verifier: its words are tier 2's, or a lone `STOP` (a lexer's). A matcher's program, a
/// digest or a grammar's names are the engine's assembler's (`rir::assemble`).
pub fn assemble(text: &str) -> Result<Words, String> {
    let mut parts = Words::default();
    let mut header = false;
    for (number, raw) in text.lines().enumerate() {
        let context = |error: String| format!("line {}: {error}", number + 1);
        let tokens = tokens(raw).map_err(context)?;
        let mut line = Line { tokens: tokens.into_iter().peekable(), names: None };
        let Some(first) = line.tokens.next() else { continue };
        let Token::Word(keyword) = first else { return Err(context("a row starts with a word".into())) };
        if !header {
            if keyword != "program" {
                return Err(context("a program starts with `program`".into()));
            }
            if line.word().map_err(context)? != "-" {
                return Err(context("a parser's program has no digest (the engine's assembler checks one)".into()));
            }
            while line.tokens.peek().is_some() {
                let field = line.word().map_err(context)?;
                match field.split_once('=') {
                    Some(("ir", value)) if value == IR.to_string() => {}
                    Some(("grammar", "none")) => {}
                    _ => return Err(context(format!("a parser's program has no header field `{field}`"))),
                }
            }
            header = true;
            continue;
        }
        word_row(&mut parts, &mut line, &keyword).map_err(context)?;
        line.end().map_err(context)?;
    }
    if !header {
        return Err("no program".into());
    }
    validate(&parts).map_err(|error| format!("the verifier refused it: {error:?}"))?;
    Ok(parts)
}

/// A parser's program, verified: its block programs, its labels, and its words, tier 2's
/// (`stream::validate_tier2`) or a lone `STOP`.
pub fn validate(program: &Words) -> Result<(), Error> {
    if program.words.is_empty() || program.words.len() > usize::from(u16::MAX) + 1 {
        return Err(Error::InvalidTarget(0));
    }
    for block in &program.block_programs {
        block.verify()?;
    }
    if program.labels.iter().any(|&label| program.strings.get(usize::from(label)).is_none_or(|s| std::str::from_utf8(s).is_err())) {
        return Err(Error::InvalidOperand(0));
    }
    if program.words.iter().any(|&w| crate::pp_words::is_pp(split(w).0)) {
        return crate::pp_words::validate(program);
    }
    if program.words.iter().any(|&w| crate::stream::is_stream(split(w).0)) {
        return crate::stream::validate_tier2(program);
    }
    if program.words == [word(STOP, 0, 0)] && program.switches.is_empty() {
        return Ok(());
    }
    Err(Error::InvalidOpcode(0))
}

/// The word program's head rows, in the order the assembler reads them: the mode, the
/// strings, the labels, the longs, tier 2's switches and readings.
pub fn head_rows(out: &mut String, program: &Words) {
    let flag = u8::from;
    let _ = writeln!(out, "  mode set={} query={}", flag(program.set_mode), flag(program.tree_sitter_query));
    for (at, string) in program.strings.iter().enumerate() {
        let _ = writeln!(out, "  string {at} {}", quote(string));
    }
    for (at, label) in program.labels.iter().enumerate() {
        let _ = writeln!(out, "  label {at} s{label}");
    }
    for (at, long) in program.longs.iter().enumerate() {
        let _ = writeln!(out, "  long {at} {long}");
    }
    for (at, s) in program.switches.iter().enumerate() {
        switch_rows(out, at, s);
    }
    reading_rows(out, &program.readings);
    crate::rir_text::mark_word_rows(out, &program.mark_words);
    crate::rir_text::mark_pass_rows(out, &program.mark_passes);
    crate::rir_text::mark_column_rows(out, &program.mark_columns);
    crate::rir_text::super_class_rows(out, &program.super_classes);
    crate::rir_text::word_kind_rows(out, &program.word_kinds);
    crate::rir_text::extra_rows(out, &program.extras);
    crate::rir_text::token_mark_rows(out, &program.token_marks);
    crate::rir_text::gap_pattern_rows(out, &program.gap_patterns);
    crate::rir_text::recover_rows(out, &program.recover);
    crate::rir_text::count_rows(out, &program.counts);
    crate::rir_text::local_check_rows(out, &program.local_checks);
    crate::rir_text::rule_rows(out, &program.rules);
    crate::rir_text::trial_rows(out, &program.trials);
    crate::rir_text::name_rows(out, &program.names);
    for s in &program.pp.ops {
        let _ = writeln!(out, "  ppop s{s}");
    }
    for s in &program.pp.cpp_ops {
        let _ = writeln!(out, "  ppop s{s} cpp");
    }
    if program.pp.suffix {
        let _ = writeln!(out, "  ppsuffix");
    }
    if program.pp.cpp {
        let _ = writeln!(out, "  ppcpp");
    }
}

/// Each block program's rows (`block::block_rows`).
pub fn block_programs_rows(out: &mut String, program: &Words) {
    for (at, block) in program.block_programs.iter().enumerate() {
        crate::block::block_rows(out, at, block);
    }
}

/// The words, one row each, with a kind and a field as `kind` and `field` print them (a
/// grammar's names, or `#id`), and a label's name after it.
pub fn word_rows(out: &mut String, program: &Words, kind: &dyn Fn(u16) -> String, field: &dyn Fn(u16) -> String) {
    for (pc, &instruction) in program.words.iter().enumerate() {
        let (opcode, mode, arg) = split(instruction);
        let name = OPCODES.iter().find(|(code, _)| *code == opcode).map(|(_, name)| (*name).to_owned());
        let name = name.unwrap_or_else(|| format!("OP_{opcode:02x}"));
        let _ = write!(out, "  {pc:04} {name}");
        if mode != 0 {
            let _ = write!(out, " m={mode}");
        }
        let _ = match operand(opcode, mode) {
            Operand::Target => write!(out, " @{arg:04}"),
            Operand::Label => write!(out, " L{arg}"),
            Operand::Predicate => write!(out, " P{arg}"),
            Operand::Assert => write!(out, " A{arg}"),
            Operand::Kind => write!(out, " {}", kind(arg)),
            Operand::Field => write!(out, " {}", field(arg)),
            Operand::Number => write!(out, " {arg}"),
            Operand::String => write!(out, " s{arg}"),
            Operand::Switch => write!(out, " T{arg}"),
        };
        if operand(opcode, mode) == Operand::Label
            && let Some(name) = label_name(program, arg)
        {
            let _ = write!(out, "  ; {name}");
        }
        out.push('\n');
    }
}

/// Label `label`'s name: the string it names.
pub fn label_name(program: &Words, label: u16) -> Option<&str> {
    let string = *program.labels.get(usize::from(label))?;
    std::str::from_utf8(program.strings.get(usize::from(string))?).ok()
}

/// A parser's program as `rir` (the inverse of `assemble`): no digest, no grammar, kinds and
/// fields as `#id`. The engine's disassembler (`rir::disassemble`) prints a matcher's program,
/// a digest and a grammar's names.
pub fn disassemble(program: &Words) -> String {
    let mut out = format!("program - ir={IR} grammar=none\n");
    head_rows(&mut out, program);
    block_programs_rows(&mut out, program);
    word_rows(&mut out, program, &|id| format!("#{id}"), &|id| format!("#{id}"));
    out
}

/// A local check's words (`localcheck`, `reclocal`): `mM dD` and its ops.
fn local_check(line: &mut Line<'_>) -> Result<crate::program::LocalCheck, String> {
    use crate::program::LocalOp;
    let token = line.peek_word().as_deref() == Some("t");
    if token {
        line.word()?;
    }
    let mask: u16 = line.number("m")?;
    let delay: u8 = line.number("d")?;
    let back: u8 = if line.peek_word().is_some_and(|w| w.len() > 1 && w.starts_with('r')) { line.number("r")? } else { 0 };
    let mut ops = Vec::new();
            while let Some(w) = line.peek_word() {
                line.word()?;
                let bad = || format!("a bad local op `{w}`");
                let (tag, rest) = w.split_at(1);
                if rest.is_empty() && (tag == "s" || tag == "l" || tag == "e") {
                    ops.push(match tag { "s" => LocalOp::Start, "l" => LocalOp::Last, _ => LocalOp::Ended });
                    continue;
                }
                let nums = |r: &str| -> Result<Vec<u64>, String> { r.split('.').map(|x| u64::from_str_radix(x, if tag == "b" || tag == "c" { 16 } else { 10 }).map_err(|_| bad())).collect() };
                let v = nums(rest)?;
                let two = |v: &[u64]| -> Result<(u16, u16), String> { if v.len() == 2 { Ok((v[0] as u16, v[1] as u16)) } else { Err(bad()) } };
                ops.push(match tag {
                    "b" if v.len() == 4 => LocalOp::Bytes([v[0], v[1], v[2], v[3]]),
                    "c" if v.len() == 1 => LocalOp::Const(v[0]),
                    "w" if v.len() == 1 => LocalOp::Within(v[0] as u8),
                    "n" if v.len() == 1 => LocalOp::Not(v[0] as u16),
                    "a" => { let (a, b) = two(&v)?; LocalOp::And(a, b) }
                    "o" => { let (a, b) = two(&v)?; LocalOp::Or(a, b) }
                    "x" => { let (a, b) = two(&v)?; LocalOp::Xor(a, b) }
                    "m" => { let (a, b) = two(&v)?; LocalOp::AndNot(a, b) }
                    "p" => { let (a, k) = two(&v)?; LocalOp::Prev(a, k as u8) }
                    "f" => { let (a, b) = two(&v)?; LocalOp::Fill(a, b) }
                    _ => return Err(bad()),
                });
            }
            Ok(crate::program::LocalCheck { mask, delay, ops, token, back })
}

#[cfg(test)]
mod opcode_tests {
    /// Every opcode has a number of its own: two words with one number read as whichever the
    /// decoder matches first (SETTLE and the preprocessor's READ were both 0x67 after a merge).
    #[test]
    fn every_opcode_has_its_own_number() {
        let mut seen = std::collections::HashMap::new();
        for &(code, name) in super::OPCODES {
            if let Some(other) = seen.insert(code, name) {
                panic!("{name} and {other} are both {code:#x}");
            }
        }
    }
}
