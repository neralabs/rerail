//! The delta join ladder (the design *Delta Join Ladder*): an oracle (`spec`), generators of programs and edit chains
//! (`draw`) and the invariants' checkers (`check`), over one schema of relations (`Schema`), so that every rung's tests
//! are written in one harness and run on any bench: the CPU's twins here, a device or a mixed runner in
//! `rerail-delta-device`'s tests.

pub mod check;
pub mod draw;
pub mod spec;
pub mod trace;

#[cfg(test)]
mod tests;

use crate::contract::{Bench, Port, PortSet, Ports};
use crate::dir::BlockId;
use crate::sym::Atoms;
use crate::trace::Trace;
use crate::wave::Cross;
use rerail_blocks::layer::{ColType, Shape};

/// The schema's input relations and their arities: every generated program reads these.
pub const INPUTS: [(&str, usize); 4] = [("e", 2), ("f", 2), ("g", 1), ("h", 3)];
/// The schema's derived relations and their arities, each with a counts port after them (its columns and a count).
pub const OUTPUTS: [(&str, usize); 4] = [("p", 1), ("q", 2), ("r", 2), ("s", 3)];

/// A run's shape of `n` 64-bit columns, ordered by each in turn.
pub fn cols(n: usize) -> Shape {
    Shape::run(vec![ColType::I64; n], (0..n as u16).collect(), None)
}

/// An input's shape (R12): partitioned by its first column, the document its row is in (a document's id, 32 bits),
/// the rest `cols`'. The cross-file wave reads it across documents: its columns are values, no id local to a document
/// (L9).
pub fn doc_cols(n: usize) -> Shape {
    Shape::run([vec![ColType::I32], vec![ColType::I64; n - 1]].concat(), (0..n as u16).collect(), Some(0))
}

/// A recursive relation's shape (0364): `cols(n)`, then its level, 32 bits, its last column.
pub fn levelled(n: usize) -> Shape {
    let mut s = Shape::run([vec![ColType::I64; n], vec![ColType::I32]].concat(), (0..=n as u16).collect(), None);
    s.levels = true;
    s
}

/// Output `n`'s shape: levelled (`LV`, a program with recursion: every head's) or not.
fn out_shape<const LV: bool>(n: usize) -> Shape {
    if LV { levelled(n) } else { cols(n) }
}

/// The ladder's ports: `INPUTS` in; `OUTPUTS`, then their counts, out (eight: one group of the wave's outputs).
pub struct Schema;

impl PortSet for Schema {
    const INS: usize = INPUTS.len();
    const GLOBALS: usize = 0;
    const OUTS: usize = 2 * OUTPUTS.len();

    fn ports() -> Ports {
        let ins = INPUTS.iter().map(|&(name, n)| Port { name, shape: doc_cols(n) }).collect();
        let mut outs: Vec<Port> = OUTPUTS.iter().map(|&(name, n)| Port { name, shape: cols(n) }).collect();
        const COUNTS: [&str; 4] = ["p#counts", "q#counts", "r#counts", "s#counts"];
        outs.extend(OUTPUTS.iter().zip(COUNTS).map(|(&(_, n), name)| Port { name, shape: cols(n + 1) }));
        Ports { ins, globals: Vec::new(), outs }
    }
}

/// The input shapes, in the schema's order.
pub fn input_shapes() -> Vec<Shape> {
    INPUTS.iter().map(|&(_, n)| doc_cols(n)).collect()
}

/// The ladder's texts (R13): interned in every ladder bench (`bench`) after the language's names, so that text
/// `TEXTS[k]` has the atom id `TEXT_FIRST + k`, and from R13 every drawn value (`draw::Rng::texts`) is one of them. A
/// function reads a value as a text through its atom: the draw's values are numbers to `+` and texts to
/// `@str_concat`. The texts are related so that calls meet one another: concatenations of shorter ones, upper-case
/// forms, shared prefixes and suffixes.
pub const TEXTS: [&str; 40] = [
    "a", "b", "ab", "ba", "AB", "Ab", "aB", "BA", "x", "xb", "bx", "xa", "ax", "aa", "bb", "AA", "BB", "abab", "ABAB", "aab", "abb", "bab", "aba", "c", "ac", "ca", "bc", "cb", "abc", "cab", "ABC",
    "X", "XB", "B", "A", "C", "xx", "XX", "cc", "CC",
];
/// The atom id of `TEXTS[0]` in a ladder bench (`bench`): the language's names, and the vocabulary document's, before it.
pub const TEXT_FIRST: i64 = 240;

