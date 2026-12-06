//! `parent_link` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `parent_link`'s chunk of some lanes.
unsafe fn b0_parent_link_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<16>;
	let mut v54: R<8>;
	let mut v57: R<8>;
	let mut v58: u32;
	let mut v59: R<8>;
	let mut v60: bool;
	let mut v75: bool;
	let mut v62: R<8>;
	let mut v79: R<8>;
	let mut v82: R<8>;
	let mut v63: R<8>;
	let mut v66: R<8>;
	let mut v67: R<16>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v106: u64;
	let mut v91: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v101: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = (((v3 as u64)) as *const u32).read_unaligned();
		if ((v4 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v4.wrapping_add((((v5 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v4.wrapping_add((((v5.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v4.wrapping_add((((v5.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v13 as u32));
	v47 = and_r(v0, v46);
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
		v54 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v48, v44), 4);
		(v57, v58, v59) = (v48, 0u32, v54);
		'l12: loop {
			'b17: {
				v60 = any(&v57);
				if v60 {
					'b18: {
						v75 = (v58 < 7u32);
						if v75 {
							v79 = bsl_r(v57, cne_r(v59, splat(4294967295u32 as u32)), splat(if v75 { u32::MAX } else { 0 }));
							v82 = v79;
							break 'b18;
						} else {
							v82 = splat(if v75 { u32::MAX } else { 0 });
							break 'b18;
						}
					}
					v86 = and_r(v82, cne_r(and_r(v59, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v87 = and_r(v57, v86);
					v88 = any(&v87);
					if v88 {
						v91 = and_r(v59, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v95 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v87, v91), 4);
						v96 = bsl_r(v87, v95, v59);
						v97 = bic_r(v87, v47);
						v98 = any(&v97);
						if v98 {
							v101 = v58.wrapping_add(1u32);
							(v57, v58, v59) = (v97, v101, v96);
							continue 'l12;
						} else {
							v62 = v96;
							break 'b17;
						}
					} else {
						v62 = v59;
						break 'b17;
					}
				} else {
					v62 = v59;
					break 'b17;
				}
			}
			v63 = cne_r(v62, splat(4294967295u32 as u32));
			v66 = and_r(v63, cne_r(and_r(v62, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v67 = add64(splat64(v2 as u64), v52);
			v68 = v66;
			v69 = bic_r(v48, v68);
			stj_u32(v48, bsl_r(v69, v62, splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v72 = and_r(v48, v68);
			v73 = any(&v72);
			if v73 {
				v106 = v2.wrapping_add((((v13 as u64)).wrapping_mul(4u64)));
				(((v106 as u64)) as *mut u32).write_unaligned((words8(add_r(v44, splat(1u32 as u32)))[last(&v72)] as u32));
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// `parent_link`'s chunk of every lane.
unsafe fn b0_parent_link_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<16>;
	let mut v53: R<8>;
	let mut v56: R<8>;
	let mut v57: u32;
	let mut v58: R<8>;
	let mut v59: bool;
	let mut v74: bool;
	let mut v61: R<8>;
	let mut v78: R<8>;
	let mut v81: R<8>;
	let mut v62: R<8>;
	let mut v65: R<8>;
	let mut v66: R<16>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v71: R<8>;
	let mut v72: bool;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: bool;
	let mut v105: u64;
	let mut v90: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v100: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 8]);
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = (((v3 as u64)) as *const u32).read_unaligned();
		if ((v4 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v4.wrapping_add((((v5 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v4.wrapping_add((((v5.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v4.wrapping_add((((v5.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v13 as u32));
	v47 = bic_r(v0, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
		v53 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v47, v44), 4);
		(v56, v57, v58) = (v47, 0u32, v53);
		'l12: loop {
			'b17: {
				v59 = any(&v56);
				if v59 {
					'b18: {
						v74 = (v57 < 7u32);
						if v74 {
							v78 = bsl_r(v56, cne_r(v58, splat(4294967295u32 as u32)), splat(if v74 { u32::MAX } else { 0 }));
							v81 = v78;
							break 'b18;
						} else {
							v81 = splat(if v74 { u32::MAX } else { 0 });
							break 'b18;
						}
					}
					v85 = and_r(v81, cne_r(and_r(v58, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v86 = and_r(v56, v85);
					v87 = any(&v86);
					if v87 {
						v90 = and_r(v58, splat(2147483648u32.wrapping_sub(1u32) as u32));
						v94 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v86, v90), 4);
						v95 = bsl_r(v86, v94, v58);
						v96 = bic_r(v86, v46);
						v97 = any(&v96);
						if v97 {
							v100 = v57.wrapping_add(1u32);
							(v56, v57, v58) = (v96, v100, v95);
							continue 'l12;
						} else {
							v61 = v95;
							break 'b17;
						}
					} else {
						v61 = v58;
						break 'b17;
					}
				} else {
					v61 = v58;
					break 'b17;
				}
			}
			v62 = cne_r(v61, splat(4294967295u32 as u32));
			v65 = and_r(v62, cne_r(and_r(v61, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v66 = add64(splat64(v2 as u64), v51);
			v67 = v65;
			v68 = bic_r(v47, v67);
			stj_u32(v47, bsl_r(v68, v61, splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v71 = and_r(v47, v67);
			v72 = any(&v71);
			if v72 {
				v105 = v2.wrapping_add((((v13 as u64)).wrapping_mul(4u64)));
				(((v105 as u64)) as *mut u32).write_unaligned((words8(add_r(v44, splat(1u32 as u32)))[last(&v71)] as u32));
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
pub unsafe fn parent_link_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 4096);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_parent_link_f(cx);
		} else {
			b0_parent_link_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
