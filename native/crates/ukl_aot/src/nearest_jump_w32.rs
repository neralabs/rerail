//! `nearest_jump` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = x[j] as u64 | (x[j + 32] as u64) << 32; j += 1; }
	_o
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	let mut _o = [0u32; 64];
	let mut j = 0usize;
	while j < 32 { _o[j] = a[j] as u32; _o[j + 32] = (a[j] >> 32) as u32; j += 1; }
	regs16(_o)
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<8>, s: u64) -> [u64; 32] {
	let i = words8(i);
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((i[j] as u64).wrapping_mul(s)); j += 1; }
	_o
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned(); j += 1; }
	r64(_o)
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<16>) {
	let a = l64(v);
	for j in 0..32 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<16> {
	let mut _o = [0u64; 32];
	let mut j = 0usize;
	while j < 32 { _o[j] = b.wrapping_add((j as u64).wrapping_mul(s)); j += 1; }
	r64(_o)
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 32 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::copy((f as usize).wrapping_add(j.wrapping_mul(n)) as *const u8, (t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, n);
			b &= b - 1;
		}
	}
}
/// Lanes' places a block (`cpyb`) zeroed.
#[inline(always)]
unsafe fn zrob(t: u64, k: &R<8>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 32 * n);
	} else {
		let mut b = bits(k);
		while b != 0 {
			let j = b.trailing_zeros() as usize;
			core::ptr::write_bytes((t as usize).wrapping_add(j.wrapping_mul(n)) as *mut u8, 0, n);
			b &= b - 1;
		}
	}
}
/// A thread's frames for a kernel's entry, at least `need` bytes: one buffer for every kernel (an entry runs no other).
#[inline(never)]
unsafe fn scratch(need: usize) -> *mut u8 {
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	})
}

/// Woven places (`weave`): lane `j`'s `n` bytes word by word, its word at byte `c` at `t + 32 c + 4 j`, from
/// `f`'s: each word's lanes a run, the lanes of `k` its, the others' as they were.
unsafe fn cpyw(t: u64, f: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let (s, d) = ((f as usize + 32 * c) as *const u32, (t as usize + 32 * c) as *mut u32);
		let a: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(s.add(4 * r)); r += 1; } R(_o) };
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, a, o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places zeroed (`cpyw`).
unsafe fn zrow(t: u64, k: &R<8>, n: usize) {
	for c in (0..n).step_by(4) {
		let d = (t as usize + 32 * c) as *mut u32;
		let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(d.add(4 * r)); r += 1; } R(_o) };
		let v: R<8> = bsl_r(*k, R([vdupq_n_u32(0); 8]), o);
		for r in 0..8 {
			vst1q_u32(d.add(4 * r), v.0[r]);
		}
	}
}
/// Woven places at each lane's own address (`cpyw`).
#[inline(always)]
unsafe fn cpywg(t: [u64; 32], f: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::copy((f[j] as usize + 32 * c) as *const u8, (t[j] as usize + 32 * c) as *mut u8, 4);
			}
		}
	}
}
#[inline(always)]
unsafe fn zrowg(t: [u64; 32], k: &R<8>, n: usize) {
	let b = bits(k);
	for j in 0..32 {
		if b >> j & 1 != 0 {
			for c in (0..n).step_by(4) {
				core::ptr::write_bytes((t[j] as usize + 32 * c) as *mut u8, 0, 4);
			}
		}
	}
}
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's, a pointer)`, each
/// lane's at its place and the lane times its bytes, else once, in the first lane's. A pointer is the host's `usize`
/// widened to the device's 8 bytes (wasm32's 4-byte pointers; elsewhere the same 8 bytes).
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool, bool)]) {
	for &(j, off, n, each, ptr) in at {
		let a = argv.wrapping_add(j).read_unaligned();
		let wide = if ptr { (a as *const usize).read_unaligned() as u64 } else { 0 };
		let s = if ptr { &wide as *const u64 as *const u8 } else { a };
		if each {
			for lane in 0..32 {
				core::ptr::copy(s, fp.add(off + lane * n), n);
			}
		} else {
			core::ptr::copy(s, fp.add(off), n);
		}
	}
}
/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
	pub(super) l: &'a Launch,
	pub(super) lid0: u32,
	pub(super) fp: *mut u8,
	pub(super) tg: *mut u8,
	pub(super) argv: *const *const u8,
}

