//! A program's `ast` matchers (decision 0106) lowered for the transducer and run as one wave over a batch's tapes
//! (decision 0107): the engine's `AstWave`, which facts runs where `with_matchers` binds.

use crate::code_rule_dsl::logic::profile::CarriedExt;
use rerail_blocks::vector::Vector;
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// The process's lowered matchers, by their text and their base policy's: lowered once.
type Lowered = Result<(Arc<crate::code_rule_dsl::transducer::packed::LoweredMatcher>, Vec<crate::code_rule_dsl::matcher::DocumentGate>, Arc<crate::code_rule_dsl::waves::policies::Captor>), String>;
#[derive(Default)]
struct LoweredWaves(Mutex<HashMap<(String, String), Lowered>>);


/// The engine's compiler of `ast` matchers (`waves::policies::lower_matcher`), registered at load.
pub(crate) struct Compiler;

impl AstCompiler for Compiler {
    /// Each relation's matcher lowered for the transducer, over the program's first `.policy` (its utils). A matcher
    /// that does not lower fails the run, naming it.
    fn compile(&self, matchers: &[(String, String, Vec<String>)], demand: &[Option<rerail_blocks::vector::Vector<usize>>], policies: &[serde_json::Value]) -> Result<Matchers, String> {
        compiled(matchers, demand, policies)
    }
}

fn compiled(matchers: &[(String, String, Vec<String>)], demand: &[Option<rerail_blocks::vector::Vector<usize>>], policies: &[serde_json::Value]) -> Result<crate::code_rule_dsl::facts::vtab::syntax::Matchers, String> {
    let base = policies.first();
    let base_text = base.map(|b| b.to_string()).unwrap_or_default();
    matchers
        .iter()
        .enumerate()
        .map(|(k, (rel, text, captures))| {
            let key = (text.clone(), base_text.clone());
            let got = {
                let held_ = crate::code_rule_dsl::logic::profile::shared::<LoweredWaves>();
                let mut kept = held_.0.lock().unwrap_or_else(|p| p.into_inner());
                kept.entry(key)
                    .or_insert_with(|| crate::code_rule_dsl::waves::policies::lower_matcher(text, base).map(|(m, g, c)| (Arc::new(m), g, Arc::new(c))))
                    .clone()
            };
            let (lowered, gates, captor) = got.map_err(|why| format!("{rel}: the matcher {text} does not lower: {why}"))?;
            let made = crate::code_rule_dsl::logic::plan::corpus::preparation::text::transformed(text);
            let texts: Vec<bool> = captures.iter().map(|c| made.contains(c)).collect();
            let grouped: Vec<String> = captures.iter().filter(|c| made.contains(*c) && !captor.grammar.transform.as_ref().is_some_and(|t| t.contains(c))).cloned().collect();
            let groups = crate::code_rule_dsl::waves::findings::node_groups(&captor.grammar, &grouped);
            let direct = direct_captures(&captor, captures, &texts, &groups);
            let identity = lowered.identity();
            let tag = crate::code_rule_dsl::language::tape_tag(captor.grammar.language).ok_or_else(|| format!("{rel}: the matcher's grammar is not registered"))?;
            Ok(Matcher { rel: rel.clone(), tag, lowered, gates, captures: captures.clone(), captor, demanded_by: demand.get(k).cloned().flatten(), direct, texts, groups, identity })
        })
        .collect::<Result<Vec<_>, String>>()
        .and_then(Wave::new)
        .map(|wave| Matchers::new(Arc::new(wave)))
}


/// A program's `ast` matcher (decision 0106): the relation of its matched nodes, `rr_ast_<k>(n)`, its matcher lowered
/// for the transducer, and the conditions on a document's path and text it runs under.
pub(crate) struct Matcher {
    pub(crate) rel: String,
    /// The tape grammar the compiled matcher reads, resolved once from its captor.
    tag: u8,
    pub(in crate::code_rule_dsl) lowered: Arc<crate::code_rule_dsl::transducer::packed::LoweredMatcher>,
    pub(in crate::code_rule_dsl) gates: Vec<crate::code_rule_dsl::matcher::DocumentGate>,
    /// The metavariables the atom captures, in its relation's column order after `n` (decision 0107).
    pub(crate) captures: Vec<String>,
    pub(in crate::code_rule_dsl) captor: Arc<crate::code_rule_dsl::waves::policies::Captor>,
    /// The matchers (by place in the wave) whose roots hold every node this one's rows are read at
    /// (`matchers::demanded_by_roots`, decision 0459): its rows are made only there. `None`: at every root.
    pub(crate) demanded_by: Option<rerail_blocks::vector::Vector<usize>>,
    /// Where every capture is read from the tape at the transducer's roots, not by W's matcher there
    /// (`direct_captures`): the nodes' paths from the root, and the regex groups' texts of the root's text.
    pub(crate) direct: Option<Direct>,
    /// Per capture, whether it binds text, not nodes (`preparation::text::transformed`, which types its column): a
    /// name of the rule's `transform`, or a named group of its regexes that no pattern binds.
    pub(crate) texts: Vec<bool>,
    /// The rule's regexes of the root node itself that hold a group a text capture names (`findings::node_groups`):
    /// such a capture binds the group's text at each of its bindings.
    pub(crate) groups: Vec<regex::Regex>,
    /// `LoweredMatcher::identity`, made once (`matcher_roots`' key).
    pub(crate) identity: [u8; 32],
}