/// How far C8's disjoint copy of a state moves each value (`check::doubled`): a number `v` becomes `v + COPY`, and so a
/// text's atom `TEXT_FIRST + k` becomes `TEXT_FIRST + COPY + k`, where every ladder bench holds `copy_text(TEXTS[k])`.
pub const COPY: i64 = 1000;

/// The copy of a ladder text (C8's disjoint copy, `COPY`): its letters a, b, c, x as p, q, r, y, in the same case, so
/// that the copies relate as the texts do (`"ab"` is `"a"` then `"b"`, so `"pq"` is `"p"` then `"q"`; the upper case
/// of `"pq"` is `"PQ"`), and no copy is a text.
pub fn copy_text(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'a' => 'p',
            'b' => 'q',
            'c' => 'r',
            'x' => 'y',
            'A' => 'P',
            'B' => 'Q',
            'C' => 'R',
            'X' => 'Y',
            o => o,
        })
        .collect()
}

/// The atom id of text `t` of `TEXTS`.
pub fn text_id(t: &str) -> i64 {
    TEXT_FIRST + TEXTS.iter().position(|x| *x == t).unwrap_or_else(|| panic!("{t:?}: not one of the ladder's texts")) as i64
}

/// A ladder's bench on the CPU: a runner, its directory, and its atoms (`atoms`).
pub fn bench() -> Result<(Bench, Atoms), String> {
    let mut bench = Bench::new()?;
    let atoms = atoms(&mut bench)?;
    Ok((bench, atoms))
}

/// A new atoms table on `bench` holding `TEXTS` first, and their copies (`copy_text`) `COPY` atoms after them, texts
/// no run reads between (interned from a document of them, as any document's strings are): every ladder run's.
pub fn atoms(bench: &mut Bench) -> Result<Atoms, String> {
    let atoms = Atoms::new(&mut bench.dir);
    let pad = (0..COPY as usize - TEXTS.len()).map(|k| format!("pad{k}"));
    let all = TEXTS.iter().map(|t| t.to_string()).chain(pad).chain(TEXTS.iter().map(|t| copy_text(t)));
    let text: String = all.map(|t| format!("text(\"{t}\").\n")).collect();
    let ids = crate::files::doc_of(&bench.ops, &mut bench.dir, &mut bench.blobs, &text)?;
    let place = |bench: &Bench, id: &crate::files::BlobId| bench.blobs.place_now(&bench.dir, id).and_then(|p| p.ok_or_else(|| "a blob not housed".to_string()));
    let (s, t) = (place(bench, &ids.source)?, place(bench, &ids.tape)?);
    crate::intern::intern(&bench.ops, &mut bench.dir, &mut bench.blobs, atoms, s, t, "ladder0.rerail", "ladder0")?;
    bench.blobs.commit(&bench.ops, &mut bench.dir)?;
    Ok(atoms)
}

/// The texts of the atoms of a bench's table, for the oracle (`spec::Texts`): a value's text, and a text's id (one the
/// table does not hold: `spec::Unheld`'s).
pub struct AtomTexts<'a> {
    dir: &'a crate::dir::Directory,
    atoms: Atoms,
    unheld: spec::Unheld,
}

impl AtomTexts<'_> {
    pub fn of(dir: &crate::dir::Directory, atoms: Atoms) -> AtomTexts<'_> {
        AtomTexts { dir, atoms, unheld: spec::Unheld::default() }
    }
}

impl spec::Texts for AtomTexts<'_> {
    fn text(&self, v: i64) -> Option<String> {
        if v < 0 {
            return self.unheld.text(v);
        }
        (v >= 1 && v <= i64::from(self.atoms.count(self.dir))).then(|| self.atoms.name(self.dir, v))
    }

    fn id(&self, t: &str) -> i64 {
        self.atoms.find(self.dir, t).unwrap_or_else(|| self.unheld.id(t))
    }
}

/// A symbol no rule names: a port the run does not read or write (each its own, below this one).
const UNNAMED: u32 = u32::MAX - 1;

