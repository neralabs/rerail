use rerail_blocks::vector::Vector;
use super::{
    CapturePredicate, Error, LuaItem, LuaMatcher, LuaPattern, LuaRepetition, LuaSetMember,
    TextPredicate,
};
use regex_automata::{
    Input,
    dfa::{Automaton, dense},
    nfa::thompson::{self, State},
    util::{
        look::{Look, LookMatcher},
        primitives::StateID,
    },
};
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaptureProgram {
    Equal {
        left: u16,
        right: u16,
        negated: bool,
        any: bool,
    },
    Text {
        capture: u16,
        value: u16,
        negated: bool,
        any: bool,
    },
    AnyOf {
        capture: u16,
        strings: Vector<u16>,
        negated: bool,
        any: bool,
    },
    Kind {
        capture: u16,
        kinds: Vector<u16>,
        negated: bool,
        any: bool,
        empty_all: bool,
    },
    Contains {
        capture: u16,
        strings: Vector<u16>,
        negated: bool,
        any: bool,
    },
    Relation {
        capture: u16,
        kinds: Vector<u16>,
        ancestor: bool,
        negated: bool,
    },
    SameLine {
        left: u16,
        right: u16,
        negated: bool,
    },
}

impl CaptureProgram {
    pub(super) fn lower(predicate: &CapturePredicate) -> Self {
        match predicate {
            CapturePredicate::Equal {
                left,
                right,
                negated,
                any,
            } => Self::Equal {
                left: *left,
                right: *right,
                negated: *negated,
                any: *any,
            },
            CapturePredicate::Text {
                capture,
                predicate,
                negated,
                any,
            } => Self::Text {
                capture: *capture,
                value: *predicate,
                negated: *negated,
                any: *any,
            },
            CapturePredicate::AnyOf {
                capture,
                strings,
                negated,
                any,
            } => Self::AnyOf {
                capture: *capture,
                strings: strings.clone(),
                negated: *negated,
                any: *any,
            },
            CapturePredicate::Kind {
                capture,
                kind,
                negated,
                any,
            } => Self::Kind {
                capture: *capture,
                kinds: rerail_blocks::vector![*kind],
                negated: *negated,
                any: *any,
                empty_all: false,
            },
            CapturePredicate::Kinds {
                capture,
                kinds,
                negated,
            } => Self::Kind {
                capture: *capture,
                kinds: kinds.clone(),
                negated: *negated,
                any: false,
                empty_all: true,
            },
            CapturePredicate::Contains {
                capture,
                strings,
                negated,
                any,
            } => Self::Contains {
                capture: *capture,
                strings: strings.clone(),
                negated: *negated,
                any: *any,
            },
            CapturePredicate::Relation {
                capture,
                kinds,
                ancestor,
                negated,
            } => Self::Relation {
                capture: *capture,
                kinds: kinds.clone(),
                ancestor: *ancestor,
                negated: *negated,
            },
            CapturePredicate::SameLine {
                left,
                right,
                negated,
            } => Self::SameLine {
                left: *left,
                right: *right,
                negated: *negated,
            },
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValueProgram {
    Equal { string: u16 },
    Prefix { string: u16 },
    Regex(ByteNfa),
    Lua(LuaProgram),
}

impl ValueProgram {
    pub(super) fn maximum_lua_capture_slot(&self) -> u32 {
        match self {
            Self::Lua(program) => program.capture_count,
            _ => 0,
        }
    }

    pub(super) fn lower(predicate: &TextPredicate, strings: &[Vec<u8>]) -> Result<Self, Error> {
        Ok(match predicate {
            TextPredicate::Equal(string) => Self::Equal { string: *string },
            TextPredicate::Prefix(string) => Self::Prefix { string: *string },
            TextPredicate::Regex { source, .. } => Self::Regex(ByteNfa::compile(
                std::str::from_utf8(&strings[usize::from(*source)])
                    .map_err(|_| Error::InvalidOperand(usize::from(*source)))?,
            )?),
            TextPredicate::LuaPattern { compiled, .. } => Self::Lua(LuaProgram::lower(compiled)),
        })
    }

    pub(super) fn canonical_bytes(&self) -> Vec<u8> {
        fn u32_bytes(output: &mut Vec<u8>, value: u32) {
            output.extend_from_slice(&value.to_le_bytes());
        }
        fn matcher(output: &mut Vec<u8>, found: &ValueMatcher) {
            match found {
                ValueMatcher::Any => output.push(0),
                ValueMatcher::Byte(byte) => output.extend([1, *byte]),
                ValueMatcher::Class { class, negated } => {
                    output.extend([2, *class, u8::from(*negated)]);
                }
                ValueMatcher::Set { members, negated } => {
                    output.extend([3, u8::from(*negated)]);
                    u32_bytes(output, members.len() as u32);
                    for member in members {
                        match member {
                            ValueSetMember::Byte(byte) => output.extend([0, *byte]),
                            ValueSetMember::Range(start, end) => {
                                output.extend([1, *start, *end]);
                            }
                            ValueSetMember::Class { class, negated } => {
                                output.extend([2, *class, u8::from(*negated)]);
                            }
                        }
                    }
                }
            }
        }
        let mut output = Vec::new();
        match self {
            Self::Equal { string } => {
                output.push(0);
                output.extend_from_slice(&string.to_le_bytes());
            }
            Self::Prefix { string } => {
                output.push(1);
                output.extend_from_slice(&string.to_le_bytes());
            }
            Self::Regex(program) => {
                output.push(2);
                u32_bytes(&mut output, program.start);
                u32_bytes(&mut output, program.anchored_start);
                u32_bytes(&mut output, program.states.len() as u32);
                for state in &program.states {
                    match state {
                        NfaState::Bytes(ranges) => {
                            output.push(0);
                            u32_bytes(&mut output, ranges.len() as u32);
                            for (start, end, next) in ranges {
                                output.extend([*start, *end]);
                                u32_bytes(&mut output, *next);
                            }
                        }
                        NfaState::Look { kind, next } => {
                            output.push(1);
                            u32_bytes(&mut output, *kind as u32);
                            u32_bytes(&mut output, *next);
                        }
                        NfaState::Split(alternatives) => {
                            output.push(2);
                            u32_bytes(&mut output, alternatives.len() as u32);
                            for alternative in alternatives {
                                u32_bytes(&mut output, *alternative);
                            }
                        }
                        NfaState::Capture { slot, next } => {
                            output.push(3);
                            u32_bytes(&mut output, *slot);
                            u32_bytes(&mut output, *next);
                        }
                        NfaState::Fail => output.push(4),
                        NfaState::Match => output.push(5),
                    }
                }
            }
            Self::Lua(program) => {
                output.extend([
                    3,
                    u8::from(program.anchored),
                    u8::from(program.end_anchored),
                ]);
                u32_bytes(&mut output, program.capture_count);
                u32_bytes(&mut output, program.items.len() as u32);
                for item in &program.items {
                    match item {
                        LuaInstruction::Atom {
                            matcher: found,
                            repetition,
                        } => {
                            output.extend([0, *repetition]);
                            matcher(&mut output, found);
                        }
                        LuaInstruction::Frontier(found) => {
                            output.push(1);
                            matcher(&mut output, found);
                        }
                        LuaInstruction::Balanced { open, close } => {
                            output.extend([2, *open, *close]);
                        }
                        LuaInstruction::CaptureStart(slot) => {
                            output.push(3);
                            u32_bytes(&mut output, *slot);
                        }
                        LuaInstruction::CaptureEnd(slot) => {
                            output.push(4);
                            u32_bytes(&mut output, *slot);
                        }
                        LuaInstruction::PositionCapture(slot) => {
                            output.push(5);
                            u32_bytes(&mut output, *slot);
                        }
                        LuaInstruction::Backreference(slot) => {
                            output.push(6);
                            u32_bytes(&mut output, *slot);
                        }
                    }
                }
            }
        }
        output
    }

    pub fn is_match(
        &self,
        bytes: &[u8],
        strings: &[Vec<u8>],
        work: &mut usize,
    ) -> Result<bool, Error> {
        match self {
            Self::Equal { string } => Ok(bytes == strings[usize::from(*string)]),
            Self::Prefix { string } => Ok(bytes.starts_with(&strings[usize::from(*string)])),
            Self::Regex(program) => program.is_match_with_work(bytes, work, &LookMatcher::new()),
            Self::Lua(program) => program.is_match(bytes, work),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LuaProgram {
    pub anchored: bool,
    pub end_anchored: bool,
    pub capture_count: u32,
    pub items: Vec<LuaInstruction>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LuaInstruction {
    Atom {
        matcher: ValueMatcher,
        repetition: u8,
    },
    Frontier(ValueMatcher),
    Balanced {
        open: u8,
        close: u8,
    },
    CaptureStart(u32),
    CaptureEnd(u32),
    PositionCapture(u32),
    Backreference(u32),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValueMatcher {
    Any,
    Byte(u8),
    Class {
        class: u8,
        negated: bool,
    },
    Set {
        members: Vec<ValueSetMember>,
        negated: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValueSetMember {
    Byte(u8),
    Range(u8, u8),
    Class { class: u8, negated: bool },
}

impl ValueMatcher {
    fn class_matches(class: u8, byte: u8) -> bool {
        match class.to_ascii_lowercase() {
            b'a' => byte.is_ascii_alphabetic(),
            b'c' => byte.is_ascii_control(),
            b'd' => byte.is_ascii_digit(),
            b'g' => byte.is_ascii_graphic(),
            b'l' => byte.is_ascii_lowercase(),
            b'p' => byte.is_ascii_punctuation(),
            b's' => byte.is_ascii_whitespace(),
            b'u' => byte.is_ascii_uppercase(),
            b'w' => byte.is_ascii_alphanumeric(),
            b'x' => byte.is_ascii_hexdigit(),
            b'z' => byte == 0,
            _ => false,
        }
    }

    pub fn matches(&self, byte: u8) -> bool {
        match self {
            Self::Any => true,
            Self::Byte(expected) => byte == *expected,
            Self::Class { class, negated } => Self::class_matches(*class, byte) != *negated,
            Self::Set { members, negated } => {
                let found = members.iter().any(|member| match member {
                    ValueSetMember::Byte(expected) => byte == *expected,
                    ValueSetMember::Range(start, end) => (*start..=*end).contains(&byte),
                    ValueSetMember::Class { class, negated } => {
                        Self::class_matches(*class, byte) != *negated
                    }
                });
                found != *negated
            }
        }
    }
}

#[derive(Clone)]
enum ValueCapture {
    Open(usize),
    Range(std::ops::Range<usize>),
    Position,
}

impl LuaProgram {
    fn lower(pattern: &LuaPattern) -> Self {
        let matcher = |matcher: &LuaMatcher| match matcher {
            LuaMatcher::Any => ValueMatcher::Any,
            LuaMatcher::Byte(byte) => ValueMatcher::Byte(*byte),
            LuaMatcher::Class { class, negated } => ValueMatcher::Class {
                class: *class,
                negated: *negated,
            },
            LuaMatcher::Set { members, negated } => ValueMatcher::Set {
                members: members
                    .iter()
                    .map(|member| match member {
                        LuaSetMember::Byte(byte) => ValueSetMember::Byte(*byte),
                        LuaSetMember::Range(start, end) => ValueSetMember::Range(*start, *end),
                        LuaSetMember::Class { class, negated } => ValueSetMember::Class {
                            class: *class,
                            negated: *negated,
                        },
                    })
                    .collect(),
                negated: *negated,
            },
        };
        let items = pattern
            .items
            .iter()
            .map(|item| match item {
                LuaItem::Atom {
                    matcher: found,
                    repetition,
                } => LuaInstruction::Atom {
                    matcher: matcher(found),
                    repetition: match repetition {
                        LuaRepetition::One => 0,
                        LuaRepetition::Optional => 1,
                        LuaRepetition::ZeroOrMore { greedy: true } => 2,
                        LuaRepetition::ZeroOrMore { greedy: false } => 3,
                        LuaRepetition::OneOrMore => 4,
                    },
                },
                LuaItem::Frontier(found) => LuaInstruction::Frontier(matcher(found)),
                LuaItem::Balanced { open, close } => LuaInstruction::Balanced {
                    open: *open,
                    close: *close,
                },
                LuaItem::CaptureStart(slot) => LuaInstruction::CaptureStart(*slot as u32),
                LuaItem::CaptureEnd(slot) => LuaInstruction::CaptureEnd(*slot as u32),
                LuaItem::PositionCapture(slot) => LuaInstruction::PositionCapture(*slot as u32),
                LuaItem::Backreference(slot) => LuaInstruction::Backreference(*slot as u32),
            })
            .collect();
        Self {
            anchored: pattern.anchored,
            end_anchored: pattern.end_anchored,
            capture_count: pattern.capture_count as u32,
            items,
        }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn test_work_count(&self, bytes: &[u8]) -> (Result<bool, Error>, usize) {
        let mut work = 0;
        let result = self.is_match(bytes, &mut work);
        (result, work)
    }

    /// Exercise the shared CPU work counter with exactly `remaining` steps available.
    #[cfg(all(any(test, feature = "test-hooks"), any(target_os = "macos", target_os = "linux", windows)))]
    pub fn test_match_with_budget(
        &self,
        bytes: &[u8],
        remaining: usize,
    ) -> (Result<bool, Error>, usize) {
        let Some(initial) = super::MAX_STEPS_PER_PATH.checked_sub(remaining) else {
            return (Err(Error::InvalidAnchor), 0);
        };
        let mut work = initial;
        let result = self.is_match(bytes, &mut work);
        (result, work - initial)
    }

    fn is_match(&self, bytes: &[u8], work: &mut usize) -> Result<bool, Error> {
        fn suffix(
            program: &LuaProgram,
            item: usize,
            bytes: &[u8],
            at: usize,
            captures: Vec<Option<ValueCapture>>,
            work: &mut usize,
        ) -> Result<bool, Error> {
            *work += 1;
            if *work > super::MAX_STEPS_PER_PATH {
                return Err(Error::WorkLimit);
            }
            let Some(current) = program.items.get(item) else {
                return Ok(!program.end_anchored || at == bytes.len());
            };
            match current {
                LuaInstruction::Atom {
                    matcher,
                    repetition,
                } => {
                    let available = bytes[at..]
                        .iter()
                        .take_while(|byte| matcher.matches(**byte))
                        .count();
                    let (minimum, maximum, greedy) = match repetition {
                        0 => (1, 1, true),
                        1 => (0, available.min(1), true),
                        2 => (0, available, true),
                        3 => (0, available, false),
                        4 => (1, available, true),
                        _ => return Err(Error::InvalidOperand(item)),
                    };
                    if available < minimum {
                        return Ok(false);
                    }
                    let counts: Box<dyn Iterator<Item = usize>> = if greedy {
                        Box::new((minimum..=maximum).rev())
                    } else {
                        Box::new(minimum..=maximum)
                    };
                    for count in counts {
                        if suffix(program, item + 1, bytes, at + count, captures.clone(), work)? {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                }
                LuaInstruction::Frontier(set) => {
                    let previous = at.checked_sub(1).map_or(0, |index| bytes[index]);
                    let current = bytes.get(at).copied().unwrap_or(0);
                    if !set.matches(previous) && set.matches(current) {
                        suffix(program, item + 1, bytes, at, captures, work)
                    } else {
                        Ok(false)
                    }
                }
                LuaInstruction::Balanced { open, close } => {
                    if bytes.get(at) != Some(open) {
                        return Ok(false);
                    }
                    let mut depth = 1_usize;
                    let mut end = at + 1;
                    while let Some(byte) = bytes.get(end) {
                        *work += 1;
                        if *work > super::MAX_STEPS_PER_PATH {
                            return Err(Error::WorkLimit);
                        }
                        if byte == open {
                            depth += 1;
                        } else if byte == close {
                            depth -= 1;
                            if depth == 0 {
                                return suffix(program, item + 1, bytes, end + 1, captures, work);
                            }
                        }
                        end += 1;
                    }
                    Ok(false)
                }
                LuaInstruction::CaptureStart(slot) => {
                    let mut captures = captures;
                    captures[*slot as usize] = Some(ValueCapture::Open(at));
                    suffix(program, item + 1, bytes, at, captures, work)
                }
                LuaInstruction::CaptureEnd(slot) => {
                    let mut captures = captures;
                    let Some(ValueCapture::Open(start)) = captures[*slot as usize] else {
                        return Ok(false);
                    };
                    captures[*slot as usize] = Some(ValueCapture::Range(start..at));
                    suffix(program, item + 1, bytes, at, captures, work)
                }
                LuaInstruction::PositionCapture(slot) => {
                    let mut captures = captures;
                    captures[*slot as usize] = Some(ValueCapture::Position);
                    suffix(program, item + 1, bytes, at, captures, work)
                }
                LuaInstruction::Backreference(slot) => {
                    let Some(Some(ValueCapture::Range(range))) = captures.get(*slot as usize)
                    else {
                        return Ok(false);
                    };
                    let expected = &bytes[range.clone()];
                    let Some(end) = at.checked_add(expected.len()) else {
                        return Ok(false);
                    };
                    if bytes.get(at..end) == Some(expected) {
                        suffix(program, item + 1, bytes, end, captures, work)
                    } else {
                        Ok(false)
                    }
                }
            }
        }
        let starts: Box<dyn Iterator<Item = usize>> = if self.anchored {
            Box::new(std::iter::once(0))
        } else {
            Box::new(0..=bytes.len())
        };
        for at in starts {
            if suffix(
                self,
                0,
                bytes,
                at,
                vec![None; self.capture_count as usize],
                work,
            )? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ByteDfa {
    start: u32,
    transitions: Vector<[u32; 256]>,
    eoi: Vector<u32>,
    matches: Vec<bool>,
    dead: Vec<bool>,
    quit: Vec<bool>,
}

impl ByteDfa {
    pub(super) fn compile(source: &str) -> Result<Self, Error> {
        let dfa = dense::Builder::new()
            .configure(dense::Config::new().unicode_word_boundary(true))
            .build(source)
            .map_err(|_| Error::UnsupportedPattern)?;
        let start = dfa
            .start_state_forward(&Input::new(b""))
            .map_err(|_| Error::UnsupportedPattern)?;
        let mut indexes = HashMap::<StateID, u32>::new();
        let mut queue = VecDeque::new();
        indexes.insert(start, 0);
        queue.push_back(start);
        let mut transitions = rerail_blocks::vector::Vector::new();
        let mut eoi = rerail_blocks::vector::Vector::new();
        let mut matches = Vec::new();
        let mut dead = Vec::new();
        let mut quit = Vec::new();
        while let Some(state) = queue.pop_front() {
            let index = indexes[&state] as usize;
            debug_assert_eq!(index, transitions.len());
            let mut row = [0_u32; 256];
            for (byte, target) in row.iter_mut().zip(0_u8..=u8::MAX) {
                let next = dfa.next_state(state, target);
                *byte = Self::intern(next, &mut indexes, &mut queue);
            }
            let next_eoi = dfa.next_eoi_state(state);
            transitions.push(row);
            eoi.push(Self::intern(next_eoi, &mut indexes, &mut queue));
            matches.push(dfa.is_match_state(state));
            dead.push(dfa.is_dead_state(state));
            quit.push(dfa.is_quit_state(state));
        }
        Ok(Self {
            start: 0,
            transitions,
            eoi,
            matches,
            dead,
            quit,
        })
    }

    fn intern(
        state: StateID,
        indexes: &mut HashMap<StateID, u32>,
        queue: &mut VecDeque<StateID>,
    ) -> u32 {
        if let Some(index) = indexes.get(&state) {
            return *index;
        }
        let index = indexes.len() as u32;
        indexes.insert(state, index);
        queue.push_back(state);
        index
    }

    pub(super) fn is_match(&self, bytes: &[u8]) -> Result<bool, Error> {
        let mut state = self.start;
        for &byte in bytes {
            state = self.transitions[state as usize][byte as usize];
            if self.matches[state as usize] {
                return Ok(true);
            }
            if self.dead[state as usize] {
                return Ok(false);
            }
            if self.quit[state as usize] {
                return Err(Error::UnsupportedPattern);
            }
        }
        state = self.eoi[state as usize];
        if self.quit[state as usize] {
            return Err(Error::UnsupportedPattern);
        }
        Ok(self.matches[state as usize])
    }

    pub(super) fn state_count(&self) -> usize {
        self.transitions.len()
    }
}

struct NfaRun<'a> {
    bytes: &'a [u8],
    look: &'a LookMatcher,
    /// The generation each state was last added in: added this step where it is `generation`.
    seen: &'a mut [u32],
    generation: u32,
    consuming: &'a mut Vec<u32>,
    pending: &'a mut Vec<u32>,
    work: &'a mut usize,
}

#[derive(Default)]
struct NfaScratch {
    current: Vec<u32>,
    next: Vec<u32>,
    pending: Vec<u32>,
    seen: Vec<u32>,
    epoch: u32,
}

std::thread_local! {
    static NFA_SCRATCH: std::cell::RefCell<NfaScratch> = std::cell::RefCell::new(NfaScratch::default());
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ByteNfa {
    pub(super) start: u32,
    pub(super) anchored_start: u32,
    pub states: Vec<NfaState>,
    /// The literals every match starts with, where the pattern has a finite set of them (`Required::of`): a text with
    /// none of them matches nowhere, found by one multi-literal scan, not a step of the states per byte.
    pub(super) required: Option<Required>,
}

/// The literals one of which starts every match of a pattern (`regex_syntax`'s prefix extraction, a finite set), and
/// their searcher. A module's text tested by `(?:\bimport_module|\bload_python_module|…)\(…` ran the states over every
/// byte of every module: 659 + 421 samples of `add_state` and `is_match` in the dead-code program's matcher wave.
#[derive(Clone, Debug)]
pub struct Required {
    literals: Vec<Vec<u8>>,
    /// The literals are the pattern's every match (`regex_syntax`'s exact literals: no look, class or repeat around
    /// them), so a text that holds one matches, with no run of the states: a module tested for whether it mentions a
    /// word (`execute|query|…`, the data-layer programs' tests) held one in most modules, and ran the states over the
    /// whole text for each.
    exact: bool,
    searcher: aho_corasick::AhoCorasick,
}

impl PartialEq for Required {
    fn eq(&self, other: &Self) -> bool {
        self.literals == other.literals
    }
}
impl Eq for Required {}

impl Required {
    /// The fewest literals worth a scan: at most this many, each at least `LEAST` bytes (a shorter one is everywhere).
    const MOST: usize = 64;
    const LEAST: usize = 3;

    /// `source`'s prefix literals, read with the syntax `thompson::NFA::new` reads (its defaults), where every match
    /// starts with one of a finite set of them, none shorter than `LEAST`; for a pattern that can start anywhere only.
    /// One anchored at the text's start ends its states at their first mismatch (`is_match_with_work`), so its scan
    /// would cost more than it saves; its work stays the states' alone, as the device counts it.
    fn of(source: &str) -> Option<Self> {
        use regex_syntax::hir::literal::{ExtractKind, Extractor};
        let hir = regex_syntax::parse(source).ok()?;
        if hir.properties().look_set_prefix().contains(regex_syntax::hir::Look::Start) {
            return None;
        }
        let mut extractor = Extractor::new();
        extractor.kind(ExtractKind::Prefix);
        let seq = extractor.extract(&hir);
        let literals: Vec<Vec<u8>> = seq.literals()?.iter().map(|literal| literal.as_bytes().to_vec()).collect();
        if literals.is_empty() || literals.len() > Self::MOST || literals.iter().any(|literal| literal.len() < Self::LEAST) {
            return None;
        }
        // The extractor reads a look (`\b`, `$`) as the empty string, so calls `\bclass\b`'s literal exact: a pattern
        // with a look is not.
        let exact = seq.is_exact() && hir.properties().look_set().is_empty();
        // A module's whole text goes through it: a DFA, a table step a byte, where the literals are few enough for its
        // table (the builder's own choice is an NFA's states a byte).
        let bytes: usize = literals.iter().map(Vec::len).sum();
        let searcher = aho_corasick::AhoCorasick::builder()
            .kind((bytes <= Self::DFA_BYTES).then_some(aho_corasick::AhoCorasickKind::DFA))
            .build(&literals)
            .ok()?;
        Some(Required { literals, exact, searcher })
    }

    /// The most literal bytes the searcher is a DFA for: its states are about the literals' bytes, each a row of the
    /// byte classes, a few megabytes of table at most.
    const DFA_BYTES: usize = 4096;

    /// Whether `bytes` hold one of the literals: a match can start nowhere else.
    fn found_in(&self, bytes: &[u8]) -> bool {
        self.searcher.is_match(bytes)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NfaState {
    Bytes(Vec<(u8, u8, u32)>),
    Look { kind: Look, next: u32 },
    Split(Vector<u32>),
    Capture { slot: u32, next: u32 },
    Fail,
    Match,
}

impl ByteNfa {
    /// The most work `is_match_with_work` charges per byte read, and once more for the start: a
    /// step's ranges (each charged once, each at most one `add_state`), and the states those calls
    /// pop, at most one per call and one per edge to a state not yet seen in the step.
    pub(super) fn work_per_byte(&self) -> usize {
        let (mut ranges, mut edges) = (0, 0);
        for state in &self.states {
            match state {
                NfaState::Bytes(transitions) => ranges += transitions.len(),
                NfaState::Split(alternatives) => edges += alternatives.len(),
                NfaState::Look { .. } | NfaState::Capture { .. } => edges += 1,
                _ => {}
            }
        }
        2 * ranges + edges + 1
    }

    pub fn compile(source: &str) -> Result<Self, Error> {
        let nfa = thompson::NFA::new(source).map_err(|_| Error::UnsupportedPattern)?;
        let states = nfa
            .states()
            .iter()
            .map(|state| match state {
                State::ByteRange { trans } => {
                    NfaState::Bytes(vec![(trans.start, trans.end, trans.next.as_usize() as u32)])
                }
                State::Sparse(sparse) => NfaState::Bytes(
                    sparse
                        .transitions
                        .iter()
                        .map(|trans| (trans.start, trans.end, trans.next.as_usize() as u32))
                        .collect(),
                ),
                State::Dense(dense) => {
                    let mut ranges = Vec::<(u8, u8, u32)>::new();
                    for byte in 0_u8..=u8::MAX {
                        let Some(next) = dense.matches_byte(byte) else {
                            continue;
                        };
                        let next = next.as_usize() as u32;
                        if let Some((_, end, previous)) = ranges.last_mut()
                            && *previous == next
                            && *end != u8::MAX
                            && *end + 1 == byte
                        {
                            *end = byte;
                        } else {
                            ranges.push((byte, byte, next));
                        }
                    }
                    NfaState::Bytes(ranges)
                }
                State::Look { look, next } => NfaState::Look {
                    kind: *look,
                    next: next.as_usize() as u32,
                },
                State::Union { alternates } => NfaState::Split(
                    alternates
                        .iter()
                        .map(|state| state.as_usize() as u32)
                        .collect(),
                ),
                State::BinaryUnion { alt1, alt2 } => {
                    NfaState::Split(rerail_blocks::vector![alt1.as_usize() as u32, alt2.as_usize() as u32])
                }
                State::Capture { next, slot, .. } => NfaState::Capture {
                    slot: slot.as_usize() as u32,
                    next: next.as_usize() as u32,
                },
                State::Fail => NfaState::Fail,
                State::Match { .. } => NfaState::Match,
            })
            .collect();
        Ok(Self {
            start: nfa.start_unanchored().as_usize() as u32,
            anchored_start: nfa.start_anchored().as_usize() as u32,
            states,
            required: Required::of(source),
        })
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub(super) fn is_match(&self, bytes: &[u8]) -> Result<bool, Error> {
        let look = LookMatcher::new();
        self.is_match_with_work(bytes, &mut 0, &look)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn test_work_count(&self, bytes: &[u8]) -> (Result<bool, Error>, usize) {
        let mut work = 0;
        let result = self.is_match_with_work(bytes, &mut work, &LookMatcher::new());
        (result, work)
    }

    /// Exercise the same bounded CPU matcher used by the unbounded cost oracle.
    #[cfg(all(any(test, feature = "test-hooks"), any(target_os = "macos", target_os = "linux", windows)))]
    pub fn test_match_with_budget(
        &self,
        bytes: &[u8],
        remaining: usize,
    ) -> (Result<bool, Error>, usize) {
        let Some(initial) = super::MAX_STEPS_PER_PATH.checked_sub(remaining) else {
            return (Err(Error::InvalidAnchor), 0);
        };
        let mut work = initial;
        let result = self.is_match_with_work(bytes, &mut work, &LookMatcher::new());
        (result, work - initial)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn test_find_work_count(&self, bytes: &[u8]) -> (Option<[u32; 2]>, usize) {
        self.test_find_work_count_from(bytes, 0)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn test_find_work_count_from(
        &self,
        bytes: &[u8],
        start: usize,
    ) -> (Option<[u32; 2]>, usize) {
        let (result, work) = self.test_find_with_budget_from(bytes, start, usize::MAX);
        (result.expect("unbounded CPU find oracle"), work)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn test_find_with_budget_from(
        &self,
        bytes: &[u8],
        start: usize,
        limit: usize,
    ) -> (Result<Option<[u32; 2]>, Error>, usize) {
        self.find_with_budget_from(bytes, start, limit)
    }

    /// Ordered full-input find with an exact bounded state-transition cost.
    pub(super) fn find_with_budget_from(
        &self,
        bytes: &[u8],
        start: usize,
        limit: usize,
    ) -> (Result<Option<[u32; 2]>, Error>, usize) {
        if start > bytes.len() {
            return (Err(Error::InvalidAnchor), 0);
        }
        struct Budget {
            used: usize,
            limit: usize,
        }
        impl Budget {
            fn charge(&mut self) -> Result<(), Error> {
                self.used = self.used.checked_add(1).ok_or(Error::WorkLimit)?;
                if self.used > self.limit {
                    Err(Error::WorkLimit)
                } else {
                    Ok(())
                }
            }
        }
        #[allow(clippy::too_many_arguments)]
        fn closure(
            nfa: &ByteNfa,
            bytes: &[u8],
            at: usize,
            first: u32,
            captures: [u32; 2],
            seen: &mut [bool],
            output: &mut Vec<(u32, [u32; 2])>,
            work: &mut Budget,
        ) -> Result<(), Error> {
            let mut pending = vec![(first, captures)];
            while let Some((state, mut captures)) = pending.pop() {
                work.charge()?;
                if std::mem::replace(&mut seen[state as usize], true) {
                    continue;
                }
                match &nfa.states[state as usize] {
                    NfaState::Bytes(_) | NfaState::Match => output.push((state, captures)),
                    NfaState::Look { kind, next } => {
                        if LookMatcher::new().matches(*kind, bytes, at) {
                            pending.push((*next, captures));
                        }
                    }
                    NfaState::Split(next) => {
                        pending.extend(next.iter().rev().map(|&next| (next, captures)))
                    }
                    NfaState::Capture { slot, next } => {
                        if *slot < 2 {
                            captures[*slot as usize] = at as u32;
                        }
                        pending.push((*next, captures));
                    }
                    NfaState::Fail => {}
                }
            }
            Ok(())
        }
        let mut work = Budget { used: 0, limit };
        let result = (|| {
            let mut current = Vec::new();
            closure(
                self,
                bytes,
                start,
                self.start,
                [u32::MAX; 2],
                &mut vec![false; self.states.len()],
                &mut current,
                &mut work,
            )?;
            let mut matched = None;
            for at in start..=bytes.len() {
                let keep = current
                    .iter()
                    .position(|(state, _)| matches!(self.states[*state as usize], NfaState::Match))
                    .unwrap_or(current.len());
                if keep < current.len() {
                    matched = Some(current[keep].1);
                }
                if at == bytes.len() {
                    break;
                }
                let mut next = Vec::new();
                let mut seen = vec![false; self.states.len()];
                for (state, captures) in current.iter().take(keep) {
                    if let NfaState::Bytes(ranges) = &self.states[*state as usize] {
                        for &(first, last, target) in ranges {
                            work.charge()?;
                            if (first..=last).contains(&bytes[at]) {
                                closure(
                                    self,
                                    bytes,
                                    at + 1,
                                    target,
                                    *captures,
                                    &mut seen,
                                    &mut next,
                                    &mut work,
                                )?;
                            }
                        }
                    }
                }
                current = next;
                if current.is_empty() {
                    break;
                }
            }
            Ok(matched)
        })();
        (result, work.used)
    }

    /// Whether `bytes` match, charging `work` a step per state added and range tested. No state
    /// is added once none is alive, so the scan stops there: an anchored test of a long text (a
    /// module's, a class's) ends at its first mismatch, not at the text's end.
    fn is_match_with_work(
        &self,
        bytes: &[u8],
        work: &mut usize,
        look: &LookMatcher,
    ) -> Result<bool, Error> {
        // No literal every match starts with: no match. The scan is charged a step per 64 bytes it reads.
        if let Some(required) = &self.required {
            let scan = 1 + bytes.len() / 64;
            if *work + scan > super::MAX_STEPS_PER_PATH {
                *work = super::MAX_STEPS_PER_PATH + 1;
                return Err(Error::WorkLimit);
            }
            *work += scan;
            if !required.found_in(bytes) {
                return Ok(false);
            }
            if required.exact {
                return Ok(true);
            }
        }
        let nstates = self.states.len();
        NFA_SCRATCH.with(|cell| {
            let mut s = cell.borrow_mut();
            s.current.clear();
            s.next.clear();
            s.pending.clear();
            if s.seen.len() < nstates {
                s.seen.resize(nstates, 0);
            }
            // Reserve `bytes.len() + 1` consecutive non-zero generations; wrap safely if needed.
            let need = (bytes.len() as u32).saturating_add(2);
            let base_gen = match s.epoch.checked_add(need) {
                Some(_) if s.epoch > 0 => s.epoch,
                _ => {
                    s.seen.fill(0);
                    s.epoch = 1;
                    1
                }
            };
            s.epoch = base_gen.saturating_add(need);
            let NfaScratch { current, next, pending, seen, .. } = &mut *s;
            let seen = &mut seen[..nstates];
            if self.add_state(
                self.start,
                0,
                &mut NfaRun {
                    bytes,
                    look,
                    seen,
                    generation: base_gen,
                    consuming: current,
                    pending,
                    work: &mut *work,
                },
            )? {
                return Ok(true);
            }
            for (step_idx, (at, &byte)) in bytes.iter().enumerate().enumerate() {
                if current.is_empty() {
                    break;
                }
                let generation = base_gen + 1 + step_idx as u32;
                next.clear();
                for &state in current.iter() {
                    let NfaState::Bytes(ranges) = &self.states[state as usize] else {
                        continue;
                    };
                    for &(start, end, target) in ranges {
                        *work += 1;
                        if *work > super::MAX_STEPS_PER_PATH {
                            return Err(Error::WorkLimit);
                        }
                        if (start..=end).contains(&byte)
                            && self.add_state(
                                target,
                                at + 1,
                                &mut NfaRun {
                                    bytes,
                                    look,
                                    seen,
                                    generation,
                                    consuming: next,
                                    pending,
                                    work: &mut *work,
                                },
                            )?
                        {
                            return Ok(true);
                        }
                    }
                }
                std::mem::swap(current, next);
            }
            Ok(false)
        })
    }

    fn add_state(&self, state: u32, at: usize, run: &mut NfaRun<'_>) -> Result<bool, Error> {
        run.pending.clear();
        run.pending.push(state);
        while let Some(state) = run.pending.pop() {
            *run.work += 1;
            if *run.work > super::MAX_STEPS_PER_PATH {
                return Err(Error::WorkLimit);
            }
            let index = state as usize;
            if run.seen[index] == run.generation {
                continue;
            }
            run.seen[index] = run.generation;
            match &self.states[index] {
                NfaState::Bytes(_) => run.consuming.push(state),
                NfaState::Look { kind, next } => {
                    if run.look.matches(*kind, run.bytes, at) {
                        run.pending.push(*next);
                    }
                }
                NfaState::Split(alternatives) => {
                    run.pending.extend(alternatives.iter().rev().copied());
                }
                NfaState::Capture { next, .. } => run.pending.push(*next),
                NfaState::Fail => {}
                NfaState::Match => return Ok(true),
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use regex::Regex;

    /// A pattern that can start anywhere and whose every match starts with one of a few literals is answered by a scan
    /// for them where the text holds none (`Required`): the dead-code program's dynamic import test read every byte of
    /// every module through the states. The answers are the regex crate's; a long text without the literals costs a
    /// step per 64 bytes, not a step of the states per byte. An anchored pattern has no scan.
    #[test]
    fn a_text_without_the_literals_every_match_starts_with_is_rejected_by_one_scan() {
        let pattern = r#"(?P<ENTRY>(?:\bimport_module|\bload_python_module|\bimportlib\.import_module)\(\s*['\"](?P<module>[^'\"]+)['\"]\s*\)\.(?P<attr>[A-Za-z_][A-Za-z0-9_]*))"#;
        let nfa = ByteNfa::compile(pattern).unwrap();
        assert!(nfa.required.is_some(), "its literals: {:?}", nfa.required);
        let long = "def f(x):\n    return x + 1\n".repeat(400);
        for text in [long.as_str(), "m = importlib.import_module('a.b').c", "x = load_python_module(\"pkg\").attr", "import_module('a')", "ximport_module('a').b", ""] {
            let (found, _) = nfa.test_work_count(text.as_bytes());
            assert_eq!(found, Ok(Regex::new(pattern).unwrap().is_match(text)), "{text:.40}");
        }
        let (_, cost) = nfa.test_work_count(long.as_bytes());
        assert_eq!(cost, 1 + long.len() / 64, "one scan");
        assert!(ByteNfa::compile("^import_module").unwrap().required.is_none(), "anchored: no scan");
    }

    /// A pattern that is its literals (a word list, `execute|query|load_with_includes`) is answered by the scan alone,
    /// found or not: a long text that holds one costs the scan, not a step of the states per byte. One whose literals
    /// only start its matches (`\bexecute`, `execute\s*\(`) still runs the states where one is found. The answers are the
    /// regex crate's.
    #[test]
    fn a_pattern_that_is_its_literals_is_answered_by_the_scan() {
        let long = "def f(x):\n    return x + 1\n".repeat(400);
        let hit = format!("{long}    db.execute(q)\n");
        for (pattern, exact) in [("execute|execute_async|query|load_with_includes", true), ("compile", true), (r"\bexecute", false), (r"execute\s*\(", false), (r"execute\(", true)] {
            let nfa = ByteNfa::compile(pattern).unwrap();
            assert_eq!(nfa.required.as_ref().map(|required| required.exact), Some(exact), "{pattern}");
            for text in [long.as_str(), hit.as_str(), "execute", "executes", "xexecute(", ""] {
                let (found, _) = nfa.test_work_count(text.as_bytes());
                assert_eq!(found, Ok(Regex::new(pattern).unwrap().is_match(text)), "{pattern} on {text:.40}");
            }
            let (_, cost) = nfa.test_work_count(hit.as_bytes());
            assert_eq!(cost == 1 + hit.len() / 64, exact, "{pattern}: the scan alone where exact ({cost})");
        }
    }

    #[test]
    fn regex_values_charge_the_inherited_budget_before_acceptance_or_rejection() {
        for (pattern, text) in [
            ("^a+$", "aaaa"),
            ("^a+b$", "aaaa"),
            ("^", "é"),
            (r"\bαβ\b", "αβ"),
        ] {
            let nfa = ByteNfa::compile(pattern).unwrap();
            let (expected, cost) = nfa.test_work_count(text.as_bytes());
            assert_eq!(expected, Ok(Regex::new(pattern).unwrap().is_match(text)));
            assert!(cost > 0 && cost < super::super::MAX_STEPS_PER_PATH);
            let program = ValueProgram::Regex(nfa);
            for remaining in [cost - 1, cost, cost + 1] {
                let initial = super::super::MAX_STEPS_PER_PATH - remaining;
                let mut used = initial;
                let actual = program.is_match(text.as_bytes(), &[], &mut used);
                assert_eq!(
                    actual,
                    if remaining < cost {
                        Err(Error::WorkLimit)
                    } else {
                        expected.clone()
                    },
                    "pattern={pattern}, remaining={remaining}"
                );
                assert_eq!(
                    used - initial,
                    if remaining < cost {
                        remaining + 1
                    } else {
                        cost
                    }
                );
            }
        }
    }

    #[test]
    fn metal_cutover_retains_independent_cpu_value_oracles() {
        for (pattern, text, expected) in [
            ("^a?$", "", true),
            ("^a?b$", "ab", true),
            ("^a?b$", "cb", false),
        ] {
            let parsed = LuaPattern::parse(pattern.as_bytes()).unwrap();
            let lowered = LuaProgram::lower(&parsed);
            let (actual, work) = lowered.test_work_count(text.as_bytes());
            assert_eq!(actual, Ok(expected));
            assert!(work > 0);
            assert_eq!(
                parsed.matches_with_work(text.as_bytes(), &mut 0).unwrap(),
                expected
            );
        }
        for pattern in ["ab", "a+", "a.*b", "a|ab", ""] {
            let regex = Regex::new(pattern).unwrap();
            let nfa = ByteNfa::compile(pattern).unwrap();
            for text in ["", "ab", "zzabbb", "caaab", "nomatch"] {
                let (actual, work) = nfa.test_work_count(text.as_bytes());
                assert_eq!(actual, Ok(regex.is_match(text)));
                assert!(work > 0);
                let expected = regex
                    .find(text)
                    .map(|found| [found.start() as u32, found.end() as u32]);
                assert_eq!(nfa.test_find_work_count(text.as_bytes()).0, expected);
                for start in 0..=text.len() {
                    let expected = regex
                        .find_at(text, start)
                        .map(|found| [found.start() as u32, found.end() as u32]);
                    assert_eq!(
                        nfa.test_find_work_count_from(text.as_bytes(), start).0,
                        expected,
                        "pattern={pattern:?}, text={text:?}, start={start}"
                    );
                }
            }
        }
    }

    #[test]
    fn lua_optional_atoms_consume_only_matching_bytes() {
        for (pattern, text, expected) in [
            ("^a?$", "", true),
            ("^a?$", "a", true),
            ("^a?$", "b", false),
            ("^a?b$", "b", true),
            ("^a?b$", "ab", true),
            ("^a?b$", "cb", false),
            ("^a?a?$", "", true),
            ("^a?a?$", "b", false),
        ] {
            let parsed = LuaPattern::parse(pattern.as_bytes()).unwrap();
            assert_eq!(
                parsed.matches_with_work(text.as_bytes(), &mut 0),
                Ok(expected),
                "{pattern} {text:?}"
            );
            assert_eq!(
                LuaProgram::lower(&parsed).is_match(text.as_bytes(), &mut 0),
                Ok(expected),
                "{pattern} {text:?}"
            );
        }
    }

    #[test]
    fn byte_dfa_matches_regex_oracle() {
        let patterns = [
            "",
            "^value$",
            "[A-Z][a-z]+",
            "(?:foo|bar)+?",
            r"^[^\n]*$",
            "é|東京",
            r"\p{Greek}+",
        ];
        let values = [
            "",
            "value",
            "a value here",
            "ClassName",
            "foofoobar",
            "class",
            "classification",
            "é",
            "東京",
            "αβγ",
            "line\nbreak",
        ];
        for pattern in patterns {
            let oracle = Regex::new(pattern).unwrap();
            let dfa = ByteDfa::compile(pattern).unwrap();
            assert!(dfa.state_count() > 0);
            for value in values {
                assert_eq!(
                    dfa.is_match(value.as_bytes()).unwrap(),
                    oracle.is_match(value),
                    "pattern={pattern:?} value={value:?}"
                );
            }
        }
    }

    #[test]
    fn byte_nfa_lowers_every_regex_shape_without_pattern_cases() {
        for pattern in [
            "",
            "^value$",
            "[A-Z][a-z]+",
            "(?:foo|bar)+?",
            r"\bclass\b",
            r"^[^\n]*$",
            "é|東京",
            r"\p{Greek}+",
        ] {
            let oracle = Regex::new(pattern).unwrap();
            let nfa = ByteNfa::compile(pattern).unwrap();
            assert!(!nfa.states.is_empty(), "pattern={pattern:?}");
            assert!((nfa.start as usize) < nfa.states.len());
            for value in [
                "",
                "value",
                "a value here",
                "ClassName",
                "foofoobar",
                "class",
                "classification",
                "é",
                "東京",
                "αβγ",
                "line\nbreak",
            ] {
                assert_eq!(
                    nfa.is_match(value.as_bytes()).unwrap(),
                    oracle.is_match(value),
                    "pattern={pattern:?} value={value:?}"
                );
            }
        }
    }
}