/// How a [`Matcher::direct`] matcher's captures are read at a root, in the atom's order: a node by the binder's path
/// (its place among the node captures), or a regex group's texts in the root's text.
pub(crate) enum Slot {
    Node(usize),
    Group(String),
}

/// A matcher's captures read from the tape (decision 0107 §2: any means that gives W's rows): every node capture by
/// a path derived from W's rule (`matcher::bind::Binder`), every text capture a regex group of the root's text. The
/// matcher neither relaxed (W confirms its roots) nor with a `transform` capture; else `None`, and W binds them.
pub(crate) struct Direct {
    binder: Option<crate::code_rule_dsl::matcher::bind::Binder>,
    slots: Vec<Slot>,
}

fn direct_captures(captor: &crate::code_rule_dsl::waves::policies::Captor, captures: &[String], texts: &[bool], groups: &[regex::Regex]) -> Option<Direct> {
    if captures.is_empty() || captor.verify || crate::code_rule_dsl::logic::profile::var("RERAIL_AST_DIRECT_CAPTURES").is_ok_and(|v| v == "off") {
        return None;
    }
    let grouped = |c: &str| groups.iter().any(|regex| regex.capture_names().flatten().any(|g| g == c));
    let mut nodes = Vec::new();
    let mut slots = Vec::with_capacity(captures.len());
    for (c, &text) in captures.iter().zip(texts) {
        if text {
            // A transform's text is W's.
            if !grouped(c) {
                return None;
            }
            slots.push(Slot::Group(c.clone()));
        } else {
            slots.push(Slot::Node(nodes.len()));
            nodes.push(c.clone());
        }
    }
    let binder = if nodes.is_empty() { None } else { Some(crate::code_rule_dsl::matcher::bind::Binder::of(&captor.grammar.matcher, &nodes)?) };
    Some(Direct { binder, slots })
}

/// A [`Matcher::direct`] matcher's rows at the transducer's `roots` of the tape: the root, then each capture's node
/// (by its path) or each of its group's texts (rows the product of them, as `captured_rows`'). A root where a node
/// capture is not bound, or its node is one the projection leaves out, has no row, as `captured_rows`'.
fn direct_rows(
    m: &Matcher,
    d: &Direct,
    tape: &crate::code_rule_dsl::tape::TapeDoc,
    parents: &std::cell::OnceCell<crate::code_rule_dsl::matcher::bind::Parents>,
    p: &Projected,
    roots: &BTreeSet<u32>,
    atoms: &dyn crate::content_store::AtomTable,
    out: &mut Relation,
) -> StoreResult<u64> {
    let global = |core: u32| {
        let local = p.local_of_node(core);
        (local != NONE).then(|| p.global(local))
    };
    let mut rows = 0;
    let mut nodes = Vec::new();
    let width = 1 + d.slots.len();
    // Fast path (99% of AST matchers): every slot is a single `Slot::Node(k)` -> zero heap allocations per root.
    let all_nodes = d.slots.iter().all(|s| matches!(s, Slot::Node(_)));
    if all_nodes && width <= 16 {
        let mut row = [0i64; 16];
        'roots: for &root in roots {
            let Some(r) = global(root) else { continue };
            if let Some(binder) = &d.binder
                && !binder.bind_lazy(tape, parents, root, &mut nodes)
            {
                continue;
            }
            row[0] = r;
            for (idx, slot) in d.slots.iter().enumerate() {
                if let Slot::Node(k) = *slot {
                    match global(nodes[k]) {
                        Some(g) => row[1 + idx] = g,
                        None => continue 'roots,
                    }
                }
            }
            out.push(&row[..width]);
            rows += 1;
        }
        return Ok(rows);
    }
    // General path (with `Slot::Group` or wide rows): reusable flat buffers, zero per-root `Vec<Vec<i64>>` churn.
    let mut vals: Vec<i64> = Vec::new();
    let mut ends: Vec<usize> = Vec::with_capacity(d.slots.len());
    let mut at: Vec<usize> = vec![0; d.slots.len()];
    let mut row: Vec<i64> = vec![0; width];
    'roots: for &root in roots {
        let Some(r) = global(root) else { continue };
        if let Some(binder) = &d.binder
            && !binder.bind_lazy(tape, parents, root, &mut nodes)
        {
            continue;
        }
        vals.clear();
        ends.clear();
        for slot in &d.slots {
            let before = vals.len();
            match slot {
                Slot::Node(k) => match global(nodes[*k]) {
                    Some(g) => vals.push(g),
                    None => continue 'roots,
                },
                Slot::Group(name) => {
                    for text in crate::code_rule_dsl::waves::findings::group_texts(&m.groups, name, tape.transducer_text_str(root)) {
                        vals.push(i64::from(atoms.intern(&text)?));
                    }
                }
            }
            if vals.len() == before {
                continue 'roots;
            }
            ends.push(vals.len());
        }
        row[0] = r;
        for (k, a) in at.iter_mut().enumerate() {
            *a = if k == 0 { 0 } else { ends[k - 1] };
        }
        loop {
            for (k, &a) in at.iter().enumerate() {
                row[1 + k] = vals[a];
            }
            out.push(&row);
            rows += 1;
            let mut k = at.len();
            loop {
                if k == 0 {
                    break;
                }
                k -= 1;
                at[k] += 1;
                if at[k] < ends[k] {
                    break;
                }
                at[k] = if k == 0 { 0 } else { ends[k - 1] };
                if k == 0 {
                    k = usize::MAX;
                    break;
                }
            }
            if k == usize::MAX || at.is_empty() {
                break;
            }
        }
    }
    Ok(rows)
}

