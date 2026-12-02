//! A label program's walk without the interpreter's machinery (O28).
//!
//! Most of a lowered matcher's label programs are short walks: tests of the node, a move along a
//! tree edge, a cursor saved and restored around it, a fork between tests (`matcher::lower`). The
//! interpreter runs each (program, node) as a task with a scheduler entry, quotas and arena blocks,
//! sized for unbounded backtracking those walks never need. A micro walk is the same program run
//! from one start with a few frames on a stack: a frame is a forked path, or a move's remaining
//! candidates (children, descendants, following siblings), so the stack grows with the program's
//! nesting, not with a node's fan-out. On Metal it is one thread per (pass, start), with no task
//! list built on the host (`label_micro` in `label_passes.uglykl`, the same walk).
//!
//! The walk's outputs are the interpreter's, as a label reads them: a roots label is the starts that
//! emit (the walk stops at the first), a targets label every node captured on a path that emits. A
//! program with an operation outside the walk's (size, assertions, repeats, greedy forks,
//! directives) is not a micro walk. A text test is a fixed predicate of its node, so it is read
//! from bits: the term index's row (`prefilter::terms`) or one pass over the file by the text layer
//! (`text::scan`, decision 0042), never a regex run per node. A walk that needs more frames, captures or steps than it has
//! fails, and its pass runs on the interpreter instead. Its steps scale with the file (`steps`).

use rerail_blocks::vector::Vector;
use super::*;
use std::collections::BTreeSet;
use crate::code_rule_dsl::tape::DERIVED_CLASS_BASE;
use crate::code_rule_dsl::transducer::packed::value::ValueProgram;

/// Cursor slots, captures and frames a walk carries, and the steps it takes.
pub(in crate::code_rule_dsl) const CURSORS: usize = 8;
pub(in crate::code_rule_dsl) const CAPTURES: usize = 2;
/// Captures a root walk's path carries (`Micro::records`): a root program's metavariables.
pub(in crate::code_rule_dsl) const ROOT_CAPTURES: usize = 8;
pub(in crate::code_rule_dsl) const FRAMES: usize = 128;
pub(in crate::code_rule_dsl) const STEPS: u32 = 1 << 16;

/// The steps a walk of `words` words may take on a file of `nodes` nodes: `STEPS`, or twice a pass
/// over every node per word where that is more. A move's candidates are a file's nodes at most, so
/// a walk with one move from the root takes about that; one with nested moves may take more and
/// then fails (06 S7: a descent from a 25 K-node module took more than `STEPS`).
/// A micro walk's words as the profile names them (`kind=1 save0 parent … capture emit1`): the device's walk table
/// and the label census (`RERAIL_LABEL_CENSUS`) print the same, so their rows can be matched.
pub fn describe(words: &[u32]) -> String {
    let parts = words.iter().map(|&word| {
        let (op, mode, arg) = split(word);
        let named = if mode == 1 { "n" } else { "" };
        match op {
            0 => "fail".to_owned(),
            1 => format!("kind={arg}"),
            2 => format!("field={arg}"),
            3 => format!("flags{mode}/{arg}"),
            4 => format!("text{arg}"),
            10 => format!("class={arg}"),
            16 => format!("child{named}"),
            17 => format!("next{named}"),
            18 => "parent".to_owned(),
            19 => format!("desc{named}"),
            20 => format!("after{named}"),
            21 => format!("save{arg}"),
            22 => format!("load{arg}"),
            32 => "capture".to_owned(),
            48 => format!("fork@{arg}"),
            49 => format!("jump@{arg}"),
            64 => format!("emit{arg}"),
            other => format!("op{other}/{arg}"),
        }
    });
    parts.collect::<Vec<_>>().join(" ")
}

pub fn steps(nodes: usize, words: usize) -> u32 {
    u32::try_from(nodes.saturating_mul(words).saturating_mul(2)).unwrap_or(u32::MAX).max(STEPS)
}

const NONE: u32 = u32::MAX;

