//! A projection's numbering's reads as CLIF functions, written once (decision 0353 step 2): what the host's `Ranks`
//! and `granules::Table` answer, for the kernels (the UKL backend: `<ukl/reads/ids.h>`) and the JIT. The host's are
//! written directly (`ids::Numbering::is`, …; decision 0536), held equal to these by the facts crate's tests.
//!
//! A read takes the descriptor's address (`ids::Numbering`) and reaches each column through its run, `off` bytes from
//! the run's own address (a relation's reads' family: every load aligned, a word of the block). An item is a numbered
//! node (0), a token (1) or a node under a field (2); a number is an item's rank among its kind.
//!
//! - `num_is`, `num_rank`, `num_select`: the rank index's bit, rank and select.

use crate::ids::{WORDS, at};
use crate::reads::{B, NONE};
use cranelift_codegen::ir::{
    InstBuilder, Value,
    condcodes::IntCC,
    types::{I32, I64},
};


impl B<'_, '_> {
    /// The address of the items of the run at `run` (an address).
    fn items_at(&mut self, run: Value) -> Value {
        let off = self.word_at(I64, run, at::RUN_OFF);
        self.f.ins().iadd(run, off)
    }
    /// The run at descriptor offset `at` plus `k` runs' (`k` a u32): its items' address.
    fn run_k(&mut self, offset: i32, k: Value) -> Value {
        let base = self.f.ins().iadd_imm(self.tape, i64::from(offset));
        let run = self.item(base, k, i64::from(at::RUN));
        self.items_at(run)
    }
    /// The u32 at index `i` of the u32s at `items`.
    fn u32_of(&mut self, items: Value, i: Value) -> Value {
        let p = self.item(items, i, 4);
        self.word_at(I32, p, 0)
    }
    /// The descriptor's u32 at `offset`.
    fn field(&mut self, offset: i32) -> Value {
        self.word_at(I32, self.tape, offset)
    }
    /// The length of the descriptor's run at `offset`, as a u32.
    fn run_len(&mut self, offset: i32) -> Value {
        let len = self.word_at(I64, self.tape, offset + at::RUN_LEN);
        self.f.ins().ireduce(I32, len)
    }
    /// Word `w` of rank group `g` (both u32s).
    fn group_word(&mut self, g: Value, w: Value) -> Value {
        let groups = self.follow(self.tape, at::GROUPS);
        let group = self.item(groups, g, 8 * i64::from(WORDS));
        let word = self.item(group, w, 8);
        self.word_at(I64, word, 0)
    }
    /// `item`'s count before group `g`: word 3's low or high half (nodes, tokens), word 4's low (fielded).
    fn before(&mut self, g: Value, item: Value) -> Value {
        let half = self.f.ins().ushr_imm(item, 1);
        let w = self.f.ins().iadd_imm(half, i64::from(super::ids::ITEMS));
        let word = self.group_word(g, w);
        let odd = self.f.ins().band_imm(item, 1);
        let shift = self.f.ins().imul_imm(odd, 32);
        let shift = self.f.ins().uextend(I64, shift);
        let v = self.f.ins().ushr(word, shift);
        self.f.ins().ireduce(I32, v)
    }
    /// `item`'s count.
    fn count_of(&mut self, item: Value) -> Value {
        let p = self.item(self.tape, item, 4);
        self.word_at(I32, p, at::COUNT)
    }
    /// The first `i` in `0..n` (u32s) for which `below(i)` is false, `below` true before it and false from it.
    pub(crate) fn bisect(&mut self, n: Value, below: &mut dyn FnMut(&mut Self, Value) -> Value) -> Value {
        let zero = self.c32(0);
        self.bisect_in(zero, n, below)
    }
    /// `bisect` within `lo..hi`: the first `i` there for which `below(i)` is false (`hi` where none is).
    fn bisect_in(&mut self, lo: Value, hi: Value, below: &mut dyn FnMut(&mut Self, Value) -> Value) -> Value {
        let (head, body, done) = (self.f.create_block(), self.f.create_block(), self.f.create_block());
        self.f.append_block_param(head, I32);
        self.f.append_block_param(head, I32);
        self.f.append_block_param(done, I32);
        self.f.ins().jump(head, &[lo.into(), hi.into()]);
        self.f.switch_to_block(head);
        let (lo, hi) = (self.f.block_params(head)[0], self.f.block_params(head)[1]);
        let more = self.f.ins().icmp(IntCC::UnsignedLessThan, lo, hi);
        self.f.ins().brif(more, body, &[], done, &[lo.into()]);
        self.f.switch_to_block(body);
        let sum = self.f.ins().iadd(lo, hi);
        let middle = self.f.ins().ushr_imm(sum, 1);
        let yes = below(self, middle);
        let next = self.f.ins().iadd_imm(middle, 1);
        let lo = self.f.ins().select(yes, next, lo);
        let hi = self.f.ins().select(yes, hi, middle);
        self.f.ins().jump(head, &[lo.into(), hi.into()]);
        self.f.switch_to_block(done);
        self.f.block_params(done)[0]
    }
}