/// A program's matchers (decision 0106) and the wave they run as: every matcher's labels and roots in one run per
/// chunk (decision 0107).
pub(crate) struct Wave {
    pub(crate) list: Vec<Matcher>,
    pub(in crate::code_rule_dsl) wave: Option<Arc<crate::code_rule_dsl::transducer::packed::LoweredWave>>,
}

impl Wave {
    /// `list` as one wave (labels shared by matchers are one pass).
    pub(in crate::code_rule_dsl) fn new(list: Vec<Matcher>) -> Result<Self, String> {
        let wave = if list.is_empty() {
            None
        } else {
            let clauses: Vec<&crate::code_rule_dsl::transducer::packed::LoweredMatcher> = list.iter().map(|m| m.lowered.as_ref()).collect();
            Some(Arc::new(crate::code_rule_dsl::transducer::packed::LoweredWave::new(&clauses).map_err(|e| format!("the ast matchers as one wave: {e:?}"))?))
        };
        Ok(Self { list, wave })
    }
}

impl AstWave for Wave {
    fn len(&self) -> usize {
        self.list.len()
    }
    fn accepts(&self, tag: u8) -> bool {
        self.list.iter().any(|m| m.tag == tag)
    }
    fn identities(&self) -> Vec<[u8; 32]> {
        self.list.iter().map(|m| m.identity).collect()
    }
    fn matched(
        &self,
        tapes: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
        at: &[Option<&Projected>],
        binding: crate::code_rule_dsl::typing::file_local::Binding,
        atoms: &dyn crate::content_store::AtomTable,
    ) -> StoreResult<Vec<(String, Relation)>> {
        matched(tapes, at, self, binding, atoms)
    }
    /// A capture's column holds nodes of the matched document (`captured_rows`' `global`), unless the atom's rule
    /// `transform`s it into text (a symbol).
    fn node_columns(&self) -> Vec<(String, Vec<usize>)> {
        self.list
            .iter()
            .map(|m| (m.rel.clone(), m.texts.iter().enumerate().filter(|(_, text)| !**text).map(|(i, _)| i + 1).collect()))
            .collect()
    }
}

/// A chunk's matcher wave as one launch of the executor (decision 0107), as every other dispatch: priced by its tape
/// nodes and passes, placed on the cores or the GPU, run on that lane's worker and scored. Its GPU form is the wave's
/// passes and roots in one command buffer; its cores' form the interpreter, which the GPU's runs instead where the
/// device refuses the batch.
struct MatcherWave {
    wave: Arc<crate::code_rule_dsl::transducer::packed::LoweredWave>,
    tapes: Vec<crate::code_rule_dsl::tape::TapeDoc>,
    /// Per matcher, per tape: whether the matcher runs there (its gates hold).
    active: Vec<Vec<bool>>,
    gpu: bool,
}

/// What a wave's launch returns: per matcher, per tape, the matched roots; how it ran; its wall seconds on the lane.
type WaveFound = Result<(Vec<Vec<BTreeSet<u32>>>, crate::code_rule_dsl::transducer::packed::WaveRun, f64), String>;

/// The cores' interpreter: seconds a tape node and pass (one thread), and the GPU's: priors, until a run has measured
/// its own launches (`price::observe`: a line of a launch's fixed cost and a unit's). Measured 2026-11-17 on s1000
/// (M5, format 16, the structured MSL, the machine's load 40 to 110): the GPU 6.2 ms a launch + 1.5e-8 s a unit of
/// wall, 4.3 ms + 3.7e-9 s of host CPU; the cores 7 launches of 7.1e6 units in 0.77 s, 1.1e-7 s a unit under a load
/// of about 50 on 18 threads, so about 4e-8 unloaded (the price scales the cores by their load itself). The
/// GPU's was 2.5e-8 and its host CPU nothing; the cores' 2e-8 (2026-11-16, before format 16 and the structured MSL).
const WAVE_CPU_PER_NODE_PASS: f64 = 4e-8;
const WAVE_GPU_PER_NODE_PASS: f64 = 1.5e-8;
const WAVE_GPU_HOST_PER_NODE_PASS: f64 = 4e-9;

