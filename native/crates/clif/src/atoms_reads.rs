//! The atoms' reads as CLIF functions, written once (decision 0478 step 2b): an id's string in a directory of runs
//! of atoms (`rerail_blocks::atoms::AtomsDirRoot`), for the kernels (`<ukl/reads/relation.h>`) and the JIT (the host's,
//! `atoms::str_in`, written directly: decision 0536).
//!
//! A directory names each run by a reference (decision 0740): its block's descriptor and its root's offset, the same
//! for every reader. A CLIF read reads one block from its base `t`, so the reads come in two: the directory's
//! (`atoms_run`, `atoms_runs`, `atoms_run_at`, `atoms_run_ids`), whose `t` is the directory, give a run's reference,
//! which the caller resolves through its own table of bases; the run's (`atoms_len`, `atoms_at`, `atoms_find`), whose
//! `t` is the run's root (`rerail_blocks::atoms::AtomsRoot`), read its strings through its own spans.
//!
//! An id's run is found by a binary search of the runs' first ids; its string ends at `ends[id - first]` (the block's
//! first) and begins where the one before it ends (`0` for the block's first). Id `0` is the empty string, in no run.
//!
//! A string is found by its hash (the store's, `content_store::atoms::hash_str`) in each run's table from hash to id
//! (`atoms_find`): the read gives the atoms whose slot has the hash's high half and whose string is as long, and its
//! caller compares their bytes, which lie where it reads them (the kernels' arena: another buffer than the
//! directory's).

use crate::reads::B;
use cranelift_codegen::ir::{
    InstBuilder, Value,
    condcodes::IntCC,
    types::{I32, I64},
};
use rerail_blocks::atoms::{AtomsDirRoot, AtomsRoot, DirEntry};
use rerail_blocks::RelSpan;
use std::mem::{offset_of, size_of};

const DIR_N: i32 = offset_of!(AtomsDirRoot, n) as i32;
const DIR_ENTRIES: i32 = offset_of!(AtomsDirRoot, entries) as i32;
const E_FIRST: i32 = offset_of!(DirEntry, first) as i32;
const E_END: i32 = offset_of!(DirEntry, end) as i32;
const E_RUN: i32 = offset_of!(DirEntry, run) as i32;
const E_SIZE: i64 = size_of::<DirEntry>() as i64;
const R_FIRST: i32 = offset_of!(AtomsRoot, first) as i32;
const R_MASK: i32 = offset_of!(AtomsRoot, mask) as i32;
const R_ENDS: i32 = offset_of!(AtomsRoot, ends) as i32;
const R_TABLE: i32 = offset_of!(AtomsRoot, table) as i32;
const R_STRINGS: i32 = offset_of!(AtomsRoot, strings) as i32;
// The floor's `RelSpan` (decision 0686 flat 9): a 32-bit offset in its target's alignment, then a 32-bit length.
const _: () = assert!(size_of::<RelSpan<u8>>() == 8 && size_of::<DirEntry>() == 16);

/// No string: an id no run holds.
const NONE: i64 = u32::MAX as i64;

impl B<'_, '_> {
    /// The entry of the run holding `id` (a u32), and whether one does: the last whose first id is at most `id`, if
    /// `id` is below its end.
    fn atoms_entry(&mut self, id: Value) -> (Value, Value) {
        let n = self.word_at(I32, self.tape, DIR_N);
        let entries = self.follow_rel::<DirEntry>(self.tape, DIR_ENTRIES);
        let k = self.bisect(n, &mut |b, t| {
            let e = b.item(entries, t, E_SIZE);
            let first = b.word_at(I32, e, E_FIRST);
            b.f.ins().icmp(IntCC::UnsignedLessThanOrEqual, first, id)
        });
        let any = self.f.ins().icmp_imm(IntCC::NotEqual, k, 0);
        // The entry before `k` (the first entry's when there is none, read but not used).
        let one = self.c32(1);
        let before = self.f.ins().isub(k, one);
        let zero = self.c32(0);
        let before = self.f.ins().select(any, before, zero);
        let e = self.item(entries, before, E_SIZE);
        let end = self.word_at(I32, e, E_END);
        let below = self.f.ins().icmp(IntCC::UnsignedLessThan, id, end);
        let held = self.f.ins().band(any, below);
        (e, held)
    }

