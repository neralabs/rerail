//! Cone executors (decision 0766): Rust that makes a cone's exits (`program_image::cones`) in place of its rules. A
//! run whose program holds a cone with an executor's key reads the executor's exits as forms (`.form EXIT
//! cone.NAME.EXIT reads …`, `forms::form`), and the cone's other relations are not made: no rows, no symbols
//! interned, no store entries.
//!
//! An executor runs once a batch: its `run` makes the batch's value (`Batch::cone_value`, kept with the batch), and
//! each exit's rows are read off that value (`rows`) where a rule reads the exit. A cone that calls another (reads
//! one of its exits) reads the other's value by its name (`ExecCall::value`), typed, made once for the two, with no
//! rows between them. The rules stay the cone's definition and its executor's tests' oracle.

use super::Batch;
use super::forms::{CrossFormCall, Form, FormCall, FormRows};
use std::any::Any;
use std::sync::Arc;

/// What an executor is given: the form call of the exit that asked first, its reads those of the executor and of every
/// executor it calls (`all_reads`, by name).
pub struct ExecCall<'a> {
    pub call: &'a FormCall<'a>,
    names: &'a [&'a str],
    owner: &'static str,
    caller: Option<&'static str>,
}

impl ExecCall<'_> {
    pub fn batch(&self) -> &Batch {
        self.call.batch
    }
    /// Name of the executor that invoked this one via `ExecCall::value`, or `None` when invoked directly for an exit.
    pub fn caller(&self) -> Option<&'static str> {
        self.caller
    }
    /// Relation `name` of the executor's `reads`.
    pub fn read(&self, name: &str) -> Result<&Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, String> {
        self.read_opt(name).ok_or_else(|| format!("a cone executor's cone reads no {name} here"))
    }
    /// Relation `name` of the executor's `reads`, where its cone in this program reads it: a stage cut from a program
    /// holds a part of the cone, which reads only some (`corpus::swap_cones`). What no exit made here reads.
    pub fn read_opt(&self, name: &str) -> Option<&Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
        let at = self.names.iter().position(|n| *n == name)?;
        self.call.reads.get(at)
    }
    /// The value of executor `name` (one this executor `calls`) over this batch, made now if none of its exits was
    /// read before: a cone that calls another reads it so, typed. `None` for a value of another type.
    pub fn value<T: Any + Send + Sync>(&self, name: &str) -> Result<Option<Arc<T>>, String> {
        let e = executor(name).ok_or_else(|| format!("no cone executor {name}"))?;
        Ok(value_in(e, self.call, self.names, Some(self.owner))?.downcast::<T>().ok())
    }
}

/// What a cross-file executor is given: its reads, every file's rows, by its names of them, and their symbols' texts.
pub struct CrossCall<'a> {
    pub reads: &'a [Arc<dyn crate::code_rule_dsl::facts::vtab::Source>],
    names: &'a [&'a str],
    pub texts: &'a dyn Fn(&[i64]) -> Result<Vec<String>, String>,
}

impl CrossCall<'_> {
    /// Relation `name` of the executor's `reads`, where the program gives it.
    pub fn read_opt(&self, name: &str) -> Option<&Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
        let at = self.names.iter().position(|n| *n == name)?;
        self.reads.get(at)
    }
}