impl MatcherWave {
    fn on(&self, backend: crate::code_rule_dsl::transducer::packed::MatcherBackend) -> WaveFound {
        use crate::code_rule_dsl::transducer::packed::MatcherBackend;
        let started = std::time::Instant::now();
        crate::code_rule_dsl::logic::profile::decision("ast matcher wave: matchers, passes, tapes, node-passes", || {
            let nodes: usize = self.tapes.iter().map(|t| t.transducer_len()).sum();
            format!("{} matchers, {} passes, {} tapes, {} node-passes", self.active.len(), self.wave.passes(), self.tapes.len(), nodes * self.wave.passes().max(1))
        });
        // On the cores, parts of the tapes side by side: a tape's labels and roots read that tape alone, so each part's
        // roots are the whole's at its tapes (a corpus batch's wave over every file ran on one core, 8 s on t50's
        // product run). Each part's limited roots are placed back at their tapes.
        let grain = self.tapes.len().div_ceil(crate::code_rule_dsl::logic::profile::cores_threads() * 4).max(WAVE_PART_TAPES);
        if !matches!(backend, MatcherBackend::Cpu) || self.tapes.len() <= grain {
            let (found, run) = self.wave.roots_batch(backend, &self.tapes, &self.active).map_err(|e| format!("{e:?}"))?;
            return Ok((found, run, started.elapsed().as_secs_f64()));
        }
        use rayon::prelude::*;
        let starts: Vec<usize> = (0..self.tapes.len()).step_by(grain).collect();
        let parts: Vec<Result<_, String>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
            starts
                .par_iter().carried()
                .map(crate::code_rule_dsl::logic::profile::carried("ast matcher wave part (pool)", |&at: &usize| {
                    let end = (at + grain).min(self.tapes.len());
                    let active: Vec<Vec<bool>> = self.active.iter().map(|a| a[at..end].to_vec()).collect();
                    self.wave.roots_batch(backend, &self.tapes[at..end], &active).map_err(|e| format!("{e:?}"))
                }))
                .collect()
        });
        let mut found: Vec<Vec<std::collections::BTreeSet<u32>>> = vec![Vec::with_capacity(self.tapes.len()); self.active.len()];
        let mut run = crate::code_rule_dsl::transducer::packed::WaveRun::default();
        for (&at, part) in starts.iter().zip(parts) {
            let (part_found, part_run) = part?;
            for (all, theirs) in found.iter_mut().zip(part_found) {
                all.extend(theirs);
            }
            run.limited.extend(part_run.limited.into_iter().map(|(c, t)| (c, t + at)));
            run.roots_cpu.resize(part_run.roots_cpu.len().max(run.roots_cpu.len()), 0);
            for (all, theirs) in run.roots_cpu.iter_mut().zip(&part_run.roots_cpu) {
                *all += theirs;
            }
        }
        Ok((found, run, started.elapsed().as_secs_f64()))
    }
}

/// The fewest tapes a part of a CPU wave has: a part labels its tapes as one pass, whose setup a few would not carry
/// (parts of 16 tapes took a chunk's wave from one pass to several, and the waves' CPU from 12 s to 24 s on t50's
/// product run). A chunk's wave is one part; a corpus batch's, of every file, is split.
const WAVE_PART_TAPES: usize = 256;

impl rerail_accel::kernel::Program for MatcherWave {
    fn name(&self) -> &'static str {
        "ast matcher wave"
    }

    fn units(&self) -> f64 {
        let passes = self.wave.passes().max(1) as f64;
        self.tapes.iter().map(|t| t.transducer_len() as f64).sum::<f64>() * passes
    }

    fn per_unit(&self, lane: rerail_accel::Lane) -> Option<f64> {
        match lane {
            rerail_accel::Lane::Cpu => Some(WAVE_CPU_PER_NODE_PASS),
            rerail_accel::Lane::Gpu if self.gpu => Some(WAVE_GPU_PER_NODE_PASS),
            _ => None,
        }
    }

    fn host_per_unit(&self, lane: rerail_accel::Lane) -> Option<f64> {
        match lane {
            rerail_accel::Lane::Gpu => self.per_unit(lane).map(|_| WAVE_GPU_HOST_PER_NODE_PASS),
            _ => self.per_unit(lane),
        }
    }

    fn run(&self, lane: rerail_accel::Lane) -> Result<rerail_accel::kernel::ProgramOutput, String> {
        use crate::code_rule_dsl::transducer::packed::MatcherBackend;
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if lane == rerail_accel::Lane::Gpu {
            // A Metal run that fails stops the run (decision 0382 §6): no CPU wave in its place. What does not fit is
            // split, and work past its budget replanned, inside the run (0334).
            let found = self.on(MatcherBackend::MetalInterpreter).unwrap_or_else(|e| panic!("rerail: the ast matcher wave failed on Metal: {e} ({} tapes; the device: {})", self.tapes.len(), rerail_accel::gpu::shared::describe()));
            // The wave's GPU form is the Metal interpreter: no generated kernel (decision 0202).
            rerail_accel::forms::missing("metal-jit-form", "ast matcher wave", "ast matcher wave", "the wave runs the Metal interpreter: no generated MSL", 1);
            return Ok(Arc::new(Ok(found) as WaveFound));
        }
        let _ = lane;
        // The wave's CPU form is the interpreter: no Cranelift form of its roots (decision 0202).
        rerail_accel::forms::missing("cpu-jit-form", "ast matcher wave", "ast matcher wave", "the wave runs the CPU interpreter: no Cranelift form", 1);
        Ok(Arc::new(self.on(MatcherBackend::Cpu)))
    }
}