    /// Entry `k` of the directory.
    fn atoms_entry_at(&mut self, k: Value) -> Value {
        let entries = self.follow_rel::<DirEntry>(self.tape, DIR_ENTRIES);
        self.item(entries, k, E_SIZE)
    }

    /// The offsets in the run's strings (`t`, its root) where atom `id` begins and ends (u64s).
    fn atoms_bounds(&mut self, id: Value) -> (Value, Value) {
        let from = self.word_at(I64, self.tape, R_FIRST);
        let from = self.f.ins().ireduce(I32, from);
        let i = self.f.ins().isub(id, from);
        let ends = self.follow_rel::<u64>(self.tape, R_ENDS);
        let at = self.item(ends, i, 8);
        let end = self.word_at(I64, at, 0);
        let first = self.f.ins().icmp_imm(IntCC::Equal, i, 0);
        let start = self.either(I64, first, |b| b.c64(0), |b| b.word_at(I64, at, -8));
        (start, end)
    }
}

/// `atoms_run(dir, id)`: the reference of the run that holds atom `id` (its root's), 0 where none does (id 0's
/// empty string is in none).
pub fn atoms_run(b: &mut B<'_, '_>) -> Value {
    let id = b.arg(0);
    let (e, held) = b.atoms_entry(id);
    b.either(I64, held, |b| b.word_at(I64, e, E_RUN), |b| b.c64(0))
}

/// `atoms_runs(dir)`: how many runs the directory lists.
pub fn atoms_runs(b: &mut B<'_, '_>) -> Value {
    b.word_at(I32, b.tape, DIR_N)
}

/// `atoms_run_at(dir, k)`: run `k`'s reference (its root's).
pub fn atoms_run_at(b: &mut B<'_, '_>) -> Value {
    let k = b.arg(0);
    let e = b.atoms_entry_at(k);
    b.word_at(I64, e, E_RUN)
}

/// `atoms_run_ids(dir, k)`: run `k`'s ids, `first | end << 32`, which `atoms_find` keeps to.
pub fn atoms_run_ids(b: &mut B<'_, '_>) -> Value {
    let k = b.arg(0);
    let e = b.atoms_entry_at(k);
    b.word_at(I64, e, E_FIRST)
}

/// `atoms_len(run, id)`: the length of atom `id`'s string, in the run whose root is `t` (`atoms_run`'s, resolved):
/// `id` one of its ids.
pub fn atoms_len(b: &mut B<'_, '_>) -> Value {
    let id = b.arg(0);
    let (start, end) = b.atoms_bounds(id);
    let len = b.f.ins().isub(end, start);
    b.f.ins().ireduce(I32, len)
}

/// `atoms_at(run, id)`: the address of atom `id`'s string's first byte, in the run whose root is `t`: `id` one of its
/// ids.
pub fn atoms_at(b: &mut B<'_, '_>) -> Value {
    let id = b.arg(0);
    let (start, _) = b.atoms_bounds(id);
    let strings = b.follow_rel::<u8>(b.tape, R_STRINGS);
    b.f.ins().iadd(strings, start)
}

