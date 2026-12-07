//! A memo entry as stored (decision 0240 §4): one output image (decision 0239), compressed, its symbols by content.
//!
//! The entry's relations are the image's, each as made (`Builder::rows_as_is`: in its order, every row): a relation
//! `r:<key>` of the rows under `key` (`Entry::rows`), its symbol columns (the plan's, `Syms`) text, the others
//! integers; for each output, `c:<name>` its node columns, `o:<name>` its rows typed as the run handed them (decision
//! 0239: a text column's value one of the image's strings), and `n:<name>` their number where they have no columns;
//! `#nodes` the document's nodes. A symbol is held as its string, so an entry reads the same in every process: a process that
//! numbered the store's atoms otherwise (a fork, decision 0170) reads it as any other. Before, the entry held the
//! store's ids, and each read and write mapped them (`numbering`: `to_store`, `to_process`, and every entry's ids
//! held before the waves). The image is stored as made, not compressed (decision 0295 §2), and read where it is in
//! its segment (`SegmentBytes`).

use rerail_blocks::vector::Vector;
use super::{Entry, Syms};
use crate::code_rule_dsl::logic::plan::output::{Builder, Finished, Image, Rows, col};
use crate::content_store::atoms::{Atoms, Sym};
use crate::content_store::{SegmentBytes, StoreError, StoreResult};
use std::collections::HashMap;

const NODES: &str = "#nodes";
/// How many of the image's first strings are its symbols' (`encode_parts` writes them first); then one past the
/// largest atom id they had where the entry was made (the store's atoms handle), where it names any: a process holding
/// every stored atom below it, and not forked from the store's (decision 0170), holds the entry's symbols already, so
/// `hold` reads nothing of the entry. Only a hint for that: the entry reads by its strings, in every process. An entry
/// written before it has one row.
const SYMS: &str = "#syms";
/// The atom id each of the image's symbol strings (`0..SYMS`) had where the entry was made, in their order. A reader
/// checks each id it needs against its own table's string (`Atoms::same_strs`), a compare of bytes and no hash
/// lookup; where any differs (another numbering, a fork, an id not held here) it reads the entry by its strings
/// (`intern_all`), as before. On callreal's one-file edits interning the outputs' strings was about half of the
/// unchanged files' decode. An entry written before it has none, and reads by its strings.
const IDS: &str = "#ids";

fn bad(what: impl std::fmt::Display) -> StoreError {
    StoreError::Invalid(format!("a corpus memo entry {what}"))
}

/// The entry's image (`encode_parts`), written where it is read: an entry of its own, not stored (a test's).
#[cfg(any(test, feature = "test-hooks"))]
pub fn encode(entry: &Entry, syms: &Syms, atoms: &Atoms) -> StoreResult<SegmentBytes> {
    let made = encode_parts(entry, syms, atoms)?;
    Ok(SegmentBytes::made(made.len(), |out| made.write(out)))
}

/// The entry's image, made and not yet written (`Finished::write`: into its segment): its symbols' strings read from
/// `atoms`, the table its rows were made under.
///
/// One operation (decision 0687): each relation's rows are made in its frame, and the builder keeps them as columns.
pub(super) fn encode_parts(entry: &Entry, syms: &Syms, atoms: &Atoms) -> StoreResult<Finished> {
    rerail_blocks::frame::op(|fr| encode_in(fr, entry, syms, atoms))
}