/// The chains of documents `docs` (each one module's rule text and its stratum, `k_order`'s; `None`: none), lowered
/// on `bench` once, as the bootstrap does: L1's K-form of every document, then `chains`. A refused program is an
/// error naming the refusal.
pub fn lower(bench: &mut Bench, atoms: Atoms, docs: &[(String, Option<i64>)]) -> Result<crate::chains::Chains, String> {
    let mut tape = Trace::new(&crate::l1::tape_shape())?.with_roll_up(crate::trace::RollUp::Never);
    let mut rows = Vec::new();
    for (i, (text, _)) in docs.iter().enumerate() {
        let d = i as i64 + 1;
        let ids = crate::files::doc_of(&bench.ops, &mut bench.dir, &mut bench.blobs, text)?;
        let place = |bench: &Bench, id: &crate::files::BlobId| bench.blobs.place_now(&bench.dir, id).and_then(|p| p.ok_or_else(|| "a blob not housed".to_string()));
        let (s, t) = (place(bench, &ids.source)?, place(bench, &ids.tape)?);
        let syms = crate::intern::intern(&bench.ops, &mut bench.dir, &mut bench.blobs, atoms, s, t, &format!("ladder{d}.rerail"), &format!("ladder{d}"))?;
        bench.blobs.commit(&bench.ops, &mut bench.dir)?;
        rows.push(crate::l1::tape_row(d, d, 0, &ids, &syms));
    }
    let pairs: Vec<(&[i64], i32)> = rows.iter().map(|r| (&r[..], 1)).collect();
    let ht = crate::contract::push_layer(&bench.ops, &mut bench.dir, &mut tape, &pairs)?;
    let g = crate::contract::Global { block: atoms.0, count: u64::from(atoms.count(&bench.dir)) };
    let mut kform = crate::contract::apply(&crate::l1::L1, &mut bench.cx(), &[(&tape, Some(ht))], &[g])?;
    // Each document's stratum, as the bootstrap's `k_order(d, k)` gives it.
    let order = crate::kform::RELATIONS.iter().position(|r| r.0 == "k_order").expect("k_order");
    kform[order] = docs.iter().enumerate().filter_map(|(i, (_, k))| k.map(|k| vec![i as i64 + 1, k])).collect();
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in kform.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut tr = Trace::new(&crate::kform::shape(k))?;
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(crate::contract::push_layer(&bench.ops, &mut bench.dir, &mut tr, &pairs)?);
    }
    crate::chains::chains(&bench.ops, &mut bench.dir, &heads, atoms.0)
}

/// `prog` lowered on `bench` as one module, as the cross-file wave's operator over the schema: every rule's body
/// reads inputs alone (one stratum; `staged` for more).
pub fn op(bench: &mut Bench, atoms: Atoms, prog: &spec::Program) -> Result<Cross<Schema>, String> {
    let chains = lower(bench, atoms, &[(prog.to_string(), None)])?;
    let sym = |name: &str, k: usize| atoms.find(&bench.dir, name).map_or(UNNAMED - 1 - k as u32, |s| s as u32);
    let ins = INPUTS.iter().enumerate().map(|(k, &(name, _))| sym(name, k)).collect();
    let mut outs: Vec<u32> = OUTPUTS.iter().enumerate().map(|(k, &(name, _))| sym(name, INPUTS.len() + k)).collect();
    outs.extend([UNNAMED; 4]);
    let counts = OUTPUTS.iter().enumerate().map(|(k, &(name, _))| prog.counted(name).then_some(OUTPUTS.len() + k)).collect();
    Ok(Cross { chains, ins, outs, docs: None, counts, select: crate::wave::Select::ALL, ports: core::marker::PhantomData })
}

/// A stratum's ports: `INPUTS`, then `OUTPUTS` (the lower strata's heads), in; `Schema`'s outputs out. With `LV` (a
/// program with recursion), every head is levelled (0364): a recursive one's level is its rows' own, any other's 1.
pub struct Layered<const LV: bool = false>;

impl<const LV: bool> PortSet for Layered<LV> {
    const INS: usize = INPUTS.len() + OUTPUTS.len();
    const GLOBALS: usize = 0;
    const OUTS: usize = Schema::OUTS;

    fn ports() -> Ports {
        let mut ins: Vec<Port> = INPUTS.iter().map(|&(name, n)| Port { name, shape: doc_cols(n) }).collect();
        ins.extend(OUTPUTS.iter().map(|&(name, n)| Port { name, shape: out_shape::<LV>(n) }));
        let mut outs = Schema::ports().outs;
        for (o, &(_, n)) in outs.iter_mut().zip(&OUTPUTS) {
            o.shape = out_shape::<LV>(n);
        }
        Ports { ins, globals: Vec::new(), outs }
    }
}

/// A program staged by strata (Δphase): each stratum's wave over the one lowering, in `k_order`, its ports wired to
/// the pipeline's inputs and the lower strata's outputs.
pub struct Strata<const LV: bool = false> {
    pub waves: Vec<Cross<Layered<LV>>>,
    /// Each stage's wires (`contract::Wire`): the pipeline's inputs are `INPUTS`, then an empty trace of each port's
    /// shape (`Layered`'s inputs, in order), read for a port the stage does not read.
    pub wires: Vec<Vec<crate::contract::Wire>>,
    /// Each output's stage (`None`: no rule derives it).
    pub producer: [Option<usize>; OUTPUTS.len()],
    /// The pipeline's input shapes (`staged_shapes`).
    pub shapes: Vec<Shape>,
    /// Each pipeline input's patterns (`contract::in_patterns`): the chain block's table and the relation's symbol,
    /// for each input the program names; its folds build the orders its lines probe it by.
    pub patterns: Vec<Option<(BlockId, u32)>>,
}

