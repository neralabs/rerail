//! `intern` (decision 0736, B5; *0736: Operations* §10; B§7's second answerer, Intern: Pure, text ↔ symbol): a
//! changed document's identifiers and strings written into the atoms block, the one program global every level
//! shares, with its node → symbol facts. Its slots: the blocks of the document's source and of its tape (read, where
//! the file layer placed them; two blobs, which may lie in one block or two), the atoms block (read-write) and the
//! document's symbols block (write), the language's table (read) and the names the answer gives the document (read).
//!
//! The symbols block is the document's node → symbol relation, partitioned by the document (its node ids are its own,
//! L9) and laid out by node id: for each node, the symbol of its text when it is a name (an identifier or a variable:
//! what the `text` view reads; an operator's is the language's name for its token, found, never made) and the symbol
//! of its value when it is a string (what `value` reads), 0 where it has none. Only identifiers and strings make new
//! atoms: a number is its value, and punctuation is the language's. Before its nodes it holds the symbols of the
//! document's path and module, and nothing else: its nodes' count and the tape's view are the tape's own, read where
//! the tape lies, and the path and module are the names block's. Its length is its nodes' (`syms_bytes`), which the
//! scan reports as the launch ends (`Ctx::seal`). Once written it is frozen, and housed as a blob. The language's names (its kinds and fields) and K-form's step kinds are interned
//! once, by the first run that finds them missing (one find, of the last of them: they are appended in order), so a
//! read finds every name a view or a pass compares.
//!
//! A symbol is an atom's id: the same text has the same id across runs and documents. Nothing reads the atoms to
//! write them but this operation: a view reads the symbols block, and finds names (`find_in`), never interns.

use crate::tape::{Reads, Str};
use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::atoms::{append_in, append_in_by, find_in, find_in_by};
use rerail_blocks::gens::{BODY_AT, set_word, word};
use rerail_blocks::maps::{HashBytes, hash_bytes};
use rerail_rr_syntax::tape::{FIRST_ANONYMOUS, KIND_NAMES, Kind};

crate::params! {
    /// Where the document's source and tape lie in their blocks, by offset and length.
    pub struct InternP {
        pub src_at: u64,
        pub src_len: u64,
        pub tape_at: u64,
        pub tape_len: u64,
    }
}

/// A tape's view, in words (`rerail_clif::view::TapeView`): its reads' offsets from the tape's first byte
/// (`f16::Placement::view` at base 0), what the device's tape reads read it by (`<ukl/reads/tape.h>`). A fact of the
/// tape's bytes alone: a kernel makes it from the tape's header where the tape lies (`<ukl/delta/rr.h>`'s `rr_of`).
pub const VIEW_WORDS: usize = 34;

/// K-form's step kinds, which a pass writes as symbols.
pub const STEP_KINDS: [&str; 3] = ["atom", "not", "cmp"];

/// The slots.
const SOURCE: usize = 0;
const TAPE: usize = 1;
pub const ATOMS: usize = 2;
const SYMS: usize = 3;
/// The language's table (read; `language_bytes`): what a kernel reads a node's kind by, and the names it interns.
pub const LANG: usize = 4;
/// The names the answer gives the document (read): its path and its module, the host's own input.
pub const NAMES: usize = 5;

/// The names block's words: the path's and the module's lengths, then their bytes (the host's, `intern::launch`).
pub const GIVEN_PATH_LEN_AT: usize = BODY_AT;
pub const GIVEN_MODULE_LEN_AT: usize = BODY_AT + 4;
pub const GIVEN_AT: usize = BODY_AT + 8;

/// The names block's answer (AD-003 B9: `Atoms::count` a header word intern writes into the answer): the atoms' count
/// once the scan is done, the word past the given bytes (`pl` and `ml` long).
pub const fn count_at(pl: usize, ml: usize) -> usize {
    (GIVEN_AT + pl + ml).next_multiple_of(4)
}

/// A names block's body bytes for a path and a module `pl` and `ml` long: their lengths, their bytes, the count.
pub const fn given_bytes(pl: usize, ml: usize) -> usize {
    count_at(pl, ml) + 4 - BODY_AT
}

/// The atoms' count the scan wrote into the names block.
pub fn given_count(names: &[u8]) -> u32 {
    let (p, m) = (word::<u32>(names, GIVEN_PATH_LEN_AT) as usize, word::<u32>(names, GIVEN_MODULE_LEN_AT) as usize);
    word::<u32>(names, count_at(p, m))
}

/// The symbols block's words: the path's symbol, the module's, then each node's text and value symbols.
pub const PATH_SYM_AT: usize = BODY_AT;
pub const MODULE_SYM_AT: usize = BODY_AT + 4;
pub const NODES_AT: usize = BODY_AT + 8;