fn encode_in(fr: &rerail_blocks::frame::Frame, entry: &Entry, syms: &Syms, atoms: &Atoms) -> StoreResult<Finished> {
    let mut b = Builder::new(0, false);
    // The symbols' strings first, so they are the image's strings `0..SYMS`: holding the entry's atoms reads them
    // there, not every row (`hold`).
    let mut shown: HashMap<i64, i64> = HashMap::new();
    // Each symbol's id, in its string's order (`IDS`).
    let mut ids: Vector<i64> = Vector::new();
    for (key, (w, values)) in &entry.rows {
        let w = *w;
        if w == 0 {
            continue;
        }
        let Some(cols) = syms.columns(key, w).filter(|c| c.len() == w) else { continue };
        let paths = syms.paths(key, w).filter(|c| c.len() == w).unwrap_or_else(|| vec![false; w]);
        for row in values.chunks_exact(w) {
            for (c, &v) in row.iter().enumerate() {
                // A node path's atom: its high 32 bits (decision 0722).
                let v = if paths[c] { i64::from(rerail_blocks::located::path_atom(v)) } else { v };
                if (cols[c] || paths[c]) && !shown.contains_key(&v) {
                    let atom = Sym::try_from(v).map_err(|_| bad(format!("of {key}: symbol {v} is no atom")))?;
                    let at = atoms.with_str(atom, |s| i64::from(b.text(s))).ok_or_else(|| bad(format!("of {key}: symbol {v} is no atom of this process's")))?;
                    assert_eq!(at, ids.len() as i64, "symbol {v}'s string is not the image's next: the symbols are its first strings, one each");
                    ids.push(v);
                    shown.insert(v, at);
                }
            }
        }
    }
    let end = shown.keys().copied().max().map_or(0, |m| m + 1);
    b.rows_as_is(SYMS, &[col::INT], &[shown.len() as i64, end]);
    b.rows_as_is(IDS, &[col::INT], &ids);
    b.rows_as_is(NODES, &[col::INT], &[entry.nodes as i64]);
    for (key, (w, values)) in &entry.rows {
        let w = *w;
        let name = format!("r:{key}");
        if w == 0 {
            b.rows_as_is(&name, &[], &[]);
            continue;
        }
        let cols = syms.columns(key, w).filter(|c| c.len() == w).unwrap_or_else(|| vec![false; w]);
        let paths = syms.paths(key, w).filter(|c| c.len() == w).unwrap_or_else(|| vec![false; w]);
        let types: rerail_blocks::frame::InlineVec<u8, 16> = cols.iter().zip(&paths).map(|(&s, &p)| if s { col::TEXT } else if p { col::PATH } else { col::INT }).collect();
        let mut rows = fr.vec_with::<i64>(values.len());
        for row in values.chunks_exact(w) {
            for (c, &v) in row.iter().enumerate() {
                if paths[c] {
                    let at = *shown.get(&i64::from(rerail_blocks::located::path_atom(v))).ok_or_else(|| bad(format!("of {key}: node path {v}'s atom is not shown")))?;
                    rows.push(rerail_blocks::located::path(at, rerail_blocks::located::path_steps(v)));
                    continue;
                }
                if !cols[c] {
                    rows.push(v);
                    continue;
                }
                let at = match shown.get(&v) {
                    Some(&at) => at,
                    None => {
                        let atom = Sym::try_from(v).map_err(|_| bad(format!("of {key}: symbol {v} is no atom")))?;
                        let at = atoms.with_str(atom, |s| i64::from(b.text(s))).ok_or_else(|| bad(format!("of {key}: symbol {v} is no atom of this process's")))?;
                        shown.insert(v, at);
                        at
                    }
                };
                rows.push(at);
            }
        }
        b.rows_as_is(&name, &types, &rows);
    }
    for (name, (nodes, rows)) in &entry.outputs {
        b.rows_as_is(&format!("c:{name}"), &[col::INT], &fr.collect(nodes.iter().map(|&c| c as i64)));
        if rows.width() == 0 {
            b.rows_as_is(&format!("n:{name}"), &[col::INT], &[rows.len() as i64]);
        }
        let types = rows.types();
        let mut values = fr.vec_with::<i64>(rows.len() * types.len());
        for i in 0..rows.len() {
            for (c, &v) in rows.row(i).iter().enumerate() {
                values.push(if types[c] == col::TEXT { i64::from(b.text(rows.text(v))) } else { v });
            }
        }
        b.rows_as_is(&format!("o:{name}"), types, &values);
    }
    Ok(b.finish_parts())
}