/// Each matcher's relation over the documents' tapes: the chunk's matcher wave as one launch ([`MatcherWave`]), its
/// roots mapped from tape preorder (a core id) to the batch's node ids. A document with no tape (a guest, a text-only
/// file) or one a matcher's gates exclude has no rows of that matcher.
fn matched(
    tapes: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
    at: &[Option<&Projected>],
    matchers: &Wave,
    binding: crate::code_rule_dsl::typing::file_local::Binding,
    atoms: &dyn crate::content_store::AtomTable,
) -> StoreResult<Vec<(String, Relation)>> {
    use crate::code_rule_dsl::logic::profile;
    let _span = profile::span(|| "ast matchers on the transducer".into());
    let Some(wave) = &matchers.wave else { return Ok(Vec::new()) };
    let metal = matches!(binding, crate::code_rule_dsl::typing::file_local::Binding::Metal);
    // Each tape's document in the batch (`at`, the caller's); the tapes outside it take no part.
    let held: Vector<usize> = (0..tapes.len()).filter(|&i| at[i].is_some()).collect();
    // A matcher runs where its gates hold and W admits the file: its `syntax` (valid or invalid) and text literals.
    let gates = profile::span(|| "ast matcher gates".into());
    let errors: Vec<crate::code_rule_dsl::soundness::SyntaxErrors> = held.iter().map(|&i| crate::code_rule_dsl::soundness::SyntaxErrors::of_doc(&tapes[i].1)).collect();
    let active: Vec<Vec<bool>> = matchers
        .list
        .iter()
        .map(|m| {
            held.iter()
                .zip(&errors)
                .map(|(&i, errors)| {
                    let source = tapes[i].0.source.as_str();
                    m.tag == crate::code_rule_dsl::facts::core::facts_tag(&tapes[i].0)
                        && m.gates.iter().all(|g| g.holds(&tapes[i].2, source))
                        && m.captor.grammar.admits_source(source, errors, &mut rustc_hash::FxHashMap::default())
                })
                .collect()
        })
        .collect();
    // Each read at its path, which a `filePath` test inside a matcher tests.
    let docs: Vec<crate::code_rule_dsl::tape::TapeDoc> = held.iter().map(|&i| tapes[i].1.with_path(&tapes[i].2)).collect();
    let nodes: u64 = docs.iter().map(|d| d.transducer_len() as u64).sum();
    drop(gates);
    // The roots this run found already, or read from the files' entries (`matcher_roots`): those matchers do not run
    // on those tapes.
    use crate::code_rule_dsl::facts::vtab::syntax::matcher_roots;
    let kept_roots = matcher_roots::on();
    // Only host files are keyed in `matcher_roots` by file path: guests and tape values share their host's `path`
    // (`a.py`) and would otherwise read or overwrite the host file's cached roots.
    let cacheable: Vec<bool> = held.iter().map(|&i| at[i].is_none_or(|p| p.key() < crate::code_rule_dsl::facts::vtab::syntax::GUEST_KEYS)).collect();
    let keys: Vec<([i64; 2], u64)> = if kept_roots {
        let paths: Vec<u64> = held.iter().map(|&i| matcher_roots::path_key(&tapes[i].2)).collect();
        matchers.list.iter().flat_map(|m| {
            let id = matcher_roots::words(&m.identity);
            paths.iter().map(move |&p| (id, p))
        }).collect()
    } else {
        Vec::new()
    };
    let mut active = active;
    let mut from_kept: Vec<Vec<Option<Arc<[u32]>>>> = vec![vec![None; docs.len()]; matchers.len()];
    if kept_roots {
        let mut got = matcher_roots::get(&keys).into_iter();
        let (mut hits, mut asked) = (0usize, 0usize);
        for (c, on) in active.iter_mut().enumerate() {
            for (t, on) in on.iter_mut().enumerate() {
                let roots = got.next().expect("a key a matcher-tape");
                if !*on || !cacheable[t] {
                    continue;
                }
                asked += 1;
                if let Some(roots) = roots {
                    from_kept[c][t] = Some(roots);
                    *on = false;
                    hits += 1;
                }
            }
        }
        profile::decision("ast matcher roots found earlier in the run (matcher-tapes)", || format!("{hits} of {asked}"));
    }
    let n_docs = docs.len();
    let run_span = profile::span(|| "ast matcher wave run".into());
    let (mut found, limited) = if docs.is_empty() || active.iter().all(|a| !a.iter().any(|&on| on)) {
        (vec![vec![BTreeSet::new(); docs.len()]; matchers.len()], Vec::new())
    } else {
        // The GPU's form only once its generated kernels are at hand (decision 0395): till then, the cores'.
        // The batch's one tape format, the label kernels' constant (`DocTable::format`: 16, for 16 and 16z).
        let format = || 16;
        let gpu = cfg!(any(target_os = "macos", target_os = "linux", windows)) && metal && wave.metal_ready(format());
        let program = MatcherWave { wave: Arc::clone(wave), tapes: docs, active: active.clone(), gpu };
        let kernel = rerail_accel::Kernel::Program(rerail_accel::kernel::ProgramKernel(Arc::new(program)));
        let ex = crate::code_rule_dsl::logic::lanes::executor_for(metal);
        let (mut done, _) = crate::code_rule_dsl::logic::lanes::prof::run_on(&ex, "ast matcher wave", rerail_accel::Batch(vec![rerail_accel::Launch::new(kernel)])).map_err(StoreError::Invalid)?;
        let done = done.remove(0);
        let rerail_accel::kernel::Output::Program(r) = done.out else {
            return Err(StoreError::Invalid("ast matcher wave: not a program's result".into()));
        };
        let r = r.0.downcast::<WaveFound>().map_err(|_| StoreError::Invalid("ast matcher wave: a result of another type".into()))?;
        // Taken whole where this is its one holder: copied, each document's set of each matcher was made again
        // (1.31 M on cold PostHog).
        let r = std::sync::Arc::try_unwrap(r).unwrap_or_else(|r| r.as_ref().clone());
        let (found, run, wall) = r.map_err(|e| StoreError::Invalid(format!("ast matcher wave: {e}")))?;
        if run.metal {
            profile::device("ast matcher wave", run.command_buffers as u64, run.device, wall, nodes);
        }
        profile::decision("ast matcher wave lane", || (if run.metal { "metal" } else { "cpu" }).to_owned());
        if crate::code_rule_dsl::prof::on() {
            for (m, ns) in matchers.list.iter().zip(&run.roots_cpu) {
                crate::code_rule_dsl::prof::count_named_args(format_args!("wave.roots_us.{}", m.rel), (*ns / 1000) as usize);
            }
            for (m, per) in matchers.list.iter().zip(&found) {
                crate::code_rule_dsl::prof::count_named_args(format_args!("wave.roots_n.{}", m.rel), per.iter().map(BTreeSet::len).sum());
            }
        }
        if !run.limited.is_empty() {
            profile::decision("ast matcher roots over the work limit (confirmed by W)", || format!("{} matcher-files", run.limited.len()));
        }
        (found, run.limited)
    };
    // Kept: each root set this wave found whole (not one over the work limit, which W confirms); given: those kept.
    if kept_roots {
        let mut made = Vec::new();
        for (c, on) in active.iter().enumerate() {
            for (t, _) in on.iter().enumerate().filter(|&(t, on)| *on && cacheable[t]) {
                if !limited.contains(&(c, t)) {
                    made.push((keys[c * n_docs + t], found[c][t].iter().copied().collect::<Arc<[u32]>>()));
                }
            }
        }
        matcher_roots::put(made);
        for (c, per) in from_kept.into_iter().enumerate() {
            for (t, roots) in per.into_iter().enumerate() {
                if let Some(roots) = roots {
                    found[c][t] = roots.iter().copied().collect();
                }
            }
        }
    }
    profile::work(profile::Unit::Node, nodes);
    drop(run_span);
    let _rows_span = profile::span(|| "ast matcher rows".into());
    // A matcher read only where other matchers' roots are (decision 0459): its roots there alone, before any capture.
    let mut demanded: Vec<Option<Vec<BTreeSet<u32>>>> = matchers
        .list
        .iter()
        .map(|m| {
            let by = m.demanded_by.as_ref()?;
            Some((0..held.len()).map(|t| by.iter().flat_map(|&b| found[b].get(t)).flatten().copied().collect::<BTreeSet<u32>>()).collect())
        })
        .collect();
    let found: Vec<Vec<BTreeSet<u32>>> = found
        .into_iter()
        .zip(&mut demanded)
        .map(|(roots, demand)| match demand.take() {
            Some(demand) => {
                let kept: Vec<BTreeSet<u32>> = roots.iter().zip(&demand).map(|(roots, demand)| roots.intersection(demand).copied().collect()).collect();
                crate::code_rule_dsl::prof::count("ast.demanded_dropped", roots.iter().map(BTreeSet::len).sum::<usize>() - kept.iter().map(BTreeSet::len).sum::<usize>());
                kept
            }
            None => roots,
        })
        .collect();
    let mut out = Vec::new();
    // Each held tape's parents, made when a binding first walks up on it, then every matcher's.
    let parents: Vec<std::cell::OnceCell<crate::code_rule_dsl::matcher::bind::Parents>> = held.iter().map(|_| std::cell::OnceCell::new()).collect();
    for (c, (m, found)) in matchers.list.iter().zip(found).enumerate() {
        let columns = crate::code_rule_dsl::logic::plan::corpus::ast_columns(&m.rel);
        let mut r = Relation::new(columns, rerail_blocks::order::Order::on(0, &[]));
        let mut rows = 0u64;
        // A tape where this matcher's program outran the work limit gave every candidate root: W confirms them there.
        let over: Vector<usize> = limited.iter().filter(|&&(at, _)| at == c).map(|&(_, t)| t).collect();
        if m.captures.is_empty() && !m.captor.verify && !over.is_empty() {
            let _confirm = profile::span(|| "ast roots over the work limit, confirmed (W's matcher at each root)".into());
            let held_over: Vector<usize> = over.iter().map(|&t| held[t]).collect();
            let found_over: Vec<BTreeSet<u32>> = over.iter().map(|&t| found[t].clone()).collect();
            let (found_rows, budget, _) = captured_rows(m, &held_over, &found_over, at, tapes, atoms, Some(wave.w_key(c)))?;
            if budget > 0 {
                profile::decision("ast captures over a file's visit budget (no rows)", || format!("{}: {budget} roots", m.rel));
            }
            for row in found_rows.iter().flat_map(|t| t.iter().map(std::slice::from_ref)) {
                r.push(row);
                rows += 1;
            }
        }
        if let (Some(direct), true) = (&m.direct, over.is_empty()) {
            let _direct = profile::span(|| "ast captures read from the tape (their paths from the root)".into());
            for ((&i, found), parents) in held.iter().zip(&found).zip(&parents) {
                rows += direct_rows(m, direct, &tapes[i].1, parents, at[i].expect("held"), found, atoms, &mut r)?;
            }
        } else if m.captures.is_empty() && !m.captor.verify {
            for (t, (&i, found)) in held.iter().zip(found).enumerate() {
                if over.contains(&t) {
                    continue;
                }
                let p = at[i].expect("held");
                for core in found {
                    let local = p.local_of_node(core);
                    if local != NONE {
                        r.push(&[p.global(local)]);
                        rows += 1;
                    }
                }
            }
        } else {
            // Captures, or a relaxed matcher's roots to confirm (decision 0107): W's matcher at each root.
            let _captures = profile::span(|| "ast captures and confirmations (W's matcher at each root)".into());
            let roots: usize = found.iter().map(BTreeSet::len).sum();
            let (found_rows, limited, cpu) = captured_rows(m, &held, &found, at, tapes, atoms, Some(wave.w_key(c)))?;
            let found_n = found_rows.iter().map(Vec::len).sum::<usize>() / (1 + m.captures.len());
            // What the host's confirmation costs each relation: its roots, the rows kept and the pool's CPU.
            if crate::code_rule_dsl::prof::on() {
                crate::code_rule_dsl::prof::count_named_args(format_args!("wave.captures_us.{}", m.rel), (cpu / 1000) as usize);
                profile::decision("ast captures by W at each root: roots, rows, captures, CPU ms", || {
                    format!("{}: {roots} roots, {} rows, {} captures, {:.1} ms", m.rel, found_n, m.captures.len(), cpu as f64 / 1e6)
                });
            }
            if limited > 0 {
                profile::decision("ast captures over a file's visit budget (no rows)", || format!("{}: {limited} roots", m.rel));
            }
            // A relaxed matcher's cost (decision 0107 §3): the roots W confirmed on the host, and the rows it kept.
            if m.captor.verify {
                crate::code_rule_dsl::prof::count("ast.relaxed_roots", roots);
                crate::code_rule_dsl::prof::count("ast.relaxed_kept", found_n);
                profile::decision("relaxed matchers: roots W confirmed, rows kept", || format!("{}: {roots} roots, {} kept", m.rel, found_n));
            }
            for row in found_rows.iter().flat_map(|t| t.chunks_exact(1 + m.captures.len())) {
                r.push(row);
                rows += 1;
            }
        }
        crate::code_rule_dsl::prof::count("ast.matched", rows as usize);
        // Each matcher's rows over its tapes: a wave run again over the same tapes (an asked phase's round) gives the
        // same line again, counted.
        profile::decision("ast matcher rows: relation, tapes, rows, columns", || format!("{}: {} tapes, {rows} rows, {} columns", m.rel, held.len(), columns.len()));
        out.push((m.rel.clone(), r));
    }
    Ok(out)
}