/// The language block's body length, its first word.
const LANG_LEN_AT: usize = BODY_AT;

/// The language block's words, at `BODY_AT`: its body's length, its codes' and its names' counts; then each code's
/// entry by its number in the table (its kind, its field at `LANG_FIELD`, and `LANG_EXTRA`: a comment); each name's
/// end in the names' bytes; the names' bytes, back to back.
pub const LANG_CODES_N_AT: usize = BODY_AT + 8;
pub const LANG_NAMES_N_AT: usize = BODY_AT + 12;
pub const LANG_CODES_AT: usize = BODY_AT + 16;
/// A language entry's field's shift, and its bit for a comment.
pub const LANG_FIELD: u32 = 16;
pub const LANG_EXTRA: u32 = 1 << 31;

/// The names the scan interns once, in order: the language's kinds and fields, and K-form's step kinds.
pub fn language_names() -> impl DoubleEndedIterator<Item = &'static str> + Clone {
    KIND_NAMES.iter().chain(rerail_rr_syntax::tape::FIELD_NAMES).chain(&STEP_KINDS).copied().filter(|n| !n.is_empty())
}

/// The `.rerail` language's table, by code number: each code's kind and field (`entry_kind_field`'s) and whether it
/// is extra.
fn language_codes() -> impl Iterator<Item = u32> {
    let t = rerail_rr_syntax::tape::lang().table();
    (0..t.len() as u32).map(move |n| {
        let e = t.entry(n);
        let (k, f) = rerail_rr_syntax::tape::entry_kind_field(e);
        assert!(f < 1 << 15, "a field below 2^15");
        u32::from(k) | u32::from(f) << LANG_FIELD | if e.flags & rerail_rr_syntax::tape_format::CODE_EXTRA != 0 { LANG_EXTRA } else { 0 }
    })
}

/// The language block's body bytes.
pub fn language_bytes() -> usize {
    let names: usize = language_names().map(str::len).sum();
    (LANG_CODES_AT - BODY_AT + 4 * (language_codes().count() + language_names().count()) + names).next_multiple_of(8)
}

/// The language block written (its room `language_bytes`): once, for every document's `intern`.
pub fn write_language(bytes: &mut [u8]) {
    let (nc, nn) = (language_codes().count(), language_names().count());
    set_word::<u64>(bytes, LANG_LEN_AT, language_bytes() as u64);
    set_word::<u32>(bytes, LANG_CODES_N_AT, nc as u32);
    set_word::<u32>(bytes, LANG_NAMES_N_AT, nn as u32);
    for (k, e) in language_codes().enumerate() {
        set_word::<u32>(bytes, LANG_CODES_AT + 4 * k, e);
    }
    let (ends, first) = (LANG_CODES_AT + 4 * nc, LANG_CODES_AT + 4 * (nc + nn));
    let mut at = first;
    for (k, n) in language_names().enumerate() {
        bytes[at..at + n.len()].copy_from_slice(n.as_bytes()); // copy: derived (the language's names, written once)
        at += n.len();
        set_word::<u32>(bytes, ends + 4 * k, (at - first) as u32);
    }
}

crate::params! {
    /// `language`'s params: none it reads (the table is the language's own).
    pub struct LanguageP {
        pub pad: u64,
    }
}

/// `language` (AD-003 B9): the language's table written by an operation, once a directory, into its one slot.
fn language(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let ([], [table]) = c.views([], [0]);
    write_language(table);
}

crate::params! {
    /// `names`' params: where its two plan sections lie (the names' lengths, a row each; their bytes, back to back
    /// in a column of words), how many names, and whether a name not found is made.
    pub struct NamesP {
        pub lens_at: u64,
        pub bytes_at: u64,
        pub n: u32,
        pub make: u32,
    }
}

/// `names`' slots: the plan (read: its two sections), the atoms (read, written to make a name) and the answer
/// (written: the atoms' count, then each name's symbol, `NONE` for one not found).
pub const N_PLAN: usize = 0;
pub const N_ATOMS: usize = 1;
pub const N_ANSWER: usize = 2;
pub const ANSWER_COUNT_AT: usize = BODY_AT;
/// No symbol: a name not found.
pub const NO_SYMBOL: u32 = u32::MAX;

/// A names answer's body bytes for `n` names.
pub const fn names_answer_bytes(n: usize) -> usize {
    (4 + 4 * n).next_multiple_of(8)
}

/// Name `k`'s symbol in a names answer.
pub fn answer_symbol(answer: &[u8], k: usize) -> u32 {
    word::<u32>(answer, ANSWER_COUNT_AT + 4 + 4 * k)
}