/// The image of `bytes` (`encode`'s), checked, read where it is.
fn image(bytes: &SegmentBytes) -> StoreResult<Image> {
    let (block, at) = bytes.block();
    Image::in_block(block, at, bytes.len()).map_err(bad)
}

/// The image of `bytes`, checking only the header, metadata, and relations `keep_r` / `keep_o` / `keep_meta_o` demand.
pub(super) fn image_for_check(
    bytes: &SegmentBytes,
    keep_r: &dyn Fn(&str) -> bool,
    keep_o: &dyn Fn(&str) -> bool,
    keep_meta_o: &dyn Fn(&str) -> bool,
) -> StoreResult<Image> {
    let (block, at) = bytes.block();
    Image::in_block_projected(block, at, bytes.len(), &|name| {
        name == NODES
            || name == SYMS
            || name == IDS
            || name.strip_prefix("c:").is_some_and(keep_meta_o)
            || name.strip_prefix("n:").is_some_and(keep_meta_o)
            || name.strip_prefix("o:").is_some_and(keep_o)
            || name.strip_prefix("r:").is_some_and(keep_r)
    })
    .map_err(bad)
}

/// The image of `bytes`, checking only `r:own:covered` (for `MemoBlob::over`).
pub(super) fn covered_in(bytes: &SegmentBytes) -> StoreResult<Image> {
    let (block, at) = bytes.block();
    Image::in_block_projected(block, at, bytes.len(), &|name| name == "r:own:covered").map_err(bad)
}

/// The image of `bytes`, checking only the header, metadata, and relations `keep` demands (plus outputs).
fn image_projected(bytes: &SegmentBytes, keep: &dyn Fn(&str) -> bool) -> StoreResult<Image> {
    image_for_check(bytes, keep, &|_| true, &|_| true)
}

/// This process's atoms of the image's symbol strings: none needed, the ids it was made with (`IDS`), or each found.
pub(super) enum Ids<'i> {
    /// No kept `r:` relation holds any symbol or path column.
    Empty,
    /// Each of the image's symbols' ids (`0..SYMS`), every one this table's atom of its string.
    Made(&'i [i64]),
    /// The strings the kept relations name, each found by its string.
    Found(HashMap<u32, i64>),
}

impl Ids<'_> {
    pub(super) fn of(&self, v: i64) -> StoreResult<i64> {
        match self {
            Ids::Empty => None,
            Ids::Made(made) => usize::try_from(v).ok().and_then(|v| made.get(v)).copied(),
            Ids::Found(found) => found.get(&(v as u32)).copied(),
        }
        .ok_or_else(|| bad("names a string not interned"))
    }
}

/// Each string the symbol columns of the relations `keep` takes hold (by the image's index), as this process's atom.
/// Skips `IDS` scanning completely when no kept `r:` relation has symbol or path rows, and validates only the wanted
/// indices against `IDS` when fewer than half of the image's symbols are needed.
pub(super) fn atoms_of<'i>(image: &'i Image, keep: &dyn Fn(&str) -> bool, atoms: &Atoms) -> StoreResult<Ids<'i>> {
    let mut wanted: Vector<u32> = rerail_blocks::vector::Vector::new();
    for (name, rel) in image.relations() {
        let Some(key) = name.strip_prefix("r:") else { continue };
        if !keep(key) || rel.rows == 0 {
            continue;
        }
        for (c, &t) in rel.types().iter().enumerate() {
            if t == col::TEXT {
                wanted.extend(rel.col(c).iter().map(|&v| v as u32));
            } else if t == col::PATH {
                wanted.extend(rel.col(c).iter().map(|&v| rerail_blocks::located::path_atom(v)));
            }
        }
    }
    if wanted.is_empty() {
        return Ok(Ids::Empty);
    }
    wanted.sort_unstable();
    wanted.dedup();
    let strings: Vec<&str> = wanted.iter().map(|&i| image.checked_string(i).map_err(bad)).collect::<StoreResult<_>>()?;
    if let Some(made) = image.rel(IDS).map(|r| r.col(0)) {
        if let Some(w_syms) = wanted.iter().map(|&i| made.get(i as usize).and_then(|&v| Sym::try_from(v).ok())).collect::<Option<Vec<Sym>>>()
            && atoms.same_strs(&w_syms, &strings)
        {
            return Ok(Ids::Made(made));
        }
    }
    let got = atoms.intern_all(&strings)?;
    Ok(Ids::Found(wanted.into_iter().zip(got).map(|(i, a)| (i, i64::from(a))).collect()))
}