/// The position of `m`'s set bit `k` (a u64 and a u32; `k` below its popcount): the byte by the bytes' running
/// popcounts, then the bit within it (`ranks::select64`).
fn select64(b: &mut B<'_, '_>, m: Value, k: Value) -> Value {
    const ONES: i64 = 0x0101_0101_0101_0101;
    let half = b.f.ins().ushr_imm(m, 1);
    let half = b.f.ins().band_imm(half, 0x5555_5555_5555_5555);
    let x = b.f.ins().isub(m, half);
    let lo = b.f.ins().band_imm(x, 0x3333_3333_3333_3333);
    let hi = b.f.ins().ushr_imm(x, 2);
    let hi = b.f.ins().band_imm(hi, 0x3333_3333_3333_3333);
    let x = b.f.ins().iadd(lo, hi);
    let shifted = b.f.ins().ushr_imm(x, 4);
    let x = b.f.ins().iadd(x, shifted);
    let x = b.f.ins().band_imm(x, 0x0f0f_0f0f_0f0f_0f0f);
    // Byte b of `sums`: the set bits of bytes 0..=b.
    let sums = b.f.ins().imul_imm(x, ONES);
    // The bytes whose running count is at most `k` come before the bit's byte: one high bit for each.
    let k64 = b.f.ins().uextend(I64, k);
    let k8 = b.f.ins().imul_imm(k64, ONES);
    let high = b.f.ins().bor_imm(k8, 0x8080_8080_8080_8080_u64 as i64);
    let le = b.f.ins().isub(high, sums);
    let le = b.f.ins().band_imm(le, 0x8080_8080_8080_8080_u64 as i64);
    let byte = b.f.ins().popcnt(le);
    let first = b.f.ins().icmp_imm(IntCC::Equal, byte, 0);
    let prev = b.f.ins().iadd_imm(byte, -1);
    let prev = b.f.ins().imul_imm(prev, 8);
    let before = b.f.ins().ushr(sums, prev);
    let before = b.f.ins().band_imm(before, 0xff);
    let zero = b.c64(0);
    let before = b.f.ins().select(first, zero, before);
    let at = b.f.ins().imul_imm(byte, 8);
    let bits = b.f.ins().ushr(m, at);
    let bits = b.f.ins().band_imm(bits, 0xff);
    // Clear the byte's lower set bits: at most 7.
    let left = b.f.ins().isub(k64, before);
    let (head, body, done) = (b.f.create_block(), b.f.create_block(), b.f.create_block());
    b.f.append_block_param(head, I64);
    b.f.append_block_param(head, I64);
    b.f.append_block_param(done, I64);
    b.f.ins().jump(head, &[bits.into(), left.into()]);
    b.f.switch_to_block(head);
    let (bits, left) = (b.f.block_params(head)[0], b.f.block_params(head)[1]);
    let more = b.f.ins().icmp_imm(IntCC::NotEqual, left, 0);
    b.f.ins().brif(more, body, &[], done, &[bits.into()]);
    b.f.switch_to_block(body);
    let less = b.f.ins().iadd_imm(bits, -1);
    let bits = b.f.ins().band(bits, less);
    let left = b.f.ins().iadd_imm(left, -1);
    b.f.ins().jump(head, &[bits.into(), left.into()]);
    b.f.switch_to_block(done);
    let bits = b.f.block_params(done)[0];
    let bit = b.f.ins().ctz(bits);
    let p = b.f.ins().iadd(at, bit);
    b.f.ins().ireduce(I32, p)
}