/// `names` (AD-003 B9): a name the host has turned into its symbol, as `intern` turns a document's: found, or made
/// when the params say so, in order.
fn names(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <NamesP as crate::Params>::read(c.params);
    let ([plan], [atoms, answer]) = c.views([N_PLAN], [N_ATOMS, N_ANSWER]);
    let lens = rerail_blocks::layer::Runs::new(&plan[p.lens_at as usize..]);
    let region = &plan[p.bytes_at as usize..];
    let bytes = &region[rerail_blocks::layer::Runs::new(region).col_at(0)..];
    let n = p.n as usize;
    assert_eq!(lens.len(), n, "the names its params count");
    let mut at = 0;
    for k in 0..n {
        let len = lens.get(k, 0) as usize;
        let s = core::str::from_utf8(&bytes[at..at + len]).expect("names written from a &str");
        let id = if p.make != 0 { put(atoms, s) } else { find_in(atoms, s, hash_bytes(s.as_bytes())).unwrap_or(NO_SYMBOL) };
        set_word::<u32>(answer, ANSWER_COUNT_AT + 4 + 4 * k, id);
        at += len;
    }
    set_word::<u32>(answer, ANSWER_COUNT_AT, rerail_blocks::atoms::count_in(atoms));
}

/// `names`: one item.
pub const NAMES_OP: &[TwinPhase] = &[TwinPhase { name: "find", items: |_| 1, run: names, again: None }];

/// `language`: one item.
pub const LANGUAGE: &[TwinPhase] = &[TwinPhase { name: "write", items: |_| 1, run: language, again: None }];

/// A symbols block's body bytes for `n` nodes.
pub const fn syms_bytes(n: usize) -> usize {
    NODES_AT - BODY_AT + 8 * n
}

/// The path and the module a names block gives.
pub fn given_names(names: &[u8]) -> (&str, &str) {
    let (p, m) = (word::<u32>(names, GIVEN_PATH_LEN_AT) as usize, word::<u32>(names, GIVEN_MODULE_LEN_AT) as usize);
    let s = |a: usize, b: usize| core::str::from_utf8(&names[a..b]).expect("names written from a &str");
    (s(GIVEN_AT, GIVEN_AT + p), s(GIVEN_AT + p, GIVEN_AT + p + m))
}

/// The nodes of the format 16 tape `tape` (its own bytes), from its header, read where it lies.
pub fn tape_nodes(tape: &[u8]) -> usize {
    word::<u32>(tape, rerail_rr_syntax::tape_format::f16::head::NODES) as usize
}

/// The nodes a symbols block of `bytes` (as long as its body, `syms_bytes`) holds.
pub fn count(syms: &[u8]) -> usize {
    (syms.len().saturating_sub(NODES_AT)) / 8
}

/// The path's and the module's symbols.
pub fn doc_syms(syms: &[u8]) -> (u32, u32) {
    (word::<u32>(syms, PATH_SYM_AT), word::<u32>(syms, MODULE_SYM_AT))
}

const fn node_at(n: usize) -> usize {
    NODES_AT + 8 * n
}

/// Node `n`'s text symbol (a leaf's), 0 for none.
pub fn text(syms: &[u8], n: usize) -> u32 {
    word::<u32>(syms, node_at(n))
}

/// Node `n`'s value symbol (a string's), 0 for none.
pub fn value(syms: &[u8], n: usize) -> u32 {
    word::<u32>(syms, node_at(n) + 4)
}

/// `s`'s id in the atoms, made when it has none.
fn put(atoms: &mut [u8], s: &str) -> u32 {
    let h = hash_bytes(s.as_bytes());
    find_in(atoms, s, h).or_else(|| append_in(atoms, s, h)).expect("room in the atoms block")
}

/// A string value's hash and length, of its UTF-8 as it is read.
fn value_hash(v: &Str<'_>) -> (u64, usize) {
    let mut h = HashBytes::default();
    v.each_utf8(|b| h.push(b));
    (h.finish(), h.len())
}

/// A string value's id in the atoms, when they hold it: found where its body lies, compared as it is read.
fn find_value(atoms: &[u8], v: &Str<'_>) -> Option<u32> {
    match v.plain() {
        Some(s) => find_in(atoms, s, hash_bytes(s.as_bytes())),
        None => find_in_by(atoms, value_hash(v).0, |a| v.is(a)),
    }
}

/// A string value's id in the atoms, made when it has none: written there as it is read.
fn put_value(atoms: &mut [u8], v: &Str<'_>) -> u32 {
    if let Some(s) = v.plain() {
        return put(atoms, s);
    }
    let (h, len) = value_hash(v);
    find_in_by(atoms, h, |a| v.is(a)).or_else(|| append_in_by(atoms, len, h, |to| v.write(to))).expect("room in the atoms block")
}

/// A node's symbol the hash phase did not find: a name the scan makes, in node order.
pub const NEW: u32 = u32::MAX;
/// An operator's token the hash phase did not find: the scan finds it once the language's names are in (never made).
pub const FIND: u32 = u32::MAX - 1;