/// A cone's Rust, registered by name (`register`).
pub trait Executor: Send + Sync {
    /// Its name: its exits' forms are `cone.NAME.EXIT`.
    fn name(&self) -> &'static str;
    /// Its rows' version, in its exits' identities (`Form::version`): raised when its Rust makes other rows.
    fn version(&self) -> u32;
    /// The relations whose rules it makes, each with its digest (`cones::Graph::digest`: its name and rules): a
    /// program's cone of its exits holding any other relation, or one of these with other rules, is run by its rules.
    /// Any cone of these alone it makes: a stage cut from a program holds some of them.
    fn relations(&self) -> &'static [(&'static str, u64)];
    /// The exits it can make, each with its columns' types in the engine's names (`node`, `int`, `sym`). A program's
    /// cone of them exits by those its other rules read, or that leave it: only those are made as rows.
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])];
    /// The relations it reads as rows (not the tape's): its cone's inputs, made outside it by rules or by another
    /// executor, the cone drawn with them as inputs (`corpus::swap_cones`).
    fn reads(&self) -> &'static [&'static str];
    /// The relations it answers from the batch's tapes itself (`kind`, a node's kind): inputs of its cone, as `reads`
    /// are, but not read as rows; made only where another rule reads them.
    fn tape(&self) -> &'static [&'static str] {
        &[]
    }
    /// Derived relations that bound the cone (digested by name and excluded from the cone like `reads`), without
    /// being read at runtime by the executor or listed on its `.form ... reads` (e.g. `ann_host` for `python.scopes`,
    /// which holds no host-batch lookup starts and must not taint non-annotation exits like `binding` as depending
    /// on grown tape-value answers).
    fn boundary(&self) -> &'static [&'static str] {
        &[]
    }
    /// The executors whose values it reads (`ExecCall::value`): each one's exits it reads are its inputs.
    fn calls(&self) -> &'static [&'static str] {
        &[]
    }
    /// Whether its cone is cross-file: it runs in the run's cross part over every file's rows and no batch
    /// (`run_cross`, `rows_cross`), not over a batch (`run`, `rows`).
    fn cross(&self) -> bool {
        false
    }
    /// A cross-file executor's value: made once a run (each of the run's forms of its exits reads it).
    fn run_cross(&self, _call: &CrossCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        Err(format!("cone executor {}: no cross part", self.name()))
    }
    /// A cross-file executor's exit `exit`'s rows, read off its value.
    fn rows_cross(&self, _value: &(dyn Any + Send + Sync), _exit: usize, _out: &mut FormRows) -> Result<(), String> {
        Err(format!("cone executor {}: no cross part", self.name()))
    }
    /// The batch's value.
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String>;
    /// Exit `exit`'s rows (its index in `exits`), read off the batch's value: a value held per document, in its local
    /// ids, places its nodes' cells in the batch here.
    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String>;
}

static EXECUTORS: std::sync::Mutex<Vec<(&'static dyn Executor, &'static [&'static dyn Form])>> = std::sync::Mutex::new(Vec::new());

/// Registers `e` with a form for each of its exits; a second registration of its name is none.
pub fn register(e: &'static dyn Executor) {
    let mut all = EXECUTORS.lock().unwrap_or_else(|p| p.into_inner());
    if all.iter().any(|(x, _)| x.name() == e.name()) {
        return;
    }
    let forms: Vec<&'static dyn Form> = (0..e.exits().len())
        .map(|exit| {
            let name: &'static str = Box::leak(format!("cone.{}.{}", e.name(), e.exits()[exit].0).into_boxed_str());
            let f: &'static dyn Form = Box::leak(Box::new(Exit { e, exit, name }));
            f
        })
        .collect();
    all.push((e, Box::leak(forms.into_boxed_slice())));
}

/// Registers an owned dynamically compiled cone executor, returning its `'static` handle. If an executor with the
/// same content-addressed name is already registered, drops `e` and returns the existing handle without leaking.
pub fn register_owned(e: Box<dyn Executor>) -> &'static dyn Executor {
    let mut all = EXECUTORS.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((existing, _)) = all.iter().find(|(x, _)| x.name() == e.name()) {
        return *existing;
    }
    let e: &'static dyn Executor = Box::leak(e);
    let forms: Vec<&'static dyn Form> = (0..e.exits().len())
        .map(|exit| {
            let name: &'static str = Box::leak(format!("cone.{}.{}", e.name(), e.exits()[exit].0).into_boxed_str());
            let f: &'static dyn Form = Box::leak(Box::new(Exit { e, exit, name }));
            f
        })
        .collect();
    all.push((e, Box::leak(forms.into_boxed_slice())));
    e
}

/// The hand-written executors registered (excluding content-addressed `auto.*` compiled cones).
pub fn executors() -> Vec<&'static dyn Executor> {
    EXECUTORS.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(e, _)| *e).filter(|e| !e.name().starts_with("auto.")).collect()
}

pub fn executor(name: &str) -> Option<&'static dyn Executor> {
    EXECUTORS.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(e, _)| *e).find(|e| e.name() == name)
}

/// The form of an executor's exit, named `cone.NAME.EXIT`.
pub fn exit_form(name: &str) -> Option<&'static dyn Form> {
    let rest = name.strip_prefix("cone.")?;
    EXECUTORS.lock().unwrap_or_else(|p| p.into_inner()).iter().filter(|(e, _)| rest.starts_with(e.name())).flat_map(|(_, f)| f.iter().copied()).find(|f| f.name() == name)
}

