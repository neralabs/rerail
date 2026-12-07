//! The interpreted lowering (decision 0731 §2): the host walks the program, deciding what the host decides (its
//! loops over host scalars, its conditions on them) and handing every launch to a `Launcher`. What the device decides
//! is gated: a condition on a word, a loop until one holds and a break under one each write a control word by the
//! gate (`gate`), and each launch under them is an indirect launch whose counts the gate wrote, zero where a guard
//! fails. The host never reads the device's words but at the end (`Launcher::end`, decision 1).
//!
//! A run's control words (`Layout`): each word (16-byte aligned), each queue's control (`ukl/workqueue.h`'s, 8
//! words), each condition's and loop's flag, each gated site's counts (4 words: an indirect launch's 3), and each
//! launch by kind's arms (8 words an arm: its form, code, start, count, the list's length, and its scatter's cursor).
//! Each room has two (its capacity and its need, in its elements).
//!
//! Memory (decision 0731 §3): a launch that writes a room may come up short (its need past its capacity). Its phase
//! (a `(phase ...)`, or the launch alone) parks once, at its end (`Launcher::park`, the rooms' needs read through
//! the driver), grows each short room (`Launcher::grow`, to the policy's capacity, `Rooms`), resets every room it
//! writes to its need before the phase, and runs the phase's launches again (`Launch::again`), at most `RERUNS`
//! times. Before each run of a phase, what it both reads and writes is written its default (`#:accumulates`): a
//! word's by the gate, a buffer's by the runtime (`Runtime::Fill`), at the first launch of the run that binds it. A
//! grow past the run's budget ends the run, naming the bytes it needs. A `SCRATCH` row not passed is the
//! launcher's, from one arena a run (`Arg::Scratch`).

use crate::check::{Checked, Named, Phase, Ref};
use crate::gate::{self, Code, Guard};
use crate::program::{Cond, Env, Expr, Form, Stmt};
use rerail_ukl_rows::Declared;
use std::collections::HashMap;

/// What a launch's buffer row is bound to in a run: the program's parameter, word, room or queue, a launch by
/// kind's items (`Sel`, its index among the program's launches by kind), or the run's control words from this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arg {
    Param(usize),
    ParamSlice(usize, u64),
    Word(usize),
    Room(usize),
    RoomSlice(usize, u64),
    Buffer(usize),
    BufferSlice(usize, u64),
    QueueSlots(usize),
    QueueControl(usize),
    Sel(usize),
    Control(u32),
    /// The launch's `SCRATCH` row: the launcher's arena gives it, sized from the row (its lifetime the launch's, so
    /// a run's arena is its largest launch's scratch: the peak of the live scratch, not the sum).
    Scratch,
}

/// A launch the device decides on: the counts it is launched with (written by the gate before it), each guard that
/// must hold, and the grid made over a word (its extent's name in the kernel's rows, the code of its value).
#[derive(Clone, Copy, Debug)]
pub struct Gated<'a> {
    pub counts: u32,
    pub chain: &'a [Guard],
    pub over: Option<(&'static str, &'a [u32])>,
}

/// A launch: kernel `kernel` at `site`, each buffer row bound, each scalar's value; the gate's code to run first
/// (`pre`: the conditions decided since the last launch), and, where the device decides it, how.
#[derive(Clone, Copy, Debug)]
pub struct Launch<'a> {
    pub site: usize,
    pub kernel: &'static Declared,
    pub buffers: &'a [(&'static str, Arg)],
    pub scalars: &'a [(&'static str, i64)],
    pub pre: &'a [u32],
    pub gated: Option<Gated<'a>>,
    /// A launch run again after it came up short (decision 0731 §3): launched as it was, from the counts its gate
    /// wrote before (no `pre`, and no gate of its counts).
    pub again: bool,
}

/// The runtime's own launches (`ukl/uglycl.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    /// Queue `queue`'s slots made `from`'s first `count` items, the rest empty, and its control words its head 0,
    /// tail and active `count`, overflow 0.
    Seed { queue: usize, from: Arg, count: u32 },
    /// Each arm's count of the `n` items of `kinds` of its code (the arms' blocks of 8 control words from `base`, its
    /// code at 1, its count at 3), added to.
    KindCount { kinds: Arg, n: u32, base: u32, arms: u32 },
    /// Each item of an arm's code written at its arm's cursor (at 5, then one on) in launch by kind `sel`'s items.
    KindScatter { kinds: Arg, n: u32, base: u32, arms: u32, sel: usize },
    /// A phase's reset (decision 0731 §3): `target`'s first `words` 32-bit words each written `value`.
    Fill { target: Arg, words: u32, value: u32 },
}

/// A run's memory, before its first launch: its control words' first values (their length the control's), each
/// word's first control word, each queue's control words and capacity, each room's bytes, and each launch by kind's
/// items' most (its `Sel`'s `u32`s).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub control: Vec<u32>,
    pub words: Vec<u32>,
    pub queues: Vec<(u32, u32)>,
    pub rooms: Vec<RoomLayout>,
    /// Each program-owned working buffer's byte length (`(buffer ...)`).
    pub buffers: Vec<u64>,
    pub sels: usize,
    /// Whether the run needs the device's runtime (`Checked::device`).
    pub device: bool,
}

/// A room in a run: its control words (its capacity, then its need, in its elements), its capacity, its elements'
/// bytes, and its bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoomLayout {
    pub control: u32,
    pub capacity: u32,
    pub element_bytes: u32,
    pub bytes: u64,
}