/// A captured matcher's rows (decision 0107): at each root the transducer matched, W's matcher of the atom's rule
/// matched again on the host, and each capture's nodes read from its bindings (a multi-capture's every node, so its
/// rows are the product of the captures' nodes). A node the projection leaves out has no row. Tapes in parallel; also
/// how many roots hit their file's visit budget (no rows).
fn captured_rows(
    m: &Matcher,
    held: &[usize],
    found: &[BTreeSet<u32>],
    at: &[Option<&Projected>],
    tapes: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
    atoms: &dyn crate::content_store::AtomTable,
    w_key: Option<String>,
) -> StoreResult<(Vec<Vec<i64>>, usize, u128)> {
    use crate::code_rule_dsl::transducer::packed::evaluation_costs as costs;
    use crate::code_rule_dsl::waves::findings::Captured;
    use rayon::prelude::*;
    // W's steps at the roots and their subtrees' nodes, for its rate in the cost store (decision 0334): what the
    // wave weighs a clause over its budget against. And each tape's CPU, for the profile's captures (t45).
    let measure = w_key.is_some();
    // A tape's rows (`1 + captures` columns a row, one after another), its roots past the budget, W's steps and
    // nodes, and its CPU (ns).
    type TapeRun = (Vec<i64>, usize, u64, u64, u128);
    let per: Vec<StoreResult<TapeRun>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
        held
            .par_iter().carried()
            .zip(found.par_iter().carried())
            .map(crate::code_rule_dsl::logic::profile::carried("ast captures (pool)", |(&i, roots): (&usize, &BTreeSet<u32>)| {
                let mut rows = Vec::new();
                let (mut limited, mut steps, mut nodes) = (0, 0_u64, 0_u64);
                if roots.is_empty() {
                    return Ok((rows, limited, steps, nodes, 0));
                }
                let started = rerail_prof::thread_cpu();
                let p = at[i].expect("held");
                let tape = &tapes[i].1;
                // W's matcher reads the file's path (`filePath`, which a relaxed matcher leaves to it).
                let _file = crate::code_rule_dsl::matcher::FileScopeSlot::install(Vec::new(), None, tape.has_syntax_error()).path(&tapes[i].2);
                let root = ast_grep_core::AstGrep::doc(tape.clone());
                let work = m.captor.limits.visits_for(tape.transducer_len());
                let global = |core: u32| -> Option<i64> {
                    let local = p.local_of_node(core);
                    (local != NONE).then(|| p.global(local))
                };
                // Each root's captured values, capture by capture (`ends[k]` where capture k's end), reused root to
                // root: scratch of this tape's work. The rows are the product of the captures' values, written one
                // after another into the tape's rows (`width` a row), with no row made apart and copied.
                let width = 1 + m.captures.len();
                let (mut vals, mut ends): (Vec<i64>, Vec<usize>) = (Vec::new(), Vec::with_capacity(m.captures.len()));
                let mut at: Vec<usize> = vec![0; m.captures.len()];
                for &n in roots {
                    let Some(n_global) = global(n) else { continue };
                    vals.clear();
                    ends.clear();
                    let mut interned: StoreResult<()> = Ok(());
                    let (matched, used) = crate::code_rule_dsl::waves::findings::captured_each(&m.captor.grammar, &m.groups, &root, n, &m.captures, work, &mut |k, value| {
                        while ends.len() < k {
                            ends.push(vals.len());
                        }
                        match value {
                            Captured::Node(core) => vals.extend(global(core)),
                            // A transform's text is a symbol, the store's atom, as the program's constants are.
                            Captured::Text(text) => match atoms.intern(&String::from_utf8_lossy(text)) {
                                Ok(a) => vals.push(i64::from(a)),
                                Err(e) => interned = Err(e),
                            },
                        }
                    });
                    interned?;
                    if measure {
                        steps += used as u64;
                        nodes += u64::from(tape.transducer_descendants(n).end.saturating_sub(n).max(1));
                    }
                    match matched {
                        Ok(true) => {}
                        Ok(false) => continue,
                        Err(_) => {
                            limited += 1;
                            continue;
                        }
                    }
                    while ends.len() < m.captures.len() {
                        ends.push(vals.len());
                    }
                    // A capture with no value (none bound, or none the projection holds): no row.
                    if ends.iter().enumerate().any(|(k, &e)| e == if k == 0 { 0 } else { ends[k - 1] }) {
                        continue;
                    }
                    // The product in the order the captures are named, the last varying fastest.
                    at.iter_mut().enumerate().for_each(|(k, a)| *a = if k == 0 { 0 } else { ends[k - 1] });
                    loop {
                        rows.push(n_global);
                        rows.extend(at.iter().map(|&a| vals[a]));
                        let mut k = at.len();
                        loop {
                            if k == 0 {
                                break;
                            }
                            k -= 1;
                            at[k] += 1;
                            if at[k] < ends[k] {
                                break;
                            }
                            at[k] = if k == 0 { 0 } else { ends[k - 1] };
                            if k == 0 {
                                k = usize::MAX;
                                break;
                            }
                        }
                        if k == usize::MAX || at.is_empty() {
                            break;
                        }
                    }
                }
                debug_assert_eq!(rows.len() % width, 0);
                let cpu = (rerail_prof::thread_cpu() - started).as_nanos();
                Ok((rows, limited, steps, nodes, cpu))
            }))
            .collect()
    });
    let per = per.into_iter().collect::<StoreResult<Vec<_>>>()?;
    let limited = per.iter().map(|(_, l, ..)| l).sum();
    let cpu = per.iter().map(|(.., cpu)| cpu).sum();
    if let Some(key) = w_key.filter(|_| measure) {
        let (steps, nodes) = per.iter().fold((0, 0), |(s, n), (_, _, steps, nodes, _)| (s + steps, n + nodes));
        if steps > 0 {
            costs::observe([costs::Observation { program: key, steps, size: nodes, predicted: 0, over_budget: false }]);
        }
    }
    Ok((per.into_iter().map(|(rows, ..)| rows).collect(), limited, cpu))
}