/// Holds the atoms of the entry's symbols in this process (interned, or found where the store holds them), before a
/// run's waves: so a wave decoding the entry finds each in memory.
/// All of `entries` at once: one lookup of what this process lacks, not one per entry.
/// An entry whose symbols this process holds already (`SYMS`'s end at or below `atoms.held_below()`) reads nothing.
/// Returns how many entries it read.
pub fn hold(entries: &[&SegmentBytes], atoms: &Atoms) -> StoreResult<usize> {
    let held = atoms.held_below();
    let images = entries.iter().map(|b| image(b)).collect::<StoreResult<Vec<_>>>()?;
    let mut strings: Vec<&str> = Vec::new();
    let mut wanted: Vector<u32> = rerail_blocks::vector::Vector::new();
    let mut read = 0;
    for image in &images {
        let syms = image.rel(SYMS).map(|r| r.col(0));
        if let (Some(&[_, end]), Some(held)) = (syms, held)
            && end as usize <= held
        {
            continue;
        }
        read += 1;
        if let Some(n) = syms.and_then(|c| c.first().copied()) {
            let n = usize::try_from(n).map_err(|_| bad("negative symbol count"))?;
            if n > image.strings() {
                return Err(bad(format!("symbol count {n} exceeds strings {}", image.strings())));
            }
            for i in 0..n as u32 {
                strings.push(image.checked_string(i).map_err(bad)?);
            }
            continue;
        }
        // An entry written before `SYMS`: its symbol columns read.
        // Each image's strings by index, once: a symbol column repeats them row after row.
        wanted.clear();
        for (name, rel) in image.relations() {
            if !name.starts_with("r:") {
                continue;
            }
            for (c, &t) in rel.types().iter().enumerate() {
                if t == col::TEXT {
                    wanted.extend(rel.col(c).iter().map(|&v| v as u32));
                } else if t == col::PATH {
                    wanted.extend(rel.col(c).iter().map(|&v| rerail_blocks::located::path_atom(v)));
                }
            }
        }
        wanted.sort_unstable();
        wanted.dedup();
        for &i in &wanted {
            strings.push(image.checked_string(i).map_err(bad)?);
        }
    }
    // The strings many entries share, once, by hash: no string sort.
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::with_capacity(strings.len());
    strings.retain(|s| seen.insert(s));
    if strings.is_empty() {
        return Ok(read);
    }
    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("memo lookup: the entries' {} strings interned", strings.len()));
    atoms.intern_all(&strings).map(|_| read)
}

/// The entry of `bytes` (`encode`'s; its key is its row's), keeping only the relations `keep` takes: the others are
/// checked with the image, not read. Its symbols are this process's atoms of their strings.
pub fn decode(bytes: &SegmentBytes, keep: &dyn Fn(&str) -> bool, atoms: &Atoms) -> StoreResult<Entry> {
    let image = image_projected(bytes, keep)?;
    decode_from_image(&image, keep, &|_| true, atoms)
}

