//! The kernels vectorized by hand using portable width-generic `rerail_simd` vectors (compiles to
//! NEON on AArch64, AVX2/AVX-512 on x86-64, and SIMD128 on WASM): the bar the Rust `rerail-ukl-vec`
//! writes is compared with across all architectures.

use crate::FINAL;
use rerail_simd::prelude::*;

type U32x8 = Simd<u32, 8>;
type U64x8 = Simd<u64, 8>;
type M32x8 = Mask<i32, 8>;

const LANES8: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// Lane `j`'s `u32` at `b + i[j]`.
#[inline(always)]
unsafe fn gather8(b: *const u32, i: U32x8) -> U32x8 {
    let idx = i.to_array();
    // SAFETY: caller guarantees every lane index is in bounds of `b`.
    U32x8::from_array(core::array::from_fn(|j| unsafe { *b.add(idx[j] as usize) }))
}

/// Lane `j`'s `x[j]` written to `b + i[j]`.
#[inline(always)]
unsafe fn scatter8(b: *mut u32, i: U32x8, x: U32x8) {
    let (idx, vals) = (i.to_array(), x.to_array());
    for j in 0..8 {
        // SAFETY: caller guarantees every lane index is in bounds of `b`.
        unsafe { *b.add(idx[j] as usize) = vals[j] };
    }
}

/// `nearest_jump` 8 cells at a time (`Simd<u32, 8>`), the rest one at a time. Each round the lanes
/// that go on read their target's state; the others read their own cell's, which is their state
/// (each cell is written by its own lane only), so the round's value is the load's in every lane.
/// Returns the most steps a cell took.
///
/// # Safety
///
/// `state` is `cells` cells, each a state of its set's block of `nodes` (`FINAL`, or a node under `nodes`).
pub unsafe fn nearest_jump(state: *mut u32, nodes: u32, cells: u32) -> u32 {
    unsafe {
        let lanes = U32x8::from_array(LANES8);
        let (fin, nv, zero, one) = (U32x8::splat(FINAL), U32x8::splat(nodes), U32x8::splat(0), U32x8::splat(1));
        let mut most = zero;
        let mut c0 = 0u32;
        while c0 + 8 <= cells {
            let p = state.add(c0 as usize);
            let cell = U32x8::splat(c0) + lanes;
            let mut v = U32x8::from_array(core::slice::from_raw_parts(p, 8).try_into().unwrap());
            let b = U32x8::from_array(core::array::from_fn(|j| (c0 + j as u32) / nodes * nodes));
            let mut s = zero;
            loop {
                let on: M32x8 = (v & fin).simd_eq(zero) & s.simd_lt(nv);
                if !on.any() {
                    break;
                }
                v = gather8(state, on.select(b + v, cell));
                s = on.select(s + one, s);
                core::ptr::copy_nonoverlapping(v.to_array().as_ptr(), p, 8);
            }
            most = most.simd_max(s);
            c0 += 8;
        }
        let mut most = most.reduce_max();
        for cell in c0..cells {
            let mut v = *state.add(cell as usize);
            let base = cell / nodes * nodes;
            let mut steps = 0;
            while v & FINAL == 0 && steps < nodes {
                v = *state.add((base + v) as usize);
                steps += 1;
                *state.add(cell as usize) = v;
            }
            most = most.max(steps);
        }
        most
    }
}

