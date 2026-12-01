//! `semi_change` and `change_rows` (decision 0736; `blocks::change::semi` as an operation over blocks): a trace's
//! change, each of its rows with its sign, into a δ runs block, read where its layers lie.
//!
//! - `semi_change`: the change of `A ⋉ B` on `A.a_col = B.b_col` (`A ▷ B`, its rows whose key `B` does not hold,
//!   with `neg`), `A` and `B` each between two states of its trace: a row of `A` gone that matched before is gone;
//!   one added that matches after is added; a kept row whose key `B`'s change made match is added, and one whose key
//!   it made match no more is gone. And `B`'s change projected on its key, into a second runs block: a key `B` holds
//!   now and held in no row before +1, one it held and holds no more −1, each once.
//! - `change_rows`: `A`'s change alone (`A ⋉ B` with every key matching): each row gone (its before state's values,
//!   −1) and each added (+1).
//!
//! Both list the keys of the rows of one sign in a parts block (`drop::put_part`, then sealed): of the rows gone, the
//! partitions the change retracts; of the rows added, those it names.
//!
//! - L1's selection is `semi_change` of its tape port with its want (on the document), or `change_rows` of its tape
//!   port with no want: the parts are the documents it retracts (−1), the added rows those it reads, and the keys'
//!   change its asks of the tape port (P§7.1's demand out).
//! - The boot's forgetting is `semi_change` of the document set, cold, with no ask for it (`neg`): the parts are the
//!   documents nothing asks for (+1), which `drop_parts` retracts from the set and its places.
//!
//! Slots: `A`'s after head and `B`'s (read; the layers below each, the before state's among them, reached by
//! reference), the rows' runs block, the parts block and the keys' runs block (write). Nothing is gathered: a key is
//! taken once by its first changed row of `B` with that key, found by a probe of the state it is in.

use crate::drop::{put_part, seal_parts};
use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::bistate::{Bistate, ColumnIndex, Read, RowId};
use rerail_blocks::gens::Table;
use rerail_blocks::layer::{Runs, runs_claim_in, runs_set_in};
use rerail_blocks::relation::View;

crate::params! {
    /// The traces' heads (block ids in the descriptor table; `NONE`: the empty state), their arities and the columns
    /// joined on.
    pub struct SemiP {
        pub a_before: u64,
        pub a_after: u64,
        pub b_before: u64,
        pub b_after: u64,
        pub a_arity: u32,
        pub b_arity: u32,
        pub a_col: u32,
        pub b_col: u32,
        /// 1: `A ▷ B`, the rows of `A` whose key `B` does not hold.
        pub neg: u32,
        /// The sign whose rows' keys the parts block lists: −1, the partitions the change retracts (L1's); +1, those it
        /// adds (the documents a cold `A ▷ B` names, the boot's forgetting).
        pub parts_sign: i32,
    }
}

/// No head: the empty state.
pub const NONE: u64 = u64::MAX;

/// `semi_change`'s slots.
pub const A_HEAD: usize = 0;
pub const B_HEAD: usize = 1;
pub const ROWS: usize = 2;
pub const PARTS: usize = 3;
pub const KEYS: usize = 4;

/// `change_rows`' slots: `A_HEAD`, then these.
pub const C_ROWS: usize = 1;
pub const C_PARTS: usize = 2;

/// The most columns a row written has (a row read into registers).
pub const MAX_COLS: usize = 16;

/// The state at `head` of a trace of `arity` columns, through the launch's table; `None` for `NONE`.
fn state<'t>(table: &'t Table<'t>, head: u64, arity: usize) -> Option<View<'t>> {
    (head != NONE).then(|| View::chain(table, Some(head as u32), arity).expect("a trace's state, its layers reached by reference"))
}

/// The bistate between `before` and `after`; `None` when both are empty.
fn bistate<'t>(table: &'t Table<'t>, before: u64, after: u64, arity: usize) -> Option<Bistate<View<'t>>> {
    let a = state(table, after, arity)?;
    Some(match state(table, before, arity) {
        None => Bistate::cold(a),
        Some(b) => Bistate::new(b, a),
    })
}

/// Whether row `id` of `s` is kept: live before and after.
fn kept(s: &Bistate<View<'_>>, id: RowId) -> bool {
    s.before().is_some_and(|b| id < Read::end(b) && Read::live(b, id)) && Read::live(s.after(), id)
}