/// A micro walk's own word (not the interpreter's): a loop of child steps through nodes that pass a test, read as one
/// move over the start's subtree (work queue Q56). `Micro::of` writes it in place of the loop's `CHILD`:
///
/// ```text
/// i    CHILD              ->  CLOSURE j        the start's subtree, in preorder
/// i+1  FORK i+3                (kept, never run)
/// i+2  GOTO k                  k: where each node reached continues
/// i+3  tests ...               the test a node passes to be entered
/// j    GOTO i                  (kept, never run)
/// ```
///
/// Each node the loop reached continues at `k`, once, with the path's state at `i`: every child of the start, and
/// every child of a node reached that passes the tests. In preorder that is a scan of the start's subtree that enters
/// a node passing the tests (its first child is the next node) and skips the subtree of one that does not. A named
/// `CHILD` neither reaches nor enters an unnamed node. The walk holds one frame for the scan, not one a level, and
/// takes a step a node reached, not the loop's five (a loop tier walk of 411 steps on average at s1000, up to 2,345).
/// The words between `i` and `j` stay, so what reads them (label rows, set mode's reach) reads the loop as before.
pub const CLOSURE: u8 = 0x17;

/// Whether `op` with `mode` is a test of the node alone, which a closure's body may hold.
fn node_test(op: u8, mode: u8) -> bool {
    matches!(op, KIND | FIELD | SUPERTYPE | TEXT) && mode == 0 || op == FLAGS
}

/// The loops of `words` a closure reads in one move (`CLOSURE`), as (i, j, k): none whose body a jump from outside
/// enters.
fn closures(words: &[u32]) -> Vec<(usize, usize, usize)> {
    let len = words.len();
    let mut found = Vec::new();
    for i in 0..len {
        let (op, mode, _) = split(words[i]);
        if op != CHILD || i + 3 >= len {
            continue;
        }
        let (fork, _, fork_to) = split(words[i + 1]);
        let (goto, _, k) = split(words[i + 2]);
        if fork != FORK || usize::from(fork_to) != i + 3 || goto != GOTO || mode > NAMED {
            continue;
        }
        let Some(j) = (i + 3..len).find(|&pc| !node_test(split(words[pc]).0, split(words[pc]).1)) else { continue };
        let (back, _, back_to) = split(words[j]);
        let k = usize::from(k);
        if back != GOTO || usize::from(back_to) != i || (i + 1..=j).contains(&k) || k >= len {
            continue;
        }
        // No jump from outside the body lands inside it.
        let entered = words.iter().enumerate().any(|(pc, &word)| {
            let (op, _, to) = split(word);
            matches!(op, FORK | GOTO) && !(i + 1..=j).contains(&pc) && (i + 1..=j).contains(&usize::from(to))
        });
        if !entered {
            found.push((i, j, k));
        }
    }
    found
}

/// A walk outgrew its frames, captures or steps, or read a cursor it never saved.
#[derive(Debug, PartialEq, Eq)]
pub struct Overflow(pub(in crate::code_rule_dsl) &'static str);

#[derive(Clone, Debug)]
pub struct Micro {
    /// The program's words, each `TEXT`'s operand its slot in `texts`.
    pub words: Vector<u32>,
    /// Each text test's value (an index into the program's values) and the kind its node has, where
    /// the test follows a kind test that no jump skips (its domain).
    pub texts: Vec<(u16, Option<u16>)>,
    /// Set mode's reach (`set_mode::Reach`): a walk emits each label once and drops a frame that
    /// can emit no label not yet fired; None for an exact program.
    pub(in crate::code_rule_dsl) reach: Option<super::set_mode::Reach>,
}

#[derive(Clone, Copy)]
struct State {
    pc: u16,
    node: u32,
    cursors: [u32; CURSORS],
    captures: [u32; ROOT_CAPTURES],
    /// Each capture's label (`CAPTURE`'s operand).
    labels: [u16; ROOT_CAPTURES],
    captured: u8,
}

/// A root walk's path that emits (decision 0024 §3): its start, the emit's output label, and its
/// captures as (capture label, node), in capture order. Integers only: spans and text are the
/// tape's, read where a row needs them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RootRecord {
    pub start: u32,
    pub label: u16,
    pub captured: u8,
    pub captures: [(u16, u32); ROOT_CAPTURES],
}

impl RootRecord {
    pub fn captures(&self) -> &[(u16, u32)] {
        &self.captures[..usize::from(self.captured)]
    }
}

/// What a frame resumes: a forked path, or a move's next candidate.
#[derive(Clone, Copy)]
enum Resume {
    Path,
    Children { next: u32, named: bool },
    Descend { next: u32, end: u32, named: bool },
    Following { next: u32, named: bool },
    /// A closure's scan (`CLOSURE`): the next node in preorder up to `end`, entered where it passes the words
    /// `tests`.
    Closure { next: u32, end: u32, named: bool, tests: (u16, u16) },
}