/// `nearest_jump` with threads in strided order: in each group of `block` cells (a multiple of 8),
/// lane `j` takes cells `j * block / 8 + k`, `k` in turn. Returns the most steps a cell took.
///
/// # Safety
///
/// As `nearest_jump`'s.
pub unsafe fn nearest_jump_strided(state: *mut u32, nodes: u32, cells: u32, block: u32) -> u32 {
    unsafe {
        let per = block / 8;
        let offsets = U32x8::from_array(LANES8) * U32x8::splat(per);
        let (fin, nv, zero, one) = (U32x8::splat(FINAL), U32x8::splat(nodes), U32x8::splat(0), U32x8::splat(1));
        let mut most = zero;
        let whole = cells / block * block;
        let mut g = 0u32;
        while g < whole {
            for k in 0..per {
                let cell = U32x8::splat(g + k) + offsets;
                let mut v = gather8(state, cell);
                let b = U32x8::from_array(core::array::from_fn(|j| (g + k + j as u32 * per) / nodes * nodes));
                let mut s = zero;
                loop {
                    let on: M32x8 = (v & fin).simd_eq(zero) & s.simd_lt(nv);
                    if !on.any() {
                        break;
                    }
                    v = gather8(state, on.select(b + v, cell));
                    s = on.select(s + one, s);
                    scatter8(state, cell, v);
                }
                most = most.simd_max(s);
            }
            g += block;
        }
        let mut most = most.reduce_max();
        for cell in whole..cells {
            let mut v = *state.add(cell as usize);
            let base = cell / nodes * nodes;
            let mut steps = 0;
            while v & FINAL == 0 && steps < nodes {
                v = *state.add((base + v) as usize);
                steps += 1;
                *state.add(cell as usize) = v;
            }
            most = most.max(steps);
        }
        most
    }
}

/// The slot reads of 8 lanes of a format 16 tape (`reads::f16::slot`): the constants of its slot array, made once.
struct Slots<'a> {
    t: &'a [u8],
    v: &'a rerail_clif::view::TapeView,
    w: u32,
    ones: u64,
    /// Lane `k`'s `w` bytes of a run of 8 slots, little-endian, in its 8 (255: a zero byte).
    ix: Simd<u8, 64>,
    /// The node before an escaped slot read last, and its value (siblings' walks meet at one checkpoint).
    memo: (u32, u64),
}

const F16_PART: u32 = rerail_clif::view::F16_PART;

impl<'a> Slots<'a> {
    fn new(t: &'a [u8], v: &'a rerail_clif::view::TapeView) -> Slots<'a> {
        let w = v.widths & 15;
        let mut ix = [255u8; 64];
        for k in 0..8 {
            for b in 0..w.min(8) {
                ix[8 * k as usize + b as usize] = (k * w + b) as u8;
            }
        }
        Slots { t, v, w, ones: if w >= 8 { u64::MAX } else { (1u64 << (8 * w)) - 1 }, ix: Simd::from_array(ix), memo: (u32::MAX, 0) }
    }

    /// The slots of the nodes `at` of the lanes `on` marks (the others' are any).
    #[inline(always)]
    unsafe fn read(&mut self, at: U32x8, on: M32x8, first: Option<u32>) -> U64x8 {
        let (t, v, w) = (self.t, self.v, self.w);
        unsafe {
            let base = t.as_ptr();
            let ones = U64x8::splat(self.ones);
            let run = first.and_then(|p| {
                let from = (p / F16_PART)
                    .wrapping_mul(v.stride)
                    .wrapping_add(v.columns[0])
                    .wrapping_add(v.nodes.wrapping_sub(p / F16_PART * F16_PART).min(F16_PART).wrapping_mul(v.columns[1]))
                    .wrapping_add(p % F16_PART * w) as usize;
                (p % F16_PART + 8 <= F16_PART && w <= 8 && from + 64 <= t.len()).then_some(from)
            });
            let mut s: U64x8 = if let Some(from) = run {
                let chunk: [u8; 64] = core::slice::from_raw_parts(base.add(from), 64).try_into().unwrap();
                let shuffled = Simd::<u8, 64>::from_array(chunk).swizzle_dyn(self.ix).to_array();
                U64x8::from_array(core::array::from_fn(|k| u64::from_le_bytes(shuffled[8 * k..8 * k + 8].try_into().unwrap())))
            } else {
                let (part, nodes) = (U32x8::splat(F16_PART), U32x8::splat(v.nodes));
                let b = at >> U32x8::splat(10);
                let rows = (nodes - (b << U32x8::splat(10))).simd_min(part);
                let col = U32x8::splat(v.columns[0]) + b * U32x8::splat(v.stride) + rows * U32x8::splat(v.columns[1]);
                let a = col + (at & U32x8::splat(F16_PART - 1)) * U32x8::splat(w);
                let a8 = a.to_array();
                let word = |p: u32| (base.add(p as usize) as *const u64).read_unaligned();
                if a.reduce_max() as usize + 8 <= t.len() {
                    U64x8::from_array(core::array::from_fn(|k| word(a8[k]))) & ones
                } else {
                    U64x8::from_array(core::array::from_fn(|k| if a8[k] as usize + 8 <= t.len() { word(a8[k]) } else { u64::MAX })) & ones
                }
            };
            // Escaped slots of live lanes: one compare of the 8, the rare case past it.
            let esc_bits = (s.simd_eq(ones).to_bitmask() & on.to_bitmask()) as u32;
            if esc_bits != 0 {
                let nodes = at.to_array();
                let mut need = core::array::from_fn::<u32, 8, _>(|k| if (esc_bits >> k) & 1 != 0 { u32::MAX } else { 0 });
                let mut s8 = s.to_array();
                let mut any = 0u32;
                for k in 0..8 {
                    if need[k] != 0 && nodes[k] == self.memo.0 {
                        s8[k] = self.memo.1;
                        need[k] = 0;
                    }
                    any |= need[k];
                }
                if any != 0 {
                    let side = side8(t, v, 1, &nodes, &need);
                    for k in 0..8 {
                        if need[k] != 0 {
                            s8[k] = side[k];
                            self.memo = (nodes[k], side[k]);
                        }
                    }
                }
                s = U64x8::from_array(s8);
            }
            s
        }
    }
}