/// The form name of executor `e`'s exit `exit`.
pub fn form_name(e: &dyn Executor, exit: &str) -> String {
    format!("cone.{}.{exit}", e.name())
}

/// What `e`'s exits' forms read: its reads, then those of the executors it calls, each once, in that order.
pub fn all_reads(e: &dyn Executor) -> Result<Vec<&'static str>, String> {
    let mut out: Vec<&'static str> = Vec::new();
    fn walk(e: &dyn Executor, out: &mut Vec<&'static str>, depth: usize) -> Result<(), String> {
        if depth > 32 {
            return Err(format!("cone executor {}: its calls do not end", e.name()));
        }
        for r in e.reads() {
            if !out.contains(r) {
                out.push(r);
            }
        }
        for c in e.calls() {
            walk(executor(c).ok_or_else(|| format!("cone executor {} calls {c}, not registered", e.name()))?, out, depth + 1)?;
        }
        Ok(())
    }
    walk(e, &mut out, 0)?;
    Ok(out)
}

/// `e`'s value over `call`'s batch, `call`'s reads named `names` (the form's `args`: the executor's names of them):
/// made once a batch, given those of its own reads and its callees' the form reads.
fn value_in(e: &'static dyn Executor, call: &FormCall<'_>, names: &[&str], caller: Option<&'static str>) -> Result<Arc<dyn Any + Send + Sync>, String> {
    // The reads this program gives it: a stage cut from a program gives some (`ExecCall::read_opt`), and a value made
    // without one is another value. A stage that makes a staged relation the executor reads (`rf_module_alias`) runs it
    // without that read; a later stage reading the staged copy, on the same batch, runs it again with it.
    let mut mine: Vec<&str> = Vec::new();
    let mut reads = Vec::new();
    for n in all_reads(e)? {
        if let Some(at) = names.iter().position(|x| *x == n) {
            mine.push(n);
            reads.push(call.reads.get(at).cloned().ok_or_else(|| format!("cone executor {}: read {at} ({n}) of {} given", e.name(), call.reads.len()))?);
        }
    }
    let key = format!("{} {}", e.name(), mine.join(" "));
    // Content-addressed `auto.*` cones are unique to one program/phase and deduplicated per batch via
    // `Batch::cone_value`; keeping them in the process-wide `HELD` table pins multi-GB `ConeValue`s across
    // phases with ~0% cross-phase reuse and hashes millions of global phase-export rows per chunk.
    if e.name().starts_with("auto.") {
        return call.batch.cone_value(&key, || {
            let sub = FormCall { batch: call.batch, keys: None, reads: &reads, args: &[], texts: call.texts };
            e.run(&ExecCall { call: &sub, names: &mine, owner: e.name(), caller })
        });
    }
    call.batch.cone_value(&key, || held(e, call.batch, &mine, &reads, || {
        let sub = FormCall { batch: call.batch, keys: None, reads: &reads, args: &[], texts: call.texts };
        e.run(&ExecCall { call: &sub, names: &mine, owner: e.name(), caller })
    }))
}

/// A value kept for the run (`held`): the executor's, over documents of a digest (`docs_digest`), atoms from a table,
/// made with reads each of a name and a digest of its rows (`rows_digest`).
struct Held {
    executor: &'static str,
    atoms: Arc<dyn crate::content_store::AtomTable>,
    docs: [u8; 32],
    reads: Vec<(String, [u8; 32])>,
    value: Arc<std::sync::OnceLock<Result<Arc<dyn Any + Send + Sync>, String>>>,
    used: u64,
}

/// The values kept, at most `HELD_MAX`, the least lately used dropped first.
static HELD: std::sync::Mutex<(Vec<Held>, u64)> = std::sync::Mutex::new((Vec::new(), 0));
const HELD_MAX: usize = 256;

