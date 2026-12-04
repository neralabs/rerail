//! Cone executors (decision 0765): Rust that makes a cone's exits (`program_image::cones`) in place of its rules. A
//! run whose program holds a cone with an executor's key reads the executor's exits as forms (`.form EXIT
//! cone.NAME.EXIT reads …`, `forms::form`), and the cone's other relations are not made: no rows, no symbols
//! interned, no store entries.
//!
//! An executor runs once a batch: its `run` makes the batch's value (`Batch::cone_value`, kept with the batch), and
//! each exit's rows are read off that value (`rows`) where a rule reads the exit. A cone that calls another (reads
//! one of its exits) reads the other's value by its name (`ExecCall::value`), typed, made once for the two, with no
//! rows between them. The rules stay the cone's definition and its executor's tests' oracle.

use super::Batch;
use super::forms::{Form, FormCall, FormRows};
use std::any::Any;
use std::sync::Arc;

/// What an executor is given: the form call of the exit that asked first, its reads those of the executor and of every
/// executor it calls (`all_reads`, by name).
pub struct ExecCall<'a> {
    pub call: &'a FormCall<'a>,
    names: &'a [&'a str],
}

impl ExecCall<'_> {
    pub fn batch(&self) -> &Batch {
        self.call.batch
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
        Ok(value_in(e, self.call, self.names)?.downcast::<T>().ok())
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
    /// The executors whose values it reads (`ExecCall::value`): each one's exits it reads are its inputs.
    fn calls(&self) -> &'static [&'static str] {
        &[]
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

/// The executors registered.
pub fn executors() -> Vec<&'static dyn Executor> {
    EXECUTORS.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(e, _)| *e).collect()
}

pub fn executor(name: &str) -> Option<&'static dyn Executor> {
    executors().into_iter().find(|e| e.name() == name)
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
fn value_in(e: &'static dyn Executor, call: &FormCall<'_>, names: &[&str]) -> Result<Arc<dyn Any + Send + Sync>, String> {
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
    call.batch.cone_value(&key, || {
        let sub = FormCall { batch: call.batch, keys: None, reads: &reads, args: &[], texts: call.texts };
        e.run(&ExecCall { call: &sub, names: &mine })
    })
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
        let value = value_in(self.e, call, call.args)?;
        self.e.rows(call.batch, &*value, self.exit, out)
    }
}
