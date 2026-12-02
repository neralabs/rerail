//! The transducer's native IR: each word a `StructuralBlock`, the arenas a program reserves,
//! and the lowering from a word program (`lower`). The backends (the CPU JIT, Metal) lower it.

use crate::block_native::BlockNative;
use crate::program::*;

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ArenaKind {
    Pending,
    Capture,
    Cursor,
    Repeat,
    QueryBucket,
    QueryMember,
    QueuedState,
    GreedyEntry,
    ValueState,
    Candidate,
    Result,
    FinalCapture,
    Property,
    OutputByte,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservationStrategy {
    Chunked,
    Exact,
    LazyBlock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservationOrigin {
    Structural(u16),
    Scheduler,
    Reduction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReservationSite {
    pub arena: ArenaKind,
    pub strategy: ReservationStrategy,
    pub origin: ReservationOrigin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FunctionRef {
    Value(u16),
    Capture(u16),
    Output,
    Reduction,
}

/// The node a `RETAG` or a `NODE_FIELD` acts on, its mode: the innermost open node (a retag's)
/// or the last node (a field's); the node the last wrap moved; the node made last at the
/// innermost open node's level (`relabel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Here = 0,
    Moved = 1,
    Made = 2,
    /// A field's only: the node the node made last, a wrap, holds first.
    Inner = 3,
    /// A field's only: the node made last at the level, where it has none (a call's field, set
    /// where it returns: the callee's own field, or its relabel's, is kept).
    MadeUnset = 4,
    /// A field's only: the node the innermost open node, a wrap, holds first (`retag K inner G`).
    OpenFirst = 5,
}

impl On {
    pub fn of(mode: u8) -> On {
        match mode {
            0 => On::Here,
            1 => On::Moved,
            2 => On::Made,
            4 => On::MadeUnset,
            5 => On::OpenFirst,
            _ => On::Inner,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructuralOperation {
    Stop,
    Kind { kind: u16 },
    Field { field: u16 },
    Flags { required: u8, forbidden: u16 },
    Text { function: FunctionRef },
    Size { mode: u8, operand: u16 },
    Assert { function: FunctionRef },
    First { named: bool },
    Last { named: bool },
    AbsentField { field: u16 },
    Supertype { kind: u16 },
    Child { named: bool },
    Next { named: bool },
    Parent,
    Descend { named: bool },
    Following { named: bool },
    SaveCursor { slot: u16 },
    RestoreCursor { slot: u16 },
    Capture { label: u16 },
    RepeatBegin { id: u16 },
    RepeatBump { id: u16 },
    RepeatEnd { id: u16 },
    Fork { greedy: bool, target: u16 },
    Goto { target: u16 },
    Emit { label: u16, output: FunctionRef },
    // Tier 2's words over the token stream (decision 0087, `stream`).
    /// The next start of tier 1's extract `extract`.
    /// `any`: the mask of any mark (`TOKEN m=1+k`). `extras`: the extras taken too
    /// (`TOKEN_EXTRAS`, `Structure::extras`).
    Token { extract: u16, any: Option<u8>, extras: bool },
    Switch { table: u16 },
    /// The token's end: `len` bytes, or (`last`) one past the next position of extract `len`.
    Span { last: bool, len: u16 },
    /// Refuses unless tier 1's total `total` is zero.
    Empty { total: u16 },
    /// The token's bytes against a string: refuse where they differ, or with `test`, skip the
    /// next word.
    Word { string: u16, test: bool },
    /// `attached` (`OPEN m=1`): at the end of the record before the token, an `attached` rule's.
    Open { kind: u16, attached: bool },
    /// At the end of this token (`this`), or of the one before.
    /// `deep`: an indented level's node, which keeps the extras pending at least as deep as the
    /// level's indent (`CLOSE m=2`).
    Close { this: bool, deep: bool },
    /// A token's leaf; `deferred`: an extra's, left out of the nodes closed before the next
    /// node (docs/parser-generators/24-rr-and-bitlex-plan.md §2.3).
    /// `extra`: an extra's leaf placed now, never the node made last at its level.
    Leaf { kind: u16, deferred: bool, extra: bool },
    /// A token the grammar implies (`implied`, `LEAF m=3`): no node; the extras pending stay
    /// where they are, as a leaf's would.
    Settle { kind: u16 },
    /// Mark `order` (its bit in mask `mask` at the token's start; at the stream's end, `end`),
    /// if not yet taken nor passed: take it and run the next word; else skip that word.
    /// `word`: the string the token's record must name too (`Words::mark_words`).
    /// `keep`: on the mark, its arm, the mark left for the callee the arm calls.
    /// `pattern`: a token mark's (`Words::token_marks`, its index there).
    /// `column`: its question of the token's column against the level's indent (decision 0698;
    /// `Words::column`): 0 none, 1 past it, 2 less than it.
    Mark { mask: u16, order: u8, end: bool, keep: bool, word: Option<u16>, pattern: Option<u16>, column: u8 },
    /// The token starts at a bit of mask `mask`: run the next word; else skip it.
    Row { mask: u16 },
    /// A node becomes a `kind`: the innermost open node, or another (`On`).
    Retag { kind: u16, on: On },
    /// The node made last at the innermost open node's level and the nodes inside it, read by
    /// reading `reading` (`RETAG m=3`, `reread`).
    Reread { reading: u16 },
    /// A test: the node made last at the innermost open node's level is of `kind`: run the
    /// next word; else skip it (`RETAG m=4`, `ending`).
    MadeIs { kind: u16 },
    /// A node of `kind` around the node last made at this level, open: it takes that node's
    /// field and start (docs/parser-generators/24-rr-and-bitlex-plan.md §2.5).
    Wrap { kind: u16 },
    /// The token's leaf joins the grammar's leaf before it, as one leaf of `kind`; `fold`: the
    /// innermost open node's two leaves, all it holds, become one of `kind` (the token's leaf is
    /// not touched).
    Merge { kind: u16, fold: bool },
    /// A node's field: the last node's, or another's (`On`).
    NodeField { field: u16, on: On },
    /// A node's slot (decision 0698): the last node's (`On::Here`), or the node a wrap moved
    /// (`On::Moved`).
    NodeSuper { kind: u16, on: On },
    /// `flag`: the flag the call runs with, set or cleared (`push_flag`).
    Push { target: u16, flag: Option<(u16, bool)> },
    /// The token just taken is its level's word, of `kind` (`REMEMBER`).
    Remember { kind: u16 },
    /// The level's indent is the token's column (`INDENT`, decision 0698).
    Indent,
    /// The level's flag `flag`: set, clear, or a test that runs the next word where it is set
    /// (`FLAG m=0, 1, 2`).
    Flag { flag: u16, op: FlagOp },
    /// `COUNT`: a count of tokens (`Words::counts`, its index), one more (`up`, refused past
    /// `max`) or one less.
    Count { count: u16, up: bool, max: u16 },
    /// `CHECK`: a local check over the token's bytes (`Words::local_checks`, its index).
    Check { check: u16 },
    /// `SETTLE`: the pending extras before the first whose code has mark `mark`'s bit, settled.
    SettleBefore { mark: u16 },
    /// `SETTLE m=1`: where gap pattern `pattern` holds at the token (`Words::gap_patterns`, its
    /// first entry), the extra pending last dropped.
    DropLast { pattern: u16 },
    /// `SETTLE m=2`, and `m=3+f` with flag `f` set: where gap pattern `pattern` holds at the
    /// token, the extra pending last lost, made again by the next `TOKEN` after the token's
    /// leaf, of no width (a mark's `loses`).
    LoseLast { pattern: u16, flag: Option<u16> },
    /// `SETTLE m=19`, and `m=20+f` with flag `f` set: where gap pattern `pattern` holds at the
    /// token, the file refused (a mark's `refuses`).
    RefuseIf { pattern: u16, flag: Option<u16> },
    /// `SETTLE m=36`, and `m=37+f` with flag `f` set: where gap pattern `pattern` holds at the
    /// token, the first extra pending of no width at the next one's start (a mark's `loses
    /// since`).
    MoveFirst { pattern: u16, flag: Option<u16> },
    /// To switch on this token again (`again`), or to take the next.
    Return { again: bool },
    Accept,
    /// A statement starts (`STATEMENT`, decision 0650): the one before ends, and this one is marked, to be cut back to
    /// where it fails by its syntax.
    Statement,
}

/// What `FLAG` does with its flag.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum FlagOp {
    Set = 0,
    Clear = 1,
    Test = 2,
}

impl StructuralOperation {
    pub fn encoded(self) -> (u8, u8, u16) {
        match self {
            Self::Stop => (STOP, 0, 0),
            Self::Kind { kind } => (KIND, 0, kind),
            Self::Field { field } => (FIELD, 0, field),
            Self::Flags {
                required,
                forbidden,
            } => (FLAGS, required, forbidden),
            Self::Text {
                function: FunctionRef::Value(function),
            } => (TEXT, 0, function),
            Self::Size { mode, operand } => (SIZE, mode, operand),
            Self::Assert {
                function: FunctionRef::Capture(function),
            } => (ASSERT, 0, function),
            Self::First { named } => (FIRST, u8::from(named), 0),
            Self::Last { named } => (LAST, u8::from(named), 0),
            Self::AbsentField { field } => (ABSENT_FIELD, 0, field),
            Self::Supertype { kind } => (SUPERTYPE, 0, kind),
            Self::Child { named } => (CHILD, u8::from(named), 0),
            Self::Next { named } => (NEXT, u8::from(named), 0),
            Self::Parent => (PARENT, 0, 0),
            Self::Descend { named } => (DESCEND, u8::from(named), 0),
            Self::Following { named } => (FOLLOWING, u8::from(named), 0),
            Self::SaveCursor { slot } => (SAVE_CURSOR, 0, slot),
            Self::RestoreCursor { slot } => (RESTORE_CURSOR, 0, slot),
            Self::Capture { label } => (CAPTURE, 0, label),
            Self::RepeatBegin { id } => (REPEAT_BEGIN, 0, id),
            Self::RepeatBump { id } => (REPEAT_BUMP, 0, id),
            Self::RepeatEnd { id } => (REPEAT_END, 0, id),
            Self::Fork { greedy, target } => (FORK, u8::from(greedy), target),
            Self::Goto { target } => (GOTO, 0, target),
            Self::Emit { label, .. } => (EMIT, 0, label),
            Self::Token { extract, any, extras } => (TOKEN, any.map_or(0, |k| k + 1) | if extras { crate::program::TOKEN_EXTRAS } else { 0 }, extract),
            Self::Empty { total } => (EMPTY, 0, total),
            Self::Switch { table } => (SWITCH, 0, table),
            Self::Span { last, len } => (SPAN, u8::from(last), len),
            Self::Word { string, test } => (WORD_IS, u8::from(test), string),
            Self::Open { kind, attached } => (OPEN, u8::from(attached), kind),
            Self::Close { this, deep } => (CLOSE, u8::from(this) | u8::from(deep) << 1, 0),
            Self::Leaf { kind, deferred, extra } => (LEAF, if extra { 2 } else { u8::from(deferred) }, kind),
            Self::Settle { kind } => (LEAF, 3, kind),
            Self::Mark { mask, order, end, keep, .. } => (MARK, order | if end { crate::program::MARK_END } else { 0 } | if keep { MARK_KEEP } else { 0 }, mask),
            Self::Row { mask } => (ROW, 0, mask),
            Self::Retag { kind, on } => (RETAG, on as u8, kind),
            Self::Reread { reading } => (RETAG, 3, reading),
            Self::MadeIs { kind } => (RETAG, 4, kind),
            Self::Wrap { kind } => (WRAP, 0, kind),
            Self::Merge { kind, fold } => (MERGE, u8::from(fold), kind),
            Self::NodeField { field, on } => (NODE_FIELD, on as u8, field),
            Self::NodeSuper { kind, on } => (NODE_SUPER, on as u8, kind),
            Self::Push { target, flag } => (PUSH, flag.map_or(0, |(k, set)| push_flag(k, set)), target),
            Self::Remember { kind } => (REMEMBER, 0, kind),
            Self::Indent => (crate::program::INDENT, 0, 0),
            Self::Flag { flag, op } => (FLAG, op as u8, flag),
            Self::Count { count, up, .. } => (crate::program::COUNT, u8::from(!up), count),
            Self::Check { check } => (crate::program::CHECK, 0, check),
            Self::SettleBefore { mark } => (crate::program::SETTLE, 0, mark),
            Self::DropLast { pattern } => (crate::program::SETTLE, 1, pattern),
            Self::LoseLast { pattern, flag } => (crate::program::SETTLE, flag.map_or(2, |f| 3 + f as u8), pattern),
            Self::RefuseIf { pattern, flag } => (crate::program::SETTLE, flag.map_or(crate::program::SETTLE_REFUSE, |f| crate::program::SETTLE_REFUSE + 1 + f as u8), pattern),
            Self::MoveFirst { pattern, flag } => (crate::program::SETTLE, flag.map_or(crate::program::SETTLE_MOVE, |f| crate::program::SETTLE_MOVE + 1 + f as u8), pattern),
            Self::Return { again } => (RETURN, u8::from(again), 0),
            Self::Accept => (ACCEPT, 0, 0),
            Self::Statement => (crate::program::STATEMENT, 0, 0),
            Self::Text { .. } | Self::Assert { .. } => {
                unreachable!("native lowering created an invalid function reference")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StructuralBlock {
    pub position: u16,
    pub operation: StructuralOperation,
    pub next: Option<u16>,
}


#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoweringError {
    EmptyProgram,
    TooManyInstructions,
    InvalidOpcode { position: u16, opcode: u8 },
    InvalidTarget { position: u16, target: u16 },
    InvalidValueFunction { position: u16, function: u16 },
    InvalidCaptureFunction { position: u16, function: u16 },
}

fn next_position(position: usize, length: usize) -> Option<u16> {
    (position + 1 < length).then_some((position + 1) as u16)
}

fn structural_reservations(block: StructuralBlock) -> impl Iterator<Item = ReservationSite> {
    let arena = match block.operation {
        StructuralOperation::Child { .. }
        | StructuralOperation::Descend { .. }
        | StructuralOperation::Following { .. }
        | StructuralOperation::Fork { .. } => Some(ArenaKind::Pending),
        StructuralOperation::Capture { .. } => Some(ArenaKind::Capture),
        StructuralOperation::SaveCursor { .. } => Some(ArenaKind::Cursor),
        StructuralOperation::RepeatBegin { .. } => Some(ArenaKind::Repeat),
        StructuralOperation::Emit { .. } => Some(ArenaKind::Candidate),
        _ => None,
    };
    arena.into_iter().map(move |arena| ReservationSite {
        arena,
        strategy: ReservationStrategy::Chunked,
        origin: ReservationOrigin::Structural(block.position),
    })
}

fn runtime_reservations(tree_sitter_query: bool) -> impl Iterator<Item = ReservationSite> {
    let mut sites = vec![
        ReservationSite {
            arena: ArenaKind::ValueState,
            strategy: ReservationStrategy::Chunked,
            origin: ReservationOrigin::Scheduler,
        },
        ReservationSite {
            arena: ArenaKind::GreedyEntry,
            strategy: ReservationStrategy::LazyBlock,
            origin: ReservationOrigin::Scheduler,
        },
        ReservationSite {
            arena: ArenaKind::Result,
            strategy: ReservationStrategy::Exact,
            origin: ReservationOrigin::Reduction,
        },
        ReservationSite {
            arena: ArenaKind::FinalCapture,
            strategy: ReservationStrategy::Exact,
            origin: ReservationOrigin::Reduction,
        },
        ReservationSite {
            arena: ArenaKind::Property,
            strategy: ReservationStrategy::Exact,
            origin: ReservationOrigin::Reduction,
        },
        ReservationSite {
            arena: ArenaKind::OutputByte,
            strategy: ReservationStrategy::Exact,
            origin: ReservationOrigin::Reduction,
        },
    ];
    if tree_sitter_query {
        sites.extend([
            ReservationSite {
                arena: ArenaKind::QueryBucket,
                strategy: ReservationStrategy::LazyBlock,
                origin: ReservationOrigin::Scheduler,
            },
            ReservationSite {
                arena: ArenaKind::QueryMember,
                strategy: ReservationStrategy::Chunked,
                origin: ReservationOrigin::Scheduler,
            },
            ReservationSite {
                arena: ArenaKind::QueuedState,
                strategy: ReservationStrategy::LazyBlock,
                origin: ReservationOrigin::Scheduler,
            },
        ]);
    }
    sites.into_iter()
}

/// A program's words as native IR (`StructuralBlock`s), with the tables they index: what
/// the backends lower. The engine's `NativeModule` adds the matcher's value, capture and
/// output programs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Structure {
    /// The language's tape tag (`rerail_tape_format`, the image's header): the language sets
    /// it; 0 is none.
    pub tag: u8,
    pub structural: Vec<StructuralBlock>,
    pub value_functions: u16,
    pub capture_functions: u16,
    pub tree_sitter_query: bool,
    /// Set mode with one emitted label (`set_mode`): a task ends at its first emit.
    pub key_stop: bool,
    pub has_repeats: bool,
    pub maximum_cursor_slot: u32,
    pub reservation_sites: Vec<ReservationSite>,
    pub longs: rerail_blocks::vector::Vector<u64>,
    pub strings: Vec<Vec<u8>>,
    /// Tier 2's switch tables (`SWITCH`).
    pub switches: Vec<crate::stream_ir::ByteSwitch>,
    pub readings: crate::stream_ir::Readings,
    /// Tier 2's rules (`Words::rules`): each rule's first place.
    /// Each keyword's node kind, by string (`Words::word_kinds`).
    pub word_kinds: Vec<(u16, u16)>,
    /// The extras a `TOKEN` takes (`Words::extras`): a code's mark bit and the leaf's kind.
    pub extras: Vec<(u8, u16)>,
    /// The token marks (`Words::token_marks`).
    pub token_marks: Vec<crate::program::TokenMark>,
    /// The trial reads' entries (`Words::trials`): each a `TOKEN`'s place.
    pub trials: Vec<u16>,
    /// Where a statement that fails resumes (`Words::recover`, decision 0650): empty where none recovers.
    pub recover: Vec<crate::program::Recover>,
    /// The marks done where each mark is taken (`Words::taken`), by order: 64 at most.
    pub taken: Vec<u64>,
    /// The gap patterns (`Words::gap_patterns`).
    pub gap_patterns: Vec<crate::program::TokenMark>,
    /// A node's supertypes by its slot and kind (`Words::super_classes`).
    pub super_classes: Vec<(u16, u16, Vec<u16>)>,
    /// The local checks (`Words::local_checks`).
    pub local_checks: Vec<crate::program::LocalCheck>,
    pub rules: Vec<u16>,
    /// The grammar's names (`Words::names`).
    pub names: crate::program::Names,
    /// The block programs, lowered (`BlockNative`).
    pub block_programs: Vec<BlockNative>,
    pub output: FunctionRef,
    pub reduction: FunctionRef,
    /// A padded root (`ACCEPT m=1`, `whole padded`): its start its first token's or comment's.
    pub padded: bool,
}

pub fn lower(program: &Words, value_functions: u16, capture_functions: u16) -> Result<Structure, LoweringError> {
    if program.words.is_empty() {
        return Err(LoweringError::EmptyProgram);
    }
    if program.words.len() > usize::from(u16::MAX) + 1 {
        return Err(LoweringError::TooManyInstructions);
    }
    let mut structural = Vec::with_capacity(program.words.len());
    for (position, word) in program.words.iter().copied().enumerate() {
        let position = position as u16;
        let (opcode, mode, operand) = split(word);
        let operation = match opcode {
            STOP => StructuralOperation::Stop,
            KIND => StructuralOperation::Kind { kind: operand },
            FIELD => StructuralOperation::Field { field: operand },
            FLAGS => StructuralOperation::Flags {
                required: mode,
                forbidden: operand,
            },
            TEXT => {
                if operand >= value_functions {
                    return Err(LoweringError::InvalidValueFunction {
                        position,
                        function: operand,
                    });
                }
                StructuralOperation::Text {
                    function: FunctionRef::Value(operand),
                }
            }
            SIZE => StructuralOperation::Size { mode, operand },
            ASSERT => {
                if operand >= capture_functions {
                    return Err(LoweringError::InvalidCaptureFunction {
                        position,
                        function: operand,
                    });
                }
                StructuralOperation::Assert {
                    function: FunctionRef::Capture(operand),
                }
            }
            FIRST => StructuralOperation::First { named: mode != 0 },
            LAST => StructuralOperation::Last { named: mode != 0 },
            ABSENT_FIELD => StructuralOperation::AbsentField { field: operand },
            SUPERTYPE => StructuralOperation::Supertype { kind: operand },
            CHILD => StructuralOperation::Child { named: mode != 0 },
            NEXT => StructuralOperation::Next { named: mode != 0 },
            PARENT => StructuralOperation::Parent,
            DESCEND => StructuralOperation::Descend { named: mode != 0 },
            FOLLOWING => StructuralOperation::Following { named: mode != 0 },
            SAVE_CURSOR => StructuralOperation::SaveCursor { slot: operand },
            RESTORE_CURSOR => StructuralOperation::RestoreCursor { slot: operand },
            CAPTURE => StructuralOperation::Capture { label: operand },
            REPEAT_BEGIN => StructuralOperation::RepeatBegin { id: operand },
            REPEAT_BUMP => StructuralOperation::RepeatBump { id: operand },
            REPEAT_END => StructuralOperation::RepeatEnd { id: operand },
            FORK => {
                if usize::from(operand) >= program.words.len() {
                    return Err(LoweringError::InvalidTarget {
                        position,
                        target: operand,
                    });
                }
                StructuralOperation::Fork {
                    greedy: mode != 0,
                    target: operand,
                }
            }
            GOTO => {
                if usize::from(operand) >= program.words.len() {
                    return Err(LoweringError::InvalidTarget {
                        position,
                        target: operand,
                    });
                }
                StructuralOperation::Goto { target: operand }
            }
            EMIT => StructuralOperation::Emit {
                label: operand,
                output: FunctionRef::Output,
            },
            TOKEN => StructuralOperation::Token { extract: operand, any: (mode & !crate::program::TOKEN_EXTRAS).checked_sub(1), extras: mode & crate::program::TOKEN_EXTRAS != 0 },
            EMPTY => StructuralOperation::Empty { total: operand },
            SWITCH => StructuralOperation::Switch { table: operand },
            SPAN => StructuralOperation::Span { last: mode != 0, len: operand },
            WORD_IS => StructuralOperation::Word { string: operand, test: mode != 0 },
            OPEN => StructuralOperation::Open { kind: operand, attached: mode == 1 },
            CLOSE => StructuralOperation::Close { this: mode & 1 != 0, deep: mode & 2 != 0 },
            LEAF if mode == 3 => StructuralOperation::Settle { kind: operand },
            LEAF => StructuralOperation::Leaf { kind: operand, deferred: mode == 1, extra: mode == 2 },
            MARK => StructuralOperation::Mark {
                mask: operand,
                order: (mode & crate::program::MARK_ORDER),
                end: mode & crate::program::MARK_END != 0,
                keep: mode & MARK_KEEP != 0,
                word: program.mark_words.iter().find(|&&(k, _)| k == (mode & crate::program::MARK_ORDER)).map(|&(_, s)| s),
                pattern: program.token_marks.iter().position(|m| m.order == (mode & crate::program::MARK_ORDER)).map(|i| i as u16),
                column: program.column(mode & crate::program::MARK_ORDER),
            },
            ROW => StructuralOperation::Row { mask: operand },
            RETAG if mode == 3 => StructuralOperation::Reread { reading: operand },
            RETAG if mode == 4 => StructuralOperation::MadeIs { kind: operand },
            RETAG => StructuralOperation::Retag { kind: operand, on: On::of(mode) },
            WRAP => StructuralOperation::Wrap { kind: operand },
            MERGE => StructuralOperation::Merge { kind: operand, fold: mode == 1 },
            NODE_FIELD => StructuralOperation::NodeField { field: operand, on: On::of(mode) },
            NODE_SUPER => StructuralOperation::NodeSuper { kind: operand, on: On::of(mode) },
            PUSH => StructuralOperation::Push { target: operand, flag: push_flag_of(mode) },
            REMEMBER => StructuralOperation::Remember { kind: operand },
            crate::program::INDENT => StructuralOperation::Indent,
            FLAG => StructuralOperation::Flag {
                flag: operand,
                op: match mode {
                    0 => FlagOp::Set,
                    1 => FlagOp::Clear,
                    _ => FlagOp::Test,
                },
            },
            crate::program::CHECK => StructuralOperation::Check { check: operand },
            crate::program::SETTLE if mode == 1 => StructuralOperation::DropLast { pattern: operand },
            crate::program::SETTLE if mode >= crate::program::SETTLE_MOVE => StructuralOperation::MoveFirst { pattern: operand, flag: (mode > crate::program::SETTLE_MOVE).then(|| u16::from(mode - crate::program::SETTLE_MOVE - 1)) },
            crate::program::SETTLE if mode >= crate::program::SETTLE_REFUSE => StructuralOperation::RefuseIf { pattern: operand, flag: (mode > crate::program::SETTLE_REFUSE).then(|| u16::from(mode - crate::program::SETTLE_REFUSE - 1)) },
            crate::program::SETTLE if mode >= 2 => StructuralOperation::LoseLast { pattern: operand, flag: (mode > 2).then(|| u16::from(mode - 3)) },
            crate::program::SETTLE => StructuralOperation::SettleBefore { mark: operand },
            crate::program::COUNT => StructuralOperation::Count { count: operand, up: mode == 0, max: program.counts[usize::from(operand)] },
            RETURN => StructuralOperation::Return { again: mode != 0 },
            ACCEPT => StructuralOperation::Accept,
            crate::program::STATEMENT => StructuralOperation::Statement,
            _ => {
                return Err(LoweringError::InvalidOpcode { position, opcode });
            }
        };
        structural.push(StructuralBlock {
            position,
            operation,
            next: next_position(usize::from(position), program.words.len()),
        });
    }
    let has_repeats = structural
        .iter()
        .any(|block| matches!(block.operation, StructuralOperation::RepeatBegin { .. }));
    let maximum_cursor_slot = structural
        .iter()
        .filter_map(|block| match block.operation {
            StructuralOperation::SaveCursor { slot }
            | StructuralOperation::RestoreCursor { slot } => Some(u32::from(slot) + 1),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let reservation_sites = structural
        .iter()
        .copied()
        .flat_map(structural_reservations)
        .chain(runtime_reservations(program.tree_sitter_query))
        .collect();
    Ok(Structure {
        tag: 0,
        structural,
        value_functions,
        capture_functions,
        tree_sitter_query: program.tree_sitter_query,
        key_stop: program.set_mode
            && crate::set_mode::Reach::of(&program.words).is_some_and(|reach| reach.labels().len() == 1),
        has_repeats,
        maximum_cursor_slot,
        reservation_sites,
        longs: program.longs.clone(),
        strings: program.strings.clone(),
        switches: program.switches.clone(),
        readings: program.readings.clone(),
        rules: program.rules.clone(),
        names: program.names.clone(),
        word_kinds: program.word_kinds.clone(),
        extras: program.extras.clone(),
        token_marks: program.token_marks.clone(),
        trials: program.trials.clone(),
        recover: program.recover.clone(),
        taken: (0..64u8).map(|k| program.taken(k)).collect(),
        gap_patterns: program.gap_patterns.clone(),
        super_classes: program.super_classes.clone(),
        local_checks: program.local_checks.clone(),
        block_programs: program.block_programs.iter().map(BlockNative::lower).collect(),
        output: FunctionRef::Output,
        reduction: FunctionRef::Reduction,
        padded: program.words.iter().any(|&w| split(w) == (ACCEPT, 1, 0)),
    })
}