/// The elements a room is grown by past twice its average need (decision 0731 §3).
pub const ROOM_MARGIN: u64 = 64;
/// The times a launch is run again after coming up short: its need is known after the first, so one suffices; more
/// is a kernel whose need grows with its room.
pub const RERUNS: u32 = 3;

/// Decision 0731 §3: what a program's rooms needed in the runs before (each room's runs and needs' sum), which
/// sizes them (twice the average need so far, plus a margin; a room not yet run its declared capacity), and the
/// budget of a run's rooms, in bytes (`RERAIL_UGLYCL_BUDGET`, else none). Kept by the caller between runs.
#[derive(Clone, Debug)]
pub struct Rooms {
    needs: HashMap<String, (u64, u64)>,
    pub budget: u64,
}

impl Default for Rooms {
    fn default() -> Self {
        Rooms { needs: HashMap::new(), budget: std::env::var("RERAIL_UGLYCL_BUDGET").ok().and_then(|v| v.parse().ok()).unwrap_or(u64::MAX) }
    }
}

impl Rooms {
    pub fn with_budget(budget: u64) -> Self {
        Rooms { budget, ..Default::default() }
    }

    /// Room `room`'s capacity, its need now (`now`, a short launch's) one more sample: `None` where it has none.
    pub fn capacity(&self, room: &str, now: Option<u64>) -> Option<u64> {
        let (mut runs, mut sum) = self.needs.get(room).copied().unwrap_or((0, 0));
        if let Some(n) = now {
            runs += 1;
            sum += n;
        }
        (runs > 0).then(|| now.unwrap_or(0).max(2 * sum.div_ceil(runs)) + ROOM_MARGIN)
    }

    /// A run's need of room `room`, at its end.
    pub fn record(&mut self, room: &str, need: u64) {
        let e = self.needs.entry(room.to_owned()).or_default();
        e.0 += 1;
        e.1 += need;
    }

    /// The runs room `room` has been recorded in.
    pub fn runs(&self, room: &str) -> u64 {
        self.needs.get(room).map_or(0, |e| e.0)
    }
}

impl Layout {
    /// Word `name`'s `u32`s in `control` (the run's control words at its end).
    pub fn word<'c>(&self, checked: &Checked, control: &'c [u32], name: &str) -> Option<&'c [u32]> {
        let w = checked.words.iter().position(|w| w.name == name)?;
        let at = self.words[w] as usize;
        control.get(at..at + checked.words[w].words as usize)
    }
}

/// What runs a program's launches.
pub trait Launcher {
    /// Launches `l`: where it is gated, the gate's code (`pre` then `gate::counts` of its counts) first, then the
    /// launch indirect from its counts; else `pre` (if any) by the gate, then the launch.
    fn launch(&mut self, l: &Launch) -> Result<(), String>;
    /// The run's memory, before its first launch: a launcher without the device's runtime takes no program that
    /// needs it.
    fn begin(&mut self, layout: &Layout) -> Result<(), String> {
        if layout.device || !layout.buffers.is_empty() { Err("the program decides on the device (words, buffers, rooms, queues, gates, launches by kind, the library): this launcher has no runtime".into()) } else { Ok(()) }
    }
    /// The gate's `code`, run by one thread on the device after the launches before it.
    fn gate(&mut self, _code: &[u32]) -> Result<(), String> {
        Err("this launcher runs no gate".into())
    }
    /// A launch of the runtime's own (after `pre` by the gate), gated as a kernel's is.
    fn runtime(&mut self, _op: &Runtime, _pre: &[u32], _gated: Option<Gated>) -> Result<(), String> {
        Err("this launcher has no runtime".into())
    }
    /// A library operator, its buffers bound and its scalars given.
    fn library(&mut self, _op: &'static Declared, _buffers: &[(&'static str, Arg)], _scalars: &[(&'static str, i64)]) -> Result<(), String> {
        Err("this launcher has no library".into())
    }
    /// The run's control words at its end, read by the host (decision 1).
    fn end(&mut self) -> Result<Vec<u32>, String> {
        Ok(Vec::new())
    }
    /// A park (decision 0731 §3): the launches before it run, and these control words read through the driver.
    fn park(&mut self, _slots: &[u32]) -> Result<Vec<u32>, String> {
        Err("this launcher has no parks".into())
    }
    /// Room `room` made `bytes`, its first `keep` bytes kept (what the launches before the short one wrote): the
    /// launches after it bind the grown room.
    fn grow(&mut self, _room: usize, _bytes: u64, _keep: u64) -> Result<(), String> {
        Err("this launcher grows no room".into())
    }
    /// The turns to launch of a loop the device ends, `done` of its turns launched, before the next park reads
    /// whether it has ended: twice as many as so far (1, 1, 2, 4, ...), so a loop that runs `R` turns launches at most
    /// `2R + 1` and parks `O(log R)` times. A launcher whose park costs nothing (the host's memory) parks each turn.
    fn batch(&self, done: u64) -> u64 {
        done.max(1)
    }
}

/// A run's account: the kernel launches and library calls it made and the bound they were held to, the gates and
/// the runtime's launches, its layout and its control words at the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub launches: u64,
    pub bound: i64,
    pub gates: u64,
    pub runtime: u64,
    /// The parks after launches that write rooms, and the launches run again after coming up short (§3).
    pub parks: u64,
    pub reruns: u64,
    /// The parks of loops the device ends, each reading whether its loop has ended.
    pub polls: u64,
    /// Each room's need at the run's end, in its elements.
    pub needs: Vec<u64>,
    pub layout: Layout,
    pub control: Vec<u32>,
}