/// Whether state `s` holds a row whose column `col` is `k`.
fn has(s: Option<&View<'_>>, col: ColumnIndex, k: i64) -> bool {
    s.is_some_and(|s| Read::matching(s, &[col], &[k]).next().is_some())
}

/// `f` of each of `B`'s keys on `col` that its change made held (`up`) or no longer held, once: at its first row of the
/// state it is held in, all of which are changed rows (a kept row would hold it in both states).
fn flipped(b: &Bistate<View<'_>>, col: ColumnIndex, up: bool, f: &mut dyn FnMut(i64)) {
    let (to, from) = if up { (Some(b.after()), b.before()) } else { (b.before(), Some(b.after())) };
    let Some(to) = to else { return };
    let mut one = |id: RowId| {
        let k = Read::get(to, id, col);
        if !has(from, col, k) && Read::matching(to, &[col], &[k]).next() == Some(id) {
            f(k);
        }
    };
    if up { b.added().for_each(&mut one) } else { b.gone().for_each(&mut one) }
}

/// Each row of `A`'s change in `A ⋉ B` (`A ▷ B` with `neg`; `b`: none, every key matches), with its sign and the
/// state its values are read from.
fn walk<'t>(a: &Bistate<View<'t>>, b: Option<&Bistate<View<'t>>>, ac: ColumnIndex, bc: ColumnIndex, neg: bool, f: &mut dyn FnMut(i32, &View<'t>, RowId)) {
    let matches = |s: Option<&View<'_>>, k: i64| b.is_none() || has(s, bc, k) != neg;
    if let Some(ab) = a.before() {
        for id in a.gone() {
            if matches(b.and_then(Bistate::before), Read::get(ab, id, ac)) {
                f(-1, ab, id);
            }
        }
    }
    for id in a.added() {
        if matches(b.map(Bistate::after), Read::get(a.after(), id, ac)) {
            f(1, a.after(), id);
        }
    }
    let (Some(b), Some(_)) = (b, a.before()) else { return };
    // A key `B` came to hold: its kept rows come into `A ⋉ B` (go from `A ▷ B`); one it no longer holds, the reverse.
    for (up, sign) in [(true, 1), (false, -1)] {
        let sign = if neg { -sign } else { sign };
        flipped(b, bc, up, &mut |k| {
            for id in Read::matching(a.after(), &[ac], &[k]) {
                if kept(a, id) {
                    f(sign, a.after(), id);
                }
            }
        });
    }
}

