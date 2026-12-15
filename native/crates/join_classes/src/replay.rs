//! A captured class run again on the CPU (`capture::Capture`, the class lab's): its records (`ClassPart`) set up as
//! the CPU's parts over the blocks where they lie (`join_site`'s data: a scan's rows `OneRun`, a key's bucket of its
//! hashed index `Group`, dead rows by its kills' bits), its rows collected (`Collect`), the generated class of
//! its chain run (`classes::run`).

use crate::capture::{Capture, HeadCol};

use crate::class::{Part, SLOTS};
use crate::device::{ARITH, CONST, CPO_CAT, CPO_DOT, CPO_MADE, CPO_NONE, CPO_SYM, CPT_BETWEEN, CPT_CAT, CPT_COPY, CPT_DIGITS, CPT_DOT, CPT_FOUND_OR_NONE, CPT_LASTDOT_AFTER, CPT_LASTDOT_BEFORE, CPT_REPLACE, ClassPart, DOC, NONE, SLOT};
use crate::parts::{AggSetup, Collect, Collecting, Dead, EmitSetup, FilterSetup, Group, GroupRead, MapSetup, OneRun, OneRunRows, ProbeSetup, STEPS_MOST, ScanSetup, Segs, Val};
use rerail_jp_part::{AggKeyed, Keyed};
use crate::rowprog::{Bind, Read, RowProg, Src};
use crate::text::{Book, Make, MadeTextSetup, Opnd, TextIsSetup, TextOpSetup, Texts};
use rerail_blocks::block::Block;
use rerail_blocks::relation::Relation;

/// The relation at offset `at` of `block`.
fn rel_at(block: &Block, at: u64) -> &Relation {
    // SAFETY: `at` is a relation's offset in `block` (a record's, made from one), which outlives the borrow.
    unsafe { &*block.ptr::<Relation>(at as usize) }
}

fn val(p: &ClassPart, w: u32) -> Val {
    match w >> 30 {
        SLOT => Val::Slot((w & 0x3fff_ffff) as usize),
        _ => Val::Const(p.consts[(w & 0x3fff_ffff) as usize]),
    }
}

fn read(p: &ClassPart, w: u32) -> Read {
    let i = (w & (DOC - 1)) as usize;
    let src = match w >> 30 {
        SLOT => Src::Slot(i),
        CONST => Src::Const(p.consts[i]),
        _ => Src::Col(i),
    };
    Read { src, doc: w & DOC != 0 }
}

/// A record's row program (`ClassPart::prog`'s inverse). Its columns and parameters are as many as its operations
/// and arithmetic name (the record holds no count of them).
fn prog(p: &ClassPart) -> RowProg {
    let (mut nc, mut np) = (0usize, 0usize);
    for o in &p.ops[..p.nops as usize] {
        if o[0] == 0 {
            nc = nc.max(o[1] as usize + 1);
            if o[2] & 0x8000_0000 != 0 {
                np = np.max((o[2] & 0xffff) as usize + 1);
            } else {
                nc = nc.max(o[2] as usize + 1);
            }
        }
    }
    for a in &p.arith[..p.narith as usize] {
        for (k, &x) in [a[1], a[2]].iter().enumerate() {
            if a[3] >> k & 1 != 0 { np = np.max(x as usize + 1) } else { nc = nc.max(x as usize + 1) }
        }
    }
    RowProg {
        tests: p.tests[..p.ntests as usize].iter().map(|t| (t[0] as usize, t[1] as usize)).collect(),
        // The device's record holds no range: none.
        range: None,
        cols: p.rcols[..nc].iter().map(|&w| read(p, w)).collect(),
        pars: p.rpars[..np].iter().map(|&w| read(p, w)).collect(),
        ops: p.ops[..p.nops as usize].to_vec(),
        arith: p.arith[..p.narith as usize].to_vec(),
        last: (p.last != NONE).then_some(p.last),
        passed: p.passed[..p.npassed as usize].iter().map(|&b| (b != NONE).then_some(b)).collect(),
        // The device's record reads a node's document as its top half (`device_class` refuses a chunk's cells).
        binds: (0..p.nbinds as usize)
            .map(|i| {
                let w = p.bind_src[i];
                let b = if w >> 30 == ARITH { Bind::Arith((w & 0x3fff_ffff) as usize) } else { Bind::Read(read(p, w)) };
                (b, p.bind_slot[i] as usize)
            })
            .collect(),
    }
}