impl Report {
    /// Word `name`'s value at the run's end.
    pub fn word<'a>(&'a self, checked: &Checked, name: &str) -> Option<&'a [u32]> {
        self.layout.word(checked, &self.control, name)
    }
}

/// The tuneable that picks a launch by kind's form: strided where its items times its arms are at most this, else
/// compacted (decision 0731 §4). `RERAIL_TUNE_byKindStrided` overrides it.
pub const BY_KIND_STRIDED: u64 = 1 << 16;

/// Each statement's control words, by its address (a statement is walked once a turn of its loops, its words the
/// same each turn).
struct Slots {
    of: HashMap<usize, u32>,
    next: u32,
    /// Each site's counts.
    sites: Vec<u32>,
    by_kind: HashMap<usize, (u32, usize)>,
    loops: HashMap<usize, u32>,
    /// Each phase's buffer resets' counts, by the phase (`PhaseKey`) and the reset.
    fills: HashMap<(PhaseKey, usize), u32>,
}

/// A phase: a `(phase ...)`, by its statement, or a launch that writes a room outside one, by its site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum PhaseKey {
    Stmt(usize),
    Site(usize),
}

pub(crate) fn key(s: &Stmt) -> usize {
    s as *const Stmt as usize
}

impl Slots {
    fn take(&mut self, n: u32, align: u32) -> u32 {
        self.next = self.next.div_ceil(align) * align;
        let at = self.next;
        self.next += n;
        at
    }
}

/// Whether `body` (inside a loop, a `depth` of conditions of the device's deep) breaks it under a condition of the
/// device's: the loop's flag is then the device's.
fn breaks_on_device(c: &Checked, body: &[Stmt], device: bool) -> bool {
    body.iter().any(|s| match s {
        Stmt::Break { .. } => device,
        Stmt::If { cond, then, otherwise, .. } => {
            let d = device || c.reads_device(cond);
            breaks_on_device(c, then, d) || breaks_on_device(c, otherwise, d)
        }
        Stmt::Phase { body, .. } => breaks_on_device(c, body, device),
        // A break in an inner loop is that loop's.
        _ => false,
    })
}

fn assign(c: &Checked, body: &[Stmt], s: &mut Slots, sels: &mut usize) {
    for st in body {
        match st {
            Stmt::If { cond, then, otherwise, .. } => {
                if c.reads_device(cond) {
                    let at = s.take(1, 1);
                    s.of.insert(key(st), at);
                }
                assign(c, then, s, sels);
                assign(c, otherwise, s, sels);
            }
            Stmt::Phase { body, .. } => assign(c, body, s, sels),
            Stmt::Do { body, .. } | Stmt::Loop { body, .. } => {
                let device_until = matches!(st, Stmt::Loop { until: Some(u), .. } if c.reads_device(u));
                if device_until || breaks_on_device(c, body, false) {
                    let at = s.take(1, 1);
                    s.loops.insert(key(st), at);
                }
                assign(c, body, s, sels);
            }
            Stmt::Seed { .. } => {
                let at = s.take(4, 4);
                s.of.insert(key(st), at);
            }
            Stmt::ByKind { arms, .. } => {
                // The arms' blocks, then the count's and the scatter's counts.
                let base = s.take(8 * arms.len() as u32 + 8, 4);
                s.by_kind.insert(key(st), (base, *sels));
                *sels += 1;
            }
            _ => {}
        }
    }
}

/// `checked`'s layout for a run of these host values: its words', queues', flags', counts' and arms' control words.
fn layout(c: &Checked, env: &Env, kept: &Rooms) -> Result<(Layout, Slots), String> {
    let mut s = Slots { of: HashMap::new(), next: 0, sites: Vec::new(), by_kind: HashMap::new(), loops: HashMap::new(), fills: HashMap::new() };
    let mut l = Layout { device: c.device(), ..Default::default() };
    for w in &c.words {
        l.words.push(s.take(w.words, 4));
    }
    let host = |e: &Expr, what: &str| -> Result<i64, String> { e.eval(env).map_err(|e| format!("{what}: {e}")) };
    for q in &c.queues {
        let cap = gate::word(host(&q.capacity, &format!("queue {}'s capacity", q.name))?, &format!("queue {}'s capacity", q.name))?;
        l.queues.push((s.take(8, 4), cap));
    }
    for r in &c.rooms {
        let declared = host(&r.capacity, &format!("room {}'s capacity", r.name))?;
        let declared = u64::try_from(declared).map_err(|_| format!("room {}'s capacity is {declared}", r.name))?;
        let cap = kept.capacity(&r.name, None).unwrap_or(declared);
        let capacity = gate::word(cap as i64, &format!("room {}'s capacity", r.name))?;
        l.rooms.push(RoomLayout { control: s.take(2, 2), capacity, element_bytes: r.element_bytes, bytes: cap * u64::from(r.element_bytes) });
    }
    for b in &c.buffers {
        let count = host(&b.count, &format!("buffer {}'s count", b.name))?;
        let count = u64::try_from(count).map_err(|_| format!("buffer {}'s count is {count}", b.name))?;
        l.buffers.push(count * u64::from(b.element_bytes));
    }
    let bytes: u64 = l.rooms.iter().map(|r| r.bytes).sum();
    if bytes > kept.budget {
        return Err(format!("its rooms need {bytes} bytes, past the run's budget of {} bytes", kept.budget));
    }
    for _ in &c.sites {
        let at = s.take(4, 4);
        s.sites.push(at);
    }
    assign(c, &c.program.body, &mut s, &mut l.sels);
    let phases = c.phases.iter().map(|(k, p)| (PhaseKey::Stmt(*k), p)).chain(c.sites.iter().enumerate().filter_map(|(i, x)| Some((PhaseKey::Site(i), x.phase.as_ref()?))));
    for (k, p) in phases {
        for (i, r) in p.resets.iter().enumerate() {
            if matches!(r.target, Ref::Param(_)) {
                let at = s.take(4, 4);
                s.fills.insert((k, i), at);
            }
        }
    }
    l.control = vec![0; s.next.max(1) as usize];
    for r in &l.rooms {
        l.control[r.control as usize] = r.capacity;
    }
    for (w, word) in c.words.iter().enumerate() {
        for &(at, v) in &word.init {
            l.control[(l.words[w] + at) as usize] = v;
        }
    }
    Ok((l, s))
}