/// The document's source and tape, read where they lie.
fn reads<'b>(source: &'b [u8], tape: &'b [u8], p: &InternP) -> Reads<'b> {
    let src = core::str::from_utf8(&source[p.src_at as usize..(p.src_at + p.src_len) as usize]).expect("a source the file layer checked is UTF-8");
    Reads::in_place(&tape[p.tape_at as usize..(p.tape_at + p.tape_len) as usize], src).expect("a tape the parser wrote")
}

/// Node `n`'s two names to intern: its text's (an identifier's or a variable's, made when new; an operator's, found)
/// and its value's (a string's).
fn names_of<'r>(r: &'r Reads<'r>, n: usize) -> (Option<(&'r str, bool)>, Option<Str<'r>>) {
    let k = r.node(n).0;
    let t = if k == Kind::Identifier as u16 || k == Kind::Variable as u16 {
        Some((r.text(n), true))
    } else if k >= FIRST_ANONYMOUS && r.is_leaf(n) {
        Some((r.text(n), false))
    } else {
        None
    };
    (t, r.string(n))
}

/// The hash phase (shape 18, a hash build: an item a node): each node's names probed in the atoms' hash table, the
/// found ones' ids written, the rest marked for the scan (`NEW`, `FIND`). It writes no atom.
fn hash(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = <InternP as crate::Params>::read(c.params);
    let ([source, tape, atoms], [syms]) = c.views([SOURCE, TAPE, ATOMS], [SYMS]);
    let r = reads(source, tape, &p);
    let find = |s: &str| find_in(atoms, s, hash_bytes(s.as_bytes()));
    for n in tile.items() {
        let (t, v) = names_of(&r, n);
        let t = t.map_or(0, |(s, make)| find(s).unwrap_or(if make { NEW } else { FIND }));
        let v = v.map_or(0, |s| find_value(atoms, &s).unwrap_or(NEW));
        let at = node_at(n);
        set_word::<u32>(syms, at, t);
        set_word::<u32>(syms, at + 4, v);
    }
}

/// The scan (shape 10, ordered, one item): the language's names on the first run that finds them missing, the
/// document's path and module, then every name the hash phase marked, in node order: new ids by that order.
fn scan(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <InternP as crate::Params>::read(c.params);
    let ([source, tape], [atoms, syms, names]) = c.views([SOURCE, TAPE], [ATOMS, SYMS, NAMES]);
    let r = reads(source, tape, &p);
    let n_nodes = r.len();
    let last = language_names().next_back().expect("the language's names");
    if find_in(atoms, last, hash_bytes(last.as_bytes())).is_none() {
        for n in language_names() {
            put(atoms, n);
        }
    }
    let (ps, ms) = {
        let (path, module) = given_names(names);
        (put(atoms, path), put(atoms, module))
    };
    set_word::<u32>(syms, PATH_SYM_AT, ps);
    set_word::<u32>(syms, MODULE_SYM_AT, ms);
    for n in 0..r.len() {
        let at = node_at(n);
        let (t, v) = (word::<u32>(syms, at), word::<u32>(syms, at + 4));
        if t != NEW && t != FIND && v != NEW {
            continue;
        }
        let (tn, vn) = names_of(&r, n);
        if let Some((s, _)) = tn.filter(|_| t == NEW || t == FIND) {
            let id = if t == NEW { put(atoms, s) } else { find_in(atoms, s, hash_bytes(s.as_bytes())).unwrap_or(0) };
            set_word::<u32>(syms, at, id);
        }
        if let Some(s) = vn.filter(|_| v == NEW) {
            set_word::<u32>(syms, at + 4, put_value(atoms, &s));
        }
    }
    let (pl, ml) = (word::<u32>(names, GIVEN_PATH_LEN_AT) as usize, word::<u32>(names, GIVEN_MODULE_LEN_AT) as usize);
    set_word::<u32>(names, count_at(pl, ml), rerail_blocks::atoms::count_in(atoms));
    c.seal(SYMS, syms_bytes(n_nodes));
}

/// The tape's nodes, from its header where it lies: the hash phase's items.
fn nodes(c: &Ctx<'_, '_, '_>) -> u32 {
    let p = <InternP as crate::Params>::read(c.params);
    tape_nodes(&c.read(TAPE)[p.tape_at as usize..]) as u32
}

/// `intern` (*0736: Operations* §10: a hash build, then a scan for new ids): the hash phase an item a node, then the
/// ordered scan, one item.
pub const INTERN: &[TwinPhase] = &[
    TwinPhase { name: "hash", items: nodes, run: hash, again: None },
    TwinPhase { name: "scan", items: |_| 1, run: scan, again: None },
];