/// `num_is(item, x)`: whether tape node `x` is a numbered `item` (1 or 0).
pub fn is(b: &mut B<'_, '_>) -> Value {
    let (item, x) = (b.arg(0), b.arg(1));
    let gx = b.f.ins().ushr_imm(x, 6);
    let first = b.field(at::FIRST);
    let len = b.run_len(at::GROUPS);
    let g = b.f.ins().isub(gx, first);
    let after = b.f.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, gx, first);
    let inside = b.f.ins().icmp(IntCC::UnsignedLessThan, g, len);
    let ok = b.f.ins().band(after, inside);
    b.either(
        I32,
        ok,
        |b| {
            let bits = b.group_word(g, item);
            let bit = b.f.ins().band_imm(x, 63);
            let bit = b.f.ins().uextend(I64, bit);
            let v = b.f.ins().ushr(bits, bit);
            let v = b.f.ins().band_imm(v, 1);
            b.f.ins().ireduce(I32, v)
        },
        |b| b.c32(0),
    )
}

/// `num_rank(item, x)`: the numbered `item`s before tape node `x`.
pub fn rank(b: &mut B<'_, '_>) -> Value {
    let (item, x) = (b.arg(0), b.arg(1));
    let gx = b.f.ins().ushr_imm(x, 6);
    let first = b.field(at::FIRST);
    let below = b.f.ins().icmp(IntCC::UnsignedLessThan, gx, first);
    b.either(
        I32,
        below,
        |b| b.c32(0),
        |b| {
            let g = b.f.ins().isub(gx, first);
            let len = b.run_len(at::GROUPS);
            let past = b.f.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, g, len);
            b.either(
                I32,
                past,
                |b| b.count_of(item),
                |b| {
                    let before = b.before(g, item);
                    let bits = b.group_word(g, item);
                    let bit = b.f.ins().band_imm(x, 63);
                    let bit = b.f.ins().uextend(I64, bit);
                    let one = b.c64(1);
                    let mask = b.f.ins().ishl(one, bit);
                    let mask = b.f.ins().iadd_imm(mask, -1);
                    let lower = b.f.ins().band(bits, mask);
                    let n = b.f.ins().popcnt(lower);
                    let n = b.f.ins().ireduce(I32, n);
                    b.f.ins().iadd(before, n)
                },
            )
        },
    )
}

/// `num_select(item, r)`: the tape node of `item` number `r` (`NONE` past the last): its sample's group, forward.
pub fn select(b: &mut B<'_, '_>) -> Value {
    let (item, r) = (b.arg(0), b.arg(1));
    let count = b.count_of(item);
    let past = b.f.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, r, count);
    b.either(
        I32,
        past,
        |b| b.c32(NONE),
        |b| {
            let samples = b.run_k(at::SAMPLES, item);
            let s = b.f.ins().ushr_imm(r, i64::from(crate::ids::SAMPLE.trailing_zeros()));
            let g0 = b.u32_of(samples, s);
            let (head, done) = (b.f.create_block(), b.f.create_block());
            b.f.append_block_param(head, I32);
            b.f.append_block_param(done, I32);
            b.f.append_block_param(done, I32);
            b.f.append_block_param(done, I64);
            b.f.ins().jump(head, &[g0.into()]);
            b.f.switch_to_block(head);
            let g = b.f.block_params(head)[0];
            let m = b.group_word(g, item);
            let before = b.before(g, item);
            let k = b.f.ins().isub(r, before);
            let n = b.f.ins().popcnt(m);
            let n = b.f.ins().ireduce(I32, n);
            let here = b.f.ins().icmp(IntCC::UnsignedLessThan, k, n);
            let next = b.f.ins().iadd_imm(g, 1);
            let on = b.f.create_block();
            b.f.ins().brif(here, done, &[g.into(), k.into(), m.into()], on, &[]);
            b.f.switch_to_block(on);
            b.f.ins().jump(head, &[next.into()]);
            b.f.switch_to_block(done);
            let (g, k, m) = (b.f.block_params(done)[0], b.f.block_params(done)[1], b.f.block_params(done)[2]);
            let first = b.field(at::FIRST);
            let group = b.f.ins().iadd(first, g);
            let base = b.f.ins().imul_imm(group, 64);
            let bit = select64(b, m, k);
            b.f.ins().iadd(base, bit)
        },
    )
}

