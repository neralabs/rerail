//! UglyCL programs of delta operations (decision 0731; the *Δwave on UglyCL* page, agreed 2026-12-02). A program's
//! kernels are the executor's operations: each declared to UglyCL by its interface (`declarations`: a row a slot, a
//! block's, or a `WORD` row for a slot of the run's control words; its `ARGS` row its params' structure), and each
//! call of one is a launch of the operation (`Runner::run`), its slots the blocks the program's parameters bind, its
//! params the call's scalars by field.
//!
//! The run's control words are one block (`kind::CONTROL`), made at the run's start with the layout's first values.
//! What the device decides is the gate's: its code runs as an operation, `uglycl_gate`, over that block (its twin
//! `rerail_delta_twins::uglycl`, its UKL version `ukl/uglycl/gate.h`'s interpreter, UglyCL's own kernel's), the code in
//! a block of its own, made once a run for each code. A park is the host's read of control words through the
//! directory. A launch under a guard of the device's runs only where the guard holds: on the CPU (its twins) the
//! guard's words are read first, as a park reads them, a read that costs no flush there (and kept until gate code or a
//! `WORD` row writes them); on a device the guard is its command's first kernel's (`Runner::run_guarded`,
//! `delta_guard`), with no wait for the host.
//!
//! On a device the run's launches queue into one command (the directory's batch, AD-001, opened by the run where none
//! is open), the host waiting on it only at a park. A loop the device ends is launched in batches of turns
//! (`Launcher::batch`): on the CPU a park after each turn, so no turn past its end is launched; on a device, batches
//! that double, so at most twice the turns it needs.

use crate::dir::{BlockId, Directory};
use crate::op::{Across, Found, Independence, Mode, Output, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table};
use rerail_delta_twins::uglycl::{self as twin, GateP};
use rerail_uglycl::{Arg, Checked, Launch, Launcher, Layout};
pub use rerail_uglycl::Report;
use rerail_ukl_rows::{Declared, DeclaredRow, DeclaredStruct};
use std::collections::HashMap;

static GATE_PHASES: [Phase; 1] = [Phase::lanes("run", Found::Fixed, Across::Ordered, Output::InPlace, &[])];

/// `uglycl_gate`: the gate's code over the run's control words, one item.
pub static GATE: Signature = Signature::of(&crate::op::interfaces::UGLYCL_GATE, ParamsLayout::of::<GateP>(), &GATE_PHASES, Independence::Not("one item: the gate's code in order"), gate_facts);

/// The control words' facts: each word by its place.
fn gate_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot != twin::G_CTL {
        return Vec::new();
    }
    control_words(bytes)
}

/// A control block's words as facts, each by its place.
pub fn control_words(bytes: &[u8]) -> Vec<Vec<i64>> {
    bytes[BODY_AT..].as_chunks::<4>().0.iter().enumerate().map(|(i, w)| vec![i as i64, i64::from(u32::from_le_bytes(*w))]).collect()
}

/// The module's operation declared, its twin registered as its reference.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let op = reg.declare(&GATE)?;
    reg.register_reference(Version::twin(op, "uglycl_gate twin", twin::GATE_PHASES, &GATE_PHASES))
}

/// The operations a program calls, as UglyCL's declarations: each one's rows, and its params' structure.
pub struct Declarations {
    pub kernels: &'static [Declared],
    pub structs: &'static [DeclaredStruct],
}