fn opnd(p: &ClassPart, o: usize) -> Option<Opnd> {
    let [k, a, b, _] = p.topnd[o];
    match k {
        CPO_SYM => Some(Opnd::Sym(val(p, a))),
        CPO_CAT | CPO_DOT => Some(Opnd::Cat(val(p, a), val(p, b), k == CPO_DOT)),
        CPO_MADE => Some(Opnd::Made(val(p, a))),
        CPO_NONE => None,
        _ => None,
    }
}

fn slot_of(v: Option<Opnd>) -> Result<usize, String> {
    match v {
        Some(Opnd::Made(Val::Slot(s))) => Ok(s),
        _ => Err("a text comparison of a made text not in a slot".into()),
    }
}


/// The dead rows of `p`'s relation `rel` in `b`: its kills' bits where it has kills, else its own.
fn dead_of<'b>(b: &'b Block, p: &ClassPart, rel: &'b Relation) -> &'b [u64] {
    if p.kills != 0 { rel_at(b, p.kills).own_dead() } else { rel.own_dead() }
}

/// A probe's part of record `p` over its relation in `b` (`ClassPart::probe`'s inverse).
fn probe<'b>(b: &'b Block, p: &ClassPart, seen: &'b core::cell::Cell<[u64; 2]>) -> ProbeSetup<'b, SLOTS, Group> {
    let rel = rel_at(b, p.rel);
    let nk = p.nkeys as usize;
    let all = &p.cols[..p.ncols as usize];
    let keys = (0..nk).map(|i| (val(p, p.key[i]), all[i] as usize)).collect();
    let index = (nk > 0).then_some(p.index as usize);
    let cols: Vec<usize> = all.iter().map(|&c| c as usize).collect();
    let probed = GroupRead::new(rel, index, &cols, dead_of(b, p, rel), seen);
    // A device record's slots alone: its matches carry no more (`DEVICE_SLOTS`).
    ProbeSetup::over(probed, keys, prog(p)).carrying((0..crate::class::DEVICE_SLOTS).collect())
}

pub type ProbeCols = Vec<(usize, u64, Vec<(u32, [u32; 7])>)>;

/// Each probing part's relation as it lies (the lab's `--cols`): part `k`, its rows, and each column it reads (its
/// keys' first): the column, then its chunks' count by encoding (`col::CONST..=DICT`, then plain, unsealed).
pub fn probe_cols(c: &Capture) -> ProbeCols {
    let mut out = Vec::new();
    for (k, p) in c.parts.iter().enumerate() {
        let (Some(b), true) = (c.part_block[k].map(|b| &c.blocks[b]), p.ncols > 0 && p.rel != 0) else { continue };
        let rel = rel_at(b, p.rel);
        let rows = &rel.rows;
        let n = rows.nchunks.load(core::sync::atomic::Ordering::Acquire) as usize;
        let cols = p.cols[..p.ncols as usize]
            .iter()
            .map(|&col| {
                let d = rows.col(col as usize);
                let mut tags = [0u32; 7];
                for ch in 0..n {
                    tags[d.sealed(ch).map_or(6, |s| (s.tag as usize).min(5))] += 1;
                }
                (col, tags)
            })
            .collect();
        out.push((k, rel.rows.len.load(core::sync::atomic::Ordering::Acquire) as u64, cols));
    }
    out
}

/// What a replay of a capture gives: its rows (the head's slots' values, `emit` wide) and the book its made texts are
/// places in.
pub struct Ran {
    pub rows: Vec<i64>,
    pub emit: Vec<usize>,
    pub book: Texts,
    /// Each step's rows in (the class's counts), and each part's candidates and keys looked up.
    pub counts: Vec<u64>,
    pub cands: Vec<[u64; 2]>,
    /// Each part's distinct keys looked up, where the run counted them (`run_counting`).
    pub distinct: Vec<Option<usize>>,
}