/// `atoms_find(run, h, len, k, ids)`: the `k`th atom (from 0) whose slot in the table of the run whose root is `t`,
/// probed from hash `h` (a u64) to the first empty slot, has `h`'s high half, whose id is one of `ids` (`first | end
/// << 32`, `atoms_run_ids`': one its block holds below them is another run's), and whose string is `len` bytes;
/// `u32::MAX` past the last. The caller compares each one's bytes with its string's and asks for the next on a
/// difference, then the next run: a string is one atom, so it stops at the first equal.
pub fn atoms_find(b: &mut B<'_, '_>) -> Value {
    let (h, len, want, ids) = (b.arg(0), b.arg(1), b.arg(2), b.arg(3));
    let first = b.f.ins().ireduce(I32, ids);
    let end = b.f.ins().ushr_imm(ids, 32);
    let end = b.f.ins().ireduce(I32, end);
    let tag = b.f.ins().band_imm(h, 0xFFFF_FFFF_0000_0000_u64 as i64);
    let table = b.follow_rel::<u64>(b.tape, R_TABLE);
    let mask = b.word_at(I64, b.tape, R_MASK);
    let slots = b.f.ins().iadd_imm(mask, 1);
    let start = b.f.ins().band(h, mask);
    let (probe, slot, taken, check, next_slot, done) = (b.f.create_block(), b.f.create_block(), b.f.create_block(), b.f.create_block(), b.f.create_block(), b.f.create_block());
    b.f.append_block_param(done, I32);
    let zero64 = b.c64(0);
    let zero = b.c32(0);
    // The probe `p` (of at most `slots`), at slot `i`, `seen` so far.
    b.f.append_block_param(probe, I64);
    b.f.append_block_param(probe, I64);
    b.f.append_block_param(probe, I32);
    b.f.ins().jump(probe, &[zero64.into(), start.into(), zero.into()]);
    b.f.switch_to_block(probe);
    let (p, i, seen) = (b.f.block_params(probe)[0], b.f.block_params(probe)[1], b.f.block_params(probe)[2]);
    let none = b.c32(NONE);
    let within = b.f.ins().icmp(IntCC::UnsignedLessThan, p, slots);
    b.f.ins().brif(within, slot, &[], done, &[none.into()]);
    b.f.switch_to_block(slot);
    let at = b.f.ins().ishl_imm(i, 3);
    let at = b.f.ins().iadd(table, at);
    let v = b.word_at(I64, at, 0);
    let empty = b.f.ins().icmp_imm(IntCC::Equal, v, 0);
    let none = b.c32(NONE);
    b.f.ins().brif(empty, done, &[none.into()], taken, &[]);
    b.f.switch_to_block(taken);
    let high = b.f.ins().band_imm(v, 0xFFFF_FFFF_0000_0000_u64 as i64);
    let same = b.f.ins().icmp(IntCC::Equal, high, tag);
    let id = b.f.ins().ireduce(I32, v);
    let id = b.f.ins().iadd_imm(id, -1);
    let lo = b.f.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, id, first);
    let hi = b.f.ins().icmp(IntCC::UnsignedLessThan, id, end);
    let own = b.f.ins().band(lo, hi);
    let own = b.f.ins().band(own, same);
    b.f.append_block_param(next_slot, I32);
    b.f.ins().brif(own, check, &[], next_slot, &[seen.into()]);
    b.f.switch_to_block(check);
    let (s0, s1) = b.atoms_bounds(id);
    let l = b.f.ins().isub(s1, s0);
    let l = b.f.ins().ireduce(I32, l);
    let long = b.f.ins().icmp(IntCC::Equal, l, len);
    let this = b.f.ins().icmp(IntCC::Equal, seen, want);
    let found = b.f.ins().band(long, this);
    let seen1 = b.f.ins().iadd_imm(seen, 1);
    let seen = b.f.ins().select(long, seen1, seen);
    let go_on = b.f.create_block();
    b.f.ins().brif(found, done, &[id.into()], go_on, &[]);
    b.f.switch_to_block(go_on);
    b.f.ins().jump(next_slot, &[seen.into()]);
    b.f.switch_to_block(next_slot);
    let seen = b.f.block_params(next_slot)[0];
    let p1 = b.f.ins().iadd_imm(p, 1);
    let i1 = b.f.ins().iadd_imm(i, 1);
    let i1 = b.f.ins().band(i1, mask);
    b.f.ins().jump(probe, &[p1.into(), i1.into(), seen.into()]);
    b.f.switch_to_block(done);
    b.f.block_params(done)[0]
}