/// `sigs` declared to UglyCL, made once by the caller (each declaration lives as long as the process): a slot a
/// buffer row of a block (`ukl_block`), by its mode, or a `WORD` row (`uint32_t`) for a slot of the run's control
/// words; then the `ARGS` row of the params' structure, whose fields are the scalars a call passes.
pub fn declarations(sigs: &[&'static Signature]) -> Declarations {
    let mut kernels = Vec::with_capacity(sigs.len());
    let mut structs: Vec<DeclaredStruct> = Vec::new();
    for sig in sigs {
        let mut rows: Vec<DeclaredRow> = sig
            .slots
            .iter()
            .map(|s| match s.mode {
                Mode::Word => DeclaredRow { access: "WORD", ty: "uint32_t", name: s.name, bounds: "[1]" },
                m => DeclaredRow { access: m.ukl(), ty: "ukl_block", name: s.name, bounds: "[1]" },
            })
            .collect();
        rows.push(DeclaredRow { access: "ARGS", ty: sig.params.name, name: "p", bounds: "" });
        kernels.push(Declared { library: "delta_exec", name: sig.name, rows: Box::leak(rows.into_boxed_slice()) });
        if !structs.iter().any(|s| s.name == sig.params.name) {
            let fields: Vec<&'static str> = sig.params.fields.iter().map(|f| f.name).collect();
            let types: Vec<&'static str> = sig.params.fields.iter().map(|f| f.c).collect();
            structs.push(DeclaredStruct { name: sig.params.name, fields: Box::leak(fields.into_boxed_slice()), types: Box::leak(types.into_boxed_slice()) });
        }
    }
    Declarations { kernels: Box::leak(kernels.into_boxed_slice()), structs: Box::leak(structs.into_boxed_slice()) }
}

/// A program checked against its operations: what `run` runs.
pub struct Program {
    pub checked: Checked,
    sigs: Vec<&'static Signature>,
}

impl Program {
    /// `text`'s program `entry` (its calls linked), checked against `sigs`' declarations (`declarations`, made once).
    pub fn new(text: &str, entry: &str, sigs: &[&'static Signature], decl: &Declarations) -> Result<Program, String> {
        let programs = rerail_uglycl::parse_programs(text)?;
        let program = rerail_uglycl::link(&programs, entry)?;
        let checked = rerail_uglycl::check(program, decl.kernels, decl.structs).map_err(|e| e.join("\n"))?;
        Ok(Program { checked, sigs: sigs.to_vec() })
    }
}

/// `program` run by `ops` in `dir`: each buffer parameter the block `blocks` names it by, each scalar `scalars`'. Its
/// report: its launches, gates, parks and the control words at its end.
pub fn run(ops: &Runner, dir: &mut Directory, program: &Program, blocks: &[(&str, BlockId)], scalars: &[(&str, i64)]) -> Result<Report, String> {
    let params = &program.checked.program.params;
    let mut bound = vec![None; params.len()];
    for &(name, id) in blocks {
        let i = params.iter().position(|p| p == name).ok_or_else(|| format!("{}: no parameter {name}", program.checked.program.name))?;
        bound[i] = Some(id);
    }
    let mut l = Run { ops, dir, program, bound, ctl: None, words: 0, known: Vec::new(), codes: HashMap::new(), opened: false, stop: None, stopped: None };
    let r = rerail_uglycl::run(&program.checked, scalars, &mut l);
    let closed = l.release();
    let r = r?;
    closed.map(|()| r)
}

/// A launch a run stopped before (`run_until`): its operation, slots and params.
#[cfg(any(test, feature = "test-hooks"))]
pub type Stopped = (&'static Signature, Vec<BlockId>, Vec<u8>);

/// What `run_until` asks before each launch: whether to stop before it, given the directory and the launch.
#[cfg(any(test, feature = "test-hooks"))]
pub type Stop<'s> = &'s mut dyn FnMut(&Directory, &'static Signature, &[BlockId], &[u8]) -> bool;

/// `run`, stopped before the first launch `stop` says to (a test's case: the state its launch starts from, every
/// launch before it run). Its blocks are kept (the run's control words among them, which a gate's slot names).
#[cfg(any(test, feature = "test-hooks"))]
pub fn run_until(ops: &Runner, dir: &mut Directory, program: &Program, blocks: &[(&str, BlockId)], scalars: &[(&str, i64)], stop: Stop<'_>) -> Result<Option<Stopped>, String> {
    let params = &program.checked.program.params;
    let mut bound = vec![None; params.len()];
    for &(name, id) in blocks {
        let i = params.iter().position(|p| p == name).ok_or_else(|| format!("{}: no parameter {name}", program.checked.program.name))?;
        bound[i] = Some(id);
    }
    let mut l = Run { ops, dir, program, bound, ctl: None, words: 0, known: Vec::new(), codes: HashMap::new(), opened: false, stop: Some(stop), stopped: None };
    let r = rerail_uglycl::run(&program.checked, scalars, &mut l);
    match l.stopped.take() {
        Some(s) => Ok(Some(s)),
        None => {
            let closed = l.release();
            r?;
            closed.map(|()| None)
        }
    }
}

/// A run's launcher: the runner, the directory, each parameter's block, the control block and the blocks of the
/// gate's codes.
struct Run<'a> {
    ops: &'a Runner,
    dir: &'a mut Directory,
    program: &'a Program,
    bound: Vec<Option<BlockId>>,
    ctl: Option<BlockId>,
    words: u32,
    /// The control words the host has read and nothing has written since: gate code may write any word, an
    /// operation only the word its WORD row is passed.
    known: Vec<Option<u32>>,
    codes: HashMap<Vec<u32>, BlockId>,
    /// Whether the run opened the directory's batch (and closes it at its end).
    opened: bool,
    /// A test's stop (`run_until`), and the launch it stopped before.
    #[cfg(any(test, feature = "test-hooks"))]
    stop: Option<Stop<'a>>,
    #[cfg(any(test, feature = "test-hooks"))]
    stopped: Option<Stopped>,
    #[cfg(not(any(test, feature = "test-hooks")))]
    stop: Option<()>,
    #[cfg(not(any(test, feature = "test-hooks")))]
    stopped: Option<()>,
}

impl Run<'_> {
    fn ctl(&self) -> Result<BlockId, String> {
        self.ctl.ok_or_else(|| "the run's control words before its start".to_string())
    }

    /// Control words `slots`, read on the host through the directory (a park's read) unless each is known.
    fn read(&mut self, slots: &[u32]) -> Result<Vec<u32>, String> {
        let (Some(&lo), Some(&hi)) = (slots.iter().min(), slots.iter().max()) else { return Ok(Vec::new()) };
        if hi >= self.words {
            return Err(format!("a read of control word {hi} of {}", self.words));
        }
        if let Some(known) = slots.iter().map(|&s| self.known[s as usize]).collect::<Option<Vec<u32>>>() {
            return Ok(known);
        }
        let r = self.dir.read_range("a program's control words", self.ctl()?, BODY_AT + 4 * lo as usize, 4 * (hi - lo + 1) as usize)?;
        let b = r.bytes();
        for s in lo..=hi {
            let at = 4 * (s - lo) as usize;
            self.known[s as usize] = Some(u32::from_le_bytes(b[at..at + 4].try_into().expect("4 bytes")));
        }
        drop(r);
        Ok(slots.iter().map(|&s| self.known[s as usize].expect("read")).collect())
    }

    /// Every control word unknown (gate code ran).
    fn forget(&mut self) {
        self.known.iter_mut().for_each(|k| *k = None);
    }

    /// The run's blocks let go, the batch it opened closed first (its launches finished): the batch's error, if any.
    fn release(&mut self) -> Result<(), String> {
        let closed = if std::mem::take(&mut self.opened) { self.dir.close_batch() } else { Ok(()) };
        for (_, b) in self.codes.drain() {
            self.dir.release(b);
        }
        if let Some(c) = self.ctl.take() {
            self.dir.release(c);
        }
        closed
    }
}

impl Launcher for Run<'_> {
    fn begin(&mut self, layout: &Layout) -> Result<(), String> {
        if !layout.rooms.is_empty() || !layout.queues.is_empty() || layout.sels > 0 {
            return Err("a program of delta operations has no rooms, queues or launches by kind: its operations size their own slots".into());
        }
        let words = layout.control.len();
        let first = &layout.control;
        let ctl = self.ops.input(self.dir, kind::CONTROL, 4 * words, |b| {
            for (i, w) in first.iter().enumerate() {
                b[BODY_AT + 4 * i..BODY_AT + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
            }
        })?;
        self.ctl = Some(ctl);
        self.words = words as u32;
        // On a device its launches queue into one command (AD-001), the host waiting on it only at a park.
        if !self.ops.on_cpu() && self.dir.batching().is_none() {
            self.ops.open_batch(self.dir);
            self.opened = true;
        }
        self.known = first.iter().map(|&w| Some(w)).collect();
        Ok(())
    }

    fn gate(&mut self, code: &[u32]) -> Result<(), String> {
        let ctl = self.ctl()?;
        let block = match self.codes.get(code) {
            Some(&b) => b,
            None => {
                let b = self.ops.input(self.dir, kind::CONTROL, 4 * code.len(), |b| {
                    for (i, w) in code.iter().enumerate() {
                        b[BODY_AT + 4 * i..BODY_AT + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
                    }
                })?;
                self.codes.insert(code.to_vec(), b);
                b
            }
        };
        self.forget();
        let mut p = [0u8; <GateP as rerail_delta_twins::Params>::SIZE];
        rerail_delta_twins::Params::write(&GateP { code: code.len() as u32, words: self.words }, &mut p);
        self.ops.run(self.dir, &GATE, &[ctl, block], &p, Tiling::WHOLE).map_err(|e| {
            let why = e.rsplit("why ").next().and_then(|w| w.split(')').next()).and_then(|w| w.parse::<usize>().ok());
            match why.and_then(|w| twin::WHY.get(w)) {
                Some(w) => format!("the gate refused its code: {w}"),
                None => e,
            }
        })
    }

    fn launch(&mut self, l: &Launch) -> Result<(), String> {
        let sig = *self.program.sigs.iter().find(|s| s.name == l.kernel.name).ok_or_else(|| format!("{}: not an operation of the program's", l.kernel.name))?;
        if !l.pre.is_empty() {
            self.gate(l.pre)?;
        }
        if let Some(g) = &l.gated {
            if g.over.is_some() {
                return Err("a grid over a word: an operation sizes its own phases".into());
            }
            if self.ops.on_cpu() {
                let slots: Vec<u32> = g.chain.iter().map(|c| c.slot).collect();
                let words = self.read(&slots)?;
                if !g.chain.iter().zip(&words).all(|(c, &w)| (w != 0) != c.negated) {
                    return Ok(());
                }
            }
        }
        // On a device the guard is its command's first kernel's (`delta_guard`): no read of the host's.
        let guard = l.gated.as_ref().filter(|_| !self.ops.on_cpu()).map(|g| crate::op::Guard { ctl: self.ctl.expect("begun"), words: g.chain.iter().map(|c| (c.slot, c.negated)).collect() });
        let mut slots = Vec::with_capacity(sig.slots.len());
        let mut written = Vec::new();
        for spec in sig.slots {
            let arg = l.buffers.iter().find(|(r, _)| *r == spec.name).map(|b| b.1).ok_or_else(|| format!("its slot {} is not passed", spec.name))?;
            slots.push(match (arg, spec.mode) {
                (Arg::Param(i), m) if m != Mode::Word => self.bound[i].ok_or_else(|| format!("its slot {}: parameter {} is bound to no block", spec.name, self.program.checked.program.params[i]))?,
                (Arg::Control(w), Mode::Word) => {
                    written.push(w);
                    self.ctl()?
                }
                (a, _) => return Err(format!("its slot {} is passed {a:?}: a block parameter's, or a word for a WORD row", spec.name)),
            });
        }
        let mut params = vec![0u8; sig.params.size];
        for f in sig.params.fields {
            let v = l.scalars.iter().find(|(n, _)| *n == f.name).map(|s| s.1).ok_or_else(|| format!("its params' {} is not passed", f.name))?;
            let at = &mut params[f.at..];
            match f.c {
                "uint32_t" => at[..4].copy_from_slice(&u32::try_from(v).map_err(|_| format!("{} is {v}: not a uint32_t", f.name))?.to_le_bytes()),
                "int32_t" => at[..4].copy_from_slice(&i32::try_from(v).map_err(|_| format!("{} is {v}: not an int32_t", f.name))?.to_le_bytes()),
                "uint64_t" => at[..8].copy_from_slice(&u64::try_from(v).map_err(|_| format!("{} is {v}: not a uint64_t", f.name))?.to_le_bytes()),
                "int64_t" => at[..8].copy_from_slice(&v.to_le_bytes()),
                t => return Err(format!("its params' {} is a {t}: no scalar of a program's", f.name)),
            }
        }
        #[cfg(any(test, feature = "test-hooks"))]
        if let Some(stop) = self.stop.as_mut()
            && stop(self.dir, sig, &slots, &params)
        {
            self.stopped = Some((sig, slots, params));
            return Err("stopped before this launch (a test's case)".into());
        }
        // The words its WORD rows are passed, unknown from its launch on.
        for w in written {
            if let Some(k) = self.known.get_mut(w as usize) {
                *k = None;
            }
        }
        self.ops.run_guarded(self.dir, sig, &slots, &params, Tiling::WHOLE, guard.as_ref())
    }

    fn end(&mut self) -> Result<Vec<u32>, String> {
        let all: Vec<u32> = (0..self.words).collect();
        self.read(&all)
    }

    fn park(&mut self, slots: &[u32]) -> Result<Vec<u32>, String> {
        self.read(slots)
    }

    /// On the CPU a park costs no flush: a park after each turn, so no turn past a loop's end is launched.
    fn batch(&self, done: u64) -> u64 {
        if self.ops.on_cpu() { 1 } else { done.max(1) }
    }
}
