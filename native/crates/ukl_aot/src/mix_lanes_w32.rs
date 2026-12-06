//! `mix_lanes` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `mix_lanes`'s chunk of some lanes.
unsafe fn b0_mix_lanes_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: R<8>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v57: R<16>;
	let mut v59: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v72: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: bool;
	let mut v80: R<8>;
	let mut v83: R<8>;
	let mut v85: R<8>;
	let mut v87: R<8>;
	let mut v88: u32;
	let mut v89: R<8>;
	let mut v90: bool;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v92: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v116: R<8>;
	let mut v111: R<8>;
	let mut v112: u32;
	let mut v117: R<16>;
	let mut v114: R<8>;
	let mut v126: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v16 = (((v3 as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v4 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v4.wrapping_add((((v5 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v4.wrapping_add((((v5.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v4.wrapping_add((((v5.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v16 as u32));
	v52 = and_r(v0, v51);
	v53 = bic_r(v0, v52);
	v54 = any(&v53);
	if v54 {
		'b14: {
			v57 = mul64(cat_w(v49, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
			v59 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v53, v49), 4);
			v62 = cne_r(and_r(v59, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]));
			v63 = bic_r(v53, v62);
			v65 = add_r(mul_r(v59, splat(3u32 as u32)), splat(1u32 as u32));
			v67 = bsl_r(v63, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v59.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v65);
			v69 = clt_r(v59, splat(4026531840u32 as u32));
			v70 = and_r(v53, v69);
			v72 = bsl_r(v70, add_r(v67, v59), v67);
			v74 = ceq_r(v59, splat(0u32 as u32));
			v75 = and_r(v53, v74);
			v76 = bic_r(v53, v74);
			v77 = any(&v75);
			if v77 {
				v80 = bsl_r(v75, splat(57005u32 as u32), v72);
				v83 = v80;
				break 'b14;
			} else {
				v83 = v72;
				break 'b14;
			}
		}
		v85 = bsl_r(v76, eor_r(v83, splat(7u32 as u32)), v83);
		(v87, v88, v89) = (v53, 0u32, splat(0u32 as u32));
		'l15: loop {
			'b20: {
				v90 = any(&v87);
				if v90 {
					v96 = clt_r(splat(v88 as u32), and_r(v59, splat(15u32 as u32)));
					v97 = and_r(v87, v96);
					v98 = any(&v97);
					if v98 {
						v103 = bsl_r(v97, add_r(v89, mul_r(splat(v88 as u32), v85)), v89);
						v104 = bic_r(v97, v52);
						v105 = any(&v104);
						if v105 {
							v108 = v88.wrapping_add(1u32);
							(v87, v88, v89) = (v104, v108, v103);
							continue 'l15;
						} else {
							v92 = v103;
							break 'b20;
						}
					} else {
						v92 = v89;
						break 'b20;
					}
				} else {
					v92 = v89;
					break 'b20;
				}
			}
			'b27: {
				if v54 {
					if ((0u32 < v18)) {
						(v111, v112) = (v92, 0u32);
						'l28: loop {
							v114 = add_r(mul_r(v111, splat(31u32 as u32)), splat(v112 as u32));
							if v54 {
								v126 = v112.wrapping_add(1u32);
								if v54 {
									if ((v126 < v18)) {
										(v111, v112) = (v114, v126);
										continue 'l28;
									} else {
										v116 = v114;
										break 'b27;
									}
								} else {
									v116 = v114;
									break 'b27;
								}
							} else {
								v116 = v114;
								break 'b27;
							}
						}
					} else {
						v116 = v92;
						break 'b27;
					}
				} else {
					v116 = v92;
					break 'b27;
				}
			}
			v117 = add64(splat64(v2 as u64), v57);
			stj_u32(v53, add_r(v85, v116), |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		}
	} else {
		return;
	}
}

/// `mix_lanes`'s chunk of every lane.
unsafe fn b0_mix_lanes_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<8>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<16>;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v79: R<8>;
	let mut v82: R<8>;
	let mut v84: R<8>;
	let mut v86: R<8>;
	let mut v87: u32;
	let mut v88: R<8>;
	let mut v89: bool;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v97: bool;
	let mut v91: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v115: R<8>;
	let mut v110: R<8>;
	let mut v111: u32;
	let mut v116: R<16>;
	let mut v113: R<8>;
	let mut v125: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 8]);
		v1 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as u64);
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v16 = (((v3 as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v4 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v4.wrapping_add((((v5 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v4.wrapping_add((((v5.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v4.wrapping_add((((v5.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v16 as u32));
	v52 = bic_r(v0, v51);
	v53 = any(&v52);
	if v53 {
		'b14: {
			v56 = mul64(cat_w(v49, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
			v58 = ld_u32((0u64.wrapping_add((v1 as u64))) as *const u8, ix_on(v52, v49), 4);
			v61 = cne_r(and_r(v58, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]));
			v62 = bic_r(v52, v61);
			v64 = add_r(mul_r(v58, splat(3u32 as u32)), splat(1u32 as u32));
			v66 = bsl_r(v62, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v58.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v64);
			v68 = clt_r(v58, splat(4026531840u32 as u32));
			v69 = and_r(v52, v68);
			v71 = bsl_r(v69, add_r(v66, v58), v66);
			v73 = ceq_r(v58, splat(0u32 as u32));
			v74 = and_r(v52, v73);
			v75 = bic_r(v52, v73);
			v76 = any(&v74);
			if v76 {
				v79 = bsl_r(v74, splat(57005u32 as u32), v71);
				v82 = v79;
				break 'b14;
			} else {
				v82 = v71;
				break 'b14;
			}
		}
		v84 = bsl_r(v75, eor_r(v82, splat(7u32 as u32)), v82);
		(v86, v87, v88) = (v52, 0u32, splat(0u32 as u32));
		'l15: loop {
			'b20: {
				v89 = any(&v86);
				if v89 {
					v95 = clt_r(splat(v87 as u32), and_r(v58, splat(15u32 as u32)));
					v96 = and_r(v86, v95);
					v97 = any(&v96);
					if v97 {
						v102 = bsl_r(v96, add_r(v88, mul_r(splat(v87 as u32), v84)), v88);
						v103 = bic_r(v96, v51);
						v104 = any(&v103);
						if v104 {
							v107 = v87.wrapping_add(1u32);
							(v86, v87, v88) = (v103, v107, v102);
							continue 'l15;
						} else {
							v91 = v102;
							break 'b20;
						}
					} else {
						v91 = v88;
						break 'b20;
					}
				} else {
					v91 = v88;
					break 'b20;
				}
			}
			'b27: {
				if v53 {
					if ((0u32 < v18)) {
						(v110, v111) = (v91, 0u32);
						'l28: loop {
							v113 = add_r(mul_r(v110, splat(31u32 as u32)), splat(v111 as u32));
							if v53 {
								v125 = v111.wrapping_add(1u32);
								if v53 {
									if ((v125 < v18)) {
										(v110, v111) = (v113, v125);
										continue 'l28;
									} else {
										v115 = v113;
										break 'b27;
									}
								} else {
									v115 = v113;
									break 'b27;
								}
							} else {
								v115 = v113;
								break 'b27;
							}
						}
					} else {
						v115 = v91;
						break 'b27;
					}
				} else {
					v115 = v91;
					break 'b27;
				}
			}
			v116 = add64(splat64(v2 as u64), v56);
			stj_u32(v52, add_r(v84, v115), |j| ((0u64.wrapping_add((v2 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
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
pub unsafe fn mix_lanes_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 4608);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_mix_lanes_f(cx);
		} else {
			b0_mix_lanes_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