/// Decodes an already-opened projected [`Image`], keeping only `r:` relations accepted by `keep_r` and `o:` outputs
/// accepted by `keep_out`.
pub(super) fn decode_from_image(
    image: &Image,
    keep_r: &dyn Fn(&str) -> bool,
    keep_out: &dyn Fn(&str) -> bool,
    atoms: &Atoms,
) -> StoreResult<Entry> {
    let ids = atoms_of(image, keep_r, atoms)?;
    let mut entry = Entry::default();
    let mut columns: Vec<(&str, Vector<usize>)> = Vec::new();
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for (name, rel) in image.relations() {
        if name == SYMS || name == IDS {
            continue;
        } else if name == NODES {
            entry.nodes = rel.col(0).first().copied().unwrap_or(0) as u64;
        } else if let Some(key) = name.strip_prefix("r:") {
            if !keep_r(key) {
                continue;
            }
            let types = rel.types();
            let mut values = rerail_blocks::vector::Vector::with_capacity(rel.rows * rel.width);
            for i in 0..rel.rows {
                for (c, &t) in types.iter().enumerate() {
                    let v = rel.col(c)[i];
                    values.push(match t {
                        col::TEXT => ids.of(v)?,
                        // A node path's atom is its high 32 bits (decision 0722).
                        col::PATH => rerail_blocks::located::path(ids.of(i64::from(rerail_blocks::located::path_atom(v)))?, rerail_blocks::located::path_steps(v)),
                        _ => v,
                    });
                }
            }
            entry.rows.insert(key.to_owned(), (rel.width, values));
        } else if let Some(out) = name.strip_prefix("c:") {
            if !keep_out(out) {
                continue;
            }
            let cols: Vector<usize> = rel.col(0).iter().map(|&c| c as usize).collect();
            if let Some(slot) = columns.iter_mut().find(|(k, _)| *k == out) {
                slot.1 = cols;
            } else {
                columns.push((out, cols));
            }
        } else if let Some(out) = name.strip_prefix("n:") {
            if !keep_out(out) {
                continue;
            }
            let n = rel.col(0).first().copied().unwrap_or(0) as usize;
            if let Some(slot) = counts.iter_mut().find(|(k, _)| *k == out) {
                slot.1 = n;
            } else {
                counts.push((out, n));
            }
        } else if let Some(out) = name.strip_prefix("o:") {
            if !keep_out(out) {
                continue;
            }
            // The output's texts, each once, in the order its rows name them.
            let types = rel.types().to_vec();
            let mut texts: Vec<Box<str>> = Vec::new();
            let mut small_at: Vec<(u32, i64)> = Vec::new();
            let mut large_at: Option<rustc_hash::FxHashMap<u32, i64>> = None;
            let mut vals = rerail_blocks::vector::Vector::with_capacity(rel.rows * rel.width);
            for i in 0..rel.rows {
                for (c, &t) in types.iter().enumerate() {
                    let v = rel.col(c)[i];
                    vals.push(if t == col::TEXT {
                        let key = v as u32;
                        let found = if let Some(map) = large_at.as_ref() {
                            map.get(&key).copied()
                        } else {
                            small_at.iter().find_map(|&(k, id)| (k == key).then_some(id))
                        };
                        if let Some(id) = found {
                            id
                        } else {
                            let s = image.checked_string(key).map_err(bad)?;
                            let id = texts.len() as i64;
                            texts.push(s.into());
                            if let Some(map) = large_at.as_mut() {
                                map.insert(key, id);
                            } else if small_at.len() < 16 {
                                small_at.push((key, id));
                            } else {
                                let mut map: rustc_hash::FxHashMap<u32, i64> = small_at.drain(..).collect();
                                map.insert(key, id);
                                large_at = Some(map);
                            }
                            id
                        }
                    } else {
                        v
                    });
                }
            }
            let count = counts.iter().position(|(k, _)| *k == out).map(|idx| counts.swap_remove(idx).1).unwrap_or(rel.rows);
            let rows = Rows::of_boxed_parts(types, vals, texts, count).map_err(|e| bad(format!("has rows of {out} that do not hold: {e}")))?;
            let cols = columns.iter().position(|(k, _)| *k == out).map(|idx| columns.swap_remove(idx).1).ok_or_else(|| bad(format!("has rows of {out} before its columns")))?;
            entry.outputs.insert(out.to_owned(), (cols, rows));
        } else {
            return Err(bad(format!("has a relation of no kind ({name})")));
        }
    }
    Ok(entry)
}

// cratify: `tests` is rerail-logic's (it mounts it: it reads the language, `rr::parse_version`, or the corpus's root)