/// A walk of the change, given what to do with each row.
type Walk<'w, 't> = dyn Fn(&mut dyn FnMut(i32, &View<'t>, RowId)) + 'w;

/// The walk written: its rows into `rows` (counted, claimed at once, then written in order), and the key in `ac` of
/// each row of sign `parts_sign` into the open parts block `parts`, sealed (sorted, each once).
fn write(rows: &mut [u8], parts: &mut [u8], arity: usize, ac: ColumnIndex, parts_sign: i32, go: &Walk<'_, '_>) {
    assert!(arity <= MAX_COLS, "a row of at most {MAX_COLS} columns");
    let mut n = 0u32;
    go(&mut |_, _, _| n += 1);
    let mut at = runs_claim_in(rows, n);
    let (mut row, mut np) = ([0i64; MAX_COLS], 0usize);
    go(&mut |sign, s, id| {
        if let Some(a) = at.as_mut() {
            for (k, v) in row[..arity].iter_mut().enumerate() {
                *v = Read::get(s, id, ColumnIndex::new(k as u16));
            }
            runs_set_in(rows, *a, &row[..arity], sign);
            *a += 1;
        }
        if sign == parts_sign {
            put_part(parts, np, Read::get(s, id, ac));
            np += 1;
        }
    });
    seal_parts(parts, np);
}

/// `semi_change`'s one item.
fn semi_change(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <SemiP as crate::Params>::read(c.params);
    let (ac, bc) = (ColumnIndex::new(p.a_col as u16), ColumnIndex::new(p.b_col as u16));
    let table = c.table;
    let a = bistate(table, p.a_before, p.a_after, p.a_arity as usize);
    let b = bistate(table, p.b_before, p.b_after, p.b_arity as usize);
    let ([], [rows, parts, keys]) = c.views([], [ROWS, PARTS, KEYS]);
    match (&a, &b) {
        (Some(a), Some(b)) => write(rows, parts, p.a_arity as usize, ac, p.parts_sign, &|f| walk(a, Some(b), ac, bc, p.neg != 0, f)),
        // `A` holds nothing, or nothing is wanted, on either side: no row, no partition.
        _ => {
            seal_parts(parts, 0);
        }
    }
    let Some(b) = b else { return };
    let mut n = 0u32;
    for up in [true, false] {
        flipped(&b, bc, up, &mut |_| n += 1);
    }
    let Some(mut at) = runs_claim_in(keys, n) else { return };
    for (up, sign) in [(true, 1), (false, -1)] {
        flipped(&b, bc, up, &mut |k| {
            runs_set_in(keys, at, &[k], sign);
            at += 1;
        });
    }
}

/// `change_rows`' one item.
fn change_rows(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <SemiP as crate::Params>::read(c.params);
    let ac = ColumnIndex::new(p.a_col as u16);
    let table = c.table;
    let a = bistate(table, p.a_before, p.a_after, p.a_arity as usize);
    let ([], [rows, parts]) = c.views([], [C_ROWS, C_PARTS]);
    match &a {
        Some(a) => write(rows, parts, p.a_arity as usize, ac, p.parts_sign, &|f| walk(a, None, ac, ac, false, f)),
        None => {
            seal_parts(parts, 0);
        }
    }
}

/// `semi_change`: one item.
pub const SEMI_CHANGE: &[TwinPhase] = &[TwinPhase { name: "semi", items: |_| 1, run: semi_change, again: None }];

/// `change_rows`: one item.
pub const CHANGE_ROWS: &[TwinPhase] = &[TwinPhase { name: "change", items: |_| 1, run: change_rows, again: None }];

crate::params! {
    /// `replace_rows`: the state's head (`NONE`: empty), its arity, and how many leading columns are the key.
    pub struct ReplaceP {
        pub head: u64,
        /// Where the given rows lie in their slot: a runs region whose block start is there (0: a runs block; a plan
        /// block's section, AD-003 A5).
        pub given_at: u64,
        pub arity: u32,
        pub key: u32,
        /// 1: the given rows are the whole state (B6's want): a row the state holds and no given row is, goes too.
        /// Its key is then the whole row.
        pub whole: u32,
        /// An anti step (AD-003 B4's `forget_dead`): 1 + the state's column it keys on; 0, none. The given rows are then
        /// keys (one column, ascending, as their writer listed them): each state row whose value there no given key
        /// holds goes, and nothing comes.
        pub anti: u32,
    }
}

/// `replace_rows`' slots: the state's head (read; the layers below by reference), the rows it is given (read: a runs
/// block, its +1 rows, each key once) and its change (write: a δ runs block).
pub const R_HEAD: usize = 0;
pub const R_GIVEN: usize = 1;
pub const R_RUNS: usize = 2;

/// Each change of the state by the rows given, by key: a given row the state holds
/// as it is changes nothing; else the state's rows of its key go (−1) and it comes (+1).
/// A change of `replaced`: its sign, the state's row it retracts (none: the given row it adds), and the given row.
type Replaced<'f, 't> = dyn FnMut(i32, Option<(&View<'t>, RowId)>, usize) + 'f;

/// Whether the given keys (ascending in column 0) hold `v`: a binary search.
fn keys_hold(given: &Runs<'_>, v: i64) -> bool {
    let (mut lo, mut hi) = (0, given.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        let g = given.get(mid, 0);
        if g == v {
            return given.diff(mid) > 0;
        }
        if g < v { lo = mid + 1 } else { hi = mid }
    }
    false
}

fn replaced<'t>(s: Option<&View<'t>>, given: &Runs<'_>, arity: usize, key: usize, whole: bool, anti: usize, f: &mut Replaced<'_, 't>) {
    let cols: [ColumnIndex; MAX_COLS] = core::array::from_fn(|k| ColumnIndex::new(k as u16));
    let mut k = [0i64; MAX_COLS];
    // An anti step: each row whose value in column `anti - 1` no given key holds, gone; nothing comes.
    if anti != 0 {
        if let Some(s) = s {
            for id in s.live_ids().filter(|&id| !keys_hold(given, Read::get(s, id, cols[anti - 1]))) {
                f(-1, Some((s, id)), usize::MAX);
            }
        }
        return;
    }
    // The whole state given: each row it holds that no given row is, gone (an anti step of the state against them).
    if let (true, Some(s)) = (whole, s) {
        for id in s.live_ids() {
            let given_too = (0..given.len()).any(|i| given.diff(i) > 0 && (0..arity).all(|c| Read::get(s, id, cols[c]) == given.get(i, c)));
            if !given_too {
                f(-1, Some((s, id)), usize::MAX);
            }
        }
    }
    // A given row of −1 is a key taken out: the state's rows of its key go, and none comes.
    for i in (0..given.len()).filter(|&i| given.diff(i) < 0) {
        for (c, v) in k[..key].iter_mut().enumerate() {
            *v = given.get(i, c);
        }
        if let Some(s) = s {
            for id in Read::matching(s, &cols[..key], &k[..key]) {
                f(-1, Some((s, id)), i);
            }
        }
    }
    for i in (0..given.len()).filter(|&i| given.diff(i) > 0) {
        for (c, v) in k[..key].iter_mut().enumerate() {
            *v = given.get(i, c);
        }
        let same = |id: RowId| (0..arity).all(|c| Read::get(s.expect("a state"), id, cols[c]) == given.get(i, c));
        let held = s.is_some_and(|s| Read::matching(s, &cols[..key], &k[..key]).any(same));
        if held {
            continue;
        }
        if let Some(s) = s {
            for id in Read::matching(s, &cols[..key], &k[..key]) {
                f(-1, Some((s, id)), i);
            }
        }
        f(1, None, i);
    }
}

/// `replace_rows`' one item: counted, claimed at once, then written in order.
fn replace_rows(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <ReplaceP as crate::Params>::read(c.params);
    let (arity, key, whole, anti) = (p.arity as usize, p.key as usize, p.whole != 0, p.anti as usize);
    assert!(anti <= arity, "an anti step keyed on one of the state's columns");
    assert!(arity <= MAX_COLS && key <= arity, "a row of at most {MAX_COLS} columns, its key among them");
    assert!(!whole || key == arity, "a whole state given is keyed on its whole row");
    let s = state(c.table, p.head, arity);
    let ([given], [runs]) = c.views([R_GIVEN], [R_RUNS]);
    let given = Runs::new(&given[p.given_at as usize..]);
    let mut n = 0u32;
    replaced(s.as_ref(), &given, arity, key, whole, anti, &mut |_, _, _| n += 1);
    let Some(mut at) = runs_claim_in(runs, n) else { return };
    let mut row = [0i64; MAX_COLS];
    replaced(s.as_ref(), &given, arity, key, whole, anti, &mut |sign, old, i| {
        for (k, v) in row[..arity].iter_mut().enumerate() {
            *v = match old {
                Some((s, id)) => Read::get(s, id, ColumnIndex::new(k as u16)),
                None => given.get(i, k),
            };
        }
        runs_set_in(runs, at, &row[..arity], sign);
        at += 1;
    });
}

/// `replace_rows`: one item.
pub const REPLACE_ROWS: &[TwinPhase] = &[TwinPhase { name: "replace", items: |_| 1, run: replace_rows, again: None }];

/// `anti_rows` (AD-003 B4): `replace_rows`' anti step (`ReplaceP::anti`), its runs the state's rows: one item.
pub const ANTI_ROWS: &[TwinPhase] = &[TwinPhase { name: "anti", items: |_| 1, run: replace_rows, again: None }];

crate::params! {
    /// `l9_check`'s sides (AD-003 C2, L9 in the validation mode): side 0 a per-partition operator's output's change,
    /// then up to `L9_SIDES - 1` more, its inputs' changes and its demand's; each its two heads (`b`, `a`: `NONE`, cut to
    /// 32 bits, the empty state), the column its partition lies in (`c`) and its arity (`r`); `n` of them.
    pub struct L9P {
        pub b0: u32,
        pub a0: u32,
        pub c0: u32,
        pub r0: u32,
        pub b1: u32,
        pub a1: u32,
        pub c1: u32,
        pub r1: u32,
        pub b2: u32,
        pub a2: u32,
        pub c2: u32,
        pub r2: u32,
        pub b3: u32,
        pub a3: u32,
        pub c3: u32,
        pub r3: u32,
        pub b4: u32,
        pub a4: u32,
        pub c4: u32,
        pub r4: u32,
        pub b5: u32,
        pub a5: u32,
        pub c5: u32,
        pub r5: u32,
        pub n: u32,
        pub pad: u32,
    }
}

/// The sides `l9_check` reads at most: the output's, then its inputs' and its demand's.
pub const L9_SIDES: usize = 6;

/// `l9_check`'s slots: its control (written: whether the output changed a partition no other side's change names), its
/// key block (read: it refers to every head but the output's before, so the launch reaches each side's layers) and the
/// output's before head (read: its commit may have let it go, so no block refers to it; the key block where the
/// output began empty).
pub const L9_CONTROL: usize = 0;
pub const L9_KEY: usize = 1;
pub const L9_BEFORE: usize = 2;

/// Its control's bytes, and where its answer lies: 1 when the output's change has a row whose partition no other
/// side's change has, else 0; and the least such partition (`L9_FIRST_AT`).
pub const L9_BYTES: usize = 24;
pub const L9_BEYOND_AT: usize = rerail_blocks::gens::BODY_AT + 8;
pub const L9_FIRST_AT: usize = rerail_blocks::gens::BODY_AT + 16;

impl L9P {
    /// Its sides, each `[before, after, column, arity]`.
    pub fn sides(&self) -> [[u32; 4]; L9_SIDES] {
        [
            [self.b0, self.a0, self.c0, self.r0],
            [self.b1, self.a1, self.c1, self.r1],
            [self.b2, self.a2, self.c2, self.r2],
            [self.b3, self.a3, self.c3, self.r3],
            [self.b4, self.a4, self.c4, self.r4],
            [self.b5, self.a5, self.c5, self.r5],
        ]
    }

    /// The params of `sides` (at most `L9_SIDES`), each `[before, after, column, arity]`.
    pub fn of(sides: &[[u32; 4]]) -> L9P {
        assert!(sides.len() <= L9_SIDES, "l9_check reads at most {L9_SIDES} sides");
        let s = |k: usize| sides.get(k).copied().unwrap_or([u32::MAX, u32::MAX, 0, 0]);
        let [b0, a0, c0, r0] = s(0);
        let [b1, a1, c1, r1] = s(1);
        let [b2, a2, c2, r2] = s(2);
        let [b3, a3, c3, r3] = s(3);
        let [b4, a4, c4, r4] = s(4);
        let [b5, a5, c5, r5] = s(5);
        L9P { b0, a0, c0, r0, b1, a1, c1, r1, b2, a2, c2, r2, b3, a3, c3, r3, b4, a4, c4, r4, b5, a5, c5, r5, n: sides.len() as u32, pad: 0 }
    }
}

/// The least partition the output's change named and no other side's change does, if any (`l9_check`'s control).
pub fn l9_beyond(control: &[u8]) -> Option<i64> {
    (rerail_blocks::gens::word::<u32>(control, L9_BEYOND_AT) != 0).then(|| rerail_blocks::gens::word::<i64>(control, L9_FIRST_AT))
}

/// Whether `f` holds of a partition a side's change names: its rows gone's (the before state's values) or added's, at
/// its column. Nothing is gathered: each row is read where it lies.
fn any_changed(table: &Table<'_>, side: [u32; 4], f: &mut dyn FnMut(i64) -> bool) -> bool {
    let [b, a, col, arity] = side;
    let view = |h: u32| View::chain(table, (h != u32::MAX).then_some(h), arity as usize).expect("a side's state, its layers reached by reference");
    let w = Bistate::new(view(b), view(a));
    let c = ColumnIndex::new(col as u16);
    if w.added().any(|id| f(Read::get(w.after(), id, c))) {
        return true;
    }
    w.before().is_some_and(|s| w.gone().any(|id| f(Read::get(s, id, c))))
}

fn l9_check(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = <L9P as crate::Params>::read(c.params);
    let sides = p.sides();
    let n = (p.n as usize).min(L9_SIDES);
    // A partition the output's change names that no other side's does: each sought where the other sides lie.
    let mut first: Option<i64> = None;
    if n > 0 {
        any_changed(c.table, sides[0], &mut |q| {
            if !sides[1..n].iter().any(|&s| any_changed(c.table, s, &mut |r| r == q)) {
                first = Some(first.map_or(q, |f| f.min(q)));
            }
            false
        });
    }
    let ([], [ctl]) = c.views([], [L9_CONTROL]);
    rerail_blocks::gens::set_word::<u64>(ctl, rerail_blocks::gens::BODY_AT, L9_BYTES as u64);
    rerail_blocks::gens::set_word::<u32>(ctl, L9_BEYOND_AT, u32::from(first.is_some()));
    rerail_blocks::gens::set_word::<i64>(ctl, L9_FIRST_AT, first.unwrap_or(0));
}

/// `l9_check`: one item.
pub const L9_CHECK: &[TwinPhase] = &[TwinPhase { name: "l9", items: |_| 1, run: l9_check, again: None }];