/// What a walk marks at each path that emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emit {
    /// The start, once: a roots label (the walk stops at the first).
    Start,
    /// The start, at every path: a count by root.
    EveryStart,
    /// Each node the path captured: a targets label, or a count by captured node.
    Captures,
}

impl Emit {
    /// A pass's mode as `metal_label_passes` routes it: 0 roots, 1 captured, 2 and 3 counts.
    pub(in crate::code_rule_dsl) fn of_mode(mode: u32) -> Self {
        match mode {
            0 => Self::Start,
            2 => Self::EveryStart,
            _ => Self::Captures,
        }
    }
}

/// A walk's frames, kept between walks so a sweep allocates them once.
#[derive(Default)]
pub struct Frames(Vec<(State, Resume)>);

impl Micro {
    /// Why `program` is not a micro walk: its first operation outside the walk's, by name.
    pub fn refusal(program: &Program) -> &'static str {
        if program.tree_sitter_query || !program.directives.is_empty() || !program.output_program.instructions.is_empty() {
            return "query, directives or output";
        }
        for &word in &program.words {
            let (op, mode, arg) = split(word);
            let name = match op {
                // `of` takes a plain text test as a slot, whatever its value program.
                TEXT if mode == 0 && usize::from(arg) < program.value_programs.len() => continue,
                TEXT => match program.value_programs.get(usize::from(arg)) {
                    Some(ValueProgram::Equal { .. }) => "text equal",
                    Some(ValueProgram::Prefix { .. }) => "text prefix",
                    Some(ValueProgram::Regex(_)) => "text regex",
                    _ => "text lua",
                },
                SIZE => "size",
                ASSERT => "assert",
                FIRST | LAST => "first or last",
                ABSENT_FIELD => "absent field",
                REPEAT_BEGIN | REPEAT_BUMP | REPEAT_END => "repeat",
                FORK if mode != 0 => "greedy fork",
                KIND | FIELD | SUPERTYPE if mode != 0 => "test mode",
                SAVE_CURSOR | RESTORE_CURSOR if usize::from(arg) >= CURSORS => "cursors",
                CHILD | DESCEND | NEXT | FOLLOWING if mode != 0 && mode != NAMED => "axis mode",
                STOP | CAPTURE | EMIT | PARENT | FLAGS | KIND | FIELD | SUPERTYPE | CHILD | DESCEND | NEXT | FOLLOWING
                | SAVE_CURSOR | RESTORE_CURSOR | FORK | GOTO => continue,
                _ => "op",
            };
            return name;
        }
        "other"
    }

    /// `program` as a micro walk, where every operation is one.
    pub fn of(program: &Program) -> Option<Self> {
        if program.tree_sitter_query
            || !program.directives.is_empty()
            || !program.output_program.instructions.is_empty()
            || program.words.is_empty()
            || program.words.len() > usize::from(u16::MAX)
        {
            return None;
        }
        let len = program.words.len();
        let walks = program.words.iter().all(|&word| {
            let (op, mode, arg) = split(word);
            match op {
                STOP | CAPTURE | EMIT | PARENT | FLAGS => true,
                KIND | FIELD | SUPERTYPE => mode == 0,
                CHILD | DESCEND | NEXT | FOLLOWING => mode == 0 || mode == NAMED,
                SAVE_CURSOR | RESTORE_CURSOR => usize::from(arg) < CURSORS,
                TEXT => mode == 0 && usize::from(arg) < program.value_programs.len(),
                FORK => mode == 0 && usize::from(arg) < len,
                GOTO => usize::from(arg) < len,
                _ => false,
            }
        });
        if !walks {
            return None;
        }
        // A text test reads a fixed predicate of its node: a slot of bits (`texts`), not a regex.
        let targets = program
            .words
            .iter()
            .filter_map(|&word| match split(word) {
                (FORK | GOTO, _, arg) => Some(arg),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let (mut words, mut texts) = (rerail_blocks::vector::Vector::from(&program.words[..]), Vec::<(u16, Option<u16>)>::new());
        for pc in 0..words.len() {
            let (op, mode, value) = split(words[pc]);
            if op != TEXT {
                continue;
            }
            let kind = (pc > 0 && !targets.contains(&(pc as u16)))
                .then(|| split(words[pc - 1]))
                .and_then(|(op, mode, arg)| (op == KIND && mode == 0).then_some(arg));
            let slot = texts.iter().position(|&text| text == (value, kind)).unwrap_or_else(|| {
                texts.push((value, kind));
                texts.len() - 1
            });
            words[pc] = u32::from(op) | u32::from(mode) << 8 | (slot as u32) << 16;
        }
        // Set mode's reach reads the loop's words as they were (`CLOSURE` keeps them): one from the loop's `CHILD`.
        let reach = if program.set_mode { super::set_mode::Reach::of(&words) } else { None };
        for (i, j, _) in closures(&words) {
            let (_, mode, _) = split(words[i]);
            words[i] = u32::from(CLOSURE) | u32::from(mode) << 8 | (j as u32) << 16;
        }
        Some(Self { words, texts, reach })
    }

    /// Whether a walk ends at its first emit: set mode with one label (the device's root walks
    /// read this, `metal_label_passes`).
    pub fn key_stop(&self) -> bool {
        self.reach.as_ref().is_some_and(|reach| reach.labels().len() == 1)
    }

    /// Whether the walk reads a closure (`CLOSURE`): its length follows its start's subtree.
    pub fn closes(&self) -> bool {
        self.words.iter().any(|&word| split(word).0 == CLOSURE)
    }

    /// The walk's words as (op, mode, arg), for diagnostics.
    pub fn ops(&self) -> Vec<(u8, u8, u16)> {
        self.words.iter().map(|&word| split(word)).collect()
    }

    /// The most frames a walk of this program holds at once. The frames on the stack were pushed
    /// at increasing words: a path goes back only by a jump whose loop holds no pushing word (an
    /// axis step or a fork), so it never returns before a word that pushed. Each pushing word
    /// then holds at most one frame. `None` where a loop pushes.
    /// A closure's body (`CLOSURE`) is never run: its words are not counted.
    pub fn depth(&self) -> Option<usize> {
        let mut run = vec![true; self.words.len()];
        for (pc, &word) in self.words.iter().enumerate() {
            let (op, _, j) = split(word);
            if op == CLOSURE {
                run[pc + 1..=usize::from(j)].fill(false);
            }
        }
        let pushes = |pc: usize| run[pc] && matches!(split(self.words[pc]).0, FORK | CHILD | DESCEND | FOLLOWING | CLOSURE);
        for (pc, &word) in self.words.iter().enumerate() {
            let (op, _, arg) = split(word);
            if run[pc] && matches!(op, FORK | GOTO) && usize::from(arg) <= pc && (usize::from(arg)..=pc).any(pushes) {
                return None;
            }
        }
        Some((0..self.words.len()).filter(|&pc| pushes(pc)).count())
    }

    /// Each text slot's bits on `tape` (bit `n` of slot `s`: node `n` passes text test `s`), by the
    /// program's own value programs; `None` where one fails (its work limit), so the program runs
    /// on the interpreter.
    ///
    /// The lowered slots the tape has no row for are decided together, by one pass over its text
    /// (`text::scan::Batch`: every slot's literals in one searcher), where each made a pass of its own
    /// (`scan`), and only at the nodes of their kinds where each names one; a slot the batch cannot
    /// decide on the tape is scanned alone, as before.
    /// `RERAIL_TEXTS_BATCH=off`: each its own pass.
    pub fn texts(&self, program: &Program, tape: &TapeDoc) -> Option<Vec<Vector<u64>>> {
        let mut out: Vec<Option<Vector<u64>>> = vec![None; self.texts.len()];
        let scanned: Vec<(usize, std::sync::Arc<crate::code_rule_dsl::text::Lowered>)> = (0..self.texts.len())
            .filter(|&slot| tape.transducer_text_row(&self.slot_key(program, slot)).is_none())
            .filter_map(|slot| self.lowered(program, slot).map(|lowered| (slot, lowered)))
            .collect();
        if scanned.len() > 1 && !std::env::var("RERAIL_TEXTS_BATCH").is_ok_and(|v| v == "off") {
            let batch = batch_of(scanned.iter().map(|(_, lowered)| std::sync::Arc::clone(lowered)).collect());
            let len = tape.transducer_len();
            // Only the nodes of the slots' kinds, where every slot names its kind: a walk reads a slot after its
            // kind test, and these rows are the walk's own (no other reads them off the tape).
            let kinds: Option<Vec<u16>> = scanned.iter().map(|&(slot, _)| self.texts[slot].1).collect();
            let candidates = match kinds {
                Some(kinds) => (0..len as u32).filter(|&node| kinds.contains(&tape.transducer_kind(node))).collect::<Vec<_>>(),
                None => (0..len as u32).collect::<Vec<_>>(),
            };
            let span = |node: u32| tape.transducer_span(node);
            let nodes = crate::code_rule_dsl::text::scan::Nodes { text: tape.transducer_source(), len, candidates: &candidates, span: &span };
            for ((slot, _), bits) in scanned.iter().zip(batch.bits(&nodes)) {
                out[*slot] = bits;
            }
            crate::code_rule_dsl::prof::count("texts.batched", scanned.len());
            #[cfg(feature = "test-hooks")]
            TEXTS_BATCHED.fetch_add(scanned.len() as u64, std::sync::atomic::Ordering::Relaxed);
        }
        out.into_iter().enumerate().map(|(slot, bits)| bits.or_else(|| self.slot(program, slot, tape))).collect()
    }

    /// Slot `slot`'s bits on `tape` (`texts`): the term index's row where the tape has it
    /// (`R[tid]`, `prefilter::terms`), else each node's text tested.
    pub fn slot(&self, program: &Program, slot: usize, tape: &TapeDoc) -> Option<Vector<u64>> {
        if let Some(row) = tape.transducer_text_row(&self.slot_key(program, slot)) {
            crate::code_rule_dsl::prof::count("texts.indexed", 1);
            // `RERAIL_TEXTS_CHECK`: the index's row against the text's.
            if std::env::var_os("RERAIL_TEXTS_CHECK").is_some() {
                let scanned = self.scan(program, slot, tape);
                if scanned.as_deref() != Some(&row[..]) {
                    crate::code_rule_dsl::prof::count("texts.check_differ", 1);
                    eprintln!("TEXTS differ: {}", self.slot_key(program, slot));
                } else {
                    crate::code_rule_dsl::prof::count("texts.check_same", 1);
                }
            }
            return Some(Vector::from(&row[..]));
        }
        crate::code_rule_dsl::prof::count("texts.scanned", 1);
        self.scan(program, slot, tape)
    }

    /// Whether node `node`'s text passes slot `slot`'s test (its kind aside).
    pub(in crate::code_rule_dsl) fn test(&self, program: &Program, slot: usize, tape: &TapeDoc, node: u32) -> Option<bool> {
        if let Some(lowered) = self.lowered(program, slot) {
            return lowered.compiled().is_match(tape.transducer_text(node));
        }
        let (value, _) = self.texts[slot];
        let mut work = 0;
        program.value_programs[usize::from(value)].is_match(tape.transducer_text(node), &program.strings, &mut work).ok()
    }

    /// Slot `slot`'s test in the text layer (decision 0042); `None` for a Lua pattern, which keeps
    /// its value program.
    pub fn lowered(&self, program: &Program, slot: usize) -> Option<std::sync::Arc<crate::code_rule_dsl::text::Lowered>> {
        use crate::code_rule_dsl::text::{Domain, Source, Spelling, lower};
        let (value, _) = self.texts[slot];
        let string = |index: u16| String::from_utf8(program.strings.get(usize::from(index))?.clone()).ok();
        let source = match &program.predicates[usize::from(value)] {
            TextPredicate::Equal(index) => Source::of(Spelling::Equal(string(*index)?)),
            TextPredicate::Prefix(index) => Source::of(Spelling::Prefix(string(*index)?)),
            TextPredicate::Regex { source, .. } => Source::regex(string(*source)?),
            TextPredicate::LuaPattern { .. } => return None,
        };
        lower(&source, Domain::ANY).ok()
    }

    /// Slot `slot`'s bits on `tape`, from one pass over the file's text (`text::scan`), not each
    /// node's; a Lua pattern on each node's text. A lowered test's bits cover every node, whatever
    /// the slot's kind: they are keyed by plan alone (`slot_key`).
    fn scan(&self, program: &Program, slot: usize, tape: &TapeDoc) -> Option<Vector<u64>> {
        let (value, kind) = self.texts[slot];
        let len = tape.transducer_len();
        if let Some(lowered) = self.lowered(program, slot) {
            let candidates = (0..len as u32).collect::<Vec<_>>();
            let span = |node: u32| tape.transducer_span(node);
            let nodes = crate::code_rule_dsl::text::scan::Nodes { text: tape.transducer_source(), len, candidates: &candidates, span: &span };
            return crate::code_rule_dsl::text::scan::bits(&lowered, &nodes);
        }
        let candidates = (0..len as u32).filter(|&node| kind.is_none_or(|kind| tape.transducer_kind(node) == kind));
        let mut bits = rerail_blocks::vector![0_u64; len.div_ceil(64)];
        let value_program = &program.value_programs[usize::from(value)];
        for node in candidates {
            let mut work = 0;
            if value_program.is_match(tape.transducer_text(node), &program.strings, &mut work).ok()? {
                bits[node as usize / 64] |= 1 << (node % 64);
            }
        }
        Some(bits)
    }

    /// What slot `slot`'s bits depend on, as a key. Passes whose slots share a key share their bits.
    /// A lowered test's key is its plan's (decision 0042: equal however spelt), with no kind: its
    /// bits cover every node, and a walk reads them only after the slot's kind test, so one row
    /// serves every walk with the test (a fused walk's slots, whose kind is unknown, included).
    /// Another test's key is its value program, the strings it reads and its kind.
    pub fn slot_key(&self, program: &Program, slot: usize) -> String {
        let (value, kind) = self.texts[slot];
        if let Some(lowered) = self.lowered(program, slot) {
            return lowered.key.0.clone();
        }
        let value = &program.value_programs[usize::from(value)];
        let strings = match value {
            ValueProgram::Equal { string } | ValueProgram::Prefix { string } => vec![program.strings[usize::from(*string)].clone()],
            ValueProgram::Regex(_) => Vec::new(),
            _ => program.strings.clone(),
        };
        format!("{value:?}|{strings:?}|{kind:?}")
    }

    /// The walk from `start` on `tape`, whose labels (classes from `DERIVED_CLASS_BASE`) are
    /// `labels` and whose text slots are `texts` (`Micro::texts`): `mark` takes what `emit` says of
    /// each output (a count tallies one call a mark).
    pub fn run(
        &self,
        tape: &TapeDoc,
        labels: &[Vector<u64>],
        texts: &[Vector<u64>],
        start: u32,
        emit: Emit,
        frames: &mut Frames,
        mark: &mut impl FnMut(u32),
    ) -> Result<(), Overflow> {
        self.walk(tape, labels, texts, start, CAPTURES, frames, &mut |state: &State, _| match emit {
            Emit::Start => {
                mark(start);
                true
            }
            Emit::EveryStart => {
                mark(start);
                false
            }
            Emit::Captures => {
                state.captures[..usize::from(state.captured)].iter().for_each(|&node| mark(node));
                false
            }
        })
    }

    /// A fused program's walk (`fusion::Fused`) from `start`: `mark` called with each emit's label
    /// (its member) and node, as `run` marks them. A start's walk does not end at its first emit,
    /// which answers one member: in set mode each member's later emits are skipped instead.
    #[allow(clippy::too_many_arguments)]
    pub fn run_labelled(
        &self,
        tape: &TapeDoc,
        labels: &[Vector<u64>],
        texts: &[Vector<u64>],
        start: u32,
        emit: Emit,
        frames: &mut Frames,
        mark: &mut impl FnMut(u16, u32),
    ) -> Result<(), Overflow> {
        self.walk(tape, labels, texts, start, CAPTURES, frames, &mut |state: &State, label| {
            match emit {
                Emit::Start | Emit::EveryStart => mark(label, start),
                Emit::Captures => state.captures[..usize::from(state.captured)].iter().for_each(|&node| mark(label, node)),
            }
            false
        })
    }

    /// A root program's walk from `start` on `tape` (labelled: `transducer_labels`), every path
    /// that emits appended to `out` as a record, in the walk's order.
    pub fn records(
        &self,
        tape: &TapeDoc,
        texts: &[Vector<u64>],
        start: u32,
        frames: &mut Frames,
        out: &mut Vec<RootRecord>,
    ) -> Result<(), Overflow> {
        self.walk(tape, tape.transducer_labels(), texts, start, ROOT_CAPTURES, frames, &mut |state: &State, label| {
            let mut captures = [(0_u16, NONE); ROOT_CAPTURES];
            for (at, slot) in captures.iter_mut().enumerate().take(usize::from(state.captured)) {
                *slot = (state.labels[at], state.captures[at]);
            }
            out.push(RootRecord { start, label, captured: state.captured, captures });
            false
        })
    }

    /// The walk from `start`, `emitted` called at each path that emits with the emit's label
    /// (`true`: the walk ends there); a path holds at most `most` captures.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        tape: &TapeDoc,
        labels: &[Vector<u64>],
        texts: &[Vector<u64>],
        start: u32,
        most: usize,
        frames: &mut Frames,
        emitted: &mut impl FnMut(&State, u16) -> bool,
    ) -> Result<(), Overflow> {
        let stack = &mut frames.0;
        stack.clear();
        let has = |node: u32, class: u16| {
            if class >= DERIVED_CLASS_BASE {
                labels
                    .get(usize::from(class - DERIVED_CLASS_BASE))
                    .and_then(|bits| bits.get(node as usize / 64))
                    .is_some_and(|word| word >> (node % 64) & 1 != 0)
            } else {
                tape.transducer_has_supertype(node, class)
            }
        };
        // A test of the node alone (`node_test`), as the walk's words read it.
        let passes = |word: u32, node: u32| {
            let (op, mode, arg) = split(word);
            match op {
                KIND => tape.transducer_kind(node) == arg,
                FIELD => tape.transducer_field(node) == arg,
                FLAGS => {
                    let flags = tape.transducer_flags(node);
                    flags & mode == mode && flags & arg as u8 == 0
                }
                SUPERTYPE => has(node, arg),
                TEXT => texts[usize::from(arg)][node as usize / 64] >> (node % 64) & 1 != 0,
                _ => false,
            }
        };
        let enters = |node: u32, (from, to): (u16, u16)| (from..to).all(|pc| passes(self.words[usize::from(pc)], node));
        let mut state = State {
            pc: 0,
            node: start,
            cursors: [NONE; CURSORS],
            captures: [NONE; ROOT_CAPTURES],
            labels: [0; ROOT_CAPTURES],
            captured: 0,
        };
        let mut steps = 0_u32;
        let mut fired = 0_u64;
        let limit = self::steps(tape.transducer_len(), self.words.len());
        loop {
            // The path from `state` until it ends.
            loop {
                steps += 1;
                if steps > limit {
                    return Err(Overflow("steps"));
                }
                let (op, mode, arg) = split(self.words[usize::from(state.pc)]);
                let named = mode == NAMED;
                let alive = match op {
                    STOP => false,
                    KIND | FIELD | FLAGS | SUPERTYPE | TEXT => passes(self.words[usize::from(state.pc)], state.node),
                    CLOSURE => {
                        let range = tape.transducer_descendants(state.node);
                        let mut resume = Resume::Closure { next: range.start, end: range.end, named, tests: (state.pc + 3, arg) };
                        // Each node reached continues where the loop's exit jumps.
                        let exit = split(self.words[usize::from(state.pc) + 2]).2;
                        match candidate(tape, &mut resume, &enters) {
                            Some(node) => {
                                if stack.len() == FRAMES {
                                    return Err(Overflow("frames"));
                                }
                                stack.push((State { pc: exit, ..state }, resume));
                                state.node = node;
                                state.pc = exit;
                                continue;
                            }
                            None => false,
                        }
                    }
                    PARENT => tape.transducer_parent(state.node).map(|parent| state.node = parent).is_some(),
                    NEXT => tape.transducer_next_sibling(state.node, named).map(|next| state.node = next).is_some(),
                    CHILD | DESCEND | FOLLOWING => {
                        let mut resume = match op {
                            CHILD => Resume::Children { next: tape.transducer_children(state.node).next().unwrap_or(NONE), named },
                            DESCEND => {
                                let range = tape.transducer_descendants(state.node);
                                Resume::Descend { next: range.start, end: range.end, named }
                            }
                            _ => Resume::Following { next: tape.transducer_next_sibling(state.node, named).unwrap_or(NONE), named },
                        };
                        match candidate(tape, &mut resume, &enters) {
                            Some(node) => {
                                if stack.len() == FRAMES {
                                    return Err(Overflow("frames"));
                                }
                                stack.push((State { pc: state.pc + 1, ..state }, resume));
                                state.node = node;
                                true
                            }
                            None => false,
                        }
                    }
                    SAVE_CURSOR => {
                        state.cursors[usize::from(arg)] = state.node;
                        true
                    }
                    RESTORE_CURSOR => match state.cursors[usize::from(arg)] {
                        NONE => return Err(Overflow("cursor")),
                        node => {
                            state.node = node;
                            true
                        }
                    },
                    CAPTURE => {
                        let at = usize::from(state.captured);
                        if at == most {
                            return Err(Overflow("captures"));
                        }
                        state.captures[at] = state.node;
                        state.labels[at] = arg;
                        state.captured += 1;
                        true
                    }
                    FORK => {
                        if stack.len() == FRAMES {
                            return Err(Overflow("frames"));
                        }
                        stack.push((State { pc: arg, ..state }, Resume::Path));
                        true
                    }
                    GOTO => {
                        state.pc = arg;
                        continue;
                    }
                    EMIT => match &self.reach {
                        // Set mode: a label once; the walk ends once every label fired.
                        Some(reach) if fired & reach.bit(arg) != 0 => false,
                        Some(reach) => {
                            fired |= reach.bit(arg);
                            if emitted(&state, arg) || fired == reach.all() {
                                return Ok(());
                            }
                            false
                        }
                        None => {
                            if emitted(&state, arg) {
                                return Ok(());
                            }
                            false
                        }
                    },
                    _ => return Err(Overflow("operation")),
                };
                if !alive {
                    break;
                }
                state.pc += 1;
                if usize::from(state.pc) >= self.words.len() {
                    return Err(Overflow("end"));
                }
            }
            // The next frame with a path left.
            loop {
                let Some((frame, mut resume)) = stack.pop() else {
                    return Ok(());
                };
                if let Some(reach) = &self.reach
                    && !reach.live(frame.pc, fired)
                {
                    continue;
                }
                if let Resume::Path = resume {
                    state = frame;
                    break;
                }
                if let Some(node) = candidate(tape, &mut resume, &enters) {
                    stack.push((frame, resume));
                    state = State { node, ..frame };
                    break;
                }
            }
        }
    }
}