/// A class run over the blocks: its parts (each keyed part in `Group`, the device's hashed index; each scan
/// `OneRun`), each step's rows in, its emit; false where none of its chain is built. The caller's (the lab passes
/// `class::run_site`).
pub type Runner<'r> = &'r dyn Fn(&[Part<'_>], &[core::cell::Cell<u64>; STEPS_MOST], &EmitSetup<'_, Collecting>) -> bool;

/// `c` run once by its class (`class`, the caller's) over its blocks, `atoms` its atoms' directory
/// (`AtomsDir::root`). Why not: a part the replay has no form of, or no class built of its chain.
pub fn run(c: &Capture, atoms: *const u8, class: Runner<'_>) -> Result<Ran, String> {
    run_counting(c, atoms, class, false)
}

/// `run`, each probing part's distinct keys counted where `counting` (`Ran::distinct`; a counted run is not timed).
pub fn run_counting(c: &Capture, atoms: *const u8, class: Runner<'_>, counting: bool) -> Result<Ran, String> {
    let book = Book::of_ids();
    let block = |k: usize| -> Result<&Block, String> { c.part_block[k].map(|b| &c.blocks[b]).ok_or_else(|| format!("part {k} ({}) reads no block", c.chain[k])) };
    let n = c.parts.len().checked_sub(1).ok_or("no parts")?;
    let seen: Vec<core::cell::Cell<[u64; 2]>> = (0..n).map(|_| Default::default()).collect();
    let mut parts: Vec<Part<'_>> = Vec::with_capacity(n);
    for (k, p) in c.parts[..n].iter().enumerate() {
        let name = c.chain[k].as_str();
        if p.hof != NONE {
            return Err(format!("{name}: a part over a recursive head's rows"));
        }
        parts.push(match name {
            "Scan" if p.nkeys > 0 => return Err("Scan: a first atom keyed by constants (a bucket's scan)".into()),
            "Scan" => {
                let b = block(k)?;
                let rel = rel_at(b, p.rel);
                let to = if p.to != 0 { p.to } else { rel.rows.len() };
                let rows: OneRunRows<'_> = OneRunRows::new(Segs::new().part(0, 0, rel, p.cols[..p.ncols as usize].iter().map(|&c| c as usize + 1).max().unwrap_or(0)), p.from, to, Dead::bits(dead_of(b, p, rel)));
                Part::Scan(crate::parts::Scans::OneRun(ScanSetup::<OneRun>::over(rows, p.cols[..p.ncols as usize].iter().map(|&c| c as usize).collect(), prog(p))))
            }
            "Probe" => Part::Probe(Keyed::Group(probe(block(k)?, p, &seen[k]))),
            "Semi" => Part::Semi(Keyed::Group(probe(block(k)?, p, &seen[k]))),
            "Anti" => Part::Anti(Keyed::Group(probe(block(k)?, p, &seen[k]))),
            "Agg" => {
                let col = (p.agg_kind != 0).then_some(p.agg_col as usize);
                Part::Agg(AggKeyed::Group(AggSetup { probe: probe(block(k)?, p, &seen[k]), kind: p.agg_kind, col, bind: p.agg_bind != 0, slot: p.agg_slot as usize, over: Default::default(), bound: None, folds: Default::default() }))
            }
            "Filter" => Part::Filter(FilterSetup::new(prog(p))),
            "Map" => Part::Map(MapSetup { binds: (0..p.nbinds as usize).map(|i| (read(p, p.bind_src[i]), p.bind_slot[i] as usize)).collect() }),
            "Pass" => Part::Pass,
            "MadeText" => {
                let x = opnd(p, 0);
                let make = match p.tmake {
                    CPT_COPY => Make::Copy,
                    CPT_CAT | CPT_DOT => Make::Cat { dot: p.tmake == CPT_DOT, y: opnd(p, 1).ok_or("a cat of no Y")? },
                    CPT_BETWEEN => Make::Between { y: opnd(p, 1).ok_or("between of no Y")?, z: opnd(p, 2).ok_or("between of no Z")? },
                    CPT_LASTDOT_BEFORE | CPT_LASTDOT_AFTER => Make::LastDot { after: p.tmake == CPT_LASTDOT_AFTER },
                    CPT_REPLACE => Make::LitReplace { y: opnd(p, 1).ok_or("a replace of no Y")?, z: opnd(p, 2).ok_or("a replace of no Z")? },
                    CPT_DIGITS => {
                        let [_, num, w, _] = p.topnd[1];
                        Make::Digits { n: val(p, num), width: (w != NONE).then(|| val(p, w)) }
                    }
                    m => return Err(format!("MadeText: a making {m} the replay has no form of")),
                };
                let x = x.unwrap_or(Opnd::Sym(Val::Const(0)));
                let m = MadeTextSetup::new(atoms, book.clone(), x, make, p.tto as usize);
                Part::MadeText(match p.tfound {
                    0 => m,
                    CPT_FOUND_OR_NONE => m.found().or_none(),
                    _ => m.found(),
                })
            }
            "TextIs" => {
                let range = slot_of(opnd(p, 0))?;
                let Some(Opnd::Sym(y)) = opnd(p, 1) else { return Err("TextIs of a Y not a symbol".into()) };
                Part::TextIs(TextIsSetup::new(atoms, range, range, y, 0, p.tkeep != 0).of_book(book.clone()))
            }
            "TextOp" => Part::TextOp(TextOpSetup {
                atoms,
                book: book.clone(),
                x: opnd(p, 0).ok_or("TextOp of no X")?,
                y: opnd(p, 1).ok_or("TextOp of no Y")?,
                op: p.top,
                keep: p.tkeep != 0,
                split: p.tsplit != 0,
                host: false,
                unheld: Default::default(),
            }),
            other => return Err(format!("{other}: a part the replay has no form of")),
        });
    }
    if counting {
        for p in &parts {
            if let Part::Probe(k) | Part::Semi(k) | Part::Anti(k) = p {
                k.lookups().counting();
            }
        }
    }
    let e = &c.parts[n];
    let emit: Vec<usize> = (0..e.nslots as usize)
        .map(|i| match val(e, e.slots[i]) {
            Val::Slot(s) => Ok(s),
            Val::Const(_) => Err("an emit of a constant".to_string()),
        })
        .collect::<Result<_, _>>()?;
    let sink = Collect::default();
    let setup = EmitSetup { slots: emit.clone(), out: &sink };
    let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
    if !class(&parts, &counts, &setup) {
        return Err(format!("no class built of {}", parts.iter().map(Part::name).collect::<Vec<_>>().join(",")));
    }
    let distinct = parts
        .iter()
        .map(|p| match p {
            Part::Probe(k) | Part::Semi(k) | Part::Anti(k) => k.lookups().keys.borrow().as_ref().map(std::collections::HashSet::len),
            _ => None,
        })
        .collect();
    drop(parts);
    Ok(Ran { rows: sink.rows.into_inner(), emit, book, counts: counts.iter().map(core::cell::Cell::get).collect(), cands: seen.iter().map(core::cell::Cell::get).collect(), distinct })
}

/// A head's row as compared: each column a number, or a made text's bytes.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Cell {
    Num(i64),
    Text(Vec<u8>),
}