/// A slot's low two bits and its step (`s >> 2`), of each of 8 lanes' values.
#[inline(always)]
fn split8(s: U64x8) -> (U32x8, U32x8) {
    let f: U32x8 = s.cast::<u32>() & U32x8::splat(3);
    let st: U32x8 = (s >> U64x8::splat(2)).cast::<u32>();
    (f, st)
}

/// Format 16's parent read (`reads::f16::parent`, `clif_f16_parent`) of every node of a tape,
/// 8 nodes at a time (`Simd<u32, 8>`).
///
/// # Safety
///
/// `v` is the view of the format 16 tape `t`, and `out` holds its nodes.
pub unsafe fn parent_all(t: &[u8], v: &rerail_clif::view::TapeView, out: &mut [u32]) {
    use rerail_tape_format::reads::f16::parent;
    const NONE: u32 = u32::MAX;
    unsafe {
        let n = v.nodes;
        let mut slots = Slots::new(t, v);
        let lanes = U32x8::from_array(LANES8);
        let (zero, one, two) = (U32x8::splat(0), U32x8::splat(1), U32x8::splat(2));
        let mut c = 0u32;
        while c + 8 <= n {
            let mut j = U32x8::splat(c) + lanes;
            let mut res = U32x8::splat(NONE);
            let mut on = j.simd_ne(zero);
            let mut first = c.checked_sub(1);
            loop {
                if !on.any() {
                    break;
                }
                let before = on.select(j - one, zero);
                let (f, st) = split8(slots.read(before, on, first.take()));
                let found = on & (f & one).simd_eq(zero);
                res = found.select(before, res);
                let mut go = on & !found;
                let past = go & (st - one).simd_ge(j);
                go &= !past;
                j = go.select(j - st, j);
                let up = go & (f & two).simd_ne(zero);
                res = up.select(j, res);
                go &= !up;
                on = go & j.simd_ne(zero);
            }
            core::ptr::copy_nonoverlapping(res.to_array().as_ptr(), out.as_mut_ptr().add(c as usize), 8);
            c += 8;
        }
        for i in c..n {
            out[i as usize] = parent(t, v, i);
        }
    }
}