/// `e`'s value over `batch`'s documents with reads `names` (`reads`' rows), kept for the run: each program the stage cut
/// makes runs over its own batches, and a stage holding part of an executor's cone made the value again (python.refs
/// three times a batch over the dead-code program, 19 s of its 24). A value made with reads that hold every one of
/// these alike (by name and rows) is this one: a read the program here does not give is one no exit read here needs.
/// The key is the documents as they are (`made::same_input`'s key, digest, path and tag) and the atom table the read
/// symbols are of, so another run's documents or store make another value.
fn held(e: &'static dyn Executor, batch: &Batch, names: &[&str], reads: &[Arc<dyn crate::code_rule_dsl::facts::vtab::Source>], make: impl FnOnce() -> Result<Arc<dyn Any + Send + Sync>, String>) -> Result<Arc<dyn Any + Send + Sync>, String> {
    let docs = docs_digest(batch);
    let given: Vec<(String, [u8; 32])> = names.iter().zip(reads).map(|(n, r)| ((*n).to_owned(), rows_digest(r.as_ref()))).collect();
    let cell = {
        let mut all = HELD.lock().unwrap_or_else(|p| p.into_inner());
        all.1 += 1;
        let now = all.1;
        let found = all.0.iter_mut().find(|h| h.executor == e.name() && h.docs == docs && Arc::ptr_eq(&h.atoms, &batch.atoms) && given.iter().all(|g| h.reads.contains(g)));
        match found {
            Some(h) => {
                h.used = now;
                h.value.clone()
            }
            None => {
                if all.0.len() >= HELD_MAX
                    && let Some(at) = all.0.iter().enumerate().min_by_key(|(_, h)| h.used).map(|(i, _)| i)
                {
                    all.0.swap_remove(at);
                }
                let value = Arc::new(std::sync::OnceLock::new());
                all.0.push(Held { executor: e.name(), atoms: Arc::clone(&batch.atoms), docs, reads: given, value: value.clone(), used: now });
                value
            }
        }
    };
    crate::code_rule_dsl::logic::profile::decision("cone values kept for the run (decision 0766)", || format!("{}: {} with {}", e.name(), if cell.get().is_some() { "held" } else { "made" }, names.join(" ")));
    cell.get_or_init(make).clone()
}

/// The batch's documents as `made::same_input` compares them: each one's key, digest, path and tag, in order.
fn docs_digest(batch: &Batch) -> [u8; 32] {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    for i in 0..batch.docs.len() {
        h.update(batch.docs.key(i).to_le_bytes());
        h.update(batch.docs.digest(i));
        h.update(batch.docs.path(i).as_bytes());
        h.update([0, batch.docs.tag(i)]);
    }
    h.finalize().into()
}

/// A read's rows, in order.
fn rows_digest(r: &dyn crate::code_rule_dsl::facts::vtab::Source) -> [u8; 32] {
    use sha2::Digest as _;
    let w = r.columns().len();
    let mut h = sha2::Sha256::new();
    h.update((w as u64).to_le_bytes());
    for i in 0..r.len() {
        for c in 0..w {
            h.update(r.value(i, c).to_le_bytes());
        }
    }
    h.finalize().into()
}

/// One exit of an executor, as a form.
struct Exit {
    e: &'static dyn Executor,
    exit: usize,
    name: &'static str,
}

impl Form for Exit {
    fn name(&self) -> &'static str {
        self.name
    }
    fn version(&self) -> u32 {
        self.e.version()
    }
    fn columns(&self) -> &'static [&'static str] {
        self.e.exits()[self.exit].1
    }
    fn keyed(&self) -> &'static [usize] {
        &[]
    }
    fn rows(&self, call: &FormCall<'_>, _column: usize, out: &mut FormRows) -> Result<(), String> {
        let value = value_in(self.e, call, call.args, None)?;
        self.e.rows(call.batch, &*value, self.exit, out)
    }
    fn cross_rows(&self, call: &mut CrossFormCall<'_>, out: &mut FormRows) -> Option<Result<(), String>> {
        if !self.e.cross() {
            return None;
        }
        // One value a run, whichever exit asks first: keyed by the executor and the reads it was given.
        let key = format!("{} {}", self.e.name(), call.args.join(" "));
        let value = match call.values.iter().find(|(k, _)| *k == key) {
            Some((_, v)) => Ok(v.clone()),
            None => {
                crate::code_rule_dsl::logic::profile::decision("cone values kept for the run (decision 0766)", || format!("{}: made with {}", self.e.name(), call.args.join(" ")));
                self.e.run_cross(&CrossCall { reads: call.reads, names: call.args, texts: call.texts }).inspect(|v| call.values.push((key, v.clone())))
            }
        };
        Some(value.and_then(|v| self.e.rows_cross(&*v, self.exit, out)))
    }
}