/// `nearest_jump`'s chunk of some lanes.
unsafe fn b0_nearest_jump_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<8>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v57: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v71: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v79: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v92: R<8>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as u64);
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = (((v4 as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cge_r(v45, splat(v13 as u32));
	v48 = and_r(v1, v47);
	v49 = bic_r(v1, v48);
	v50 = any(&v49);
	if v50 {
		v54 = add64(splat64(v2 as u64), mul64(cat_w(v45, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v55 = { let mut b = bits(&v49); let mut o = [0; 32]; if b != 0 { let _ix = words8(v45); let _ab: u64 = 0u64.wrapping_add((v2 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
		v57 = mul_r(({ let w0 = words8(v45); let w1 = words8(splat(v14 as u32)); let mut _o = [0u32; 32]; let mut _m = bits(&v49); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs8(_o) }), splat(v14 as u32));
		(v60, v61, v62) = (v49, v55, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v63 = any(&v60);
				if v63 {
					v71 = ceq_r(and_r(v61, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v74 = and_r(v71, clt_r(v62, splat(v14 as u32)));
					v75 = and_r(v60, v74);
					v76 = any(&v75);
					if v76 {
						v79 = add_r(v57, v61);
						v83 = { let mut b = bits(&v75); let mut o = [0; 32]; if b != 0 { let _ix = words8(v79); let _ab: u64 = 0u64.wrapping_add((v2 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
						v84 = bsl_r(v75, v83, v61);
						v86 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v62);
						{ let mut b = bits(&v75); if b != 0 { let _ix = words8(v45); let _ab: u64 = 0u64.wrapping_add((v2 as u64)); let xs = words8(v84);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
						v88 = bic_r(v75, v48);
						(v60, v61, v62) = (v88, v84, v86);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v66 = cgt_r(v62, splat(0u32 as u32));
			v67 = and_r(v49, v66);
			v68 = any(&v67);
			if v68 {
				{ let b = bits(&v67); let xs = words8(v62); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v3.wrapping_add(0u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// `nearest_jump`'s chunk of every lane.
unsafe fn b0_nearest_jump_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<8>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: R<16>;
	let mut v54: R<8>;
	let mut v56: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: bool;
	let mut v70: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v78: R<8>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: bool;
	let mut v91: R<8>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 8]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as u64);
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = (((v4 as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cge_r(v45, splat(v13 as u32));
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v53 = add64(splat64(v2 as u64), mul64(cat_w(v45, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
		v54 = { let mut b = bits(&v48); let mut o = [0; 32]; if b != 0 { let _ix = words8(v45); let _ab: u64 = 0u64.wrapping_add((v2 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
		v56 = mul_r(({ let w0 = words8(v45); let w1 = words8(splat(v14 as u32)); let mut _o = [0u32; 32]; let mut _m = bits(&v48); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs8(_o) }), splat(v14 as u32));
		(v59, v60, v61) = (v48, v54, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v62 = any(&v59);
				if v62 {
					v70 = ceq_r(and_r(v60, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v73 = and_r(v70, clt_r(v61, splat(v14 as u32)));
					v74 = and_r(v59, v73);
					v75 = any(&v74);
					if v75 {
						v78 = add_r(v56, v60);
						v82 = { let mut b = bits(&v74); let mut o = [0; 32]; if b != 0 { let _ix = words8(v78); let _ab: u64 = 0u64.wrapping_add((v2 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs8(o) };
						v83 = bsl_r(v74, v82, v60);
						v85 = bsl_r(v74, add_r(v61, splat(1u32 as u32)), v61);
						{ let mut b = bits(&v74); if b != 0 { let _ix = words8(v45); let _ab: u64 = 0u64.wrapping_add((v2 as u64)); let xs = words8(v83);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
						v87 = bic_r(v74, v47);
						(v59, v60, v61) = (v87, v83, v85);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v65 = cgt_r(v61, splat(0u32 as u32));
			v66 = and_r(v48, v65);
			v67 = any(&v66);
			if v67 {
				{ let b = bits(&v66); let xs = words8(v61); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v3.wrapping_add(0u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn nearest_jump_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = core::ptr::null_mut();
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_nearest_jump_f(cx);
		} else {
			b0_nearest_jump_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