/// 8 lanes' `x[link]`: a 32-byte table lookup of the lanes' bytes (`Simd::<u8, 32>::swizzle_dyn`).
#[inline(always)]
fn take8(x: U32x8, link: U32x8) -> U32x8 {
    let bytes = x.to_array();
    let mut tb = [0u8; 32];
    for k in 0..8 {
        tb[4 * k..4 * k + 4].copy_from_slice(&bytes[k].to_le_bytes());
    }
    let idx_u32 = (link * U32x8::splat(0x0404_0404) + U32x8::splat(0x0302_0100)).to_array();
    let mut ix = [0u8; 32];
    for k in 0..8 {
        ix[4 * k..4 * k + 4].copy_from_slice(&idx_u32[k].to_le_bytes());
    }
    let out = Simd::<u8, 32>::from_array(tb).swizzle_dyn(Simd::from_array(ix)).to_array();
    U32x8::from_array(core::array::from_fn(|k| u32::from_le_bytes(out[4 * k..4 * k + 4].try_into().unwrap())))
}

/// Every node's parent in one pass from one slot read a node and the answers before it, with
/// 3-round in-register pointer jumping over each chunk of 8 lanes.
///
/// # Safety
///
/// As `parent_all`'s.
pub unsafe fn parent_all_scan(t: &[u8], v: &rerail_clif::view::TapeView, out: &mut [u32]) {
    const NONE: u32 = u32::MAX;
    let n = v.nodes;
    assert!(out.len() >= n as usize, "parent_all_scan: an out shorter than the tape's nodes");
    unsafe {
        let mut slots = Slots::new(t, v);
        let lanes = U32x8::from_array(LANES8);
        let (zero, one, two, nv) = (U32x8::splat(0), U32x8::splat(1), U32x8::splat(2), U32x8::splat(n));
        let mut c = 0u32;
        while c < n {
            let cv = U32x8::splat(c);
            let i = cv + lanes;
            let live = i.simd_lt(nv);
            let on = live & i.simd_ne(zero);
            let before = on.select(i - one, zero);
            let whole = c + 8 <= n;
            let (f, st) = split8(slots.read(before, on, c.checked_sub(1).filter(|_| whole)));
            let mut res = U32x8::splat(NONE);
            let mut link = lanes;
            let found = on & (f & one).simd_eq(zero);
            res = found.select(before, res);
            let mut go = on & !found;
            go &= !(st - one).simd_ge(i);
            let jp = i - st;
            let up = go & (f & two).simd_ne(zero);
            res = up.select(jp, res);
            go = (go & !up) & jp.simd_ne(zero);
            let inside = go & jp.simd_ge(cv);
            link = inside.select(jp - cv, link);
            let mut wait = inside;
            let out_of = go & !inside;
            if out_of.any() {
                let sib = jp.to_array();
                let mut r8 = res.to_array();
                let mut bits = out_of.to_bitmask() as u32;
                while bits != 0 {
                    let k = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    r8[k] = *out.get_unchecked(sib[k] as usize);
                }
                res = U32x8::from_array(r8);
            }
            if wait.any() {
                for _ in 0..3 {
                    let r2 = take8(res, link);
                    let w2_u32 = take8(wait.select(U32x8::splat(u32::MAX), zero), link);
                    let l2 = take8(link, link);
                    res = wait.select(r2, res);
                    link = wait.select(l2, link);
                    wait &= w2_u32.simd_ne(zero);
                }
                debug_assert!(!wait.any());
            }
            if whole {
                core::ptr::copy_nonoverlapping(res.to_array().as_ptr(), out.as_mut_ptr().add(c as usize), 8);
            } else {
                let r8 = res.to_array();
                out[c as usize..n as usize].copy_from_slice(&r8[..(n - c) as usize]);
            }
            c += 8;
        }
    }
}