/// Rows as compared, each the head's columns.
pub type Rows = Vec<Vec<Cell>>;

/// The walk's rows and the replay's, each as the head's columns, sorted: equal where the class made the walk's rows.
/// A made text is compared by its bytes: the walk's an atom (`atoms`' text of it), the replay's a place in its book.
///
/// # Safety
///
/// `atoms` is the root of the capture's atoms' directory (`AtomsDir::root`), its blocks mapped for the call.
pub unsafe fn rows_of(c: &Capture, r: &Ran, atoms: *const u8) -> Result<(Rows, Rows), String> {
    let w = c.head.len().max(1);
    let atom = |v: i64| -> Cell {
        // SAFETY: `atoms` is the capture's atoms' directory, its blocks mapped (the caller's contract).
        Cell::Text(unsafe { rerail_blocks::atoms::str_in(atoms, v as u32) }.map(<[u8]>::to_vec).unwrap_or_default())
    };
    let walked: Vec<Vec<Cell>> = c.walked.chunks(w).map(|row| row.iter().zip(&c.head).map(|(&v, h)| match h {
        HeadCol::Slot(s) if c.made.contains(s) => atom(v),
        _ => Cell::Num(v),
    }).collect()).collect();
    let ew = r.emit.len().max(1);
    let book = r.book.borrow();
    let mut ran: Vec<Vec<Cell>> = Vec::with_capacity(r.rows.len() / ew);
    for row in r.rows.chunks(ew) {
        let mut out = Vec::with_capacity(w);
        for h in &c.head {
            out.push(match *h {
                HeadCol::Const(v) => Cell::Num(v),
                HeadCol::Slot(s) => {
                    let v = row[r.emit.iter().position(|&x| x == s).ok_or_else(|| format!("head slot {s} not emitted"))?];
                    if c.made.contains(&s) {
                        // SAFETY: the book's texts lie in the capture's blocks or are its own.
                        Cell::Text(unsafe { book.get(v) }.map(<[u8]>::to_vec).unwrap_or_default())
                    } else {
                        Cell::Num(v)
                    }
                }
            });
        }
        ran.push(out);
    }
    let (mut a, mut b) = (walked, ran);
    a.sort_unstable();
    b.sort_unstable();
    Ok((a, b))
}