/// The pipeline's input shapes: `INPUTS`, then an empty input of each of `Layered`'s input shapes.
pub fn staged_shapes<const LV: bool>() -> Vec<Shape> {
    input_shapes().into_iter().chain(Layered::<LV>::ports().ins.into_iter().map(|p| p.shape)).collect()
}

/// `prog` staged by strata on `bench`: a head's stratum one past the highest of the heads its rules read outside its
/// own recursive part (0: inputs alone), a part's heads one stratum (Δfix's rounds run it), each stratum a document of
/// its rules with that stratum in `k_order`, lowered once, a wave each. A part that negates itself is refused by the
/// lowering, by name (not stratified: `WHY_NEG_RECURSIVE`).
pub fn staged<const LV: bool>(bench: &mut Bench, atoms: Atoms, prog: &spec::Program) -> Result<Strata<LV>, String> {
    let heads: Vec<&str> = OUTPUTS.iter().map(|o| o.0).collect();
    let mut level: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for part in prog.strata() {
        let rules = || prog.rules.iter().filter(|r| part.contains(&r.head));
        let reads = rules().flat_map(|r| &r.body).filter_map(|l| if let spec::Lit::Atom { rel, .. } = l { level.get(rel).map(|l| l + 1) } else { None }).max().unwrap_or(0);
        for h in part.iter() {
            level.insert(h.clone(), reads);
        }
    }
    let n = level.values().max().map_or(0, |m| m + 1);
    let docs: Vec<(String, Option<i64>)> = (0..n)
        .map(|k| (spec::Program { rules: prog.rules.iter().filter(|r| level[&r.head] == k).cloned().collect() }.to_string(), Some(k as i64)))
        .collect();
    let chains = lower(bench, atoms, &docs)?;
    let mut producer = [None; OUTPUTS.len()];
    for (j, h) in heads.iter().enumerate() {
        producer[j] = level.get(*h).copied();
    }
    let reads = |k: usize, rel: &str| prog.rules.iter().filter(|r| level[&r.head] == k).flat_map(|r| &r.body).any(|l| matches!(l, spec::Lit::Atom { rel: x, .. } if x == rel));
    let sym = |name: &str| atoms.find(&bench.dir, name).map(|s| s as u32);
    let (mut waves, mut wires) = (Vec::new(), Vec::new());
    for k in 0..n {
        use crate::contract::Wire;
        let unnamed = |p: usize| UNNAMED - 1 - p as u32;
        let mut ins = Vec::new();
        let mut w = Vec::new();
        for (i, &(name, _)) in INPUTS.iter().enumerate() {
            let read = reads(k, name);
            ins.push(if read { sym(name).ok_or(format!("{name} not interned"))? } else { unnamed(i) });
            w.push(if read { Wire::Input(i) } else { Wire::Input(INPUTS.len() + i) });
        }
        for (j, &(name, _)) in OUTPUTS.iter().enumerate() {
            let p = INPUTS.len() + j;
            let from = producer[j].filter(|&t| t < k && reads(k, name));
            ins.push(if from.is_some() { sym(name).ok_or(format!("{name} not interned"))? } else { unnamed(p) });
            w.push(from.map_or(Wire::Input(INPUTS.len() + p), |t| Wire::Stage(t, j)));
        }
        let mine = |j: usize| producer[j] == Some(k);
        let mut outs: Vec<u32> = OUTPUTS.iter().enumerate().map(|(j, &(name, _))| if mine(j) { sym(name).unwrap_or(UNNAMED) } else { unnamed(Layered::<LV>::INS + j) }).collect();
        outs.extend([UNNAMED; 4]);
        let counts = OUTPUTS.iter().enumerate().map(|(j, &(name, _))| (mine(j) && prog.counted(name)).then_some(OUTPUTS.len() + j)).collect();
        waves.push(Cross { chains: crate::chains::Chains { block: chains.block, answer: chains.answer, patterns: chains.patterns.clone(), kform: chains.kform, atoms: chains.atoms, memo: chains.memo }, ins, outs, docs: None, counts, select: crate::wave::Select::stratum(k as u32), ports: core::marker::PhantomData });
        wires.push(w);
    }
    let shapes = staged_shapes::<LV>();
    let patterns = (0..shapes.len()).map(|i| INPUTS.get(i).and_then(|&(name, _)| sym(name)).map(|s| (chains.block, s))).collect();
    Ok(Strata { waves, wires, producer, shapes, patterns })
}