/// Side list `k`'s values (`reads::f16`'s `side`) of the nodes `i` of the lanes `need` marks, the others 0.
#[inline(never)]
unsafe fn side8(t: &[u8], v: &rerail_clif::view::TapeView, k: usize, i: &[u32; 8], need: &[u32; 8]) -> [u64; 8] {
    use rerail_clif::view::{F16_BLOCK as BLOCK, F16_PART as PART, F16_SUB as SUB};
    let at = |base: u32, off: u32, n: usize| -> &[u8] {
        let from = base as usize + off as usize;
        t.get(from..from + n).unwrap_or_else(|| panic!("format 16: a read past the tape's end"))
    };
    let u16_at = |base, off| u32::from(u16::from_le_bytes(at(base, off, 2).try_into().unwrap()));
    let u32_at = |base, off| u32::from_le_bytes(at(base, off, 4).try_into().unwrap());
    let (list, parts) = (v.side[k], v.parts[k]);
    let blocks = v.nodes.wrapping_add(BLOCK - 1) / BLOCK;
    let vw = (v.widths >> (16 + 4 * k)) & 15;
    let m = if vw >= 8 { u64::MAX } else { (1u64 << (8 * vw)) - 1 };
    let iota = Simd::<u8, 64>::from_array(core::array::from_fn(|j| j as u8));
    let mut out = [0u64; 8];
    for l in 0..8 {
        if need[l] == 0 {
            continue;
        }
        let p = i[l] / PART;
        let start = u32_at(parts, p * 4);
        let limit = u32_at(parts, p * 4 + 4);
        let nsub = SUB.min(blocks.wrapping_sub(p * SUB));
        let j = (i[l] / BLOCK) % SUB;
        let lo = if j == 0 { 0 } else { u16_at(list, start.wrapping_add((j - 1) * 2).min(limit)) };
        let hi = u16_at(list, start.wrapping_add(j * 2).min(limit));
        let offsets = start.wrapping_add(nsub.wrapping_mul(2));
        let count = u16_at(list, start.wrapping_add(nsub.wrapping_sub(1).wrapping_mul(2)).min(limit));
        let len = hi.saturating_sub(lo);
        let from = list as usize + offsets as usize + lo as usize;
        if offsets.wrapping_add(hi) > limit || from + len.next_multiple_of(64) as usize > t.len() {
            out[l] = rerail_tape_format::reads::f16::slot(t, v, i[l]);
            continue;
        }
        // Compare 64 bytes at a time via portable `Simd<u8, 64>` and popcnt the mask.
        let mut below = 0u32;
        let low = Simd::<u8, 64>::splat((i[l] % BLOCK) as u8);
        let mut q = 0;
        while q < len {
            let keys = Simd::<u8, 64>::from_slice(&t[from + q as usize..from + q as usize + 64]);
            let inside = iota.simd_lt(Simd::splat((len - q).min(64) as u8));
            below += (keys.simd_lt(low) & inside).to_bitmask().count_ones();
            q += 64;
        }
        let a = offsets.wrapping_add(count).wrapping_add((lo + below).wrapping_mul(vw)).min(limit);
        out[l] = u64::from_le_bytes(at(list, a, 8).try_into().unwrap()) & m;
    }
    out
}

/// Every node's slot (`reads::f16::slot`) by the 8-lane reader: its runs, its gathers, its side-list count search.
///
/// # Safety
///
/// As `parent_all`'s; `out` holds the tape's nodes.
pub unsafe fn slots_all(t: &[u8], v: &rerail_clif::view::TapeView, out: &mut [u64]) {
    let n = v.nodes;
    unsafe {
        let mut slots = Slots::new(t, v);
        let lanes = U32x8::from_array(LANES8);
        let (zero, nv) = (U32x8::splat(0), U32x8::splat(n));
        let mut c = 0;
        while c < n {
            let at = U32x8::splat(c) + lanes;
            let on = at.simd_lt(nv);
            let at = on.select(at, zero);
            let s = slots.read(at, on, (c + 8 <= n).then_some(c)).to_array();
            let k = (n - c).min(8) as usize;
            out[c as usize..c as usize + k].copy_from_slice(&s[..k]);
            c += 8;
        }
    }
}