/// `checked` run with these values of its scalar parameters: each launch handed to `launcher`, its rooms sized as
/// for a first run.
pub fn run(checked: &Checked, scalars: &[(&str, i64)], launcher: &mut dyn Launcher) -> Result<Report, String> {
    run_kept(checked, scalars, launcher, &mut Rooms::default())
}

/// `run`, its rooms sized from the runs `rooms` has recorded, and this run's needs recorded in it at its end.
pub fn run_kept(checked: &Checked, scalars: &[(&str, i64)], launcher: &mut dyn Launcher, rooms: &mut Rooms) -> Result<Report, String> {
    let p = &checked.program;
    let mut env = Env::new();
    for (i, name) in p.params.iter().enumerate() {
        if checked.kinds[i] == crate::Kind::Scalar {
            let v = scalars.iter().find(|(n, _)| n == name).ok_or_else(|| format!("{}: no value for {name}", p.name))?.1;
            env.insert(name.clone(), v);
        }
    }
    let (layout, slots) = layout(checked, &env, rooms).map_err(|e| format!("{}: {e}", p.name))?;
    for (q, (_, cap)) in checked.queues.iter().zip(&layout.queues) {
        env.insert(format!("{}.capacity", q.name), i64::from(*cap));
    }
    for (w, &at) in checked.words.iter().zip(&layout.words) {
        env.insert(format!("@{}", w.name), i64::from(at));
    }
    let bound = checked.launches.eval(&env).map_err(|e| format!("{}: its launch bound: {e}", p.name))?;
    launcher.begin(&layout).map_err(|e| format!("{}: {e}", p.name))?;
    let n = checked.rooms.len();
    let mut w = Walk { c: checked, launcher, slots, layout, env, chain: Vec::new(), pending: Code::default(), loops: Vec::new(), report: Report { bound, ..Default::default() }, kept: rooms, fill: vec![0; n], written: vec![false; n], phase: None, again: false };
    w.body(&p.body).map_err(|e| format!("{}: {e}", p.name))?;
    if !w.pending.is_empty() {
        let code = std::mem::take(&mut w.pending);
        w.gate(&code.0)?;
    }
    let control = w.launcher.end().map_err(|e| format!("{}: {e}", p.name))?;
    for (r, room) in checked.rooms.iter().enumerate() {
        if w.written[r] {
            w.kept.record(&room.name, w.fill[r]);
        }
    }
    let mut report = w.report;
    report.needs = w.fill;
    report.layout = w.layout;
    report.control = control;
    Ok(report)
}

/// A loop being walked: its flag (where the device decides when it ends) and the guards around it.
struct Loop {
    flag: Option<u32>,
    outer: usize,
}

/// How a statement ended: on, or broken out of its loop by the host.
#[derive(PartialEq, Eq)]
enum Flow {
    On,
    Break,
}

struct Walk<'a> {
    c: &'a Checked,
    launcher: &'a mut dyn Launcher,
    slots: Slots,
    layout: Layout,
    env: Env,
    chain: Vec<Guard>,
    /// The gate's code not yet run: the conditions decided since the last launch, run before the next.
    pending: Code,
    loops: Vec<Loop>,
    report: Report,
    kept: &'a mut Rooms,
    /// Each room's need as of its last park (what the launches before the next wrote), and whether a launch
    /// writes it.
    fill: Vec<u64>,
    written: Vec<bool>,
    /// The phase being walked: its key and resets, and whether each is written in this run of it.
    phase: Option<(PhaseKey, Phase, Vec<bool>)>,
    /// Whether the phase's launches run again (`Launch::again`).
    again: bool,
}