/// A move's next candidate, advancing past it; a closure's enters a node that `enters` passes.
fn candidate(tape: &TapeDoc, resume: &mut Resume, enters: &dyn Fn(u32, (u16, u16)) -> bool) -> Option<u32> {
    let named_ok = |node: u32, named: bool| !named || tape.transducer_flags(node) & 1 != 0;
    match resume {
        Resume::Path => None,
        Resume::Children { next, named } => {
            while *next != NONE {
                let node = *next;
                *next = tape.transducer_next_sibling(node, false).unwrap_or(NONE);
                if named_ok(node, *named) {
                    return Some(node);
                }
            }
            None
        }
        Resume::Descend { next, end, named } => {
            while *next < *end {
                let node = *next;
                *next += 1;
                if named_ok(node, *named) {
                    return Some(node);
                }
            }
            None
        }
        Resume::Following { next, named } => {
            let node = *next;
            (node != NONE).then(|| {
                *next = tape.transducer_next_sibling(node, *named).unwrap_or(NONE);
                node
            })
        }
        Resume::Closure { next, end, named, tests } => {
            while *next < *end {
                let node = *next;
                let subtree = tape.transducer_descendants(node).end;
                if !named_ok(node, *named) {
                    *next = subtree;
                    continue;
                }
                *next = if enters(node, *tests) { node + 1 } else { subtree };
                return Some(node);
            }
            None
        }
    }
}

/// Tests: the slots `Micro::texts` decided in a shared pass.
#[cfg(feature = "test-hooks")]
pub static TEXTS_BATCHED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The scan batch of `plans` (`Micro::texts`), made once per set of plans in the run.
fn batch_of(plans: Vec<std::sync::Arc<crate::code_rule_dsl::text::Lowered>>) -> std::sync::Arc<crate::code_rule_dsl::text::scan::Batch> {
    #[derive(Default)]
    struct Batches(std::sync::Mutex<std::collections::HashMap<Vec<crate::code_rule_dsl::text::Key>, std::sync::Arc<crate::code_rule_dsl::text::scan::Batch>>>);
    let key: Vec<crate::code_rule_dsl::text::Key> = plans.iter().map(|plan| plan.key.clone()).collect();
    let held = crate::code_rule_dsl::logic::profile::shared::<Batches>();
    let mut batches = held.0.lock().expect("scan batches");
    std::sync::Arc::clone(batches.entry(key).or_insert_with(|| std::sync::Arc::new(crate::code_rule_dsl::text::scan::Batch::of(plans))))
}