impl Walk<'_> {
    fn gate(&mut self, code: &[u32]) -> Result<(), String> {
        gate::depth(code)?;
        self.report.gates += 1;
        self.launcher.gate(code)
    }

    /// What `name` is for the gate: a control word, or the host's value.
    fn value(&self, name: &str) -> Result<gate::Value, String> {
        match self.c.device_name(name) {
            Some(Named::Word(w, at)) => Ok(gate::Value::Slot(self.layout.words[w] + at)),
            Some(Named::QueueField(q, at)) => Ok(gate::Value::Slot(self.layout.queues[q].0 + at)),
            Some(Named::Host) => unreachable!("device_name gives the device's"),
            None => self.env.get(name).copied().map(gate::Value::Host).ok_or_else(|| format!("{name} is not known")),
        }
    }

    fn arg(&self, r: Ref, byte_offset: Option<u64>, sel: Option<Arg>, info: Option<u32>) -> Result<Arg, String> {
        Ok(match (r, byte_offset) {
            (Ref::Param(i), None) => Arg::Param(i),
            (Ref::Param(i), Some(off)) => Arg::ParamSlice(i, off),
            (Ref::Word(w), _) => Arg::Control(self.layout.words[w]),
            (Ref::Room(r), None) => Arg::Room(r),
            (Ref::Room(r), Some(off)) => Arg::RoomSlice(r, off),
            (Ref::Buffer(b), None) => Arg::Buffer(b),
            (Ref::Buffer(b), Some(off)) => Arg::BufferSlice(b, off),
            (Ref::QueueSlots(q), _) => Arg::QueueSlots(q),
            (Ref::QueueControl(q), _) => Arg::Control(self.layout.queues[q].0),
            (Ref::RoomControl(r), _) => Arg::Control(self.layout.rooms[r].control),
            (Ref::Scratch, _) => Arg::Scratch,
            (Ref::KindSel, _) => sel.ok_or("an arm's items outside its launch by kind")?,
            (Ref::KindInfo, _) => Arg::Control(info.ok_or("an arm's range outside its launch by kind")?),
        })
    }

    /// The `Arg` a statement's buffer name binds (a seed's source, a launch by kind's kinds).
    fn named_buffer(&self, n: &str) -> Result<Arg, String> {
        if let Some(i) = self.c.param(n) {
            return Ok(Arg::Param(i));
        }
        if let Some(b) = self.c.buffers.iter().position(|b| b.name == n) {
            return Ok(Arg::Buffer(b));
        }
        match self.c.rooms.iter().position(|r| r.name == n) {
            Some(r) => Ok(Arg::Room(r)),
            None => Err(format!("{n} is no buffer")),
        }
    }

    fn count(&mut self) -> Result<(), String> {
        self.report.launches += 1;
        if self.report.launches as i64 > self.report.bound {
            return Err(format!("launch {} past the program's bound of {}", self.report.launches, self.report.bound));
        }
        Ok(())
    }

    /// Site `site`'s launch, gated by the chain (and over a word, or, an arm's, over its count): outside a phase, a
    /// launch that writes a room is a phase of its own.
    fn launch(&mut self, site: usize, sel: Option<Arg>, info: Option<u32>, over_count: Option<u32>) -> Result<(), String> {
        let c = self.c;
        if self.phase.is_none()
            && let Some(p) = &c.sites[site].phase
        {
            let what = c.sites[site].kernel.name.to_owned();
            return self.in_phase(PhaseKey::Site(site), p, &what, &mut |w| w.launch_once(site, sel, info, over_count).map(|()| Flow::On)).map(|_| ());
        }
        self.launch_once(site, sel, info, over_count)
    }

    /// The resets of the phase that launch `site`'s buffers bind and are not yet written in this run of it: each
    /// written its default, a word's by the gate (where the chain holds), a buffer's over the extent of the row it
    /// binds here (`Runtime::Fill`, gated as the launch is).
    fn resets(&mut self, site: usize, buffers: &[(&'static str, Arg)], scalars: &[(&'static str, i64)]) -> Result<(), String> {
        let Some((key, p, done)) = self.phase.as_ref() else { return Ok(()) };
        let s = &self.c.sites[site];
        let mut due = Vec::new();
        for (i, r) in p.resets.iter().enumerate() {
            if done[i] {
                continue;
            }
            if let Some(&(row, _)) = s.buffers.iter().find(|(_, b)| *b == r.target) {
                due.push((i, row, r.clone()));
            }
        }
        let key = *key;
        for (i, row, r) in due {
            if let Some((_, _, done)) = self.phase.as_mut() {
                done[i] = true;
            }
            let value = |w: &Self| -> Result<Option<u32>, String> {
                r.default.as_ref().map(|d| gate::word(d.eval(&w.env)?, &format!("{}'s default", r.name))).transpose()
            };
            match r.target {
                Ref::Word(wi) => {
                    let word = &self.c.words[wi];
                    let at = self.layout.words[wi];
                    let v = value(self)?;
                    for k in 0..word.words {
                        let d = v.unwrap_or_else(|| word.init.iter().find(|(a, _)| *a == k).map_or(0, |x| x.1));
                        // The word where the chain holds, else as it is: `w + holds * (d - w)`.
                        self.pending.load(at + k);
                        gate::chain(&self.chain, &mut self.pending);
                        self.pending.konst(d);
                        self.pending.load(at + k);
                        self.pending.op(gate::SUB);
                        self.pending.op(gate::MUL);
                        self.pending.op(gate::ADD);
                        self.pending.store(at + k);
                    }
                }
                Ref::Param(_) => {
                    let v = value(self)?.expect("a buffer's reset has its default (the checker's)");
                    let target = buffers.iter().find(|(x, _)| *x == row).expect("the row it binds").1;
                    let known = gate::knowns(s.kernel, scalars);
                    let bounds = s.kernel.row(row).expect("its row").bounds;
                    let look = |n: &str| known.iter().find(|(m, _)| *m == n).map(|(_, v)| *v);
                    let n: i64 = gate::RowExpr::parse(bounds)?.eval(&look).map_err(|e| format!("{}'s reset: the extent of {}'s #:{row} ({bounds}): {e}", r.name, s.kernel.name))?.iter().product();
                    let words = gate::word((n * i64::from(r.element_bytes)).div_euclid(4) + i64::from((n * i64::from(r.element_bytes)) % 4 != 0), &format!("{}'s reset", r.name))?;
                    let counts = self.slots.fills[&(key, i)];
                    self.runtime(Runtime::Fill { target, words, value: v }, counts)?;
                }
                _ => unreachable!("a reset is a parameter's or a word's (the checker's)"),
            }
        }
        Ok(())
    }

    /// Phase `p` walked by `body`: parked once at its end, and walked again (its launches `again`) while a room it
    /// writes is short, each short room grown first, keeping what the launches before the phase wrote.
    fn in_phase(&mut self, key: PhaseKey, p: &Phase, what: &str, body: &mut dyn FnMut(&mut Self) -> Result<Flow, String>) -> Result<Flow, String> {
        let rooms = p.rooms.clone();
        let before: Vec<u64> = rooms.iter().map(|&r| self.fill[r]).collect();
        self.phase = Some((key, p.clone(), vec![false; p.resets.len()]));
        let walked = self.phase_turns(&rooms, &before, what, body);
        self.phase = None;
        self.again = false;
        walked
    }

    fn phase_turns(&mut self, rooms: &[usize], before: &[u64], what: &str, body: &mut dyn FnMut(&mut Self) -> Result<Flow, String>) -> Result<Flow, String> {
        let mut flow = body(self)?;
        let mut again = 0;
        loop {
            if !self.pending.is_empty() {
                let code = std::mem::take(&mut self.pending);
                self.gate(&code.0)?;
            }
            let slots: Vec<u32> = rooms.iter().map(|&r| self.layout.rooms[r].control + 1).collect();
            let needs = self.launcher.park(&slots).map_err(|e| format!("{what}: its park: {e}"))?;
            self.report.parks += 1;
            let short: Vec<(usize, u64)> = rooms.iter().zip(&needs).filter(|&(&r, &n)| n > self.layout.rooms[r].capacity).map(|(&r, &n)| (r, u64::from(n))).collect();
            if short.is_empty() {
                for (&r, &n) in rooms.iter().zip(&needs) {
                    self.fill[r] = u64::from(n);
                    self.written[r] = true;
                }
                return Ok(flow);
            }
            if again == RERUNS {
                let names: Vec<String> = short.iter().map(|&(r, n)| format!("{} ({n} of {})", self.c.rooms[r].name, self.layout.rooms[r].capacity)).collect();
                return Err(format!("{what}: short after {RERUNS} runs again: its rooms {}", names.join(", ")));
            }
            again += 1;
            let mut code = Code::default();
            for &(r, need) in &short {
                let name = &self.c.rooms[r].name;
                let at = rooms.iter().position(|&x| x == r).expect("a room of the phase");
                let cap = self.kept.capacity(name, Some(need)).unwrap_or(need + ROOM_MARGIN).max(need + ROOM_MARGIN);
                let room = self.layout.rooms[r];
                let bytes = cap * u64::from(room.element_bytes);
                let total: u64 = self.layout.rooms.iter().enumerate().map(|(i, x)| if i == r { bytes } else { x.bytes }).sum();
                if total > self.kept.budget {
                    return Err(format!("{what}: room {name} needs {need} elements ({} bytes; {bytes} grown), and the run's rooms {total} bytes, past its budget of {} bytes", need * u64::from(room.element_bytes), self.kept.budget));
                }
                let capacity = gate::word(cap as i64, &format!("room {name}'s capacity"))?;
                self.launcher.grow(r, bytes, before[at] * u64::from(room.element_bytes)).map_err(|e| format!("{what}: room {name}'s grow: {e}"))?;
                self.layout.rooms[r] = RoomLayout { capacity, bytes, ..room };
                code.konst(capacity);
                code.store(room.control);
            }
            // Every room it writes back to its need before the phase: its launches write them all again.
            for (&r, &b) in rooms.iter().zip(before) {
                code.konst(gate::word(b as i64, "a room's need")?);
                code.store(self.layout.rooms[r].control + 1);
            }
            self.gate(&code.0)?;
            self.report.reruns += 1;
            self.again = true;
            if let Some((_, _, done)) = self.phase.as_mut() {
                done.iter_mut().for_each(|d| *d = false);
            }
            flow = body(self)?;
        }
    }

    /// Site `site`'s launch, once: in a run of its phase again, launched as it was (its counts the gate's from the
    /// first), not counted again.
    fn launch_once(&mut self, site: usize, sel: Option<Arg>, info: Option<u32>, over_count: Option<u32>) -> Result<(), String> {
        if !self.again {
            self.count()?;
        }
        let s = &self.c.sites[site];
        let mut buffers = Vec::with_capacity(s.buffers.len());
        for (idx, (row, r)) in s.buffers.iter().enumerate() {
            let byte_off = match s.slices.iter().find(|(i, _, _)| *i == idx) {
                Some((_, expr, elem_bytes)) => {
                    let elems = expr.eval(&self.env).map_err(|e| format!("{}'s #:{row} slice offset: {e}", s.kernel.name))?;
                    let elems = u64::try_from(elems).map_err(|_| format!("{}'s #:{row} slice offset is negative ({elems})", s.kernel.name))?;
                    Some(elems * u64::from(*elem_bytes))
                }
                None => None,
            };
            buffers.push((*row, self.arg(*r, byte_off, sel, info)?));
        }
        let mut scalars = Vec::with_capacity(s.scalars.len());
        for (row, e) in &s.scalars {
            scalars.push((*row, e.eval(&self.env).map_err(|e| format!("{}'s #:{row}: {e}", s.kernel.name))?));
        }
        self.resets(site, &buffers, &scalars)?;
        if s.library {
            // The library's launches are its own: never where the device decides whether they run.
            if !self.chain.is_empty() {
                return Err(format!("{}: a library operator where the device decides whether it runs", s.kernel.name));
            }
            let pre = std::mem::take(&mut self.pending);
            if !pre.is_empty() {
                self.gate(&pre.0)?;
            }
            return self.launcher.library(s.kernel, &buffers, &scalars).map_err(|e| format!("{}: {e}", s.kernel.name));
        }
        let mut over_code = Code::default();
        let over_extent = match (&s.over, over_count, s.kind_extent) {
            (_, Some(slot), Some(extent)) => {
                over_code.load(slot);
                Some(extent)
            }
            (Some((extent, e)), _, _) => {
                gate::expr(e, &|n| self.value(n), &mut over_code)?;
                Some(*extent)
            }
            _ => None,
        };
        let mut pre = std::mem::take(&mut self.pending);
        if self.again && !pre.is_empty() {
            // Run again, a launch takes no gate code of its own: its resets' run first.
            self.gate(&pre.0)?;
            pre = Code::default();
        }
        let gated = (!self.chain.is_empty() || over_extent.is_some()).then(|| Gated { counts: self.slots.sites[site], chain: &self.chain, over: over_extent.map(|e| (e, &over_code.0[..])) });
        if !self.again && (gated.is_some() || !pre.is_empty()) {
            self.report.gates += 1;
        }
        let k = s.kernel;
        self.launcher.launch(&Launch { site, kernel: k, buffers: &buffers, scalars: &scalars, pre: &pre.0, gated, again: self.again }).map_err(|e| format!("{}: {e}", k.name))
    }

    fn runtime(&mut self, op: Runtime, counts: u32) -> Result<(), String> {
        self.report.runtime += 1;
        let pre = std::mem::take(&mut self.pending);
        let gated = (!self.chain.is_empty()).then(|| Gated { counts, chain: &self.chain, over: None });
        if gated.is_some() || !pre.is_empty() {
            self.report.gates += 1;
        }
        self.launcher.runtime(&op, &pre.0, gated)
    }

    fn body(&mut self, body: &[Stmt]) -> Result<Flow, String> {
        for s in body {
            if self.stmt(s)? == Flow::Break {
                return Ok(Flow::Break);
            }
        }
        Ok(Flow::On)
    }

    /// A loop's turns, its flag set at its start where the device decides its end. Such a loop is launched in batches
    /// (`Launcher::batch`), never to its most turns: after each batch a park reads the guards it runs under (its flag,
    /// cleared where `until` holds now, and the conditions of the device's around it), and the loop ends once one
    /// fails.
    fn turns(&mut self, s: &Stmt, until: Option<&Cond>, mut turn: impl FnMut(&mut Self) -> Result<Option<Flow>, String>) -> Result<(), String> {
        let flag = self.slots.loops.get(&key(s)).copied();
        if let Some(f) = flag {
            self.pending.konst(1);
            self.pending.store(f);
            self.chain.push(Guard { slot: f, negated: false });
        }
        self.loops.push(Loop { flag, outer: self.chain.len() });
        let (mut done, mut left) = (0u64, self.launcher.batch(0));
        let r = loop {
            match turn(self) {
                Ok(Some(Flow::On)) => {}
                Ok(_) => break Ok(()),
                Err(e) => break Err(e),
            }
            done += 1;
            let Some(f) = flag else { continue };
            left -= 1;
            if left > 0 {
                continue;
            }
            match self.poll(f, until) {
                Ok(true) => left = self.launcher.batch(done).max(1),
                Ok(false) => break Ok(()),
                Err(e) => break Err(e),
            }
        };
        self.loops.pop();
        if flag.is_some() {
            self.chain.pop();
        }
        r
    }

    /// Whether a loop the device ends, its flag `f`, runs on: `until` (where the device decides it) cleared from its
    /// flag where it holds now, then a park of every guard it runs under.
    fn poll(&mut self, f: u32, until: Option<&Cond>) -> Result<bool, String> {
        if let Some(u) = until.filter(|u| self.c.reads_device(u)) {
            let mut code = Code::default();
            code.load(f);
            gate::cond(u, &|n| self.value(n), &mut code)?;
            code.op(gate::NOT);
            code.op(gate::AND);
            code.store(f);
            self.pending.extend(&code.0);
        }
        if !self.pending.is_empty() {
            let code = std::mem::take(&mut self.pending);
            self.gate(&code.0)?;
        }
        let slots: Vec<u32> = self.chain.iter().map(|g| g.slot).collect();
        let words = self.launcher.park(&slots).map_err(|e| format!("a loop's park: {e}"))?;
        self.report.polls += 1;
        Ok(self.chain.iter().zip(&words).all(|(g, &w)| (w != 0) != g.negated))
    }

    fn stmt(&mut self, s: &Stmt) -> Result<Flow, String> {
        match s {
            Stmt::Launch(site) | Stmt::Library(site) => self.launch(*site, None, None, None)?,
            Stmt::Do { var, lo, hi, body, .. } => {
                let (lo, hi) = (lo.eval(&self.env)?, hi.eval(&self.env)?);
                let outer = self.env.get(var).copied();
                let mut i = lo;
                self.turns(s, None, |w| {
                    if i >= hi {
                        return Ok(None);
                    }
                    w.env.insert(var.clone(), i);
                    i += 1;
                    Ok(Some(match w.body(body)? {
                        Flow::Break => Flow::Break,
                        Flow::On => Flow::On,
                    }))
                })?;
                match outer {
                    Some(v) => self.env.insert(var.clone(), v),
                    None => self.env.remove(var),
                };
            }
            Stmt::Loop { most, until, body, .. } => {
                let most = most.eval(&self.env)?;
                let flag = self.slots.loops.get(&key(s)).copied();
                let mut i = 0;
                self.turns(s, until.as_ref(), |w| {
                    if i >= most {
                        return Ok(None);
                    }
                    i += 1;
                    match until {
                        // The device's: the flag cleared where it holds now.
                        Some(u) if w.c.reads_device(u) => {
                            let f = flag.expect("a loop until a word has its flag");
                            let mut code = Code::default();
                            code.load(f);
                            gate::cond(u, &|n| w.value(n), &mut code)?;
                            code.op(gate::NOT);
                            code.op(gate::AND);
                            code.store(f);
                            w.pending.extend(&code.0);
                        }
                        Some(u) if u.holds(&w.env)? => return Ok(None),
                        _ => {}
                    }
                    Ok(Some(w.body(body)?))
                })?;
            }
            Stmt::If { cond, then, otherwise, .. } => match self.slots.of.get(&key(s)).copied() {
                Some(flag) => {
                    let mut code = Code::default();
                    gate::cond(cond, &|n| self.value(n), &mut code)?;
                    code.store(flag);
                    self.pending.extend(&code.0);
                    for (arm, negated) in [(then, false), (otherwise, true)] {
                        if arm.is_empty() {
                            continue;
                        }
                        self.chain.push(Guard { slot: flag, negated });
                        let f = self.body(arm);
                        self.chain.pop();
                        // A break under a condition of the device's is the device's (`Break`): never the host's here.
                        debug_assert!(!matches!(f, Ok(Flow::Break)));
                        f?;
                    }
                }
                None => {
                    let arm = if cond.holds(&self.env)? { then } else { otherwise };
                    return self.body(arm);
                }
            },
            Stmt::Break { .. } => {
                let l = self.loops.last().ok_or("a break outside a loop")?;
                let inner = &self.chain[l.outer..];
                if inner.is_empty() {
                    return Ok(Flow::Break);
                }
                // Under the device's conditions: the loop's flag cleared where they all hold.
                let f = l.flag.expect("a loop broken on the device has its flag");
                let mut code = Code::default();
                code.load(f);
                gate::chain(inner, &mut code);
                code.op(gate::NOT);
                code.op(gate::AND);
                code.store(f);
                self.pending.extend(&code.0);
            }
            Stmt::Seed { queue, from, count, line } => {
                let q = self.c.queues.iter().position(|x| &x.name == queue).ok_or_else(|| format!("line {line}: no queue {queue}"))?;
                let n = count.eval(&self.env)?;
                let cap = self.layout.queues[q].1;
                let n = gate::word(n, "a seed's count")?;
                if n > cap {
                    return Err(format!("line {line}: a seed of {n} items in queue {queue} of {cap}"));
                }
                let from = self.named_buffer(from)?;
                let counts = self.slots.of[&key(s)];
                self.runtime(Runtime::Seed { queue: q, from, count: n }, counts)?;
            }
            Stmt::ByKind { kinds, n, form, arms, .. } => {
                let (base, sel) = self.slots.by_kind[&key(s)];
                let n = gate::word(n.eval(&self.env)?, "a launch by kind's items")?;
                let kinds = self.named_buffer(kinds)?;
                let codes = arms.iter().map(|(c, _)| gate::word(c.eval(&self.env)?, "a kind's code")).collect::<Result<Vec<u32>, String>>()?;
                let k = arms.len() as u32;
                let strided_most = std::env::var("RERAIL_TUNE_byKindStrided").ok().and_then(|v| v.parse().ok()).unwrap_or(BY_KIND_STRIDED);
                let form = form.unwrap_or(if u64::from(n) * u64::from(k) <= strided_most { Form::Strided } else { Form::Compacted });
                let info = |i: u32| base + 8 * i;
                match form {
                    Form::Strided => {
                        for (i, code) in codes.iter().enumerate() {
                            for (at, v) in [(0, 0), (1, *code), (2, 0), (3, n), (4, n)] {
                                self.pending.konst(v);
                                self.pending.store(info(i as u32) + at);
                            }
                        }
                        for (i, (_, site)) in arms.iter().enumerate() {
                            self.launch(*site, Some(kinds), Some(info(i as u32)), None)?;
                        }
                    }
                    Form::Compacted => {
                        // The arms' codes and counts, then each arm's count of the list.
                        for (i, code) in codes.iter().enumerate() {
                            for (at, v) in [(0, 1), (1, *code), (3, 0), (4, n)] {
                                self.pending.konst(v);
                                self.pending.store(info(i as u32) + at);
                            }
                        }
                        self.runtime(Runtime::KindCount { kinds, n, base, arms: k }, base + 8 * k)?;
                        // Each arm's start, the counts before it; its cursor at its start.
                        for i in 0..k {
                            if i == 0 {
                                self.pending.konst(0);
                            } else {
                                self.pending.load(info(i - 1) + 2);
                                self.pending.load(info(i - 1) + 3);
                                self.pending.op(gate::ADD);
                            }
                            self.pending.store(info(i) + 2);
                            self.pending.load(info(i) + 2);
                            self.pending.store(info(i) + 5);
                        }
                        self.runtime(Runtime::KindScatter { kinds, n, base, arms: k, sel }, base + 8 * k + 4)?;
                        for (i, (_, site)) in arms.iter().enumerate() {
                            self.launch(*site, Some(Arg::Sel(sel)), Some(info(i as u32)), Some(info(i as u32) + 3))?;
                        }
                    }
                }
            }
            Stmt::Call { program, line, .. } => return Err(format!("line {line}: a call of {program} not linked")),
            Stmt::Phase { body, line, .. } => {
                let c = self.c;
                let p = c.phases.get(&key(s)).ok_or_else(|| format!("line {line}: a phase not checked"))?;
                return self.in_phase(PhaseKey::Stmt(key(s)), p, &format!("the phase at line {line}"), &mut |w| w.body(body));
            }
        }
        Ok(Flow::On)
    }
}
