//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `tape_number`, called.
#[inline(never)]
unsafe extern "C" fn b1_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v11: R<8>;
	let mut v15: R<8>;
	let mut v22: u32;
	let mut v25: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<8>;
	let mut v46: u32;
	let mut v47: R<8>;
	let mut v52: u32;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: R<16>;
	let mut v60: R<8>;
	let mut v63: R<8>;
	let mut v68: u32;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v77: i32;
	let mut v78: bool;
	let mut v81: R<8>;
	let mut v90: u32;
	let mut v88: u32;
	let mut v99: u32;
	let mut v97: u32;
	let mut v100: R<8>;
	let mut v101: u64;
	let mut v103: R<16>;
	let mut v107: R<8>;
	let mut v108: R<16>;
	let mut v111: R<16>;
	let mut v113: u64;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v118: R<16>;
	let mut v122: R<8>;
	let mut v123: R<16>;
	let mut v126: R<16>;
	let mut v128: R<8>;
	let mut v137: u32;
	let mut v135: u32;
	let mut v141: u64;
	let mut v146: R<8>;
	let mut v147: u64;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: bool;
	let mut v156: u32;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v169: i32;
	let mut v173: R<16>;
	let mut v184: u32;
	let mut v182: u32;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v187: u64;
	let mut v189: R<16>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v194: bool;
	let mut v416: u32;
	let mut v414: u32;
	let mut v196: R<16>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v201: R<8>;
	let mut v204: R<8>;
	let mut v420: R<8>;
	let mut v205: R<8>;
	let mut v207: R<8>;
	let mut v208: R<8>;
	let mut v209: R<16>;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: bool;
	let mut v214: R<16>;
	let mut v215: R<16>;
	let mut v217: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v221: bool;
	let mut v227: R<16>;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v232: R<8>;
	let mut v233: u64;
	let mut v235: R<16>;
	let mut v238: R<8>;
	let mut v253: R<16>;
	let mut v241: R<16>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v246: R<8>;
	let mut v247: u64;
	let mut v249: R<16>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v256: R<8>;
	let mut v266: R<16>;
	let mut v278: R<8>;
	let mut v279: R<16>;
	let mut v268: R<8>;
	let mut v271: R<16>;
	let mut v274: R<16>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v285: bool;
	let mut v296: R<8>;
	let mut v297: R<8>;
	let mut v298: bool;
	let mut v287: R<8>;
	let mut v302: R<16>;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v312: R<16>;
	let mut v313: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v320: R<16>;
	let mut v324: R<16>;
	let mut v325: R<8>;
	let mut v327: R<8>;
	let mut v328: R<8>;
	let mut v334: R<16>;
	let mut v335: R<16>;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v340: bool;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v292: i32;
	let mut v343: R<8>;
	let mut v353: u32;
	let mut v351: u32;
	let mut v355: u32;
	let mut v359: R<16>;
	let mut v361: R<8>;
	let mut v362: R<8>;
	let mut v364: R<8>;
	let mut v366: R<16>;
	let mut v367: bool;
	let mut v371: R<16>;
	let mut v394: R<8>;
	let mut v395: R<16>;
	let mut v375: R<16>;
	let mut v376: R<16>;
	let mut v379: R<16>;
	let mut v381: R<8>;
	let mut v382: R<8>;
	let mut v384: R<8>;
	let mut v389: R<16>;
	let mut v398: u64;
	let mut v405: u64;
	let mut v403: u64;
	let mut v407: R<16>;
	'b5: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 8]);
		v22 = 0u32;
		v25 = 0u64;
		v37 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v37 as u64) as *mut u8, 160);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v40 = v37.wrapping_add(16u64);
		v41 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v46 = (((v40.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v47 = mul_r(v41, splat(v46 as u32));
		v52 = (((v40.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v53 = add_r(v47, splat(v52 as u32));
		v54 = and_r(a1, splat(1023u32 as u32));
		v55 = cat_w(v53, R([vdupq_n_u32(0); 8]));
		v60 = lda_u8(add64(splat64(v39 as u64), add64(v55, cat_w(v54, R([vdupq_n_u32(0); 8])))), v11);
		v63 = lo::<8, 16>(and_r(cat_w(v60, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)));
		v68 = (((v40.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v70 = clt_r(v63, splat(v68 as u32));
		v71 = and_r(v11, v70);
		v72 = bic_r(v11, v71);
		v73 = any(&v72);
		if v73 {
			'b6: {
				v77 = (words8(and_r(bsl_r(v72, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v72) & 31] as i32);
				v78 = (v77 != 0);
				if v78 {
					v90 = 16u32;
					break 'b6;
				} else {
					v88 = (((v40.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = v88;
					break 'b6;
				}
			}
			'b9: {
				if v78 {
					v99 = 16u32;
					break 'b9;
				} else {
					v97 = (((v40.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = v97;
					break 'b9;
				}
			}
			'b12: {
				v100 = mul_r(v41, splat(4u32 as u32));
				v101 = (v99 as u64);
				v103 = add64(splat64(v101 as u64), cat_w(v100, R([vdupq_n_u32(0); 8])));
				if v73 {
					v107 = ld_u32((0u64.wrapping_add((v101 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v72, v100), 1);
					v108 = cat_w(v107, R([vdupq_n_u32(0); 8]));
					v111 = v108;
					break 'b12;
				} else {
					v111 = splat64(v25 as u64);
					break 'b12;
				}
			}
			'b15: {
				v113 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v115 = lo::<8, 16>(and_r(v111, splat64(v113 as u64)));
				v116 = add_r(v100, splat(4u32 as u32));
				v118 = add64(splat64(v101 as u64), cat_w(v116, R([vdupq_n_u32(0); 8])));
				if v73 {
					v122 = ld_u32((0u64.wrapping_add((v101 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v72, v116), 1);
					v123 = cat_w(v122, R([vdupq_n_u32(0); 8]));
					v126 = v123;
					break 'b15;
				} else {
					v126 = splat64(v25 as u64);
					break 'b15;
				}
			}
			'b18: {
				v128 = lo::<8, 16>(and_r(v126, splat64(v113 as u64)));
				if v78 {
					v137 = 16u32;
					break 'b18;
				} else {
					v135 = (((v40.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v137 = v135;
					break 'b18;
				}
			}
			'b23: {
				if ((v137 != 0u32)) {
					v141 = ((v90 as u64)).wrapping_add(8u64);
					if ((v141 > ((v137 as u64)))) {
						(v146, v147, v148, v149, v150) = (v15, 0u64, v72, v115, v128);
						break 'b23;
					} else {
						if v73 {
							v156 = v137.wrapping_sub(v90).wrapping_sub(8u32);
							v158 = clt_r(v128, splat(v156 as u32));
							v159 = bic_r(v72, v158);
							v160 = bsl_r(v159, splat(v156 as u32), v128);
							v162 = clt_r(v115, v160);
							v163 = bic_r(v72, v162);
							v164 = bsl_r(v163, v160, v115);
							(v146, v147, v148, v149, v150) = (v72, v25, v15, v164, v160);
							break 'b23;
						} else {
							(v146, v147, v148, v149, v150) = (v72, v25, v15, v115, v128);
							break 'b23;
						}
					}
				} else {
					(v146, v147, v148, v149, v150) = (v72, v25, v15, v115, v128);
					break 'b23;
				}
			}
			'b30: {
				v151 = any(&v146);
				if v151 {
					'b31: {
						v169 = (words8(and_r(bsl_r(v146, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v146) & 31] as i32);
						if ((v169 != 0)) {
							v184 = 16u32;
							break 'b31;
						} else {
							v182 = (((v40.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v184 = v182;
							break 'b31;
						}
					}
					'b37: {
						v187 = (((v184 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
						v189 = mul64(cat_w(v41, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
						v191 = lt64(v189, splat64(v187 as u64));
						v192 = and_r(v146, v191);
						v193 = bic_r(v146, v191);
						v194 = any(&v192);
						if v194 {
							v196 = sub64(splat64(v187 as u64), v189);
							v198 = lt64(splat64(4u64 as u64), v196);
							v199 = bic_r(v192, v198);
							v201 = lo::<8, 16>(bsl_w(v199, v196, splat64(4u64 as u64)));
							v204 = v201;
							break 'b37;
						} else {
							v204 = splat(v22 as u32);
							break 'b37;
						}
					}
					v205 = bsl_r(v193, splat(0u32 as u32), v204);
					v207 = ceq_r(v205, splat(0u32 as u32));
					v208 = and_r(v146, v207);
					v209 = bsl_w(v208, splat64(0u64 as u64), splat64(v147 as u64));
					v210 = orr_r(v148, v208);
					v211 = bic_r(v146, v210);
					v212 = any(&v211);
					if v212 {
						'b44: {
							v214 = cat_w(v149, R([vdupq_n_u32(0); 8]));
							v215 = cat_w(v150, R([vdupq_n_u32(0); 8]));
							v217 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
							v219 = ceq_r(v217, splat(0u32 as u32));
							v220 = bic_r(v211, v219);
							v221 = any(&v220);
							if v221 {
								'b47: {
									v227 = add64(v214, mul64(splat64(2u64 as u64), cat_w(sub_r(v217, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
									v229 = lt64(v227, v215);
									v230 = bic_r(v220, v229);
									v232 = lo::<8, 16>(bsl_w(v230, v215, v227));
									v233 = (v90 as u64);
									v235 = add64(splat64(v233 as u64), cat_w(v232, R([vdupq_n_u32(0); 8])));
									if v221 {
										if v221 {
											v260 = ld_u16((0u64.wrapping_add((v233 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v220, v232), 1);
											v261 = cat_w(v260, R([vdupq_n_u32(0); 8]));
											v253 = v261;
											break 'b47;
										} else {
											v253 = splat64(v25 as u64);
											break 'b47;
										}
									} else {
										v253 = splat64(v25 as u64);
										break 'b47;
									}
								}
								v256 = bsl_r(v220, (lo::<8, 16>(and_r(v253, splat64(65535u64 as u64)))), splat(0u32 as u32));
								v238 = v256;
								break 'b44;
							} else {
								v238 = splat(0u32 as u32);
								break 'b44;
							}
						}
						'b52: {
							v241 = add64(v214, mul64(splat64(2u64 as u64), cat_w(v217, R([vdupq_n_u32(0); 8]))));
							v243 = lt64(v241, v215);
							v244 = bic_r(v211, v243);
							v246 = lo::<8, 16>(bsl_w(v244, v215, v241));
							v247 = (v90 as u64);
							v249 = add64(splat64(v247 as u64), cat_w(v246, R([vdupq_n_u32(0); 8])));
							if v212 {
								if v212 {
									v278 = ld_u16((0u64.wrapping_add((v247 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v211, v246), 1);
									v279 = cat_w(v278, R([vdupq_n_u32(0); 8]));
									v266 = v279;
									break 'b52;
								} else {
									v266 = splat64(v25 as u64);
									break 'b52;
								}
							} else {
								v266 = splat64(v25 as u64);
								break 'b52;
							}
						}
						v268 = lo::<8, 16>(and_r(v266, splat64(65535u64 as u64)));
						v271 = add64(v214, mul64(splat64(2u64 as u64), cat_w(v205, R([vdupq_n_u32(0); 8]))));
						v274 = mul64(cat_w(and_r(a1, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
						(v282, v283, v284) = (v211, v238, v238);
						'l53: loop {
							'b58: {
								v285 = any(&v282);
								if v285 {
									v296 = clt_r(v283, v268);
									v297 = and_r(v282, v296);
									v298 = any(&v297);
									if v298 {
										v302 = add64(v271, cat_w(v283, R([vdupq_n_u32(0); 8])));
										v304 = lt64(v302, v215);
										v305 = bic_r(v297, v304);
										v307 = lo::<8, 16>(bsl_w(v305, v215, v302));
										v312 = ld_u64((0u64.wrapping_add((v247 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v297, v307), 1);
										v313 = orr_r(v312, splat64(9259542123273814144u64 as u64));
										v316 = sub64(v313, and_r(v274, splat64(((!9259542123273814144u64)) as u64)));
										v318 = and_r(mvn_r(v312), v274);
										v320 = mvn_r(eor_r(v312, v274));
										v324 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v318, and_r(v320, mvn_r(v316))));
										v325 = sub_r(v268, v283);
										v327 = cge_r(v325, splat(8u32 as u32));
										v328 = bic_r(v297, v327);
										v334 = bsl_w(v328, and_r(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v325), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v324);
										v335 = { let w0 = l64(v334); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
										v338 = bsl_r(v297, add_r(v284, (lo::<8, 16>(v335))), v284);
										v339 = bic_r(v297, v210);
										v340 = any(&v339);
										if v340 {
											v343 = add_r(v283, splat(8u32 as u32));
											(v282, v283, v284) = (v339, v343, v338);
											continue 'l53;
										} else {
											v287 = v338;
											break 'b58;
										}
									} else {
										v287 = v284;
										break 'b58;
									}
								} else {
									v287 = v284;
									break 'b58;
								}
							}
							'b63: {
								v288 = bic_r(v211, v210);
								v289 = bsl_r(v288, v287, v238);
								v292 = (words8(and_r(bsl_r(v288, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v288) & 31] as i32);
								if ((v292 != 0)) {
									v353 = 16u32;
									break 'b63;
								} else {
									v351 = (((base_on(&v288, (v40.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v353 = v351;
									break 'b63;
								}
							}
							'b68: {
								v355 = (v353.wrapping_shr(16u32 as u32) & 15u32);
								v359 = add64(v214, mul64(splat64(2u64 as u64), cat_w(sub_r(v205, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
								v361 = lt64(v359, v215);
								v362 = bic_r(v288, v361);
								v364 = lo::<8, 16>(bsl_w(v362, v215, v359));
								v366 = add64(splat64(v247 as u64), cat_w(v364, R([vdupq_n_u32(0); 8])));
								v367 = any(&v288);
								if v367 {
									if v367 {
										v394 = ld_u16((0u64.wrapping_add((v247 as u64)).wrapping_add((v39 as u64))) as *const u8, ix_on(v288, v364), 1);
										v395 = cat_w(v394, R([vdupq_n_u32(0); 8]));
										v371 = v395;
										break 'b68;
									} else {
										v371 = splat64(v25 as u64);
										break 'b68;
									}
								} else {
									v371 = splat64(v25 as u64);
									break 'b68;
								}
							}
							'b71: {
								v375 = add64(v271, cat_w((lo::<8, 16>(and_r(v371, splat64(65535u64 as u64)))), R([vdupq_n_u32(0); 8])));
								v376 = cat_w(v289, R([vdupq_n_u32(0); 8]));
								v379 = add64(v375, mul64(v376, splat64(((v355 as u64)) as u64)));
								v381 = lt64(v379, v215);
								v382 = bic_r(v288, v381);
								v384 = lo::<8, 16>(bsl_w(v382, v215, v379));
								v389 = ld_u64(base_on(&v288, 0u64.wrapping_add((v247 as u64)).wrapping_add((v39 as u64))), ix_on(v288, v384), 1);
								if ((v355 >= 8u32)) {
									v398 = (!0u64);
									v405 = v398;
									break 'b71;
								} else {
									v403 = 1u64.wrapping_shl(((v355.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
									v405 = v403;
									break 'b71;
								}
							}
							v407 = bsl_w(v288, and_r(v389, splat64(v405 as u64)), v209);
							v173 = v407;
							break 'b30;
						}
					} else {
						v173 = v209;
						break 'b30;
					}
				} else {
					v173 = splat64(v147 as u64);
					break 'b30;
				}
			}
			'b36: {
				v174 = lo::<8, 16>(v173);
				v175 = sub_r(v63, splat(v68 as u32));
				if v78 {
					v416 = 16u32;
					break 'b36;
				} else {
					v414 = (((v40.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v416 = v414;
					break 'b36;
				}
			}
			v420 = bsl_r(v72, add_r(add_r(splat(v68 as u32), mul_r(v175, splat(v416 as u32))), v174), v63);
			v81 = v420;
			break 'b5;
		} else {
			v81 = v63;
			break 'b5;
		}
	}
	return v81;
}

/// `tape_next`, called.
#[inline(never)]
unsafe extern "C" fn b2_tape_next(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v6: R<8>;
	let mut v10: R<8>;
	let mut v15: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: R<8>;
	let mut v28: R<8>;
	let mut v29: u64;
	let mut v30: R<8>;
	let mut v31: bool;
	let mut v33: R<8>;
	let mut v34: R<16>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v40: R<16>;
	let mut v41: R<8>;
	let mut v42: R<8>;
	let mut v43: bool;
	let mut v78: R<8>;
	let mut v79: R<16>;
	let mut v80: R<8>;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v47: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<16>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v55: bool;
	let mut v83: bool;
	let mut v58: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: R<16>;
	let mut v64: R<16>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v70: R<16>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v75: R<16>;
	let mut v93: u64;
	let mut v96: R<8>;
	let mut v97: R<8>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v85: R<8>;
	let mut v87: R<8>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v91: bool;
	let mut v105: R<8>;
	let mut v106: R<8>;
	let mut v109: R<8>;
	let mut v110: R<16>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v172: R<16>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: bool;
	let mut v180: R<8>;
	let mut v113: R<8>;
	let mut v116: R<8>;
	let mut v117: R<8>;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v122: bool;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v188: R<8>;
	let mut v191: R<8>;
	let mut v125: R<8>;
	let mut v126: R<16>;
	let mut v129: R<8>;
	let mut v130: R<8>;
	let mut v132: R<16>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: bool;
	let mut v138: R<16>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v195: R<16>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v209: i32;
	let mut v210: bool;
	let mut v142: R<8>;
	let mut v145: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: bool;
	let mut v139: R<16>;
	let mut v219: u32;
	let mut v217: u32;
	let mut v153: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: R<16>;
	let mut v159: R<16>;
	let mut v160: R<8>;
	let mut v161: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v165: R<16>;
	let mut v166: R<8>;
	let mut v167: R<8>;
	let mut v169: R<16>;
	let mut v221: R<8>;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v225: R<8>;
	let mut v226: R<8>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: bool;
	let mut v236: R<8>;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v244: R<8>;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v249: R<8>;
	let mut v250: R<16>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v257: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v270: u32;
	let mut v268: u32;
	let mut v272: R<8>;
	let mut v273: R<8>;
	let mut v274: R<8>;
	let mut v276: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v280: R<8>;
	let mut v281: R<8>;
	let mut v283: R<8>;
	'b5: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 8]);
		v15 = 0u32;
		v20 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v20 as u64) as *mut u8, 160);
		v22 = (((v20 as u64)) as *const u64).read_unaligned();
		v23 = v20.wrapping_add(16u64);
		v24 = (fp as u64).wrapping_add(8);
		v25 = (((v24 as u64)) as *const u64).read_unaligned();
		v27 = ceq_r(a1, splat(0u32 as u32));
		v28 = and_r(v6, v27);
		v29 = (4294967295u32 as u64);
		v30 = bic_r(v6, v28);
		v31 = any(&v30);
		if v31 {
			v33 = sub_r(a1, splat(1u32 as u32));
			v34 = b11_clif_f16_get(cx, fp.wrapping_add(15872), v30[0], v30[1], v30[2], v30[3], v30[4], v30[5], v30[6], v30[7], v22, v23, v25, 0u32, v33[0], v33[1], v33[2], v33[3], v33[4], v33[5], v33[6], v33[7]);
			v37 = eq64(and_r(v34, splat64(1u64 as u64)), splat64(0u64 as u64));
			v38 = and_r(v30, v37);
			v40 = bsl_w(v38, cat_w(v33, R([vdupq_n_u32(0); 8])), splat64(v29 as u64));
			v41 = orr_r(v28, v38);
			v42 = bic_r(v30, v41);
			v43 = any(&v42);
			if v43 {
				v47 = lo::<8, 16>(shr64(v34, (2u64 as u32) % 64));
				v50 = cge_r(sub_r(v47, splat(1u32 as u32)), a1);
				v51 = and_r(v42, v50);
				v52 = bsl_w(v51, splat64(v29 as u64), v40);
				v53 = orr_r(v41, v51);
				v54 = bic_r(v42, v53);
				v55 = any(&v54);
				if v55 {
					v58 = sub_r(a1, v47);
					v61 = ne64(and_r(v34, splat64(2u64 as u64)), splat64(0u64 as u64));
					v62 = and_r(v54, v61);
					v63 = cat_w(v58, R([vdupq_n_u32(0); 8]));
					v64 = bsl_w(v62, v63, v52);
					v65 = orr_r(v53, v62);
					v66 = bic_r(v54, v65);
					v68 = ceq_r(v58, splat(0u32 as u32));
					v69 = and_r(v66, v68);
					v70 = bsl_w(v69, splat64(v29 as u64), v64);
					v71 = orr_r(v65, v69);
					v72 = bic_r(v66, v71);
					v75 = bsl_w(v72, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v63), v70);
					(v78, v79, v80, v81, v82) = (v6, v75, splat(0u32 as u32), splat(v15 as u32), v10);
					break 'b5;
				} else {
					(v78, v79, v80, v81, v82) = (v6, v52, splat(0u32 as u32), splat(v15 as u32), v10);
					break 'b5;
				}
			} else {
				(v78, v79, v80, v81, v82) = (v6, v40, splat(0u32 as u32), splat(v15 as u32), v10);
				break 'b5;
			}
		} else {
			(v78, v79, v80, v81, v82) = (v6, splat64(v29 as u64), splat(0u32 as u32), splat(v15 as u32), v10);
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v83 = any(&v78);
			if v83 {
				v93 = 1u64.wrapping_shl(32u64 as u32);
				v96 = ne64(and_r(v79, splat64(v93 as u64)), splat64(0u64 as u64));
				v97 = and_r(v78, v96);
				v98 = any(&v97);
				if v98 {
					'b17: {
						v101 = (words8(v80)[first(&v97) & 31] as u32);
						if ((v101 >= 8u32)) {
							v105 = bsl_r(v97, splat(4294967295u32 as u32), v81);
							v106 = orr_r(v82, v97);
							(v109, v110, v111, v112) = (v106, v79, v80, v105);
							break 'b17;
						} else {
							if v98 {
								'b28: {
									v116 = bsl_r(v97, add_r(v80, splat(1u32 as u32)), v80);
									v117 = lo::<8, 16>(v79);
									v119 = ceq_r(v117, splat(0u32 as u32));
									v120 = and_r(v97, v119);
									v121 = bic_r(v97, v120);
									v122 = any(&v121);
									if v122 {
										v125 = sub_r(v117, splat(1u32 as u32));
										v126 = b11_clif_f16_get(cx, fp.wrapping_add(15872), v121[0], v121[1], v121[2], v121[3], v121[4], v121[5], v121[6], v121[7], v22, v23, v25, 0u32, v125[0], v125[1], v125[2], v125[3], v125[4], v125[5], v125[6], v125[7]);
										v129 = eq64(and_r(v126, splat64(1u64 as u64)), splat64(0u64 as u64));
										v130 = and_r(v121, v129);
										v132 = bsl_w(v130, cat_w(v125, R([vdupq_n_u32(0); 8])), splat64(v29 as u64));
										v133 = orr_r(v120, v130);
										v134 = bic_r(v121, v133);
										v135 = any(&v134);
										if v135 {
											v142 = lo::<8, 16>(shr64(v126, (2u64 as u32) % 64));
											v145 = cge_r(sub_r(v142, splat(1u32 as u32)), v117);
											v146 = and_r(v134, v145);
											v147 = bsl_w(v146, splat64(v29 as u64), v132);
											v148 = orr_r(v133, v146);
											v149 = bic_r(v134, v148);
											v150 = any(&v149);
											if v150 {
												v153 = sub_r(v117, v142);
												v156 = ne64(and_r(v126, splat64(2u64 as u64)), splat64(0u64 as u64));
												v157 = and_r(v149, v156);
												v158 = cat_w(v153, R([vdupq_n_u32(0); 8]));
												v159 = bsl_w(v157, v158, v147);
												v160 = orr_r(v148, v157);
												v161 = bic_r(v149, v160);
												v163 = ceq_r(v153, splat(0u32 as u32));
												v164 = and_r(v161, v163);
												v165 = bsl_w(v164, splat64(v29 as u64), v159);
												v166 = orr_r(v160, v164);
												v167 = bic_r(v161, v166);
												v169 = bsl_w(v167, orr_r(splat64(v93 as u64), v158), v165);
												v138 = v169;
												break 'b28;
											} else {
												v138 = v147;
												break 'b28;
											}
										} else {
											v138 = v132;
											break 'b28;
										}
									} else {
										v138 = splat64(v29 as u64);
										break 'b28;
									}
								}
								v139 = bsl_w(v97, v138, v79);
								(v109, v110, v111, v112) = (v82, v139, v116, v81);
								break 'b17;
							} else {
								(v109, v110, v111, v112) = (v82, v79, v80, v81);
								break 'b17;
							}
						}
					}
					v113 = bic_r(v97, v109);
					(v78, v79, v80, v81, v82) = (v113, v110, v111, v112, v109);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		'b22: {
			v85 = bic_r(v6, v82);
			v87 = bsl_r(v85, (lo::<8, 16>(v79)), v81);
			v89 = ceq_r(v87, splat(4294967295u32 as u32));
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b25: {
					v172 = b11_clif_f16_get(cx, fp.wrapping_add(14848), v90[0], v90[1], v90[2], v90[3], v90[4], v90[5], v90[6], v90[7], v22, v23, v25, 0u32, v87[0], v87[1], v87[2], v87[3], v87[4], v87[5], v87[6], v87[7]);
					v175 = ne64(and_r(v172, splat64(1u64 as u64)), splat64(0u64 as u64));
					v176 = bic_r(v90, v175);
					v177 = any(&v176);
					if v177 {
						v183 = lo::<8, 16>(shr64(v172, (1u64 as u32) % 64));
						v185 = clt_r(v183, splat(1u32 as u32));
						v186 = bic_r(v176, v185);
						v188 = bsl_r(v176, bsl_r(v186, v183, splat(1u32 as u32)), splat(1u32 as u32));
						v191 = v188;
						break 'b25;
					} else {
						v191 = splat(1u32 as u32);
						break 'b25;
					}
				}
				'b33: {
					v192 = bic_r(v90, v89);
					v194 = bsl_r(v192, add_r(v87, splat(1u32 as u32)), splat(4294967295u32 as u32));
					v195 = cat_w(v87, R([vdupq_n_u32(0); 8]));
					v199 = lt64(splat64(4294967295u64 as u64), add64(v195, cat_w(v191, R([vdupq_n_u32(0); 8]))));
					v200 = bic_r(v90, v199);
					v202 = bsl_r(v200, add_r(v87, v191), splat(4294967295u32 as u32));
					v204 = clt_r(v202, v194);
					v205 = bic_r(v90, v204);
					v206 = bsl_r(v205, v202, v194);
					v209 = (words8(and_r(bsl_r(v90, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v90) & 31] as i32);
					v210 = (v209 != 0);
					if v210 {
						v219 = 16u32;
						break 'b33;
					} else {
						v217 = (((v23.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v219 = v217;
						break 'b33;
					}
				}
				'b36: {
					v221 = clt_r(v206, splat(v219 as u32));
					v222 = bic_r(v90, v221);
					v223 = bsl_r(v222, splat(v219 as u32), v206);
					v225 = clt_r(v223, v194);
					v226 = bic_r(v90, v225);
					v227 = bsl_r(v226, v223, v194);
					v228 = b11_clif_f16_get(cx, fp.wrapping_add(16896), v90[0], v90[1], v90[2], v90[3], v90[4], v90[5], v90[6], v90[7], v22, v23, v25, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
					v231 = ne64(and_r(v228, splat64(1u64 as u64)), splat64(0u64 as u64));
					v232 = bic_r(v90, v231);
					v233 = any(&v232);
					if v233 {
						v236 = lo::<8, 16>(shr64(v228, (1u64 as u32) % 64));
						v238 = clt_r(v236, splat(1u32 as u32));
						v239 = bic_r(v232, v238);
						v241 = bsl_r(v232, bsl_r(v239, v236, splat(1u32 as u32)), splat(1u32 as u32));
						v244 = v241;
						break 'b36;
					} else {
						v244 = splat(1u32 as u32);
						break 'b36;
					}
				}
				'b39: {
					v246 = ceq_r(a1, splat(4294967295u32 as u32));
					v247 = bic_r(v90, v246);
					v249 = bsl_r(v247, add_r(a1, splat(1u32 as u32)), splat(4294967295u32 as u32));
					v250 = cat_w(a1, R([vdupq_n_u32(0); 8]));
					v254 = lt64(splat64(4294967295u64 as u64), add64(v250, cat_w(v244, R([vdupq_n_u32(0); 8]))));
					v255 = bic_r(v90, v254);
					v257 = bsl_r(v255, add_r(a1, v244), splat(4294967295u32 as u32));
					v259 = clt_r(v257, v249);
					v260 = bic_r(v90, v259);
					v261 = bsl_r(v260, v257, v249);
					if v210 {
						v270 = 16u32;
						break 'b39;
					} else {
						v268 = (((v23.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v270 = v268;
						break 'b39;
					}
				}
				v272 = clt_r(v261, splat(v270 as u32));
				v273 = bic_r(v90, v272);
				v274 = bsl_r(v273, splat(v270 as u32), v261);
				v276 = clt_r(v274, v249);
				v277 = bic_r(v90, v276);
				v278 = bsl_r(v277, v274, v249);
				v280 = clt_r(v278, v227);
				v281 = bic_r(v90, v280);
				v283 = bsl_r(v90, bsl_r(v281, splat(4294967295u32 as u32), v278), splat(4294967295u32 as u32));
				v180 = v283;
				break 'b22;
			} else {
				v180 = splat(4294967295u32 as u32);
				break 'b22;
			}
		}
		return v180;
	}
}

/// `tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b3_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: u32;
	let mut v5: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<8>;
	let mut v13: R<8>;
	let mut v14: R<8>;
	let mut v15: bool;
	let mut v17: R<8>;
	let mut v18: u32;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<8>;
	let mut v25: R<8>;
	v0 = k;
	v4 = 0u32;
	v5 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v5 as u64) as *mut u8, 160);
	v7 = (((v5 as u64)) as *const u64).read_unaligned();
	v8 = v5.wrapping_add(16u64);
	v9 = (fp as u64).wrapping_add(8);
	v10 = (((v9 as u64)) as *const u64).read_unaligned();
	(v12, v13, v14) = (v0, v0, splat(v4 as u32));
	'l1: loop {
		v15 = any(&v12);
		if v15 {
			v17 = iota(cx.lid0 % 32);
			v18 = (words8(v17)[first(&v12) & 31] as u32);
			v20 = ceq_r(v17, splat(v18 as u32));
			v21 = and_r(v12, v20);
			v22 = (words8(a1)[first(&v21) & 31] as u32);
			v23 = b16_clif_tape_size(cx, fp.wrapping_add(6144), v21[0], v21[1], v21[2], v21[3], v21[4], v21[5], v21[6], v21[7], v7, v8, v10, v22);
			v24 = bsl_r(v21, splat(v23 as u32), v14);
			v25 = bic_r(v12, v21);
			(v12, v13, v14) = (v25, v21, v24);
			continue 'l1;
		} else {
			return v14;
		}
	}
}

/// `tape_end_of`, called.
#[inline(never)]
unsafe extern "C" fn b4_tape_end_of(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v2: R<8>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<16>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v26: R<8>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v31: R<8>;
	let mut v34: R<8>;
	let mut v36: R<8>;
	let mut v37: R<8>;
	let mut v39: R<8>;
	let mut v40: R<16>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v47: R<8>;
	let mut v49: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v56: u32;
	let mut v58: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v12 as u64) as *mut u8, 160);
		v14 = (((v12 as u64)) as *const u64).read_unaligned();
		v15 = v12.wrapping_add(16u64);
		v16 = (fp as u64).wrapping_add(8);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		v18 = b11_clif_f16_get(cx, fp.wrapping_add(12800), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v14, v15, v17, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v21 = ne64(and_r(v18, splat64(1u64 as u64)), splat64(0u64 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			v26 = lo::<8, 16>(shr64(v18, (1u64 as u32) % 64));
			v28 = clt_r(v26, splat(1u32 as u32));
			v29 = bic_r(v22, v28);
			v31 = bsl_r(v22, bsl_r(v29, v26, splat(1u32 as u32)), splat(1u32 as u32));
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v36 = ceq_r(a1, splat(4294967295u32 as u32));
	v37 = bic_r(v2, v36);
	v39 = bsl_r(v37, add_r(a1, splat(1u32 as u32)), splat(4294967295u32 as u32));
	v40 = cat_w(a1, R([vdupq_n_u32(0); 8]));
	v44 = lt64(splat64(4294967295u64 as u64), add64(v40, cat_w(v34, R([vdupq_n_u32(0); 8]))));
	v45 = bic_r(v2, v44);
	v47 = bsl_r(v45, add_r(a1, v34), splat(4294967295u32 as u32));
	v49 = clt_r(v47, v39);
	v50 = bic_r(v2, v49);
	v51 = bsl_r(v50, v47, v39);
	v56 = (((v15.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v58 = clt_r(v51, splat(v56 as u32));
	v59 = bic_r(v2, v58);
	v60 = bsl_r(v59, splat(v56 as u32), v51);
	v62 = clt_r(v60, v39);
	v63 = bic_r(v2, v62);
	return bsl_r(v63, v60, v39);
}

/// `tape_first_child`, called.
#[inline(never)]
unsafe extern "C" fn b5_tape_first_child(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v4: R<8>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: bool;
	let mut v25: R<16>;
	let mut v28: R<8>;
	let mut v29: R<8>;
	let mut v30: bool;
	let mut v33: R<8>;
	let mut v41: R<8>;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v46: R<8>;
	let mut v49: R<8>;
	let mut v34: R<8>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v38: bool;
	let mut v51: R<8>;
	let mut v60: u32;
	let mut v58: u32;
	let mut v63: R<8>;
	let mut v64: R<8>;
	'b5: {
		v4 = k;
		v14 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v14 as u64) as *mut u8, 160);
		v16 = (((v14 as u64)) as *const u64).read_unaligned();
		v17 = v14.wrapping_add(16u64);
		v18 = (fp as u64).wrapping_add(8);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = cne_r(a1, splat(4294967295u32 as u32));
		v21 = v20;
		v22 = and_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = b11_clif_f16_get(cx, fp.wrapping_add(12800), v22[0], v22[1], v22[2], v22[3], v22[4], v22[5], v22[6], v22[7], v16, v17, v19, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
				v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
				v29 = bic_r(v22, v28);
				v30 = any(&v29);
				if v30 {
					v41 = lo::<8, 16>(shr64(v25, (1u64 as u32) % 64));
					v43 = clt_r(v41, splat(1u32 as u32));
					v44 = bic_r(v29, v43);
					v46 = bsl_r(v29, bsl_r(v44, v41, splat(1u32 as u32)), splat(1u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(1u32 as u32);
					break 'b6;
				}
			}
			v51 = bsl_r(v22, cgt_r(v49, splat(1u32 as u32)), v20);
			v33 = v51;
			break 'b5;
		} else {
			v33 = v20;
			break 'b5;
		}
	}
	'b9: {
		v34 = v33;
		v35 = and_r(v4, v34);
		v36 = add_r(a1, splat(1u32 as u32));
		v38 = false;
		if v38 {
			v60 = 16u32;
			break 'b9;
		} else {
			v58 = (((base_on(&v35, (v17.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			v60 = v58;
			break 'b9;
		}
	}
	v63 = and_r(v33, clt_r(v36, splat(v60 as u32)));
	v64 = bic_r(v4, v63);
	return bsl_r(v64, splat(4294967295u32 as u32), v36);
}

/// `tape_flags`, called.
#[inline(never)]
unsafe extern "C" fn b6_tape_flags(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v4: R<16>;
	let mut v6: R<8>;
	v0 = k;
	v4 = b9_tape_code(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
	v6 = lda_u8(add64(v4, splat64(4u64 as u64)), v0);
	return v6;
}

/// `tape_next_in`, called.
#[inline(never)]
unsafe extern "C" fn b7_tape_next_in(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a2_4: uint32x4_t, a2_5: uint32x4_t, a2_6: uint32x4_t, a2_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3, a2_4, a2_5, a2_6, a2_7]);
	let mut v2: R<8>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: R<16>;
	let mut v22: R<8>;
	let mut v23: R<8>;
	let mut v24: bool;
	let mut v27: R<8>;
	let mut v29: R<8>;
	let mut v30: R<8>;
	let mut v32: R<8>;
	let mut v35: R<8>;
	let mut v37: R<8>;
	let mut v38: R<8>;
	let mut v40: R<8>;
	let mut v41: R<16>;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v48: R<8>;
	let mut v50: R<8>;
	let mut v51: R<8>;
	let mut v52: R<8>;
	let mut v57: u32;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v63: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v13 as u64) as *mut u8, 160);
		v15 = (((v13 as u64)) as *const u64).read_unaligned();
		v16 = v13.wrapping_add(16u64);
		v17 = (fp as u64).wrapping_add(8);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = b11_clif_f16_get(cx, fp.wrapping_add(15360), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], v15, v16, v18, 0u32, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v22 = ne64(and_r(v19, splat64(1u64 as u64)), splat64(0u64 as u64));
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lo::<8, 16>(shr64(v19, (1u64 as u32) % 64));
			v29 = clt_r(v27, splat(1u32 as u32));
			v30 = bic_r(v23, v29);
			v32 = bsl_r(v23, bsl_r(v30, v27, splat(1u32 as u32)), splat(1u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(1u32 as u32);
			break 'b3;
		}
	}
	v37 = ceq_r(a1, splat(4294967295u32 as u32));
	v38 = bic_r(v2, v37);
	v40 = bsl_r(v38, add_r(a1, splat(1u32 as u32)), splat(4294967295u32 as u32));
	v41 = cat_w(a1, R([vdupq_n_u32(0); 8]));
	v45 = lt64(splat64(4294967295u64 as u64), add64(v41, cat_w(v35, R([vdupq_n_u32(0); 8]))));
	v46 = bic_r(v2, v45);
	v48 = bsl_r(v46, add_r(a1, v35), splat(4294967295u32 as u32));
	v50 = clt_r(v48, v40);
	v51 = bic_r(v2, v50);
	v52 = bsl_r(v51, v48, v40);
	v57 = (((v16.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v59 = clt_r(v52, splat(v57 as u32));
	v60 = bic_r(v2, v59);
	v61 = bsl_r(v60, splat(v57 as u32), v52);
	v63 = clt_r(v61, v40);
	v64 = bic_r(v2, v63);
	v65 = bsl_r(v64, v61, v40);
	v67 = clt_r(v65, a2);
	v68 = bic_r(v2, v67);
	return bsl_r(v68, splat(4294967295u32 as u32), v65);
}

/// `tape_siblings_end`, called.
#[inline(never)]
unsafe extern "C" fn b8_tape_siblings_end(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v5: R<8>;
	let mut v7: R<8>;
	let mut v8: R<8>;
	let mut v9: bool;
	let mut v11: R<8>;
	let mut v12: R<8>;
	let mut v15: R<8>;
	'b3: {
		v0 = k;
		v5 = b10_tape_parent(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v7 = ceq_r(v5, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = b4_tape_end_of(cx, fp.wrapping_add(6144), v8[0], v8[1], v8[2], v8[3], v8[4], v8[5], v8[6], v8[7], a0, v5[0], v5[1], v5[2], v5[3], v5[4], v5[5], v5[6], v5[7]);
			v12 = bsl_r(v8, v11, splat(0u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v15;
}

/// `tape_code`, called.
#[inline(never)]
unsafe extern "C" fn b9_tape_code(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v0: R<8>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<8>;
	let mut v13: bool;
	let mut v15: R<8>;
	let mut v18: R<8>;
	let mut v19: R<8>;
	let mut v20: R<8>;
	let mut v21: R<8>;
	let mut v24: u64;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		v12 = b1_tape_number(cx, fp.wrapping_add(6144), v0[0], v0[1], v0[2], v0[3], v0[4], v0[5], v0[6], v0[7], a0, a1[0], a1[1], a1[2], a1[3], a1[4], a1[5], a1[6], a1[7]);
		v13 = (v8 != 0u32);
		if v13 {
			v15 = cge_r(v12, splat(v8 as u32));
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v13 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v19 = v18;
	v20 = and_r(v0, v19);
	v21 = bsl_r(v20, splat(0u32 as u32), v12);
	v24 = v9.wrapping_add(((((v11 as i32)) as u64)));
	return add64(splat64(v24 as u64), mul64(cat_w(v21, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
}

/// `tape_parent`, called.
#[inline(never)]
unsafe extern "C" fn b10_tape_parent(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t) -> R<8> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7]);
	let mut v4: R<8>;
	let mut v8: R<8>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: R<8>;
	let mut v22: R<8>;
	let mut v23: u64;
	let mut v24: R<8>;
	let mut v25: bool;
	let mut v27: R<8>;
	let mut v28: R<16>;
	let mut v31: R<8>;
	let mut v32: R<8>;
	let mut v34: R<16>;
	let mut v35: R<8>;
	let mut v36: R<8>;
	let mut v37: bool;
	let mut v72: R<8>;
	let mut v73: R<16>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v41: R<8>;
	let mut v44: R<8>;
	let mut v45: R<8>;
	let mut v46: R<16>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: bool;
	let mut v77: bool;
	let mut v52: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: R<16>;
	let mut v58: R<16>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v62: R<8>;
	let mut v63: R<8>;
	let mut v64: R<16>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v69: R<16>;
	let mut v83: u64;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v79: R<8>;
	let mut v95: R<8>;
	let mut v96: R<8>;
	let mut v99: R<8>;
	let mut v100: R<16>;
	let mut v101: R<8>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v106: R<8>;
	let mut v107: R<8>;
	let mut v109: R<8>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: bool;
	let mut v115: R<8>;
	let mut v116: R<16>;
	let mut v119: R<8>;
	let mut v120: R<8>;
	let mut v122: R<16>;
	let mut v123: R<8>;
	let mut v124: R<8>;
	let mut v125: bool;
	let mut v128: R<16>;
	let mut v132: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: R<16>;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: bool;
	let mut v129: R<16>;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: R<16>;
	let mut v149: R<16>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v159: R<16>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 8]);
		v13 = 0u32;
		v14 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v14 as u64) as *mut u8, 160);
		v16 = (((v14 as u64)) as *const u64).read_unaligned();
		v17 = v14.wrapping_add(16u64);
		v18 = (fp as u64).wrapping_add(8);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v21 = ceq_r(a1, splat(0u32 as u32));
		v22 = and_r(v4, v21);
		v23 = (4294967295u32 as u64);
		v24 = bic_r(v4, v22);
		v25 = any(&v24);
		if v25 {
			v27 = sub_r(a1, splat(1u32 as u32));
			v28 = b11_clif_f16_get(cx, fp.wrapping_add(13824), v24[0], v24[1], v24[2], v24[3], v24[4], v24[5], v24[6], v24[7], v16, v17, v19, 0u32, v27[0], v27[1], v27[2], v27[3], v27[4], v27[5], v27[6], v27[7]);
			v31 = eq64(and_r(v28, splat64(1u64 as u64)), splat64(0u64 as u64));
			v32 = and_r(v24, v31);
			v34 = bsl_w(v32, cat_w(v27, R([vdupq_n_u32(0); 8])), splat64(v23 as u64));
			v35 = orr_r(v22, v32);
			v36 = bic_r(v24, v35);
			v37 = any(&v36);
			if v37 {
				v41 = lo::<8, 16>(shr64(v28, (2u64 as u32) % 64));
				v44 = cge_r(sub_r(v41, splat(1u32 as u32)), a1);
				v45 = and_r(v36, v44);
				v46 = bsl_w(v45, splat64(v23 as u64), v34);
				v47 = orr_r(v35, v45);
				v48 = bic_r(v36, v47);
				v49 = any(&v48);
				if v49 {
					v52 = sub_r(a1, v41);
					v55 = ne64(and_r(v28, splat64(2u64 as u64)), splat64(0u64 as u64));
					v56 = and_r(v48, v55);
					v57 = cat_w(v52, R([vdupq_n_u32(0); 8]));
					v58 = bsl_w(v56, v57, v46);
					v59 = orr_r(v47, v56);
					v60 = bic_r(v48, v59);
					v62 = ceq_r(v52, splat(0u32 as u32));
					v63 = and_r(v60, v62);
					v64 = bsl_w(v63, splat64(v23 as u64), v58);
					v65 = orr_r(v59, v63);
					v66 = bic_r(v60, v65);
					v69 = bsl_w(v66, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v57), v64);
					(v72, v73, v74, v75, v76) = (v4, v69, splat(0u32 as u32), splat(v13 as u32), v8);
					break 'b5;
				} else {
					(v72, v73, v74, v75, v76) = (v4, v46, splat(0u32 as u32), splat(v13 as u32), v8);
					break 'b5;
				}
			} else {
				(v72, v73, v74, v75, v76) = (v4, v34, splat(0u32 as u32), splat(v13 as u32), v8);
				break 'b5;
			}
		} else {
			(v72, v73, v74, v75, v76) = (v4, splat64(v23 as u64), splat(0u32 as u32), splat(v13 as u32), v8);
			break 'b5;
		}
	}
	'l5: loop {
		'b12: {
			v77 = any(&v72);
			if v77 {
				v83 = 1u64.wrapping_shl(32u64 as u32);
				v86 = ne64(and_r(v73, splat64(v83 as u64)), splat64(0u64 as u64));
				v87 = and_r(v72, v86);
				v88 = any(&v87);
				if v88 {
					'b15: {
						v91 = (words8(v74)[first(&v87) & 31] as u32);
						if ((v91 >= 8u32)) {
							v95 = bsl_r(v87, splat(4294967295u32 as u32), v75);
							v96 = orr_r(v76, v87);
							(v99, v100, v101, v102) = (v96, v73, v74, v95);
							break 'b15;
						} else {
							if v88 {
								'b22: {
									v106 = bsl_r(v87, add_r(v74, splat(1u32 as u32)), v74);
									v107 = lo::<8, 16>(v73);
									v109 = ceq_r(v107, splat(0u32 as u32));
									v110 = and_r(v87, v109);
									v111 = bic_r(v87, v110);
									v112 = any(&v111);
									if v112 {
										v115 = sub_r(v107, splat(1u32 as u32));
										v116 = b11_clif_f16_get(cx, fp.wrapping_add(13824), v111[0], v111[1], v111[2], v111[3], v111[4], v111[5], v111[6], v111[7], v16, v17, v19, 0u32, v115[0], v115[1], v115[2], v115[3], v115[4], v115[5], v115[6], v115[7]);
										v119 = eq64(and_r(v116, splat64(1u64 as u64)), splat64(0u64 as u64));
										v120 = and_r(v111, v119);
										v122 = bsl_w(v120, cat_w(v115, R([vdupq_n_u32(0); 8])), splat64(v23 as u64));
										v123 = orr_r(v110, v120);
										v124 = bic_r(v111, v123);
										v125 = any(&v124);
										if v125 {
											v132 = lo::<8, 16>(shr64(v116, (2u64 as u32) % 64));
											v135 = cge_r(sub_r(v132, splat(1u32 as u32)), v107);
											v136 = and_r(v124, v135);
											v137 = bsl_w(v136, splat64(v23 as u64), v122);
											v138 = orr_r(v123, v136);
											v139 = bic_r(v124, v138);
											v140 = any(&v139);
											if v140 {
												v143 = sub_r(v107, v132);
												v146 = ne64(and_r(v116, splat64(2u64 as u64)), splat64(0u64 as u64));
												v147 = and_r(v139, v146);
												v148 = cat_w(v143, R([vdupq_n_u32(0); 8]));
												v149 = bsl_w(v147, v148, v137);
												v150 = orr_r(v138, v147);
												v151 = bic_r(v139, v150);
												v153 = ceq_r(v143, splat(0u32 as u32));
												v154 = and_r(v151, v153);
												v155 = bsl_w(v154, splat64(v23 as u64), v149);
												v156 = orr_r(v150, v154);
												v157 = bic_r(v151, v156);
												v159 = bsl_w(v157, orr_r(splat64(v83 as u64), v148), v155);
												v128 = v159;
												break 'b22;
											} else {
												v128 = v137;
												break 'b22;
											}
										} else {
											v128 = v122;
											break 'b22;
										}
									} else {
										v128 = splat64(v23 as u64);
										break 'b22;
									}
								}
								v129 = bsl_w(v87, v128, v73);
								(v99, v100, v101, v102) = (v76, v129, v106, v75);
								break 'b15;
							} else {
								(v99, v100, v101, v102) = (v76, v73, v74, v75);
								break 'b15;
							}
						}
					}
					v103 = bic_r(v87, v99);
					(v72, v73, v74, v75, v76) = (v103, v100, v101, v102, v99);
					continue 'l5;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v79 = bic_r(v4, v76);
		return bsl_r(v79, (lo::<8, 16>(v73)), v75);
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b11_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v11: R<8>;
	let mut v16: R<8>;
	let mut v27: u32;
	let mut v29: u64;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v53: u32;
	let mut v54: R<8>;
	let mut v59: u32;
	let mut v60: R<8>;
	let mut v79: R<8>;
	let mut v68: u32;
	let mut v70: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v76: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v93: u64;
	let mut v100: u64;
	let mut v98: u64;
	let mut v91: R<8>;
	let mut v102: R<8>;
	let mut v103: R<16>;
	let mut v108: R<16>;
	let mut v109: R<16>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u32;
	let mut v122: i32;
	let mut v126: R<16>;
	let mut v136: u32;
	let mut v134: u32;
	let mut v137: u32;
	let mut v141: i32;
	let mut v151: u32;
	let mut v149: u32;
	let mut v152: R<8>;
	let mut v153: u64;
	let mut v155: R<16>;
	let mut v159: R<8>;
	let mut v160: R<16>;
	let mut v163: R<16>;
	let mut v165: u64;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v170: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v178: R<16>;
	let mut v180: R<8>;
	let mut v183: i32;
	let mut v193: u32;
	let mut v191: u32;
	let mut v197: u64;
	let mut v202: R<8>;
	let mut v203: u64;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v212: u32;
	let mut v214: R<8>;
	let mut v215: R<8>;
	let mut v216: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: R<8>;
	let mut v225: i32;
	let mut v236: u32;
	let mut v234: u32;
	let mut v239: u64;
	let mut v241: R<16>;
	let mut v243: R<8>;
	let mut v244: R<8>;
	let mut v245: R<8>;
	let mut v246: bool;
	let mut v248: R<16>;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v253: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: R<16>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v266: R<16>;
	let mut v267: R<16>;
	let mut v269: R<8>;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v279: R<16>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v284: R<8>;
	let mut v285: u64;
	let mut v287: R<16>;
	let mut v290: R<8>;
	let mut v305: R<16>;
	let mut v293: R<16>;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v298: R<8>;
	let mut v299: u64;
	let mut v301: R<16>;
	let mut v312: R<8>;
	let mut v313: R<16>;
	let mut v308: R<8>;
	let mut v318: R<16>;
	let mut v330: R<8>;
	let mut v331: R<16>;
	let mut v320: R<8>;
	let mut v323: R<16>;
	let mut v326: R<16>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v336: R<8>;
	let mut v337: bool;
	let mut v348: R<8>;
	let mut v349: R<8>;
	let mut v350: bool;
	let mut v339: R<8>;
	let mut v354: R<16>;
	let mut v356: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v364: R<16>;
	let mut v365: R<16>;
	let mut v368: R<16>;
	let mut v370: R<16>;
	let mut v372: R<16>;
	let mut v376: R<16>;
	let mut v377: R<8>;
	let mut v379: R<8>;
	let mut v380: R<8>;
	let mut v386: R<16>;
	let mut v387: R<16>;
	let mut v390: R<8>;
	let mut v391: R<8>;
	let mut v392: bool;
	let mut v340: R<8>;
	let mut v341: R<8>;
	let mut v344: i32;
	let mut v395: R<8>;
	let mut v405: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v413: R<16>;
	let mut v415: R<8>;
	let mut v416: R<8>;
	let mut v418: R<8>;
	let mut v420: R<16>;
	let mut v421: bool;
	let mut v425: R<16>;
	let mut v448: R<8>;
	let mut v449: R<16>;
	let mut v429: R<16>;
	let mut v430: R<16>;
	let mut v433: R<16>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v438: R<8>;
	let mut v443: R<16>;
	let mut v452: u64;
	let mut v459: u64;
	let mut v457: u64;
	let mut v461: R<16>;
	'b3: {
		v11 = k;
		v16 = R([vdupq_n_u32(0); 8]);
		v27 = 0u32;
		v29 = 0u64;
		v43 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v46 = (v43.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v47 = 1u32.wrapping_add(a3);
		v48 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v53 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = mul_r(v48, splat(v53 as u32));
		v59 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v60 = add_r(v54, splat(v59 as u32));
		if ((v47 == 0u32)) {
			v79 = v60;
			break 'b3;
		} else {
			'b8: {
				v68 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v70 = sub_r(splat(v68 as u32), ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v48.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v72 = clt_r(v70, splat(1024u32 as u32));
				v73 = bic_r(v11, v72);
				v74 = bsl_r(v73, splat(1024u32 as u32), v70);
				v76 = 20u32.wrapping_add(4u32.wrapping_mul(v47));
				if ((v76 == 12u32)) {
					v89 = 16u32;
					break 'b8;
				} else {
					v87 = (((a1.wrapping_add((((v76.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = v87;
					break 'b8;
				}
			}
			v91 = add_r(v60, mul_r(v74, splat(v89 as u32)));
			v79 = v91;
			break 'b3;
		}
	}
	'b9: {
		if ((v46 >= 8u32)) {
			v93 = (!0u64);
			v100 = v93;
			break 'b9;
		} else {
			v98 = 1u64.wrapping_shl(((v46.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v100 = v98;
			break 'b9;
		}
	}
	'b14: {
		v102 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v46 as u32));
		v103 = cat_w(v79, R([vdupq_n_u32(0); 8]));
		v108 = lda_u64(add64(splat64(a0 as u64), add64(v103, cat_w(v102, R([vdupq_n_u32(0); 8])))), v11);
		v109 = and_r(v108, splat64(v100 as u64));
		v111 = eq64(v109, splat64(v100 as u64));
		v112 = and_r(v11, v111);
		v113 = bic_r(v11, v111);
		v114 = any(&v112);
		if v114 {
			'b15: {
				v117 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v118 = 44u32.wrapping_add(v117);
				v122 = (words8(and_r(bsl_r(v112, splat(if ((v118 == 12u32)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v112) & 31] as i32);
				if ((v122 != 0)) {
					v136 = 16u32;
					break 'b15;
				} else {
					v134 = (((a1.wrapping_add((((v118.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = v134;
					break 'b15;
				}
			}
			'b18: {
				v137 = 60u32.wrapping_add(v117);
				v141 = (words8(and_r(bsl_r(v112, splat(if ((v137 == 12u32)) { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v112) & 31] as i32);
				if ((v141 != 0)) {
					v151 = 16u32;
					break 'b18;
				} else {
					v149 = (((a1.wrapping_add((((v137.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v151 = v149;
					break 'b18;
				}
			}
			'b21: {
				v152 = mul_r(v48, splat(4u32 as u32));
				v153 = (v151 as u64);
				v155 = add64(splat64(v153 as u64), cat_w(v152, R([vdupq_n_u32(0); 8])));
				if v114 {
					v159 = ld_u32((0u64.wrapping_add((v153 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v112, v152), 1);
					v160 = cat_w(v159, R([vdupq_n_u32(0); 8]));
					v163 = v160;
					break 'b21;
				} else {
					v163 = splat64(v29 as u64);
					break 'b21;
				}
			}
			'b24: {
				v165 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v167 = lo::<8, 16>(and_r(v163, splat64(v165 as u64)));
				v168 = add_r(v152, splat(4u32 as u32));
				v170 = add64(splat64(v153 as u64), cat_w(v168, R([vdupq_n_u32(0); 8])));
				if v114 {
					v174 = ld_u32((0u64.wrapping_add((v153 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v112, v168), 1);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v178 = v175;
					break 'b24;
				} else {
					v178 = splat64(v29 as u64);
					break 'b24;
				}
			}
			'b27: {
				v180 = lo::<8, 16>(and_r(v178, splat64(v165 as u64)));
				v183 = (words8(and_r(bsl_r(v112, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v112) & 31] as i32);
				if ((v183 != 0)) {
					v193 = 16u32;
					break 'b27;
				} else {
					v191 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v193 = v191;
					break 'b27;
				}
			}
			'b32: {
				if ((v193 != 0u32)) {
					v197 = ((v136 as u64)).wrapping_add(8u64);
					if ((v197 > ((v193 as u64)))) {
						(v202, v203, v204, v205, v206) = (v16, 0u64, v112, v167, v180);
						break 'b32;
					} else {
						if v114 {
							v212 = v193.wrapping_sub(v136).wrapping_sub(8u32);
							v214 = clt_r(v180, splat(v212 as u32));
							v215 = bic_r(v112, v214);
							v216 = bsl_r(v215, splat(v212 as u32), v180);
							v218 = clt_r(v167, v216);
							v219 = bic_r(v112, v218);
							v220 = bsl_r(v219, v216, v167);
							(v202, v203, v204, v205, v206) = (v112, v29, v16, v220, v216);
							break 'b32;
						} else {
							(v202, v203, v204, v205, v206) = (v112, v29, v16, v167, v180);
							break 'b32;
						}
					}
				} else {
					(v202, v203, v204, v205, v206) = (v112, v29, v16, v167, v180);
					break 'b32;
				}
			}
			v207 = any(&v202);
			if v207 {
				'b39: {
					v225 = (words8(and_r(bsl_r(v202, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v202) & 31] as i32);
					if ((v225 != 0)) {
						v236 = 16u32;
						break 'b39;
					} else {
						v234 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v236 = v234;
						break 'b39;
					}
				}
				'b42: {
					v239 = (((v236 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
					v241 = mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
					v243 = lt64(v241, splat64(v239 as u64));
					v244 = and_r(v202, v243);
					v245 = bic_r(v202, v243);
					v246 = any(&v244);
					if v246 {
						v248 = sub64(splat64(v239 as u64), v241);
						v250 = lt64(splat64(4u64 as u64), v248);
						v251 = bic_r(v244, v250);
						v253 = lo::<8, 16>(bsl_w(v251, v248, splat64(4u64 as u64)));
						v256 = v253;
						break 'b42;
					} else {
						v256 = splat(v27 as u32);
						break 'b42;
					}
				}
				v257 = bsl_r(v245, splat(0u32 as u32), v256);
				v259 = ceq_r(v257, splat(0u32 as u32));
				v260 = and_r(v202, v259);
				v261 = bsl_w(v260, splat64(0u64 as u64), splat64(v203 as u64));
				v262 = orr_r(v204, v260);
				v263 = bic_r(v202, v262);
				v264 = any(&v263);
				if v264 {
					'b49: {
						v266 = cat_w(v205, R([vdupq_n_u32(0); 8]));
						v267 = cat_w(v206, R([vdupq_n_u32(0); 8]));
						v269 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v271 = ceq_r(v269, splat(0u32 as u32));
						v272 = bic_r(v263, v271);
						v273 = any(&v272);
						if v273 {
							'b52: {
								v279 = add64(v266, mul64(splat64(2u64 as u64), cat_w(sub_r(v269, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
								v281 = lt64(v279, v267);
								v282 = bic_r(v272, v281);
								v284 = lo::<8, 16>(bsl_w(v282, v267, v279));
								v285 = (v136 as u64);
								v287 = add64(splat64(v285 as u64), cat_w(v284, R([vdupq_n_u32(0); 8])));
								if v273 {
									if v273 {
										v312 = ld_u16((0u64.wrapping_add((v285 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v272, v284), 1);
										v313 = cat_w(v312, R([vdupq_n_u32(0); 8]));
										v305 = v313;
										break 'b52;
									} else {
										v305 = splat64(v29 as u64);
										break 'b52;
									}
								} else {
									v305 = splat64(v29 as u64);
									break 'b52;
								}
							}
							v308 = bsl_r(v272, (lo::<8, 16>(and_r(v305, splat64(65535u64 as u64)))), splat(0u32 as u32));
							v290 = v308;
							break 'b49;
						} else {
							v290 = splat(0u32 as u32);
							break 'b49;
						}
					}
					'b57: {
						v293 = add64(v266, mul64(splat64(2u64 as u64), cat_w(v269, R([vdupq_n_u32(0); 8]))));
						v295 = lt64(v293, v267);
						v296 = bic_r(v263, v295);
						v298 = lo::<8, 16>(bsl_w(v296, v267, v293));
						v299 = (v136 as u64);
						v301 = add64(splat64(v299 as u64), cat_w(v298, R([vdupq_n_u32(0); 8])));
						if v264 {
							if v264 {
								v330 = ld_u16((0u64.wrapping_add((v299 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v263, v298), 1);
								v331 = cat_w(v330, R([vdupq_n_u32(0); 8]));
								v318 = v331;
								break 'b57;
							} else {
								v318 = splat64(v29 as u64);
								break 'b57;
							}
						} else {
							v318 = splat64(v29 as u64);
							break 'b57;
						}
					}
					v320 = lo::<8, 16>(and_r(v318, splat64(65535u64 as u64)));
					v323 = add64(v266, mul64(splat64(2u64 as u64), cat_w(v257, R([vdupq_n_u32(0); 8]))));
					v326 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
					(v334, v335, v336) = (v263, v290, v290);
					'l58: loop {
						'b63: {
							v337 = any(&v334);
							if v337 {
								v348 = clt_r(v335, v320);
								v349 = and_r(v334, v348);
								v350 = any(&v349);
								if v350 {
									v354 = add64(v323, cat_w(v335, R([vdupq_n_u32(0); 8])));
									v356 = lt64(v354, v267);
									v357 = bic_r(v349, v356);
									v359 = lo::<8, 16>(bsl_w(v357, v267, v354));
									v364 = ld_u64((0u64.wrapping_add((v299 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v349, v359), 1);
									v365 = orr_r(v364, splat64(9259542123273814144u64 as u64));
									v368 = sub64(v365, and_r(v326, splat64(((!9259542123273814144u64)) as u64)));
									v370 = and_r(mvn_r(v364), v326);
									v372 = mvn_r(eor_r(v364, v326));
									v376 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v370, and_r(v372, mvn_r(v368))));
									v377 = sub_r(v320, v335);
									v379 = cge_r(v377, splat(8u32 as u32));
									v380 = bic_r(v349, v379);
									v386 = bsl_w(v380, and_r(v376, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v377), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v376);
									v387 = { let w0 = l64(v386); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v390 = bsl_r(v349, add_r(v336, (lo::<8, 16>(v387))), v336);
									v391 = bic_r(v349, v262);
									v392 = any(&v391);
									if v392 {
										v395 = add_r(v335, splat(8u32 as u32));
										(v334, v335, v336) = (v391, v395, v390);
										continue 'l58;
									} else {
										v339 = v390;
										break 'b63;
									}
								} else {
									v339 = v336;
									break 'b63;
								}
							} else {
								v339 = v336;
								break 'b63;
							}
						}
						'b68: {
							v340 = bic_r(v263, v262);
							v341 = bsl_r(v340, v339, v290);
							v344 = (words8(and_r(bsl_r(v340, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 })), splat(1)))[first(&v340) & 31] as i32);
							if ((v344 != 0)) {
								v405 = 16u32;
								break 'b68;
							} else {
								v403 = (((base_on(&v340, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v405 = v403;
								break 'b68;
							}
						}
						'b73: {
							v409 = (v405.wrapping_shr(((v117.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v413 = add64(v266, mul64(splat64(2u64 as u64), cat_w(sub_r(v257, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
							v415 = lt64(v413, v267);
							v416 = bic_r(v340, v415);
							v418 = lo::<8, 16>(bsl_w(v416, v267, v413));
							v420 = add64(splat64(v299 as u64), cat_w(v418, R([vdupq_n_u32(0); 8])));
							v421 = any(&v340);
							if v421 {
								if v421 {
									v448 = ld_u16((0u64.wrapping_add((v299 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v340, v418), 1);
									v449 = cat_w(v448, R([vdupq_n_u32(0); 8]));
									v425 = v449;
									break 'b73;
								} else {
									v425 = splat64(v29 as u64);
									break 'b73;
								}
							} else {
								v425 = splat64(v29 as u64);
								break 'b73;
							}
						}
						'b76: {
							v429 = add64(v323, cat_w((lo::<8, 16>(and_r(v425, splat64(65535u64 as u64)))), R([vdupq_n_u32(0); 8])));
							v430 = cat_w(v341, R([vdupq_n_u32(0); 8]));
							v433 = add64(v429, mul64(v430, splat64(((v409 as u64)) as u64)));
							v435 = lt64(v433, v267);
							v436 = bic_r(v340, v435);
							v438 = lo::<8, 16>(bsl_w(v436, v267, v433));
							v443 = ld_u64(base_on(&v340, 0u64.wrapping_add((v299 as u64)).wrapping_add((a0 as u64))), ix_on(v340, v438), 1);
							if ((v409 >= 8u32)) {
								v452 = (!0u64);
								v459 = v452;
								break 'b76;
							} else {
								v457 = 1u64.wrapping_shl(((v409.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v459 = v457;
								break 'b76;
							}
						}
						v461 = bsl_w(v340, and_r(v443, splat64(v459 as u64)), v261);
						v126 = v461;
						break 'b14;
					}
				} else {
					v126 = v261;
					break 'b14;
				}
			} else {
				v126 = splat64(v203 as u64);
				break 'b14;
			}
		} else {
			v126 = splat64(v29 as u64);
			break 'b14;
		}
	}
	return bsl_w(v113, v109, v126);
}

/// `label_leaves_mixed`, called.
#[inline(never)]
unsafe extern "C" fn b12_label_leaves_mixed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a4: u64, a5: u32, a6: u32) {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v9: R<8>;
	let mut v17: R<8>;
	let mut v23: u64;
	let mut v35: R<8>;
	let mut v36: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: bool;
	let mut v43: R<8>;
	let mut v44: R<8>;
	let mut v45: bool;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v71: u64;
	let mut v75: R<8>;
	let mut v76: u64;
	let mut v77: bool;
	let mut v81: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v101: R<8>;
	let mut v102: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v257: u64;
	let mut v103: bool;
	let mut v105: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u32;
	let mut v121: u64;
	let mut v125: R<8>;
	let mut v126: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v127: bool;
	let mut v129: u64;
	let mut v299: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u64;
	let mut v149: R<8>;
	let mut v150: u64;
	let mut v151: bool;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v173: R<8>;
	let mut v174: u64;
	let mut v175: bool;
	let mut v177: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u32;
	let mut v193: u64;
	let mut v197: R<8>;
	let mut v198: u64;
	let mut v199: bool;
	let mut v201: u64;
	let mut v204: u64;
	let mut v206: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u32;
	let mut v217: u64;
	let mut v221: R<8>;
	let mut v222: u64;
	let mut v223: bool;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u64;
	let mut v238: u32;
	let mut v241: u64;
	let mut v245: R<8>;
	let mut v246: u64;
	let mut v247: u64;
	let mut v249: u64;
	v9 = k;
	v17 = R([vdupq_n_u32(0); 8]);
	v23 = 0u64;
	(v35, v36, v37, v38, v39) = (v9, false, v23, v23, v23);
	'l1: loop {
		v40 = any(&v35);
		if v40 {
			v43 = splat(if ((!v36)) { u32::MAX } else { 0 });
			v44 = and_r(v35, v43);
			v45 = any(&v44);
			if v45 {
				'b13: {
					'b8: {
						v48 = (fp as u64).wrapping_add(4352);
						v51 = a0.wrapping_add((((a5 as u64)).wrapping_mul(140u64)));
						core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 140);
						v53 = (fp as u64).wrapping_add(21248);
						core::ptr::copy((v51 as u64) as *const u8, (v53 as u64) as *mut u8, 140);
						v55 = (fp as u64).wrapping_add(36608);
						core::ptr::copy((v51 as u64) as *const u8, (v55 as u64) as *mut u8, 140);
						v57 = (fp as u64).wrapping_add(36732);
						v58 = (((v57 as u64)) as *const u32).read_unaligned();
						v59 = a4.wrapping_add(64u64);
						v60 = (((v59 as u64)) as *const u64).read_unaligned();
						v62 = (((v60.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v62 == v58)) {
							v66 = (((a4 as u64)) as *const u64).read_unaligned();
							v67 = (((v59 as u64)) as *const u64).read_unaligned();
							v69 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v71 = v66.wrapping_sub(((v69 as u64)));
							(v75, v76) = (v17, v71);
							break 'b8;
						} else {
							if ((v62 == 0u32)) {
								v81 = 0u64;
								break 'b13;
							} else {
								(v75, v76) = (v44, v23);
								break 'b8;
							}
						}
					}
					v77 = any(&v75);
					if v77 {
						'b18: {
							v84 = (((v59 as u64)) as *const u64).read_unaligned();
							v86 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v86 == v58)) {
								v91 = (((a4.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v92 = (((v59 as u64)) as *const u64).read_unaligned();
								v94 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v97 = if any(&v75) { v91.wrapping_sub(((v94 as u64))) } else { v76 };
								(v101, v102) = (v17, v97);
								break 'b18;
							} else {
								if ((v86 == 0u32)) {
									v105 = if any(&v75) { 0u64 } else { v76 };
									v81 = v105;
									break 'b13;
								} else {
									(v101, v102) = (v75, v76);
									break 'b18;
								}
							}
						}
						v103 = any(&v101);
						if v103 {
							'b30: {
								v108 = (((v59 as u64)) as *const u64).read_unaligned();
								v110 = (((v108.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v110 == v58)) {
									v115 = (((a4.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v116 = (((v59 as u64)) as *const u64).read_unaligned();
									v118 = (((v116.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v121 = if any(&v101) { v115.wrapping_sub(((v118 as u64))) } else { v102 };
									(v125, v126) = (v17, v121);
									break 'b30;
								} else {
									if ((v110 == 0u32)) {
										v129 = if any(&v101) { 0u64 } else { v102 };
										v81 = v129;
										break 'b13;
									} else {
										(v125, v126) = (v101, v102);
										break 'b30;
									}
								}
							}
							v127 = any(&v125);
							if v127 {
								'b40: {
									v132 = (((v59 as u64)) as *const u64).read_unaligned();
									v134 = (((v132.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v134 == v58)) {
										v139 = (((a4.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v140 = (((v59 as u64)) as *const u64).read_unaligned();
										v142 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v145 = if any(&v125) { v139.wrapping_sub(((v142 as u64))) } else { v126 };
										(v149, v150) = (v17, v145);
										break 'b40;
									} else {
										if ((v134 == 0u32)) {
											v153 = if any(&v125) { 0u64 } else { v126 };
											v81 = v153;
											break 'b13;
										} else {
											(v149, v150) = (v125, v126);
											break 'b40;
										}
									}
								}
								v151 = any(&v149);
								if v151 {
									'b47: {
										v156 = (((v59 as u64)) as *const u64).read_unaligned();
										v158 = (((v156.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v158 == v58)) {
											v163 = (((a4.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v164 = (((v59 as u64)) as *const u64).read_unaligned();
											v166 = (((v164.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v169 = if any(&v149) { v163.wrapping_sub(((v166 as u64))) } else { v150 };
											(v173, v174) = (v17, v169);
											break 'b47;
										} else {
											if ((v158 == 0u32)) {
												v177 = if any(&v149) { 0u64 } else { v150 };
												v81 = v177;
												break 'b13;
											} else {
												(v173, v174) = (v149, v150);
												break 'b47;
											}
										}
									}
									v175 = any(&v173);
									if v175 {
										'b54: {
											v180 = (((v59 as u64)) as *const u64).read_unaligned();
											v182 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v182 == v58)) {
												v187 = (((a4.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v188 = (((v59 as u64)) as *const u64).read_unaligned();
												v190 = (((v188.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v193 = if any(&v173) { v187.wrapping_sub(((v190 as u64))) } else { v174 };
												(v197, v198) = (v17, v193);
												break 'b54;
											} else {
												if ((v182 == 0u32)) {
													v201 = if any(&v173) { 0u64 } else { v174 };
													v81 = v201;
													break 'b13;
												} else {
													(v197, v198) = (v173, v174);
													break 'b54;
												}
											}
										}
										v199 = any(&v197);
										if v199 {
											'b61: {
												v204 = (((v59 as u64)) as *const u64).read_unaligned();
												v206 = (((v204.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v206 == v58)) {
													v211 = (((a4.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v212 = (((v59 as u64)) as *const u64).read_unaligned();
													v214 = (((v212.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v217 = if any(&v197) { v211.wrapping_sub(((v214 as u64))) } else { v198 };
													(v221, v222) = (v17, v217);
													break 'b61;
												} else {
													if ((v206 == 0u32)) {
														v225 = if any(&v197) { 0u64 } else { v198 };
														v81 = v225;
														break 'b13;
													} else {
														(v221, v222) = (v197, v198);
														break 'b61;
													}
												}
											}
											v223 = any(&v221);
											if v223 {
												'b68: {
													v228 = (((v59 as u64)) as *const u64).read_unaligned();
													v230 = (((v228.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v230 == v58)) {
														v235 = (((a4.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v236 = (((v59 as u64)) as *const u64).read_unaligned();
														v238 = (((v236.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v241 = if any(&v221) { v235.wrapping_sub(((v238 as u64))) } else { v222 };
														(v245, v246) = (v17, v241);
														break 'b68;
													} else {
														if ((v230 == 0u32)) {
															v249 = if any(&v221) { 0u64 } else { v222 };
															v81 = v249;
															break 'b13;
														} else {
															(v245, v246) = (v221, v222);
															break 'b68;
														}
													}
												}
												v247 = if any(&v245) { 0u64 } else { v246 };
												v81 = v247;
												break 'b13;
											} else {
												v81 = v222;
												break 'b13;
											}
										} else {
											v81 = v198;
											break 'b13;
										}
									} else {
										v81 = v174;
										break 'b13;
									}
								} else {
									v81 = v150;
									break 'b13;
								}
							} else {
								v81 = v126;
								break 'b13;
							}
						} else {
							v81 = v102;
							break 'b13;
						}
					} else {
						v81 = v76;
						break 'b13;
					}
				}
				'b21: {
					if ((v81 != 0u64)) {
						v252 = (((v55 as u64)) as *const u32).read_unaligned();
						v254 = v81.wrapping_add(((v252 as u64)));
						v257 = v254;
						break 'b21;
					} else {
						v257 = v81;
						break 'b21;
					}
				}
				v258 = if any(&v44) { v257 } else { v37 };
				v260 = (((a4.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v261 = if any(&v44) { v260 } else { v38 };
				v262 = (fp as u64).wrapping_add(25856);
				v263 = v262.wrapping_add(16u64);
				core::ptr::copy((v53 as u64) as *const u8, (v263 as u64) as *mut u8, 140);
				v265 = (fp as u64).wrapping_add(8960);
				v266 = v265.wrapping_add(16u64);
				core::ptr::copy((v53 as u64) as *const u8, (v266 as u64) as *mut u8, 140);
				v268 = v265.wrapping_add(0u64);
				(((v268 as u64)) as *mut u64).write_unaligned(v258);
				(((v265.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v261);
				v272 = (((v268 as u64)) as *const u64).read_unaligned();
				v273 = if any(&v44) { v272 } else { v39 };
				v274 = (fp as u64).wrapping_add(4360);
				v275 = (((v274 as u64)) as *const u32).read_unaligned();
				v276 = v275.checked_div(32u32).unwrap_or(0);
				v278 = v276.wrapping_add(2u32.wrapping_mul(a5));
				if ((a6 >= v278)) {
					v281 = a6.wrapping_sub(v278);
					v282 = (fp as u64).wrapping_add(4356);
					v283 = (((v282 as u64)) as *const u32).read_unaligned();
					v284 = v281.wrapping_mul(32u32);
					if ((v284 < v283)) {
						'b37: {
							v288 = (fp as u64).wrapping_add(4436);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v292 = v273.wrapping_add(((((v289 as i32)) as u64)));
							v293 = v283.wrapping_sub(v284);
							if ((32u32 < v293)) {
								v299 = 32u32;
								break 'b37;
							} else {
								v299 = v293;
								break 'b37;
							}
						}
						b13_label_leaves_tail(cx, fp.wrapping_add(20992), v44[0], v44[1], v44[2], v44[3], v44[4], v44[5], v44[6], v44[7], v265, v292, v278, v281, v284, v299);
						(v35, v36, v37, v38, v39) = (v44, true, v258, v261, v273);
						continue 'l1;
					} else {
						(v35, v36, v37, v38, v39) = (v44, true, v258, v261, v273);
						continue 'l1;
					}
				} else {
					(v35, v36, v37, v38, v39) = (v44, true, v258, v261, v273);
					continue 'l1;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `label_leaves_tail`, called.
#[inline(never)]
unsafe extern "C" fn b13_label_leaves_tail(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a5: u32, a6: u32, a7: u32, a8: u32) {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a2: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<8>;
	let mut v14: R<8>;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v49: bool;
	let mut v53: bool;
	let mut v79: R<8>;
	let mut v80: u32;
	let mut v66: u32;
	let mut v81: bool;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: bool;
	let mut v90: u32;
	let mut v91: u64;
	let mut v93: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v115: u32;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v134: R<8>;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: bool;
	let mut v164: R<8>;
	let mut v165: u32;
	let mut v166: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: bool;
	let mut v132: R<8>;
	let mut v167: bool;
	let mut v191: u32;
	let mut v192: u32;
	let mut v196: R<8>;
	let mut v197: u32;
	let mut v198: u32;
	let mut v145: u64;
	let mut v149: u32;
	let mut v155: u32;
	let mut v170: R<8>;
	let mut v171: R<8>;
	let mut v172: bool;
	let mut v199: bool;
	let mut v230: R<8>;
	let mut v231: u32;
	let mut v232: R<8>;
	let mut v158: u32;
	let mut v175: u64;
	let mut v179: u32;
	let mut v185: u32;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: bool;
	let mut v233: bool;
	let mut v256: R<8>;
	let mut v257: u32;
	let mut v258: R<8>;
	let mut v188: u32;
	let mut v207: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v214: bool;
	let mut v221: u32;
	let mut v236: R<8>;
	let mut v237: R<8>;
	let mut v238: bool;
	let mut v259: bool;
	let mut v282: R<8>;
	let mut v283: u32;
	let mut v284: R<8>;
	let mut v473: u32;
	let mut v224: u32;
	let mut v242: R<8>;
	let mut v247: R<8>;
	let mut v262: R<8>;
	let mut v263: R<8>;
	let mut v264: bool;
	let mut v285: bool;
	let mut v335: R<8>;
	let mut v336: u32;
	let mut v337: R<8>;
	let mut v386: R<8>;
	let mut v387: u32;
	let mut v388: u32;
	let mut v250: u32;
	let mut v268: R<8>;
	let mut v273: R<8>;
	let mut v288: R<8>;
	let mut v289: R<8>;
	let mut v290: bool;
	let mut v338: bool;
	let mut v389: bool;
	let mut v276: u32;
	let mut v293: u32;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v298: R<8>;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: R<8>;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v343: bool;
	let mut v392: R<8>;
	let mut v393: R<8>;
	let mut v394: bool;
	let mut v302: bool;
	let mut v346: u32;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v351: R<8>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v403: u32;
	let mut v405: R<8>;
	let mut v406: R<8>;
	let mut v407: bool;
	let mut v311: R<8>;
	let mut v312: R<8>;
	let mut v313: bool;
	let mut v304: R<8>;
	let mut v355: bool;
	let mut v410: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v420: R<8>;
	let mut v421: u32;
	let mut v422: bool;
	let mut v423: R<8>;
	let mut v418: u32;
	let mut v316: R<8>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v321: R<8>;
	let mut v322: R<8>;
	let mut v323: R<8>;
	let mut v324: bool;
	let mut v308: R<8>;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v366: bool;
	let mut v357: R<8>;
	let mut v424: bool;
	let mut v327: R<8>;
	let mut v330: u32;
	let mut v369: R<8>;
	let mut v372: R<8>;
	let mut v373: R<8>;
	let mut v374: R<8>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v377: bool;
	let mut v361: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v435: bool;
	let mut v426: bool;
	let mut v461: u32;
	let mut v380: R<8>;
	let mut v383: u32;
	let mut v438: u64;
	let mut v442: u16;
	let mut v443: u32;
	let mut v445: R<8>;
	let mut v446: R<8>;
	let mut v447: bool;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: bool;
	let mut v430: u32;
	let mut v458: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 8]);
		v35 = (((a4.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a4.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v38 = (0u32 < v35);
		if v38 {
			v40 = 0u32;
			'l3: loop {
				'b11: {
					v44 = (((a2.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = (v44 & 255u32);
					if ((v45 != 18u32)) {
						if ((v45 != 19u32)) {
							if ((v45 != 21u32)) {
								if ((v45 != 22u32)) {
									v48 = true;
									break 'b4;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v53 = any(&v3);
				if v53 {
					v66 = v40.wrapping_add(1u32);
					if v53 {
						if ((v66 < v35)) {
							v40 = v66;
							continue 'l3;
						} else {
							v48 = false;
							break 'b4;
						}
					} else {
						v48 = false;
						break 'b4;
					}
				} else {
					v48 = false;
					break 'b4;
				}
			}
		} else {
			v48 = false;
			break 'b4;
		}
	}
	v49 = any(&v3);
	if v49 {
		'b19: {
			if v48 {
				(v79, v80) = (v3, 0u32);
				'l18: loop {
					v81 = any(&v79);
					if v81 {
						v84 = splat(if ((v80 < a8)) { u32::MAX } else { 0 });
						v85 = and_r(v79, v84);
						v86 = any(&v85);
						if v86 {
							v90 = b15_tape_number(cx, fp.wrapping_add(25088), v85[0], v85[1], v85[2], v85[3], v85[4], v85[5], v85[6], v85[7], a0, a7.wrapping_add(v80));
							v91 = (fp as u64).wrapping_add(9216);
							v93 = ((v80 as u64)).wrapping_mul(4u64);
							(((v91.wrapping_add(v93) as u64)) as *mut u32).write_unaligned(v90);
							v100 = (((a1.wrapping_add((((((v90 as u64)).wrapping_mul(24u64)) as u64))) as u64)) as *const u64).read_unaligned();
							v101 = (fp as u64).wrapping_add(13312);
							v102 = v101.wrapping_add(v93);
							(((v102 as u64)) as *mut u32).write_unaligned(((v100 as u32)));
							v105 = (fp as u64).wrapping_add(17408);
							v106 = v105.wrapping_add(v93);
							(((v106 as u64)) as *mut u32).write_unaligned(((v100.wrapping_shr(32u64 as u32) as u32)));
							if v86 {
								v112 = v80.wrapping_add(1u32);
								(v79, v80) = (v85, v112);
								continue 'l18;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
			} else {
				break 'b19;
			}
		}
		if v49 {
			if v38 {
				v115 = 0u32;
				'l36: loop {
					'b49: {
						v119 = (((a2.wrapping_add((((v115 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v120 = (v119 & 255u32);
						v121 = v119.wrapping_shr(8u32 as u32);
						if ((v120 == 1u32)) {
							(v134, v135, v136) = (v3, 0u32, 0u32);
							'l39: loop {
								v137 = any(&v134);
								if v137 {
									v140 = splat(if ((v135 < a8)) { u32::MAX } else { 0 });
									v141 = and_r(v134, v140);
									v142 = any(&v141);
									if v142 {
										v145 = (fp as u64).wrapping_add(13312);
										v149 = (((v145.wrapping_add((((v135 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										v155 = if any(&v141) { ((v136 | (((((((v149 & 65535u32)) == v121)) as u32)).wrapping_shl(v135 as u32)))) } else { v136 };
										if v142 {
											v158 = v135.wrapping_add(1u32);
											(v134, v135, v136) = (v141, v158, v155);
											continue 'l39;
										} else {
											v132 = splat(v155 as u32);
											break 'b49;
										}
									} else {
										v132 = splat(v136 as u32);
										break 'b49;
									}
								} else {
									v132 = splat(v136 as u32);
									break 'b49;
								}
							}
						} else {
							if ((v120 == 2u32)) {
								(v164, v165, v166) = (v3, 0u32, 0u32);
								'l44: loop {
									v167 = any(&v164);
									if v167 {
										v170 = splat(if ((v165 < a8)) { u32::MAX } else { 0 });
										v171 = and_r(v164, v170);
										v172 = any(&v171);
										if v172 {
											v175 = (fp as u64).wrapping_add(13312);
											v179 = (((v175.wrapping_add((((v165 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v185 = if any(&v171) { ((v166 | (((((v179.wrapping_shr(16u32 as u32) == v121)) as u32)).wrapping_shl(v165 as u32)))) } else { v166 };
											if v172 {
												v188 = v165.wrapping_add(1u32);
												(v164, v165, v166) = (v171, v188, v185);
												continue 'l44;
											} else {
												v132 = splat(v185 as u32);
												break 'b49;
											}
										} else {
											v132 = splat(v166 as u32);
											break 'b49;
										}
									} else {
										v132 = splat(v166 as u32);
										break 'b49;
									}
								}
							} else {
								if ((v120 == 3u32)) {
									v191 = (v121 & 255u32);
									v192 = v121.wrapping_shr(8u32 as u32);
									(v196, v197, v198) = (v3, 0u32, 0u32);
									'l52: loop {
										v199 = any(&v196);
										if v199 {
											v202 = splat(if ((v197 < a8)) { u32::MAX } else { 0 });
											v203 = and_r(v196, v202);
											v204 = any(&v203);
											if v204 {
												v207 = (fp as u64).wrapping_add(17408);
												v211 = (((v207.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v212 = (v211 & 255u32);
												v214 = (((v212 & v191)) == v191);
												v221 = if any(&v203) { ((v198 | (((((v214 & ((((v212 & v192)) == 0u32)))) as u32)).wrapping_shl(v197 as u32)))) } else { v198 };
												if v204 {
													v224 = v197.wrapping_add(1u32);
													(v196, v197, v198) = (v203, v224, v221);
													continue 'l52;
												} else {
													v132 = splat(v221 as u32);
													break 'b49;
												}
											} else {
												v132 = splat(v198 as u32);
												break 'b49;
											}
										} else {
											v132 = splat(v198 as u32);
											break 'b49;
										}
									}
								} else {
									if ((v120 == 18u32)) {
										(v230, v231, v232) = (v3, 0u32, splat(0u32 as u32));
										'l63: loop {
											v233 = any(&v230);
											if v233 {
												v236 = splat(if ((v231 < a8)) { u32::MAX } else { 0 });
												v237 = and_r(v230, v236);
												v238 = any(&v237);
												if v238 {
													v242 = { let c0: R<8> = splat(a7.wrapping_add(v231) as u32); b2_tape_next(cx, fp.wrapping_add(25088), v237[0], v237[1], v237[2], v237[3], v237[4], v237[5], v237[6], v237[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
													v247 = bsl_r(v237, orr_r(v232, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v242, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v231 as u32) % 32) as i32))); r += 1; } R(_o) })), v232);
													if v238 {
														v250 = v231.wrapping_add(1u32);
														(v230, v231, v232) = (v237, v250, v247);
														continue 'l63;
													} else {
														v132 = v247;
														break 'b49;
													}
												} else {
													v132 = v232;
													break 'b49;
												}
											} else {
												v132 = v232;
												break 'b49;
											}
										}
									} else {
										if ((v120 == 19u32)) {
											(v256, v257, v258) = (v3, 0u32, splat(0u32 as u32));
											'l73: loop {
												v259 = any(&v256);
												if v259 {
													v262 = splat(if ((v257 < a8)) { u32::MAX } else { 0 });
													v263 = and_r(v256, v262);
													v264 = any(&v263);
													if v264 {
														v268 = { let c0: R<8> = splat(a7.wrapping_add(v257) as u32); b3_tape_size(cx, fp.wrapping_add(25088), v263[0], v263[1], v263[2], v263[3], v263[4], v263[5], v263[6], v263[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
														v273 = bsl_r(v263, orr_r(v258, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v268, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v257 as u32) % 32) as i32))); r += 1; } R(_o) })), v258);
														if v264 {
															v276 = v257.wrapping_add(1u32);
															(v256, v257, v258) = (v263, v276, v273);
															continue 'l73;
														} else {
															v132 = v273;
															break 'b49;
														}
													} else {
														v132 = v258;
														break 'b49;
													}
												} else {
													v132 = v258;
													break 'b49;
												}
											}
										} else {
											if ((v120 == 21u32)) {
												(v282, v283, v284) = (v3, 0u32, splat(0u32 as u32));
												'l84: loop {
													v285 = any(&v282);
													if v285 {
														v288 = splat(if ((v283 < a8)) { u32::MAX } else { 0 });
														v289 = and_r(v282, v288);
														v290 = any(&v289);
														if v290 {
															v293 = a7.wrapping_add(v283);
															v294 = { let c0: R<8> = splat(v293 as u32); b4_tape_end_of(cx, fp.wrapping_add(25088), v289[0], v289[1], v289[2], v289[3], v289[4], v289[5], v289[6], v289[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
															v295 = { let c0: R<8> = splat(v293 as u32); b5_tape_first_child(cx, fp.wrapping_add(25088), v289[0], v289[1], v289[2], v289[3], v289[4], v289[5], v289[6], v289[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
															(v298, v299, v300, v301) = (v289, v295, splat(if false { u32::MAX } else { 0 }), v14);
															'l107: loop {
																'b119: {
																	v302 = any(&v298);
																	if v302 {
																		v311 = cne_r(v299, splat(4294967295u32 as u32));
																		v312 = and_r(v298, v311);
																		v313 = any(&v312);
																		if v313 {
																			v316 = b6_tape_flags(cx, fp.wrapping_add(25088), v312[0], v312[1], v312[2], v312[3], v312[4], v312[5], v312[6], v312[7], a0, v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7]);
																			v319 = cne_r(and_r(v316, splat(1u32 as u32)), splat(0u32 as u32));
																			v320 = and_r(v312, v319);
																			v321 = bsl_r(v320, splat(if true { u32::MAX } else { 0 }), v300);
																			v322 = orr_r(v301, v320);
																			v323 = bic_r(v312, v322);
																			v324 = any(&v323);
																			if v324 {
																				v327 = b7_tape_next_in(cx, fp.wrapping_add(25088), v323[0], v323[1], v323[2], v323[3], v323[4], v323[5], v323[6], v323[7], a0, v299[0], v299[1], v299[2], v299[3], v299[4], v299[5], v299[6], v299[7], v294[0], v294[1], v294[2], v294[3], v294[4], v294[5], v294[6], v294[7]);
																				(v298, v299, v300, v301) = (v323, v327, v321, v322);
																				continue 'l107;
																			} else {
																				v304 = v321;
																				break 'b119;
																			}
																		} else {
																			v304 = v300;
																			break 'b119;
																		}
																	} else {
																		v304 = v300;
																		break 'b119;
																	}
																}
																v308 = bsl_r(v289, orr_r(v284, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v304, splat(1)).0[r], vdupq_n_s32((((v283 as u32) % 32) as i32))); r += 1; } R(_o) })), v284);
																if v290 {
																	v330 = v283.wrapping_add(1u32);
																	(v282, v283, v284) = (v289, v330, v308);
																	continue 'l84;
																} else {
																	v132 = v308;
																	break 'b49;
																}
															}
														} else {
															v132 = v284;
															break 'b49;
														}
													} else {
														v132 = v284;
														break 'b49;
													}
												}
											} else {
												if ((v120 == 22u32)) {
													(v335, v336, v337) = (v3, 0u32, splat(0u32 as u32));
													'l95: loop {
														v338 = any(&v335);
														if v338 {
															v341 = splat(if ((v336 < a8)) { u32::MAX } else { 0 });
															v342 = and_r(v335, v341);
															v343 = any(&v342);
															if v343 {
																v346 = a7.wrapping_add(v336);
																v347 = { let c0: R<8> = splat(v346 as u32); b8_tape_siblings_end(cx, fp.wrapping_add(25088), v342[0], v342[1], v342[2], v342[3], v342[4], v342[5], v342[6], v342[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																v348 = { let c0: R<8> = splat(v346 as u32); b7_tape_next_in(cx, fp.wrapping_add(25088), v342[0], v342[1], v342[2], v342[3], v342[4], v342[5], v342[6], v342[7], a0, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7], v347[0], v347[1], v347[2], v347[3], v347[4], v347[5], v347[6], v347[7]) };
																(v351, v352, v353, v354) = (v342, v348, splat(if false { u32::MAX } else { 0 }), v14);
																'l114: loop {
																	'b130: {
																		v355 = any(&v351);
																		if v355 {
																			v364 = cne_r(v352, splat(4294967295u32 as u32));
																			v365 = and_r(v351, v364);
																			v366 = any(&v365);
																			if v366 {
																				v369 = b6_tape_flags(cx, fp.wrapping_add(25088), v365[0], v365[1], v365[2], v365[3], v365[4], v365[5], v365[6], v365[7], a0, v352[0], v352[1], v352[2], v352[3], v352[4], v352[5], v352[6], v352[7]);
																				v372 = cne_r(and_r(v369, splat(1u32 as u32)), splat(0u32 as u32));
																				v373 = and_r(v365, v372);
																				v374 = bsl_r(v373, splat(if true { u32::MAX } else { 0 }), v353);
																				v375 = orr_r(v354, v373);
																				v376 = bic_r(v365, v375);
																				v377 = any(&v376);
																				if v377 {
																					v380 = b7_tape_next_in(cx, fp.wrapping_add(25088), v376[0], v376[1], v376[2], v376[3], v376[4], v376[5], v376[6], v376[7], a0, v352[0], v352[1], v352[2], v352[3], v352[4], v352[5], v352[6], v352[7], v347[0], v347[1], v347[2], v347[3], v347[4], v347[5], v347[6], v347[7]);
																					(v351, v352, v353, v354) = (v376, v380, v374, v375);
																					continue 'l114;
																				} else {
																					v357 = v374;
																					break 'b130;
																				}
																			} else {
																				v357 = v353;
																				break 'b130;
																			}
																		} else {
																			v357 = v353;
																			break 'b130;
																		}
																	}
																	v361 = bsl_r(v342, orr_r(v337, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v357, splat(1)).0[r], vdupq_n_s32((((v336 as u32) % 32) as i32))); r += 1; } R(_o) })), v337);
																	if v343 {
																		v383 = v336.wrapping_add(1u32);
																		(v335, v336, v337) = (v342, v383, v361);
																		continue 'l95;
																	} else {
																		v132 = v361;
																		break 'b49;
																	}
																}
															} else {
																v132 = v337;
																break 'b49;
															}
														} else {
															v132 = v337;
															break 'b49;
														}
													}
												} else {
													(v386, v387, v388) = (v3, 0u32, 0u32);
													'l96: loop {
														v389 = any(&v386);
														if v389 {
															v392 = splat(if ((v387 < a8)) { u32::MAX } else { 0 });
															v393 = and_r(v386, v392);
															v394 = any(&v393);
															if v394 {
																'b123: {
																	v397 = (fp as u64).wrapping_add(17408);
																	v399 = ((v387 as u64)).wrapping_mul(4u64);
																	v401 = (((v397.wrapping_add(v399) as u64)) as *const u32).read_unaligned();
																	v403 = (v401.wrapping_shr(8u32 as u32) & 255u32);
																	v405 = splat(if ((v403 != 0u32)) { u32::MAX } else { 0 });
																	v406 = and_r(v393, v405);
																	v407 = any(&v406);
																	if v407 {
																		v410 = (fp as u64).wrapping_add(9216);
																		v412 = (((v410.wrapping_add(v399) as u64)) as *const u32).read_unaligned();
																		v415 = a1.wrapping_add((((v412 as u64)).wrapping_mul(24u64)));
																		(v420, v421, v422, v423) = (v406, 0u32, false, v14);
																		'l122: loop {
																			'b141: {
																				v424 = any(&v420);
																				if v424 {
																					v433 = splat(if ((v421 < v403)) { u32::MAX } else { 0 });
																					v434 = and_r(v420, v433);
																					v435 = any(&v434);
																					if v435 {
																						v438 = v415.wrapping_add(8u64);
																						v442 = (((v438.wrapping_add((((v421 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
																						v443 = (v442 as u32);
																						v445 = splat(if ((v443 == v121)) { u32::MAX } else { 0 });
																						v446 = and_r(v434, v445);
																						v447 = if any(&v446) { true } else { v422 };
																						v448 = orr_r(v423, v446);
																						v449 = bic_r(v434, v448);
																						v451 = splat(if ((v443 > v121)) { u32::MAX } else { 0 });
																						v452 = and_r(v449, v451);
																						v453 = orr_r(v448, v452);
																						v454 = bic_r(v434, v453);
																						v455 = any(&v454);
																						if v455 {
																							v458 = v421.wrapping_add(1u32);
																							(v420, v421, v422, v423) = (v454, v458, v447, v453);
																							continue 'l122;
																						} else {
																							v426 = v447;
																							break 'b141;
																						}
																					} else {
																						v426 = v422;
																						break 'b141;
																					}
																				} else {
																					v426 = v422;
																					break 'b141;
																				}
																			}
																			v430 = if any(&v406) { ((v388 | (((v426 as u32)).wrapping_shl(v387 as u32)))) } else { v388 };
																			v418 = v430;
																			break 'b123;
																		}
																	} else {
																		v418 = v388;
																		break 'b123;
																	}
																}
																if v394 {
																	v461 = v387.wrapping_add(1u32);
																	(v386, v387, v388) = (v393, v461, v418);
																	continue 'l96;
																} else {
																	v132 = splat(v418 as u32);
																	break 'b49;
																}
															} else {
																v132 = splat(v388 as u32);
																break 'b49;
															}
														} else {
															v132 = splat(v388 as u32);
															break 'b49;
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
					'b66: {
						if v49 {
							(((a3.wrapping_add((((v115.wrapping_mul(v37).wrapping_add(a5).wrapping_add(a6) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words8(v132)[last(&v3)] as u32));
							break 'b66;
						} else {
							break 'b66;
						}
					}
					if v49 {
						v473 = v115.wrapping_add(1u32);
						if v49 {
							if ((v473 < v35)) {
								v115 = v473;
								continue 'l36;
							} else {
								return ;
							}
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b14_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v11: R<8>;
	let mut v16: R<8>;
	let mut v27: u32;
	let mut v29: u64;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v79: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v93: u64;
	let mut v100: u64;
	let mut v98: u64;
	let mut v91: u32;
	let mut v102: u32;
	let mut v103: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: R<8>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u32;
	let mut v123: u64;
	let mut v133: u32;
	let mut v131: u32;
	let mut v134: u32;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v184: u32;
	let mut v182: u32;
	let mut v188: u64;
	let mut v193: R<8>;
	let mut v194: u64;
	let mut v195: R<8>;
	let mut v196: u32;
	let mut v197: u32;
	let mut v198: bool;
	let mut v203: u32;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: u32;
	let mut v209: R<8>;
	let mut v210: R<8>;
	let mut v211: u32;
	let mut v224: u32;
	let mut v222: u32;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: R<8>;
	let mut v234: bool;
	let mut v236: u64;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v241: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: R<8>;
	let mut v248: R<8>;
	let mut v249: u64;
	let mut v250: R<8>;
	let mut v251: R<8>;
	let mut v252: bool;
	let mut v254: u64;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<8>;
	let mut v260: R<8>;
	let mut v261: bool;
	let mut v267: u64;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u64;
	let mut v278: u32;
	let mut v293: u64;
	let mut v281: u64;
	let mut v283: R<8>;
	let mut v284: R<8>;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u64;
	let mut v300: u16;
	let mut v301: u64;
	let mut v296: u32;
	let mut v306: u64;
	let mut v318: u16;
	let mut v319: u64;
	let mut v308: u32;
	let mut v311: u64;
	let mut v314: u64;
	let mut v322: R<8>;
	let mut v323: u32;
	let mut v324: u32;
	let mut v325: bool;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: bool;
	let mut v327: u32;
	let mut v339: u64;
	let mut v341: R<8>;
	let mut v342: R<8>;
	let mut v349: u64;
	let mut v350: u64;
	let mut v353: u64;
	let mut v355: u64;
	let mut v357: u64;
	let mut v361: u64;
	let mut v362: u32;
	let mut v364: R<8>;
	let mut v365: R<8>;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: R<8>;
	let mut v377: bool;
	let mut v328: R<8>;
	let mut v329: u32;
	let mut v380: u32;
	let mut v390: u32;
	let mut v388: u32;
	let mut v394: u32;
	let mut v398: u64;
	let mut v400: R<8>;
	let mut v401: R<8>;
	let mut v405: u64;
	let mut v406: bool;
	let mut v410: u64;
	let mut v433: u16;
	let mut v434: u64;
	let mut v414: u64;
	let mut v415: u64;
	let mut v418: u64;
	let mut v420: R<8>;
	let mut v421: R<8>;
	let mut v428: u64;
	let mut v437: u64;
	let mut v444: u64;
	let mut v442: u64;
	let mut v446: u64;
	'b3: {
		v11 = k;
		v16 = R([vdupq_n_u32(0); 8]);
		v27 = 0u32;
		v29 = 0u64;
		v43 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v46 = (v43.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v47 = 1u32.wrapping_add(a3);
		v48 = a4.wrapping_shr(10u32 as u32);
		v53 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = v48.wrapping_mul(v53);
		v59 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v60 = v54.wrapping_add(v59);
		if ((v47 == 0u32)) {
			v79 = v60;
			break 'b3;
		} else {
			'b8: {
				v68 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68.wrapping_sub(v48.wrapping_shl(10u32 as u32));
				v72 = splat(if ((v70 < 1024u32)) { u32::MAX } else { 0 });
				v73 = bic_r(v11, v72);
				v74 = if any(&v73) { 1024u32 } else { v70 };
				v76 = 20u32.wrapping_add(4u32.wrapping_mul(v47));
				if ((v76 == 12u32)) {
					v89 = 16u32;
					break 'b8;
				} else {
					v87 = (((a1.wrapping_add((((v76.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = v87;
					break 'b8;
				}
			}
			v91 = v60.wrapping_add(v74.wrapping_mul(v89));
			v79 = v91;
			break 'b3;
		}
	}
	'b9: {
		if ((v46 >= 8u32)) {
			v93 = (!0u64);
			v100 = v93;
			break 'b9;
		} else {
			v98 = 1u64.wrapping_shl(((v46.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v100 = v98;
			break 'b9;
		}
	}
	'b14: {
		v102 = ((a4 & 1023u32)).wrapping_mul(v46);
		v103 = (v79 as u64);
		v108 = (((a0.wrapping_add(((v103.wrapping_add(((v102 as u64))) as u64))) as u64)) as *const u64).read_unaligned();
		v109 = (v108 & v100);
		v111 = splat(if ((v109 == v100)) { u32::MAX } else { 0 });
		v112 = and_r(v11, v111);
		v113 = bic_r(v11, v111);
		v114 = any(&v112);
		if v114 {
			'b15: {
				v117 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v118 = 44u32.wrapping_add(v117);
				if (if any(&v112) { ((v118 == 12u32)) } else { true }) {
					v133 = 16u32;
					break 'b15;
				} else {
					v131 = (((a1.wrapping_add((((v118.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = v131;
					break 'b15;
				}
			}
			'b18: {
				v134 = 60u32.wrapping_add(v117);
				if (if any(&v112) { ((v134 == 12u32)) } else { true }) {
					v145 = 16u32;
					break 'b18;
				} else {
					v143 = (((a1.wrapping_add((((v134.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b18;
				}
			}
			'b21: {
				v146 = v48.wrapping_mul(4u32);
				v147 = (v145 as u64);
				v149 = v147.wrapping_add(((v146 as u64)));
				if v114 {
					v153 = (((a0.wrapping_add(((v149 as u64))) as u64)) as *const u32).read_unaligned();
					v154 = (v153 as u64);
					v157 = v154;
					break 'b21;
				} else {
					v157 = v29;
					break 'b21;
				}
			}
			'b24: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = (((v157 & v159)) as u32);
				v164 = v147.wrapping_add(((v146.wrapping_add(4u32) as u64)));
				if v114 {
					v168 = (((a0.wrapping_add(((v164 as u64))) as u64)) as *const u32).read_unaligned();
					v169 = (v168 as u64);
					v172 = v169;
					break 'b24;
				} else {
					v172 = v29;
					break 'b24;
				}
			}
			'b27: {
				v174 = (((v172 & v159)) as u32);
				if (if any(&v112) { false } else { true }) {
					v184 = 16u32;
					break 'b27;
				} else {
					v182 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v184 = v182;
					break 'b27;
				}
			}
			'b32: {
				if ((v184 != 0u32)) {
					v188 = ((v133 as u64)).wrapping_add(8u64);
					if ((v188 > ((v184 as u64)))) {
						(v193, v194, v195, v196, v197) = (v16, 0u64, v112, v161, v174);
						break 'b32;
					} else {
						if v114 {
							v203 = v184.wrapping_sub(v133).wrapping_sub(8u32);
							v205 = splat(if ((v174 < v203)) { u32::MAX } else { 0 });
							v206 = bic_r(v112, v205);
							v207 = if any(&v206) { v203 } else { v174 };
							v209 = splat(if ((v161 < v207)) { u32::MAX } else { 0 });
							v210 = bic_r(v112, v209);
							v211 = if any(&v210) { v207 } else { v161 };
							(v193, v194, v195, v196, v197) = (v112, v29, v16, v211, v207);
							break 'b32;
						} else {
							(v193, v194, v195, v196, v197) = (v112, v29, v16, v161, v174);
							break 'b32;
						}
					}
				} else {
					(v193, v194, v195, v196, v197) = (v112, v29, v16, v161, v174);
					break 'b32;
				}
			}
			v198 = any(&v193);
			if v198 {
				'b39: {
					if (if any(&v193) { false } else { true }) {
						v224 = 16u32;
						break 'b39;
					} else {
						v222 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v224 = v222;
						break 'b39;
					}
				}
				'b42: {
					v227 = (((v224 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
					v229 = ((v48 as u64)).wrapping_mul(4u64);
					v231 = splat(if ((v227 > v229)) { u32::MAX } else { 0 });
					v232 = and_r(v193, v231);
					v233 = bic_r(v193, v231);
					v234 = any(&v232);
					if v234 {
						v236 = v227.wrapping_sub(v229);
						v238 = splat(if ((4u64 < v236)) { u32::MAX } else { 0 });
						v239 = bic_r(v232, v238);
						v241 = ((if any(&v239) { v236 } else { 4u64 }) as u32);
						v244 = v241;
						break 'b42;
					} else {
						v244 = v27;
						break 'b42;
					}
				}
				v245 = if any(&v233) { 0u32 } else { v244 };
				v247 = splat(if ((v245 == 0u32)) { u32::MAX } else { 0 });
				v248 = and_r(v193, v247);
				v249 = if any(&v248) { 0u64 } else { v194 };
				v250 = orr_r(v195, v248);
				v251 = bic_r(v193, v250);
				v252 = any(&v251);
				if v252 {
					'b49: {
						v254 = (v196 as u64);
						v255 = (v197 as u64);
						v257 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						v259 = splat(if ((v257 == 0u32)) { u32::MAX } else { 0 });
						v260 = bic_r(v251, v259);
						v261 = any(&v260);
						if v261 {
							'b52: {
								v267 = v254.wrapping_add(2u64.wrapping_mul(((v257.wrapping_sub(1u32) as u64))));
								v269 = splat(if ((v267 < v255)) { u32::MAX } else { 0 });
								v270 = bic_r(v260, v269);
								v272 = ((if any(&v270) { v255 } else { v267 }) as u32);
								v273 = (v133 as u64);
								v275 = v273.wrapping_add(((v272 as u64)));
								if v261 {
									if v261 {
										v300 = (((a0.wrapping_add(((v275 as u64))) as u64)) as *const u16).read_unaligned();
										v301 = (v300 as u64);
										v293 = v301;
										break 'b52;
									} else {
										v293 = v29;
										break 'b52;
									}
								} else {
									v293 = v29;
									break 'b52;
								}
							}
							v296 = if any(&v260) { ((((v293 & 65535u64)) as u32)) } else { 0u32 };
							v278 = v296;
							break 'b49;
						} else {
							v278 = 0u32;
							break 'b49;
						}
					}
					'b57: {
						v281 = v254.wrapping_add(2u64.wrapping_mul(((v257 as u64))));
						v283 = splat(if ((v281 < v255)) { u32::MAX } else { 0 });
						v284 = bic_r(v251, v283);
						v286 = ((if any(&v284) { v255 } else { v281 }) as u32);
						v287 = (v133 as u64);
						v289 = v287.wrapping_add(((v286 as u64)));
						if v252 {
							if v252 {
								v318 = (((a0.wrapping_add(((v289 as u64))) as u64)) as *const u16).read_unaligned();
								v319 = (v318 as u64);
								v306 = v319;
								break 'b57;
							} else {
								v306 = v29;
								break 'b57;
							}
						} else {
							v306 = v29;
							break 'b57;
						}
					}
					v308 = (((v306 & 65535u64)) as u32);
					v311 = v254.wrapping_add(2u64.wrapping_mul(((v245 as u64))));
					v314 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
					(v322, v323, v324) = (v251, v278, v278);
					'l58: loop {
						'b63: {
							v325 = any(&v322);
							if v325 {
								v333 = splat(if ((v323 < v308)) { u32::MAX } else { 0 });
								v334 = and_r(v322, v333);
								v335 = any(&v334);
								if v335 {
									v339 = v311.wrapping_add(((v323 as u64)));
									v341 = splat(if ((v339 < v255)) { u32::MAX } else { 0 });
									v342 = bic_r(v334, v341);
									v349 = (((a0.wrapping_add(((v287.wrapping_add((((((if any(&v342) { v255 } else { v339 }) as u32)) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
									v350 = (v349 | 9259542123273814144u64);
									v353 = v350.wrapping_sub(((v314 & ((!9259542123273814144u64)))));
									v355 = (((!v349)) & v314);
									v357 = (!((v349 ^ v314)));
									v361 = (9259542123273814144u64 & ((v355 | ((v357 & ((!v353)))))));
									v362 = v308.wrapping_sub(v323);
									v364 = splat(if ((v362 >= 8u32)) { u32::MAX } else { 0 });
									v365 = bic_r(v334, v364);
									v372 = ((if any(&v365) { ((v361 & 1u64.wrapping_shl(((8u32.wrapping_mul(v362) as u64)) as u32).wrapping_sub(1u64))) } else { v361 }).count_ones() as u64);
									v375 = if any(&v334) { v324.wrapping_add(((v372 as u32))) } else { v324 };
									v376 = bic_r(v334, v250);
									v377 = any(&v376);
									if v377 {
										v380 = v323.wrapping_add(8u32);
										(v322, v323, v324) = (v376, v380, v375);
										continue 'l58;
									} else {
										v327 = v375;
										break 'b63;
									}
								} else {
									v327 = v324;
									break 'b63;
								}
							} else {
								v327 = v324;
								break 'b63;
							}
						}
						'b68: {
							v328 = bic_r(v251, v250);
							v329 = if any(&v328) { v327 } else { v278 };
							if (if any(&v328) { false } else { true }) {
								v390 = 16u32;
								break 'b68;
							} else {
								v388 = (((base_on(&v328, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v390 = v388;
								break 'b68;
							}
						}
						'b73: {
							v394 = (v390.wrapping_shr(((v117.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v398 = v254.wrapping_add(2u64.wrapping_mul(((v245.wrapping_sub(1u32) as u64))));
							v400 = splat(if ((v398 < v255)) { u32::MAX } else { 0 });
							v401 = bic_r(v328, v400);
							v405 = v287.wrapping_add((((((if any(&v401) { v255 } else { v398 }) as u32)) as u64)));
							v406 = any(&v328);
							if v406 {
								if v406 {
									v433 = (((a0.wrapping_add(((v405 as u64))) as u64)) as *const u16).read_unaligned();
									v434 = (v433 as u64);
									v410 = v434;
									break 'b73;
								} else {
									v410 = v29;
									break 'b73;
								}
							} else {
								v410 = v29;
								break 'b73;
							}
						}
						'b76: {
							v414 = v311.wrapping_add(((((((v410 & 65535u64)) as u32)) as u64)));
							v415 = (v329 as u64);
							v418 = v414.wrapping_add(v415.wrapping_mul(((v394 as u64))));
							v420 = splat(if ((v418 < v255)) { u32::MAX } else { 0 });
							v421 = bic_r(v328, v420);
							v428 = (((base_on(&v328, (a0.wrapping_add(((v287.wrapping_add((((((if any(&v421) { v255 } else { v418 }) as u32)) as u64))) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
							if ((v394 >= 8u32)) {
								v437 = (!0u64);
								v444 = v437;
								break 'b76;
							} else {
								v442 = 1u64.wrapping_shl(((v394.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v444 = v442;
								break 'b76;
							}
						}
						v446 = if any(&v328) { ((v428 & v444)) } else { v249 };
						v123 = v446;
						break 'b14;
					}
				} else {
					v123 = v249;
					break 'b14;
				}
			} else {
				v123 = v194;
				break 'b14;
			}
		} else {
			v123 = v29;
			break 'b14;
		}
	}
	return (if any(&v113) { v109 } else { v123 });
}

/// `tape_number`, called.
#[inline(never)]
unsafe extern "C" fn b15_tape_number(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v11: R<8>;
	let mut v15: R<8>;
	let mut v22: u32;
	let mut v25: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v60: u8;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: bool;
	let mut v75: bool;
	let mut v78: u32;
	let mut v87: u32;
	let mut v85: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v112: u32;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v134: u32;
	let mut v132: u32;
	let mut v138: u64;
	let mut v143: R<8>;
	let mut v144: u64;
	let mut v145: R<8>;
	let mut v146: u32;
	let mut v147: u32;
	let mut v148: bool;
	let mut v153: u32;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: u32;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v161: u32;
	let mut v167: u64;
	let mut v178: u32;
	let mut v176: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: bool;
	let mut v407: u32;
	let mut v405: u32;
	let mut v190: u64;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v411: u32;
	let mut v199: u32;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: u64;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: R<8>;
	let mut v214: R<8>;
	let mut v215: bool;
	let mut v221: u64;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v226: u32;
	let mut v227: u64;
	let mut v229: u64;
	let mut v232: u32;
	let mut v247: u64;
	let mut v235: u64;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u64;
	let mut v254: u16;
	let mut v255: u64;
	let mut v250: u32;
	let mut v260: u64;
	let mut v272: u16;
	let mut v273: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v268: u64;
	let mut v276: R<8>;
	let mut v277: u32;
	let mut v278: u32;
	let mut v279: bool;
	let mut v287: R<8>;
	let mut v288: R<8>;
	let mut v289: bool;
	let mut v281: u32;
	let mut v293: u64;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v303: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v309: u64;
	let mut v311: u64;
	let mut v315: u64;
	let mut v316: u32;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: R<8>;
	let mut v331: bool;
	let mut v282: R<8>;
	let mut v283: u32;
	let mut v334: u32;
	let mut v344: u32;
	let mut v342: u32;
	let mut v346: u32;
	let mut v350: u64;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v357: u64;
	let mut v358: bool;
	let mut v362: u64;
	let mut v385: u16;
	let mut v386: u64;
	let mut v366: u64;
	let mut v367: u64;
	let mut v370: u64;
	let mut v372: R<8>;
	let mut v373: R<8>;
	let mut v380: u64;
	let mut v389: u64;
	let mut v396: u64;
	let mut v394: u64;
	let mut v398: u64;
	'b5: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 8]);
		v22 = 0u32;
		v25 = 0u64;
		v37 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v37 as u64) as *mut u8, 160);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v40 = v37.wrapping_add(16u64);
		v41 = a1.wrapping_shr(10u32 as u32);
		v46 = (((v40.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v47 = v41.wrapping_mul(v46);
		v52 = (((v40.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v53 = v47.wrapping_add(v52);
		v54 = (a1 & 1023u32);
		v55 = (v53 as u64);
		v60 = (((v39.wrapping_add(((v55.wrapping_add(((v54 as u64))) as u64))) as u64)) as *const u8).read_unaligned();
		v63 = (((((v60 as u64)) & 255u64)) as u32);
		v68 = (((v40.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v70 = splat(if ((v63 < v68)) { u32::MAX } else { 0 });
		v71 = and_r(v11, v70);
		v72 = bic_r(v11, v71);
		v73 = any(&v72);
		if v73 {
			'b6: {
				v75 = if any(&v72) { false } else { true };
				if v75 {
					v87 = 16u32;
					break 'b6;
				} else {
					v85 = (((v40.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = v85;
					break 'b6;
				}
			}
			'b9: {
				if v75 {
					v96 = 16u32;
					break 'b9;
				} else {
					v94 = (((v40.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = v94;
					break 'b9;
				}
			}
			'b12: {
				v97 = v41.wrapping_mul(4u32);
				v98 = (v96 as u64);
				v100 = v98.wrapping_add(((v97 as u64)));
				if v73 {
					v104 = (((v39.wrapping_add(((v100 as u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v104 as u64);
					v108 = v105;
					break 'b12;
				} else {
					v108 = v25;
					break 'b12;
				}
			}
			'b15: {
				v110 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v112 = (((v108 & v110)) as u32);
				v115 = v98.wrapping_add(((v97.wrapping_add(4u32) as u64)));
				if v73 {
					v119 = (((v39.wrapping_add(((v115 as u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v119 as u64);
					v123 = v120;
					break 'b15;
				} else {
					v123 = v25;
					break 'b15;
				}
			}
			'b18: {
				v125 = (((v123 & v110)) as u32);
				if v75 {
					v134 = 16u32;
					break 'b18;
				} else {
					v132 = (((v40.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = v132;
					break 'b18;
				}
			}
			'b23: {
				if ((v134 != 0u32)) {
					v138 = ((v87 as u64)).wrapping_add(8u64);
					if ((v138 > ((v134 as u64)))) {
						(v143, v144, v145, v146, v147) = (v15, 0u64, v72, v112, v125);
						break 'b23;
					} else {
						if v73 {
							v153 = v134.wrapping_sub(v87).wrapping_sub(8u32);
							v155 = splat(if ((v125 < v153)) { u32::MAX } else { 0 });
							v156 = bic_r(v72, v155);
							v157 = if any(&v156) { v153 } else { v125 };
							v159 = splat(if ((v112 < v157)) { u32::MAX } else { 0 });
							v160 = bic_r(v72, v159);
							v161 = if any(&v160) { v157 } else { v112 };
							(v143, v144, v145, v146, v147) = (v72, v25, v15, v161, v157);
							break 'b23;
						} else {
							(v143, v144, v145, v146, v147) = (v72, v25, v15, v112, v125);
							break 'b23;
						}
					}
				} else {
					(v143, v144, v145, v146, v147) = (v72, v25, v15, v112, v125);
					break 'b23;
				}
			}
			'b30: {
				v148 = any(&v143);
				if v148 {
					'b31: {
						if (if any(&v143) { false } else { true }) {
							v178 = 16u32;
							break 'b31;
						} else {
							v176 = (((v40.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v178 = v176;
							break 'b31;
						}
					}
					'b37: {
						v181 = (((v178 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
						v183 = ((v41 as u64)).wrapping_mul(4u64);
						v185 = splat(if ((v181 > v183)) { u32::MAX } else { 0 });
						v186 = and_r(v143, v185);
						v187 = bic_r(v143, v185);
						v188 = any(&v186);
						if v188 {
							v190 = v181.wrapping_sub(v183);
							v192 = splat(if ((4u64 < v190)) { u32::MAX } else { 0 });
							v193 = bic_r(v186, v192);
							v195 = ((if any(&v193) { v190 } else { 4u64 }) as u32);
							v198 = v195;
							break 'b37;
						} else {
							v198 = v22;
							break 'b37;
						}
					}
					v199 = if any(&v187) { 0u32 } else { v198 };
					v201 = splat(if ((v199 == 0u32)) { u32::MAX } else { 0 });
					v202 = and_r(v143, v201);
					v203 = if any(&v202) { 0u64 } else { v144 };
					v204 = orr_r(v145, v202);
					v205 = bic_r(v143, v204);
					v206 = any(&v205);
					if v206 {
						'b44: {
							v208 = (v146 as u64);
							v209 = (v147 as u64);
							v211 = (a1.wrapping_shr(8u32 as u32) & 3u32);
							v213 = splat(if ((v211 == 0u32)) { u32::MAX } else { 0 });
							v214 = bic_r(v205, v213);
							v215 = any(&v214);
							if v215 {
								'b47: {
									v221 = v208.wrapping_add(2u64.wrapping_mul(((v211.wrapping_sub(1u32) as u64))));
									v223 = splat(if ((v221 < v209)) { u32::MAX } else { 0 });
									v224 = bic_r(v214, v223);
									v226 = ((if any(&v224) { v209 } else { v221 }) as u32);
									v227 = (v87 as u64);
									v229 = v227.wrapping_add(((v226 as u64)));
									if v215 {
										if v215 {
											v254 = (((v39.wrapping_add(((v229 as u64))) as u64)) as *const u16).read_unaligned();
											v255 = (v254 as u64);
											v247 = v255;
											break 'b47;
										} else {
											v247 = v25;
											break 'b47;
										}
									} else {
										v247 = v25;
										break 'b47;
									}
								}
								v250 = if any(&v214) { ((((v247 & 65535u64)) as u32)) } else { 0u32 };
								v232 = v250;
								break 'b44;
							} else {
								v232 = 0u32;
								break 'b44;
							}
						}
						'b52: {
							v235 = v208.wrapping_add(2u64.wrapping_mul(((v211 as u64))));
							v237 = splat(if ((v235 < v209)) { u32::MAX } else { 0 });
							v238 = bic_r(v205, v237);
							v240 = ((if any(&v238) { v209 } else { v235 }) as u32);
							v241 = (v87 as u64);
							v243 = v241.wrapping_add(((v240 as u64)));
							if v206 {
								if v206 {
									v272 = (((v39.wrapping_add(((v243 as u64))) as u64)) as *const u16).read_unaligned();
									v273 = (v272 as u64);
									v260 = v273;
									break 'b52;
								} else {
									v260 = v25;
									break 'b52;
								}
							} else {
								v260 = v25;
								break 'b52;
							}
						}
						v262 = (((v260 & 65535u64)) as u32);
						v265 = v208.wrapping_add(2u64.wrapping_mul(((v199 as u64))));
						v268 = ((((a1 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
						(v276, v277, v278) = (v205, v232, v232);
						'l53: loop {
							'b58: {
								v279 = any(&v276);
								if v279 {
									v287 = splat(if ((v277 < v262)) { u32::MAX } else { 0 });
									v288 = and_r(v276, v287);
									v289 = any(&v288);
									if v289 {
										v293 = v265.wrapping_add(((v277 as u64)));
										v295 = splat(if ((v293 < v209)) { u32::MAX } else { 0 });
										v296 = bic_r(v288, v295);
										v303 = (((v39.wrapping_add(((v241.wrapping_add((((((if any(&v296) { v209 } else { v293 }) as u32)) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
										v304 = (v303 | 9259542123273814144u64);
										v307 = v304.wrapping_sub(((v268 & ((!9259542123273814144u64)))));
										v309 = (((!v303)) & v268);
										v311 = (!((v303 ^ v268)));
										v315 = (9259542123273814144u64 & ((v309 | ((v311 & ((!v307)))))));
										v316 = v262.wrapping_sub(v277);
										v318 = splat(if ((v316 >= 8u32)) { u32::MAX } else { 0 });
										v319 = bic_r(v288, v318);
										v326 = ((if any(&v319) { ((v315 & 1u64.wrapping_shl(((8u32.wrapping_mul(v316) as u64)) as u32).wrapping_sub(1u64))) } else { v315 }).count_ones() as u64);
										v329 = if any(&v288) { v278.wrapping_add(((v326 as u32))) } else { v278 };
										v330 = bic_r(v288, v204);
										v331 = any(&v330);
										if v331 {
											v334 = v277.wrapping_add(8u32);
											(v276, v277, v278) = (v330, v334, v329);
											continue 'l53;
										} else {
											v281 = v329;
											break 'b58;
										}
									} else {
										v281 = v278;
										break 'b58;
									}
								} else {
									v281 = v278;
									break 'b58;
								}
							}
							'b63: {
								v282 = bic_r(v205, v204);
								v283 = if any(&v282) { v281 } else { v232 };
								if (if any(&v282) { false } else { true }) {
									v344 = 16u32;
									break 'b63;
								} else {
									v342 = (((base_on(&v282, (v40.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v344 = v342;
									break 'b63;
								}
							}
							'b68: {
								v346 = (v344.wrapping_shr(16u32 as u32) & 15u32);
								v350 = v208.wrapping_add(2u64.wrapping_mul(((v199.wrapping_sub(1u32) as u64))));
								v352 = splat(if ((v350 < v209)) { u32::MAX } else { 0 });
								v353 = bic_r(v282, v352);
								v357 = v241.wrapping_add((((((if any(&v353) { v209 } else { v350 }) as u32)) as u64)));
								v358 = any(&v282);
								if v358 {
									if v358 {
										v385 = (((v39.wrapping_add(((v357 as u64))) as u64)) as *const u16).read_unaligned();
										v386 = (v385 as u64);
										v362 = v386;
										break 'b68;
									} else {
										v362 = v25;
										break 'b68;
									}
								} else {
									v362 = v25;
									break 'b68;
								}
							}
							'b71: {
								v366 = v265.wrapping_add(((((((v362 & 65535u64)) as u32)) as u64)));
								v367 = (v283 as u64);
								v370 = v366.wrapping_add(v367.wrapping_mul(((v346 as u64))));
								v372 = splat(if ((v370 < v209)) { u32::MAX } else { 0 });
								v373 = bic_r(v282, v372);
								v380 = (((base_on(&v282, (v39.wrapping_add(((v241.wrapping_add((((((if any(&v373) { v209 } else { v370 }) as u32)) as u64))) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
								if ((v346 >= 8u32)) {
									v389 = (!0u64);
									v396 = v389;
									break 'b71;
								} else {
									v394 = 1u64.wrapping_shl(((v346.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
									v396 = v394;
									break 'b71;
								}
							}
							v398 = if any(&v282) { ((v380 & v396)) } else { v203 };
							v167 = v398;
							break 'b30;
						}
					} else {
						v167 = v203;
						break 'b30;
					}
				} else {
					v167 = v144;
					break 'b30;
				}
			}
			'b36: {
				v168 = (v167 as u32);
				v169 = v63.wrapping_sub(v68);
				if v75 {
					v407 = 16u32;
					break 'b36;
				} else {
					v405 = (((v40.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v407 = v405;
					break 'b36;
				}
			}
			v411 = if any(&v72) { v68.wrapping_add(v169.wrapping_mul(v407)).wrapping_add(v168) } else { v63 };
			v78 = v411;
			break 'b5;
		} else {
			v78 = v63;
			break 'b5;
		}
	}
	return v78;
}

/// `clif_tape_size`, called.
#[inline(never)]
unsafe extern "C" fn b16_clif_tape_size(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v2: R<8>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = b14_clif_f16_get(cx, fp.wrapping_add(5120), v2[0], v2[1], v2[2], v2[3], v2[4], v2[5], v2[6], v2[7], a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `label_f16_escape`, called.
#[inline(never)]
unsafe extern "C" fn b17_label_f16_escape(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let mut v10: R<8>;
	let mut v18: R<8>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v35: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v59: u32;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v87: R<8>;
	let mut v88: u64;
	let mut v89: R<8>;
	let mut v90: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: u32;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: u32;
	let mut v92: bool;
	let mut v109: u64;
	let mut v120: u32;
	let mut v118: u32;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: R<8>;
	let mut v128: R<8>;
	let mut v129: R<8>;
	let mut v130: bool;
	let mut v132: u64;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v137: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v145: u64;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: bool;
	let mut v163: u64;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u64;
	let mut v174: u32;
	let mut v189: u64;
	let mut v177: u64;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v196: u16;
	let mut v197: u64;
	let mut v192: u32;
	let mut v202: u64;
	let mut v214: u16;
	let mut v215: u64;
	let mut v204: u32;
	let mut v207: u64;
	let mut v210: u64;
	let mut v218: R<8>;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: bool;
	let mut v223: u32;
	let mut v235: u64;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v245: u64;
	let mut v246: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v224: R<8>;
	let mut v225: u32;
	let mut v276: u32;
	let mut v286: u32;
	let mut v284: u32;
	let mut v288: u32;
	let mut v292: u64;
	let mut v294: R<8>;
	let mut v295: R<8>;
	let mut v299: u64;
	let mut v300: bool;
	let mut v304: u64;
	let mut v327: u16;
	let mut v328: u64;
	let mut v308: u64;
	let mut v309: u64;
	let mut v312: u64;
	let mut v314: R<8>;
	let mut v315: R<8>;
	let mut v322: u64;
	let mut v331: u64;
	let mut v338: u64;
	let mut v336: u64;
	let mut v340: u64;
	'b5: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 8]);
		v25 = 0u64;
		v26 = 0u32;
		v35 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v35 as u64) as *mut u8, 160);
		v39 = a3.wrapping_add(a2.wrapping_sub(a3).wrapping_mul(a4));
		v40 = (((v35 as u64)) as *const u64).read_unaligned();
		v41 = v35.wrapping_add(16u64);
		v46 = (((v41.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = (((v41.wrapping_add((((60u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = a1.wrapping_shr(10u32 as u32);
		v53 = v52.wrapping_mul(4u32);
		v54 = (v51 as u64);
		v59 = (((v40.wrapping_add(((v54.wrapping_add(((v53 as u64))) as u64))) as u64)) as *const u32).read_unaligned();
		v60 = (v59 as u64);
		v62 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
		v64 = (((v60 & v62)) as u32);
		v70 = (((v40.wrapping_add(((v54.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
		v73 = (((((v70 as u64)) & v62)) as u32);
		v78 = (((v41.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v78 != 0u32)) {
			v82 = ((v46 as u64)).wrapping_add(8u64);
			if ((v82 > ((v78 as u64)))) {
				(v87, v88, v89, v90, v91) = (v18, 0u64, v10, v64, v73);
				break 'b5;
			} else {
				v96 = v78.wrapping_sub(v46).wrapping_sub(8u32);
				v98 = splat(if ((v73 < v96)) { u32::MAX } else { 0 });
				v99 = bic_r(v10, v98);
				v100 = if any(&v99) { v96 } else { v73 };
				v102 = splat(if ((v64 < v100)) { u32::MAX } else { 0 });
				v103 = bic_r(v10, v102);
				v104 = if any(&v103) { v100 } else { v64 };
				(v87, v88, v89, v90, v91) = (v10, v25, v18, v104, v100);
				break 'b5;
			}
		} else {
			(v87, v88, v89, v90, v91) = (v10, v25, v18, v64, v73);
			break 'b5;
		}
	}
	'b10: {
		v92 = any(&v87);
		if v92 {
			'b11: {
				if (if any(&v87) { false } else { true }) {
					v120 = 16u32;
					break 'b11;
				} else {
					v118 = (((v41.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = v118;
					break 'b11;
				}
			}
			'b14: {
				v123 = (((v120 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v125 = ((v52 as u64)).wrapping_mul(4u64);
				v127 = splat(if ((v123 > v125)) { u32::MAX } else { 0 });
				v128 = and_r(v87, v127);
				v129 = bic_r(v87, v127);
				v130 = any(&v128);
				if v130 {
					v132 = v123.wrapping_sub(v125);
					v134 = splat(if ((4u64 < v132)) { u32::MAX } else { 0 });
					v135 = bic_r(v128, v134);
					v137 = ((if any(&v135) { v132 } else { 4u64 }) as u32);
					v140 = v137;
					break 'b14;
				} else {
					v140 = v26;
					break 'b14;
				}
			}
			v141 = if any(&v129) { 0u32 } else { v140 };
			v143 = splat(if ((v141 == 0u32)) { u32::MAX } else { 0 });
			v144 = and_r(v87, v143);
			v145 = if any(&v144) { 0u64 } else { v88 };
			v146 = orr_r(v89, v144);
			v147 = bic_r(v87, v146);
			v148 = any(&v147);
			if v148 {
				'b21: {
					v150 = (v90 as u64);
					v151 = (v91 as u64);
					v153 = (a1.wrapping_shr(8u32 as u32) & 3u32);
					v155 = splat(if ((v153 == 0u32)) { u32::MAX } else { 0 });
					v156 = bic_r(v147, v155);
					v157 = any(&v156);
					if v157 {
						'b24: {
							v163 = v150.wrapping_add(2u64.wrapping_mul(((v153.wrapping_sub(1u32) as u64))));
							v165 = splat(if ((v163 < v151)) { u32::MAX } else { 0 });
							v166 = bic_r(v156, v165);
							v168 = ((if any(&v166) { v151 } else { v163 }) as u32);
							v169 = (v46 as u64);
							v171 = v169.wrapping_add(((v168 as u64)));
							if v157 {
								if v157 {
									v196 = (((v40.wrapping_add(((v171 as u64))) as u64)) as *const u16).read_unaligned();
									v197 = (v196 as u64);
									v189 = v197;
									break 'b24;
								} else {
									v189 = v25;
									break 'b24;
								}
							} else {
								v189 = v25;
								break 'b24;
							}
						}
						v192 = if any(&v156) { ((((v189 & 65535u64)) as u32)) } else { 0u32 };
						v174 = v192;
						break 'b21;
					} else {
						v174 = 0u32;
						break 'b21;
					}
				}
				'b29: {
					v177 = v150.wrapping_add(2u64.wrapping_mul(((v153 as u64))));
					v179 = splat(if ((v177 < v151)) { u32::MAX } else { 0 });
					v180 = bic_r(v147, v179);
					v182 = ((if any(&v180) { v151 } else { v177 }) as u32);
					v183 = (v46 as u64);
					v185 = v183.wrapping_add(((v182 as u64)));
					if v148 {
						if v148 {
							v214 = (((v40.wrapping_add(((v185 as u64))) as u64)) as *const u16).read_unaligned();
							v215 = (v214 as u64);
							v202 = v215;
							break 'b29;
						} else {
							v202 = v25;
							break 'b29;
						}
					} else {
						v202 = v25;
						break 'b29;
					}
				}
				v204 = (((v202 & 65535u64)) as u32);
				v207 = v150.wrapping_add(2u64.wrapping_mul(((v141 as u64))));
				v210 = ((((a1 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
				(v218, v219, v220) = (v147, v174, v174);
				'l30: loop {
					'b35: {
						v221 = any(&v218);
						if v221 {
							v229 = splat(if ((v219 < v204)) { u32::MAX } else { 0 });
							v230 = and_r(v218, v229);
							v231 = any(&v230);
							if v231 {
								v235 = v207.wrapping_add(((v219 as u64)));
								v237 = splat(if ((v235 < v151)) { u32::MAX } else { 0 });
								v238 = bic_r(v230, v237);
								v245 = (((v40.wrapping_add(((v183.wrapping_add((((((if any(&v238) { v151 } else { v235 }) as u32)) as u64))) as u64))) as u64)) as *const u64).read_unaligned();
								v246 = (v245 | 9259542123273814144u64);
								v249 = v246.wrapping_sub(((v210 & ((!9259542123273814144u64)))));
								v251 = (((!v245)) & v210);
								v253 = (!((v245 ^ v210)));
								v257 = (9259542123273814144u64 & ((v251 | ((v253 & ((!v249)))))));
								v258 = v204.wrapping_sub(v219);
								v260 = splat(if ((v258 >= 8u32)) { u32::MAX } else { 0 });
								v261 = bic_r(v230, v260);
								v268 = ((if any(&v261) { ((v257 & 1u64.wrapping_shl(((8u32.wrapping_mul(v258) as u64)) as u32).wrapping_sub(1u64))) } else { v257 }).count_ones() as u64);
								v271 = if any(&v230) { v220.wrapping_add(((v268 as u32))) } else { v220 };
								v272 = bic_r(v230, v146);
								v273 = any(&v272);
								if v273 {
									v276 = v219.wrapping_add(8u32);
									(v218, v219, v220) = (v272, v276, v271);
									continue 'l30;
								} else {
									v223 = v271;
									break 'b35;
								}
							} else {
								v223 = v220;
								break 'b35;
							}
						} else {
							v223 = v220;
							break 'b35;
						}
					}
					'b40: {
						v224 = bic_r(v147, v146);
						v225 = if any(&v224) { v223 } else { v174 };
						if (if any(&v224) { false } else { true }) {
							v286 = 16u32;
							break 'b40;
						} else {
							v284 = (((base_on(&v224, (v41.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v286 = v284;
							break 'b40;
						}
					}
					'b45: {
						v288 = (v286.wrapping_shr(16u32 as u32) & 15u32);
						v292 = v150.wrapping_add(2u64.wrapping_mul(((v141.wrapping_sub(1u32) as u64))));
						v294 = splat(if ((v292 < v151)) { u32::MAX } else { 0 });
						v295 = bic_r(v224, v294);
						v299 = v183.wrapping_add((((((if any(&v295) { v151 } else { v292 }) as u32)) as u64)));
						v300 = any(&v224);
						if v300 {
							if v300 {
								v327 = (((v40.wrapping_add(((v299 as u64))) as u64)) as *const u16).read_unaligned();
								v328 = (v327 as u64);
								v304 = v328;
								break 'b45;
							} else {
								v304 = v25;
								break 'b45;
							}
						} else {
							v304 = v25;
							break 'b45;
						}
					}
					'b48: {
						v308 = v207.wrapping_add(((((((v304 & 65535u64)) as u32)) as u64)));
						v309 = (v225 as u64);
						v312 = v308.wrapping_add(v309.wrapping_mul(((v288 as u64))));
						v314 = splat(if ((v312 < v151)) { u32::MAX } else { 0 });
						v315 = bic_r(v224, v314);
						v322 = (((base_on(&v224, (v40.wrapping_add(((v183.wrapping_add((((((if any(&v315) { v151 } else { v312 }) as u32)) as u64))) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
						if ((v288 >= 8u32)) {
							v331 = (!0u64);
							v338 = v331;
							break 'b48;
						} else {
							v336 = 1u64.wrapping_shl(((v288.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v338 = v336;
							break 'b48;
						}
					}
					v340 = if any(&v224) { ((v322 & v338)) } else { v145 };
					v109 = v340;
					break 'b10;
				}
			} else {
				v109 = v145;
				break 'b10;
			}
		} else {
			v109 = v88;
			break 'b10;
		}
	}
	return v39.wrapping_add(((v109 as u32)));
}

/// `label_leaves`'s chunk of some lanes.
unsafe fn b0_label_leaves_p(cx: Cx, k: R<8>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v11: R<8>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<8>;
	let mut v46: u64;
	let mut v49: u32;
	let mut v62: u64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: R<8>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: bool;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v163: bool;
	let mut v167: R<8>;
	let mut v172: R<8>;
	let mut v173: R<8>;
	let mut v177: R<8>;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v156: bool;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v200: u32;
	let mut v205: bool;
	let mut v218: u64;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: u64;
	let mut v227: R<8>;
	let mut v228: u64;
	let mut v207: R<8>;
	let mut v208: u32;
	let mut v210: R<8>;
	let mut v211: R<8>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<8>;
	let mut v229: bool;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: u32;
	let mut v243: u64;
	let mut v244: u64;
	let mut v246: u32;
	let mut v249: u64;
	let mut v253: R<8>;
	let mut v254: u64;
	let mut v404: u32;
	let mut v406: u64;
	let mut v409: u64;
	let mut v255: bool;
	let mut v257: u64;
	let mut v411: u64;
	let mut v412: u64;
	let mut v413: u64;
	let mut v415: u64;
	let mut v416: u64;
	let mut v422: u64;
	let mut v423: u32;
	let mut v424: u32;
	let mut v426: u32;
	let mut v428: R<8>;
	let mut v429: R<8>;
	let mut v430: R<8>;
	let mut v431: bool;
	let mut v260: u64;
	let mut v262: u32;
	let mut v433: R<8>;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: R<8>;
	let mut v438: R<8>;
	let mut v439: R<8>;
	let mut v440: R<8>;
	let mut v441: R<8>;
	let mut v442: bool;
	let mut v267: u64;
	let mut v268: u64;
	let mut v270: u32;
	let mut v273: u64;
	let mut v277: R<8>;
	let mut v278: u64;
	let mut v445: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v450: u64;
	let mut v453: R<8>;
	let mut v454: R<8>;
	let mut v455: R<8>;
	let mut v456: bool;
	let mut v279: bool;
	let mut v281: u64;
	let mut v459: u32;
	let mut v461: R<8>;
	let mut v464: R<8>;
	let mut v284: u64;
	let mut v286: u32;
	let mut v466: i32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v297: u64;
	let mut v301: R<8>;
	let mut v302: u64;
	let mut v470: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: R<8>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v303: bool;
	let mut v305: u64;
	let mut v479: bool;
	let mut v308: u64;
	let mut v310: u32;
	let mut v481: R<8>;
	let mut v482: u32;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: u32;
	let mut v487: u32;
	let mut v488: u32;
	let mut v490: R<8>;
	let mut v504: R<8>;
	let mut v315: u64;
	let mut v316: u64;
	let mut v318: u32;
	let mut v321: u64;
	let mut v325: R<8>;
	let mut v326: u64;
	let mut v495: R<8>;
	let mut v496: u32;
	let mut v505: R<8>;
	let mut v506: bool;
	let mut v327: bool;
	let mut v329: u64;
	let mut v500: u32;
	let mut v501: u32;
	let mut v536: bool;
	let mut v332: u64;
	let mut v334: u32;
	let mut v539: R<8>;
	let mut v541: i32;
	let mut v542: bool;
	let mut v545: R<8>;
	let mut v339: u64;
	let mut v340: u64;
	let mut v342: u32;
	let mut v345: u64;
	let mut v349: R<8>;
	let mut v350: u64;
	let mut v513: R<8>;
	let mut v514: bool;
	let mut v555: u32;
	let mut v553: u32;
	let mut v546: bool;
	let mut v351: bool;
	let mut v353: u64;
	let mut v528: u32;
	let mut v356: u64;
	let mut v358: u32;
	let mut v525: R<8>;
	let mut v564: u32;
	let mut v562: u32;
	let mut v1499: R<8>;
	let mut v1500: u32;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u32;
	let mut v369: u64;
	let mut v373: R<8>;
	let mut v374: u64;
	let mut v565: R<8>;
	let mut v566: bool;
	let mut v1504: u32;
	let mut v1505: u32;
	let mut v1506: u32;
	let mut v375: bool;
	let mut v377: u64;
	let mut v575: u32;
	let mut v573: u32;
	let mut v1517: bool;
	let mut v380: u64;
	let mut v382: u32;
	let mut v576: R<8>;
	let mut v1525: R<8>;
	let mut v1526: u32;
	let mut v1527: R<8>;
	let mut v1542: R<8>;
	let mut v1609: bool;
	let mut v387: u64;
	let mut v388: u64;
	let mut v390: u32;
	let mut v393: u64;
	let mut v397: R<8>;
	let mut v398: u64;
	let mut v585: u32;
	let mut v583: u32;
	let mut v1528: R<16>;
	let mut v1530: u64;
	let mut v2139: u64;
	let mut v1532: R<8>;
	let mut v1538: R<8>;
	let mut v1539: R<8>;
	let mut v1540: bool;
	let mut v1543: R<8>;
	let mut v1521: R<8>;
	let mut v1522: R<8>;
	let mut v1613: R<8>;
	let mut v1614: u32;
	let mut v1615: R<8>;
	let mut v1630: R<8>;
	let mut v1697: u32;
	let mut v1698: u32;
	let mut v1699: bool;
	let mut v399: u64;
	let mut v401: u64;
	let mut v586: R<8>;
	let mut v588: R<8>;
	let mut v1547: u32;
	let mut v1523: bool;
	let mut v1616: R<16>;
	let mut v1618: u64;
	let mut v2147: u64;
	let mut v1620: R<8>;
	let mut v1626: R<8>;
	let mut v1627: R<8>;
	let mut v1628: bool;
	let mut v1631: R<8>;
	let mut v1703: R<8>;
	let mut v1704: u32;
	let mut v1705: R<8>;
	let mut v1724: R<8>;
	let mut v1803: bool;
	let mut v590: R<8>;
	let mut v591: u32;
	let mut v2066: u32;
	let mut v1635: u32;
	let mut v1706: R<16>;
	let mut v1708: u64;
	let mut v2155: u64;
	let mut v1710: R<8>;
	let mut v1711: R<8>;
	let mut v1713: R<8>;
	let mut v1720: R<8>;
	let mut v1721: R<8>;
	let mut v1722: bool;
	let mut v1725: R<8>;
	let mut v1807: R<8>;
	let mut v1808: u32;
	let mut v1809: R<8>;
	let mut v1820: R<8>;
	let mut v1833: bool;
	let mut v592: u64;
	let mut v593: R<16>;
	let mut v594: u32;
	let mut v595: u64;
	let mut v596: R<16>;
	let mut v597: bool;
	let mut v599: R<8>;
	let mut v600: bool;
	let mut v1554: u64;
	let mut v2141: u64;
	let mut v1556: R<8>;
	let mut v1562: R<8>;
	let mut v1514: R<8>;
	let mut v1515: bool;
	let mut v1729: u32;
	let mut v1811: R<8>;
	let mut v1816: R<8>;
	let mut v1817: R<8>;
	let mut v1818: bool;
	let mut v1821: R<8>;
	let mut v1837: R<8>;
	let mut v1838: u32;
	let mut v1839: R<8>;
	let mut v1850: R<8>;
	let mut v1863: bool;
	let mut v606: R<8>;
	let mut v607: R<16>;
	let mut v610: R<16>;
	let mut v1385: R<8>;
	let mut v1386: u32;
	let mut v1565: u32;
	let mut v2074: u32;
	let mut v1642: u64;
	let mut v2149: u64;
	let mut v1644: R<8>;
	let mut v1650: R<8>;
	let mut v1825: u32;
	let mut v1841: R<8>;
	let mut v1846: R<8>;
	let mut v1847: R<8>;
	let mut v1848: bool;
	let mut v1851: R<8>;
	let mut v1867: R<8>;
	let mut v1868: u32;
	let mut v1869: R<8>;
	let mut v1874: R<8>;
	let mut v1922: bool;
	let mut v1924: bool;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v614: R<8>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v627: R<8>;
	let mut v628: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: bool;
	let mut v1387: R<16>;
	let mut v1389: u64;
	let mut v2115: u64;
	let mut v1391: R<8>;
	let mut v1396: R<16>;
	let mut v1397: R<16>;
	let mut v2117: u64;
	let mut v1398: R<16>;
	let mut v1401: R<16>;
	let mut v2119: u64;
	let mut v1402: R<16>;
	let mut v1406: R<8>;
	let mut v1407: bool;
	let mut v1409: R<8>;
	let mut v1653: u32;
	let mut v1736: u64;
	let mut v2157: u64;
	let mut v1738: R<8>;
	let mut v1739: R<8>;
	let mut v1741: R<8>;
	let mut v1748: R<8>;
	let mut v1855: u32;
	let mut v1870: R<8>;
	let mut v1871: R<8>;
	let mut v1872: R<8>;
	let mut v1879: R<8>;
	let mut v1880: R<8>;
	let mut v1881: R<8>;
	let mut v1882: R<8>;
	let mut v1875: R<8>;
	let mut v1926: R<8>;
	let mut v1927: u32;
	let mut v1928: R<8>;
	let mut v1933: R<8>;
	let mut v1981: R<8>;
	let mut v1982: u32;
	let mut v1983: R<8>;
	let mut v1996: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: bool;
	let mut v641: R<8>;
	let mut v642: R<8>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v1413: u32;
	let mut v1572: u64;
	let mut v2143: u64;
	let mut v1574: R<8>;
	let mut v1580: R<8>;
	let mut v1751: u32;
	let mut v1883: bool;
	let mut v1929: R<8>;
	let mut v1930: R<8>;
	let mut v1931: R<8>;
	let mut v1938: R<8>;
	let mut v1939: R<8>;
	let mut v1940: R<8>;
	let mut v1941: R<8>;
	let mut v1934: R<8>;
	let mut v1984: R<16>;
	let mut v1986: u64;
	let mut v2163: u64;
	let mut v1988: R<8>;
	let mut v1990: R<8>;
	let mut v1992: R<8>;
	let mut v1993: R<8>;
	let mut v1994: bool;
	let mut v1997: R<8>;
	let mut v684: R<8>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v687: R<8>;
	let mut v645: R<16>;
	let mut v647: u64;
	let mut v2083: u64;
	let mut v652: u64;
	let mut v2085: u64;
	let mut v657: u64;
	let mut v2087: u64;
	let mut v662: u64;
	let mut v2089: u64;
	let mut v681: R<8>;
	let mut v682: bool;
	let mut v1583: u32;
	let mut v1660: u64;
	let mut v2151: u64;
	let mut v1662: R<8>;
	let mut v1668: R<8>;
	let mut v1894: R<8>;
	let mut v1895: R<8>;
	let mut v1896: bool;
	let mut v1885: R<8>;
	let mut v1942: bool;
	let mut v2001: R<16>;
	let mut v2165: u64;
	let mut v2003: R<8>;
	let mut v2006: R<16>;
	let mut v2013: R<8>;
	let mut v2014: u32;
	let mut v2015: R<8>;
	let mut v2016: R<8>;
	let mut v2009: R<8>;
	let mut v696: bool;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: bool;
	let mut v789: u32;
	let mut v1420: u64;
	let mut v2121: u64;
	let mut v1422: R<8>;
	let mut v1427: R<16>;
	let mut v2123: u64;
	let mut v1428: R<16>;
	let mut v2125: u64;
	let mut v1431: R<16>;
	let mut v1435: R<8>;
	let mut v1436: bool;
	let mut v1671: u32;
	let mut v1758: u64;
	let mut v2159: u64;
	let mut v1760: R<8>;
	let mut v1761: R<8>;
	let mut v1763: R<8>;
	let mut v1770: R<8>;
	let mut v1899: R<8>;
	let mut v1902: R<8>;
	let mut v1903: R<8>;
	let mut v1904: R<8>;
	let mut v1905: R<8>;
	let mut v1906: R<8>;
	let mut v1907: R<8>;
	let mut v1908: bool;
	let mut v1886: R<8>;
	let mut v1890: R<8>;
	let mut v1891: bool;
	let mut v1953: R<8>;
	let mut v1954: R<8>;
	let mut v1955: bool;
	let mut v1944: R<8>;
	let mut v2017: bool;
	let mut v2010: R<8>;
	let mut v2011: bool;
	let mut v698: R<8>;
	let mut v699: u32;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v709: R<8>;
	let mut v712: R<8>;
	let mut v721: R<8>;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v715: R<8>;
	let mut v1439: u32;
	let mut v1590: u64;
	let mut v2145: u64;
	let mut v1592: R<8>;
	let mut v1598: R<8>;
	let mut v1773: u32;
	let mut v1911: R<8>;
	let mut v1914: u32;
	let mut v1958: R<8>;
	let mut v1961: R<8>;
	let mut v1962: R<8>;
	let mut v1963: R<8>;
	let mut v1964: R<8>;
	let mut v1965: R<8>;
	let mut v1966: R<8>;
	let mut v1967: bool;
	let mut v1945: R<8>;
	let mut v1949: R<8>;
	let mut v1950: bool;
	let mut v2027: R<8>;
	let mut v2028: R<8>;
	let mut v2029: bool;
	let mut v2019: R<8>;
	let mut v2057: u32;
	let mut v724: bool;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v719: bool;
	let mut v795: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v798: R<16>;
	let mut v1601: u32;
	let mut v1678: u64;
	let mut v2153: u64;
	let mut v1680: R<8>;
	let mut v1686: R<8>;
	let mut v1970: R<8>;
	let mut v1973: u32;
	let mut v2032: R<16>;
	let mut v2034: u64;
	let mut v2036: R<8>;
	let mut v2037: R<8>;
	let mut v2039: R<8>;
	let mut v2040: R<8>;
	let mut v2041: R<8>;
	let mut v2042: R<8>;
	let mut v2043: R<8>;
	let mut v2044: R<8>;
	let mut v2046: R<8>;
	let mut v2047: R<8>;
	let mut v2048: R<8>;
	let mut v2049: R<8>;
	let mut v2050: R<8>;
	let mut v2051: bool;
	let mut v2020: R<8>;
	let mut v2024: R<8>;
	let mut v726: R<8>;
	let mut v727: u32;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v731: u32;
	let mut v732: u32;
	let mut v733: u32;
	let mut v734: R<8>;
	let mut v735: R<8>;
	let mut v737: R<8>;
	let mut v740: R<8>;
	let mut v749: R<8>;
	let mut v750: R<8>;
	let mut v751: R<8>;
	let mut v743: R<8>;
	let mut v803: R<8>;
	let mut v804: R<16>;
	let mut v807: R<16>;
	let mut v1446: u64;
	let mut v2127: u64;
	let mut v1448: R<8>;
	let mut v1453: R<16>;
	let mut v2129: u64;
	let mut v1454: R<16>;
	let mut v2131: u64;
	let mut v1457: R<16>;
	let mut v1461: R<8>;
	let mut v1462: bool;
	let mut v1689: u32;
	let mut v1780: u64;
	let mut v2161: u64;
	let mut v1782: R<8>;
	let mut v1783: R<8>;
	let mut v1785: R<8>;
	let mut v1792: R<8>;
	let mut v2054: u32;
	let mut v752: bool;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v747: bool;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v811: R<8>;
	let mut v813: R<8>;
	let mut v814: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: R<8>;
	let mut v824: R<8>;
	let mut v825: R<8>;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v830: bool;
	let mut v1465: u32;
	let mut v1795: u32;
	let mut v754: R<8>;
	let mut v755: u32;
	let mut v757: R<8>;
	let mut v758: R<8>;
	let mut v759: u32;
	let mut v760: u32;
	let mut v761: u32;
	let mut v762: R<8>;
	let mut v763: R<8>;
	let mut v765: R<8>;
	let mut v768: R<8>;
	let mut v771: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v833: R<8>;
	let mut v834: R<8>;
	let mut v835: bool;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v840: R<8>;
	let mut v841: R<8>;
	let mut v774: bool;
	let mut v880: R<8>;
	let mut v889: R<8>;
	let mut v890: R<8>;
	let mut v891: R<8>;
	let mut v883: R<8>;
	let mut v843: u64;
	let mut v2091: u64;
	let mut v848: u64;
	let mut v2093: u64;
	let mut v853: u64;
	let mut v2095: u64;
	let mut v858: u64;
	let mut v2097: u64;
	let mut v877: R<8>;
	let mut v878: bool;
	let mut v1472: u64;
	let mut v2133: u64;
	let mut v1474: R<8>;
	let mut v1479: R<16>;
	let mut v2135: u64;
	let mut v1480: R<16>;
	let mut v2137: u64;
	let mut v1483: R<16>;
	let mut v1487: R<8>;
	let mut v1488: bool;
	let mut v776: R<8>;
	let mut v777: u32;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v781: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: R<8>;
	let mut v785: R<8>;
	let mut v787: R<8>;
	let mut v892: bool;
	let mut v885: R<8>;
	let mut v886: R<8>;
	let mut v887: bool;
	let mut v985: u32;
	let mut v1491: u32;
	let mut v894: R<8>;
	let mut v895: u32;
	let mut v897: R<8>;
	let mut v898: R<8>;
	let mut v899: u32;
	let mut v900: u32;
	let mut v901: u32;
	let mut v902: R<8>;
	let mut v903: R<8>;
	let mut v905: R<8>;
	let mut v908: R<8>;
	let mut v917: R<8>;
	let mut v918: R<8>;
	let mut v919: R<8>;
	let mut v911: R<8>;
	let mut v920: bool;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: bool;
	let mut v991: u64;
	let mut v992: u32;
	let mut v993: u64;
	let mut v994: R<16>;
	let mut v922: R<8>;
	let mut v923: u32;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: u32;
	let mut v928: u32;
	let mut v929: u32;
	let mut v930: R<8>;
	let mut v931: R<8>;
	let mut v933: R<8>;
	let mut v936: R<8>;
	let mut v945: R<8>;
	let mut v946: R<8>;
	let mut v947: R<8>;
	let mut v939: R<8>;
	let mut v999: R<8>;
	let mut v1000: R<16>;
	let mut v1003: R<16>;
	let mut v948: bool;
	let mut v941: R<8>;
	let mut v942: R<8>;
	let mut v943: bool;
	let mut v1004: R<8>;
	let mut v1005: R<8>;
	let mut v1007: R<8>;
	let mut v1009: R<8>;
	let mut v1010: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1018: R<8>;
	let mut v1020: R<8>;
	let mut v1021: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: bool;
	let mut v950: R<8>;
	let mut v951: u32;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: R<8>;
	let mut v959: R<8>;
	let mut v961: R<8>;
	let mut v964: R<8>;
	let mut v967: R<8>;
	let mut v968: R<8>;
	let mut v969: R<8>;
	let mut v1029: R<8>;
	let mut v1030: R<8>;
	let mut v1031: bool;
	let mut v1034: R<8>;
	let mut v1035: R<8>;
	let mut v1036: R<8>;
	let mut v1037: R<8>;
	let mut v970: bool;
	let mut v1076: R<8>;
	let mut v1085: R<8>;
	let mut v1086: R<8>;
	let mut v1087: R<8>;
	let mut v1079: R<8>;
	let mut v1039: u64;
	let mut v2099: u64;
	let mut v1044: u64;
	let mut v2101: u64;
	let mut v1049: u64;
	let mut v2103: u64;
	let mut v1054: u64;
	let mut v2105: u64;
	let mut v1073: R<8>;
	let mut v1074: bool;
	let mut v972: R<8>;
	let mut v973: u32;
	let mut v975: R<8>;
	let mut v976: R<8>;
	let mut v977: u32;
	let mut v978: u32;
	let mut v979: u32;
	let mut v980: R<8>;
	let mut v981: R<8>;
	let mut v983: R<8>;
	let mut v1088: bool;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1083: bool;
	let mut v1181: u32;
	let mut v1090: R<8>;
	let mut v1091: u32;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1095: u32;
	let mut v1096: u32;
	let mut v1097: u32;
	let mut v1098: R<8>;
	let mut v1099: R<8>;
	let mut v1101: R<8>;
	let mut v1104: R<8>;
	let mut v1113: R<8>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1107: R<8>;
	let mut v1116: bool;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1111: bool;
	let mut v1187: u64;
	let mut v1188: u32;
	let mut v1189: u64;
	let mut v1190: R<16>;
	let mut v1118: R<8>;
	let mut v1119: u32;
	let mut v1121: R<8>;
	let mut v1122: R<8>;
	let mut v1123: u32;
	let mut v1124: u32;
	let mut v1125: u32;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1129: R<8>;
	let mut v1132: R<8>;
	let mut v1141: R<8>;
	let mut v1142: R<8>;
	let mut v1143: R<8>;
	let mut v1135: R<8>;
	let mut v1195: R<8>;
	let mut v1196: R<16>;
	let mut v1199: R<16>;
	let mut v1144: bool;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1139: bool;
	let mut v1200: R<8>;
	let mut v1201: R<8>;
	let mut v1203: R<8>;
	let mut v1205: R<8>;
	let mut v1206: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1210: R<8>;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1214: R<8>;
	let mut v1216: R<8>;
	let mut v1217: R<8>;
	let mut v1220: R<8>;
	let mut v1221: R<8>;
	let mut v1222: bool;
	let mut v1146: R<8>;
	let mut v1147: u32;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1151: u32;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1154: R<8>;
	let mut v1155: R<8>;
	let mut v1157: R<8>;
	let mut v1160: R<8>;
	let mut v1163: R<8>;
	let mut v1164: R<8>;
	let mut v1165: R<8>;
	let mut v1225: R<8>;
	let mut v1226: R<8>;
	let mut v1227: bool;
	let mut v1230: R<8>;
	let mut v1231: R<8>;
	let mut v1232: R<8>;
	let mut v1233: R<8>;
	let mut v1166: bool;
	let mut v1272: R<8>;
	let mut v1281: R<8>;
	let mut v1282: R<8>;
	let mut v1283: R<8>;
	let mut v1275: R<8>;
	let mut v1235: u64;
	let mut v2107: u64;
	let mut v1240: u64;
	let mut v2109: u64;
	let mut v1245: u64;
	let mut v2111: u64;
	let mut v1250: u64;
	let mut v2113: u64;
	let mut v1269: R<8>;
	let mut v1270: bool;
	let mut v1168: R<8>;
	let mut v1169: u32;
	let mut v1171: R<8>;
	let mut v1172: R<8>;
	let mut v1173: u32;
	let mut v1174: u32;
	let mut v1175: u32;
	let mut v1176: R<8>;
	let mut v1177: R<8>;
	let mut v1179: R<8>;
	let mut v1284: bool;
	let mut v1277: R<8>;
	let mut v1278: R<8>;
	let mut v1279: bool;
	let mut v1377: u32;
	let mut v1286: R<8>;
	let mut v1287: u32;
	let mut v1289: R<8>;
	let mut v1290: R<8>;
	let mut v1291: u32;
	let mut v1292: u32;
	let mut v1293: u32;
	let mut v1294: R<8>;
	let mut v1295: R<8>;
	let mut v1297: R<8>;
	let mut v1300: R<8>;
	let mut v1309: R<8>;
	let mut v1310: R<8>;
	let mut v1311: R<8>;
	let mut v1303: R<8>;
	let mut v1312: bool;
	let mut v1305: R<8>;
	let mut v1306: R<8>;
	let mut v1307: bool;
	let mut v1314: R<8>;
	let mut v1315: u32;
	let mut v1317: R<8>;
	let mut v1318: R<8>;
	let mut v1319: u32;
	let mut v1320: u32;
	let mut v1321: u32;
	let mut v1322: R<8>;
	let mut v1323: R<8>;
	let mut v1325: R<8>;
	let mut v1328: R<8>;
	let mut v1337: R<8>;
	let mut v1338: R<8>;
	let mut v1339: R<8>;
	let mut v1331: R<8>;
	let mut v1340: bool;
	let mut v1333: R<8>;
	let mut v1334: R<8>;
	let mut v1335: bool;
	let mut v1342: R<8>;
	let mut v1343: u32;
	let mut v1345: R<8>;
	let mut v1346: R<8>;
	let mut v1347: u32;
	let mut v1348: u32;
	let mut v1349: u32;
	let mut v1350: R<8>;
	let mut v1351: R<8>;
	let mut v1353: R<8>;
	let mut v1356: R<8>;
	let mut v1359: R<8>;
	let mut v1360: R<8>;
	let mut v1361: R<8>;
	let mut v1362: bool;
	let mut v1364: R<8>;
	let mut v1365: u32;
	let mut v1367: R<8>;
	let mut v1368: R<8>;
	let mut v1369: u32;
	let mut v1370: u32;
	let mut v1371: u32;
	let mut v1372: R<8>;
	let mut v1373: R<8>;
	let mut v1375: R<8>;
	'b5: {
		v11 = k;
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v46 = 0u64;
		v49 = 0u32;
		v62 = 0u64;
		v69 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
	v104 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v105 = (fp as u64).wrapping_add(11776);
	v106 = (fp as u64).wrapping_add(57344);
	(((v106.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v106.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v106.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v106.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v106.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v106.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v106.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v106.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v106.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v125 = (fp as u64).wrapping_add(16896);
	v127 = (fp as u64).wrapping_add(52736);
	core::ptr::copy((v106 as u64) as *const u8, (v127 as u64) as *mut u8, 72);
	v129 = (fp as u64).wrapping_add(55552);
	core::ptr::copy((v106 as u64) as *const u8, (v129 as u64) as *mut u8, 72);
	v133 = (((v69 as u64)).wrapping_mul(140u64)).wrapping_add(63u64);
	v137 = v12.wrapping_add(((((v133 & ((!63u64)))) as u64)));
	v138 = (fp as u64).wrapping_add(58368);
	v139 = v138.wrapping_add(0u64);
	v140 = v129.wrapping_add(0u64);
	core::ptr::copy((v140 as u64) as *const u8, (v139 as u64) as *mut u8, 72);
	(((v138.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v137);
	v144 = (fp as u64).wrapping_add(14336);
	core::ptr::copy((v138 as u64) as *const u8, (v105 as u64) as *mut u8, 80);
	if ((v69 == 0u32)) {
		return;
	} else {
		(v151, v152, v153) = (v11, splat(v69 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v154 = any(&v151);
				if v154 {
					v161 = cgt_r(sub_r(v152, v153), splat(1u32 as u32));
					v162 = and_r(v151, v161);
					v163 = any(&v162);
					if v163 {
						v167 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v153, v152).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v172 = ld_u32((0u64.wrapping_add((v12 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v162, v167), 140);
						v173 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v172.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v177 = cle_r(add_r(v173, mul_r(splat(2u32 as u32), v167)), v104);
						v178 = and_r(v162, v177);
						v179 = bic_r(v162, v177);
						v180 = bsl_r(v178, v167, v153);
						v181 = bsl_r(v179, v167, v152);
						(v151, v152, v153) = (v162, v181, v180);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v156 = all_eq_r(&v153, &v11);
			if ((!v156)) {
				(v203, v204) = (v11, v11);
				'l20: loop {
					v205 = any(&v203);
					if v205 {
						v207 = iota(cx.lid0 % 32);
						v208 = (words8(v207)[first(&v203) & 31] as u32);
						v210 = ceq_r(v207, splat(v208 as u32));
						v211 = and_r(v203, v210);
						v212 = (words8(v153)[first(&v211) & 31] as u32);
						v213 = (words8(v104)[first(&v211) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(52736), v211[0], v211[1], v211[2], v211[3], v211[4], v211[5], v211[6], v211[7], v105, v212, v213);
						v215 = bic_r(v203, v211);
						(v203, v204) = (v215, v211);
						continue 'l20;
					} else {
						return;
					}
				}
			} else {
				'b30: {
					'b25: {
						v185 = (words8(v153)[first(&v11) & 31] as u32);
						v186 = (fp as u64).wrapping_add(20224);
						v189 = v12.wrapping_add((((v185 as u64)).wrapping_mul(140u64)));
						core::ptr::copy((v189 as u64) as *const u8, (v186 as u64) as *mut u8, 140);
						v191 = (fp as u64).wrapping_add(52992);
						core::ptr::copy((v189 as u64) as *const u8, (v191 as u64) as *mut u8, 140);
						v193 = (fp as u64).wrapping_add(68352);
						core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 140);
						v195 = (fp as u64).wrapping_add(68476);
						v196 = (((v195 as u64)) as *const u32).read_unaligned();
						v197 = v105.wrapping_add(64u64);
						v198 = (((v197 as u64)) as *const u64).read_unaligned();
						v200 = (((v198.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v200 == v196)) {
							v218 = (((v105 as u64)) as *const u64).read_unaligned();
							v219 = (((v197 as u64)) as *const u64).read_unaligned();
							v221 = (((v219.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = v218.wrapping_sub(((v221 as u64)));
							(v227, v228) = (v30, v223);
							break 'b25;
						} else {
							if ((v200 == 0u32)) {
								v233 = 0u64;
								break 'b30;
							} else {
								(v227, v228) = (v11, v46);
								break 'b25;
							}
						}
					}
					v229 = any(&v227);
					if v229 {
						'b35: {
							v236 = (((v197 as u64)) as *const u64).read_unaligned();
							v238 = (((v236.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v238 == v196)) {
								v243 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v244 = (((v197 as u64)) as *const u64).read_unaligned();
								v246 = (((v244.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v249 = if any(&v227) { v243.wrapping_sub(((v246 as u64))) } else { v228 };
								(v253, v254) = (v30, v249);
								break 'b35;
							} else {
								if ((v238 == 0u32)) {
									v257 = if any(&v227) { 0u64 } else { v228 };
									v233 = v257;
									break 'b30;
								} else {
									(v253, v254) = (v227, v228);
									break 'b35;
								}
							}
						}
						v255 = any(&v253);
						if v255 {
							'b47: {
								v260 = (((v197 as u64)) as *const u64).read_unaligned();
								v262 = (((v260.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v262 == v196)) {
									v267 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v268 = (((v197 as u64)) as *const u64).read_unaligned();
									v270 = (((v268.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v273 = if any(&v253) { v267.wrapping_sub(((v270 as u64))) } else { v254 };
									(v277, v278) = (v30, v273);
									break 'b47;
								} else {
									if ((v262 == 0u32)) {
										v281 = if any(&v253) { 0u64 } else { v254 };
										v233 = v281;
										break 'b30;
									} else {
										(v277, v278) = (v253, v254);
										break 'b47;
									}
								}
							}
							v279 = any(&v277);
							if v279 {
								'b59: {
									v284 = (((v197 as u64)) as *const u64).read_unaligned();
									v286 = (((v284.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v286 == v196)) {
										v291 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v292 = (((v197 as u64)) as *const u64).read_unaligned();
										v294 = (((v292.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v297 = if any(&v277) { v291.wrapping_sub(((v294 as u64))) } else { v278 };
										(v301, v302) = (v30, v297);
										break 'b59;
									} else {
										if ((v286 == 0u32)) {
											v305 = if any(&v277) { 0u64 } else { v278 };
											v233 = v305;
											break 'b30;
										} else {
											(v301, v302) = (v277, v278);
											break 'b59;
										}
									}
								}
								v303 = any(&v301);
								if v303 {
									'b76: {
										v308 = (((v197 as u64)) as *const u64).read_unaligned();
										v310 = (((v308.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v310 == v196)) {
											v315 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v316 = (((v197 as u64)) as *const u64).read_unaligned();
											v318 = (((v316.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v321 = if any(&v301) { v315.wrapping_sub(((v318 as u64))) } else { v302 };
											(v325, v326) = (v30, v321);
											break 'b76;
										} else {
											if ((v310 == 0u32)) {
												v329 = if any(&v301) { 0u64 } else { v302 };
												v233 = v329;
												break 'b30;
											} else {
												(v325, v326) = (v301, v302);
												break 'b76;
											}
										}
									}
									v327 = any(&v325);
									if v327 {
										'b96: {
											v332 = (((v197 as u64)) as *const u64).read_unaligned();
											v334 = (((v332.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v334 == v196)) {
												v339 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v340 = (((v197 as u64)) as *const u64).read_unaligned();
												v342 = (((v340.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v345 = if any(&v325) { v339.wrapping_sub(((v342 as u64))) } else { v326 };
												(v349, v350) = (v30, v345);
												break 'b96;
											} else {
												if ((v334 == 0u32)) {
													v353 = if any(&v325) { 0u64 } else { v326 };
													v233 = v353;
													break 'b30;
												} else {
													(v349, v350) = (v325, v326);
													break 'b96;
												}
											}
										}
										v351 = any(&v349);
										if v351 {
											'b122: {
												v356 = (((v197 as u64)) as *const u64).read_unaligned();
												v358 = (((v356.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v358 == v196)) {
													v363 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v364 = (((v197 as u64)) as *const u64).read_unaligned();
													v366 = (((v364.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v369 = if any(&v349) { v363.wrapping_sub(((v366 as u64))) } else { v350 };
													(v373, v374) = (v30, v369);
													break 'b122;
												} else {
													if ((v358 == 0u32)) {
														v377 = if any(&v349) { 0u64 } else { v350 };
														v233 = v377;
														break 'b30;
													} else {
														(v373, v374) = (v349, v350);
														break 'b122;
													}
												}
											}
											v375 = any(&v373);
											if v375 {
												'b146: {
													v380 = (((v197 as u64)) as *const u64).read_unaligned();
													v382 = (((v380.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v382 == v196)) {
														v387 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v388 = (((v197 as u64)) as *const u64).read_unaligned();
														v390 = (((v388.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v393 = if any(&v373) { v387.wrapping_sub(((v390 as u64))) } else { v374 };
														(v397, v398) = (v30, v393);
														break 'b146;
													} else {
														if ((v382 == 0u32)) {
															v401 = if any(&v373) { 0u64 } else { v374 };
															v233 = v401;
															break 'b30;
														} else {
															(v397, v398) = (v373, v374);
															break 'b146;
														}
													}
												}
												v399 = if any(&v397) { 0u64 } else { v398 };
												v233 = v399;
												break 'b30;
											} else {
												v233 = v374;
												break 'b30;
											}
										} else {
											v233 = v350;
											break 'b30;
										}
									} else {
										v233 = v326;
										break 'b30;
									}
								} else {
									v233 = v302;
									break 'b30;
								}
							} else {
								v233 = v278;
								break 'b30;
							}
						} else {
							v233 = v254;
							break 'b30;
						}
					} else {
						v233 = v228;
						break 'b30;
					}
				}
				'b38: {
					if ((v233 != 0u64)) {
						v404 = (((v193 as u64)) as *const u32).read_unaligned();
						v406 = v233.wrapping_add(((v404 as u64)));
						v409 = v406;
						break 'b38;
					} else {
						v409 = v233;
						break 'b38;
					}
				}
				v411 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v412 = (fp as u64).wrapping_add(57600);
				v413 = v412.wrapping_add(16u64);
				core::ptr::copy((v191 as u64) as *const u8, (v413 as u64) as *mut u8, 140);
				v415 = (fp as u64).wrapping_add(24832);
				v416 = v415.wrapping_add(16u64);
				core::ptr::copy((v191 as u64) as *const u8, (v416 as u64) as *mut u8, 140);
				(((v415.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v409);
				(((v415.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v411);
				v422 = (fp as u64).wrapping_add(20232);
				v423 = (((v422 as u64)) as *const u32).read_unaligned();
				v424 = v423.checked_div(32u32).unwrap_or(0);
				v426 = v424.wrapping_add(2u32.wrapping_mul(v185));
				v428 = clt_r(v104, splat(v426 as u32));
				v429 = and_r(v11, v428);
				v430 = bic_r(v11, v429);
				v431 = any(&v430);
				if v431 {
					v433 = sub_r(v104, splat(v426 as u32));
					v434 = (fp as u64).wrapping_add(20228);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = mul_r(v433, splat(32u32 as u32));
					v438 = cge_r(v436, splat(v435 as u32));
					v439 = and_r(v430, v438);
					v440 = orr_r(v429, v439);
					v441 = bic_r(v430, v440);
					v442 = any(&v441);
					if v442 {
						'b54: {
							v445 = (((v415 as u64)) as *const u64).read_unaligned();
							v446 = (fp as u64).wrapping_add(20308);
							v447 = (((v446 as u64)) as *const u32).read_unaligned();
							v450 = v445.wrapping_add(((((v447 as i32)) as u64)));
							v453 = cle_r(add_r(v436, splat(32u32 as u32)), splat(v435 as u32));
							v454 = bic_r(v441, v453);
							v455 = bsl_r(v454, splat(0u32 as u32), splat(1u32 as u32));
							v456 = all_eq_r(&v455, &v441);
							if v456 {
								v459 = (words8(v455)[first(&v441) & 31] as u32);
								v461 = bsl_r(v441, splat(if ((v459 != 0u32)) { u32::MAX } else { 0 }), splat(if v456 { u32::MAX } else { 0 }));
								v464 = v461;
								break 'b54;
							} else {
								v464 = splat(if v456 { u32::MAX } else { 0 });
								break 'b54;
							}
						}
						v466 = (words8(and_r(v464, splat(1)))[first(&v441) & 31] as i32);
						if ((!((v466 != 0)))) {
							v470 = sub_r(splat(v435 as u32), v436);
							v472 = clt_r(splat(32u32 as u32), v470);
							v473 = bic_r(v441, v472);
							v474 = bsl_r(v473, v470, splat(32u32 as u32));
							(v477, v478) = (v441, v441);
							'l62: loop {
								v479 = any(&v477);
								if v479 {
									v481 = iota(cx.lid0 % 32);
									v482 = (words8(v481)[first(&v477) & 31] as u32);
									v484 = ceq_r(v481, splat(v482 as u32));
									v485 = and_r(v477, v484);
									v486 = (words8(v433)[first(&v485) & 31] as u32);
									v487 = (words8(v436)[first(&v485) & 31] as u32);
									v488 = (words8(v474)[first(&v485) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(52736), v485[0], v485[1], v485[2], v485[3], v485[4], v485[5], v485[6], v485[7], v415, v450, v426, v486, v487, v488);
									v490 = bic_r(v477, v485);
									(v477, v478) = (v490, v485);
									continue 'l62;
								} else {
									return;
								}
							}
						} else {
							if v442 {
								'b75: {
									if v442 {
										if ((0u32 < v71)) {
											(v495, v496) = (v441, 0u32);
											'l79: loop {
												'b92: {
													v500 = (((base_on(&v495, (v13.wrapping_add((((v496 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v501 = (v500 & 255u32);
													if ((v501 != 18u32)) {
														if ((v501 != 19u32)) {
															if ((v501 != 21u32)) {
																if ((v501 != 22u32)) {
																	v525 = bsl_r(v495, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v504 = v525;
																	break 'b75;
																} else {
																	break 'b92;
																}
															} else {
																break 'b92;
															}
														} else {
															break 'b92;
														}
													} else {
														break 'b92;
													}
												}
												v513 = bic_r(v495, v440);
												v514 = any(&v513);
												if v514 {
													v528 = v496.wrapping_add(1u32);
													if v514 {
														if ((v528 < v71)) {
															(v495, v496) = (v513, v528);
															continue 'l79;
														} else {
															v504 = splat(if false { u32::MAX } else { 0 });
															break 'b75;
														}
													} else {
														v504 = splat(if false { u32::MAX } else { 0 });
														break 'b75;
													}
												} else {
													v504 = splat(if false { u32::MAX } else { 0 });
													break 'b75;
												}
											}
										} else {
											v504 = splat(if false { u32::MAX } else { 0 });
											break 'b75;
										}
									} else {
										v504 = splat(if false { u32::MAX } else { 0 });
										break 'b75;
									}
								}
								v505 = bic_r(v441, v440);
								v506 = any(&v505);
								if v506 {
									'b95: {
										v536 = (words8(v504)[first(&v505) & 31] != 0);
										if v536 {
											'b103: {
												v539 = bsl_r(v505, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v541 = (words8(and_r(v539, splat(1)))[first(&v505) & 31] as i32);
												v542 = (v541 != 0);
												if v542 {
													v555 = 16u32;
													break 'b103;
												} else {
													v553 = (((v416.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v555 = v553;
													break 'b103;
												}
											}
											'b120: {
												if v542 {
													v564 = 16u32;
													break 'b120;
												} else {
													v562 = (((v416.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v564 = v562;
													break 'b120;
												}
											}
											'b131: {
												v565 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v436.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v566 = false;
												if v566 {
													v575 = 16u32;
													break 'b131;
												} else {
													v573 = (((v416.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v575 = v573;
													break 'b131;
												}
											}
											'b149: {
												v576 = mul_r(v565, splat(v575 as u32));
												if v566 {
													v585 = 16u32;
													break 'b149;
												} else {
													v583 = (((v416.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v585 = v583;
													break 'b149;
												}
											}
											'b174: {
												v586 = add_r(v576, splat(v585 as u32));
												v588 = add_r(v586, and_r(v436, splat(1023u32 as u32)));
												if v506 {
													(v590, v591) = (v505, 0u32);
													'l173: loop {
														'b208: {
															v592 = (((base_on(&v590, (v415 as u64)) as u64)) as *const u64).read_unaligned();
															v593 = cat_w(v588, R([vdupq_n_u32(0); 8]));
															v594 = v591.wrapping_mul(4u32);
															v595 = (v594 as u64);
															v596 = add64(v593, splat64(v595 as u64));
															v597 = any(&v590);
															if v597 {
																v606 = ld_u32((0u64.wrapping_add((v595 as u64)).wrapping_add((v592 as u64))) as *const u8, ix_on(v590, v588), 1);
																v607 = cat_w(v606, R([vdupq_n_u32(0); 8]));
																v610 = v607;
																break 'b208;
															} else {
																v610 = splat64(v62 as u64);
																break 'b208;
															}
														}
														'b252: {
															v611 = lo::<8, 16>(v610);
															v612 = and_r(v611, splat(255u32 as u32));
															v614 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v611.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v616 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v611.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v617 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v611.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v619 = clt_r(v612, v614);
															v620 = bic_r(v590, v619);
															v621 = bsl_r(v620, v612, v614);
															v623 = clt_r(v616, v617);
															v624 = bic_r(v590, v623);
															v625 = bsl_r(v624, v616, v617);
															v627 = clt_r(v621, v625);
															v628 = bic_r(v590, v627);
															v631 = cge_r(bsl_r(v628, v621, v625), splat(v555 as u32));
															v632 = and_r(v590, v631);
															v633 = any(&v632);
															if v633 {
																'b269: {
																	v636 = cge_r(v612, splat(v555 as u32));
																	v637 = and_r(v632, v636);
																	v638 = any(&v637);
																	if v638 {
																		v684 = add_r(v436, splat(v594 as u32));
																		(v693, v694, v695) = (v637, v637, splat(v49 as u32));
																		'l268: loop {
																			v696 = any(&v693);
																			if v696 {
																				v698 = iota(cx.lid0 % 32);
																				v699 = (words8(v698)[first(&v693) & 31] as u32);
																				v701 = ceq_r(v698, splat(v699 as u32));
																				v702 = and_r(v693, v701);
																				v703 = (words8(v684)[first(&v702) & 31] as u32);
																				v704 = (words8(v612)[first(&v702) & 31] as u32);
																				v705 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v702[0], v702[1], v702[2], v702[3], v702[4], v702[5], v702[6], v702[7], v415, v703, v704, v555, v564);
																				v706 = bsl_r(v702, splat(v705 as u32), v695);
																				v707 = bic_r(v693, v702);
																				(v693, v694, v695) = (v707, v702, v706);
																				continue 'l268;
																			} else {
																				v709 = bsl_r(v637, v695, v612);
																				v687 = v709;
																				break 'b269;
																			}
																		}
																	} else {
																		v687 = v612;
																		break 'b269;
																	}
																}
																'b313: {
																	v689 = cge_r(v614, splat(v555 as u32));
																	v690 = and_r(v632, v689);
																	v691 = any(&v690);
																	if v691 {
																		v712 = add_r(add_r(v436, splat(v594 as u32)), splat(1u32 as u32));
																		(v721, v722, v723) = (v690, v690, splat(v49 as u32));
																		'l312: loop {
																			v724 = any(&v721);
																			if v724 {
																				v726 = iota(cx.lid0 % 32);
																				v727 = (words8(v726)[first(&v721) & 31] as u32);
																				v729 = ceq_r(v726, splat(v727 as u32));
																				v730 = and_r(v721, v729);
																				v731 = (words8(v712)[first(&v730) & 31] as u32);
																				v732 = (words8(v614)[first(&v730) & 31] as u32);
																				v733 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v730[0], v730[1], v730[2], v730[3], v730[4], v730[5], v730[6], v730[7], v415, v731, v732, v555, v564);
																				v734 = bsl_r(v730, splat(v733 as u32), v723);
																				v735 = bic_r(v721, v730);
																				(v721, v722, v723) = (v735, v730, v734);
																				continue 'l312;
																			} else {
																				v737 = bsl_r(v690, v723, v614);
																				v715 = v737;
																				break 'b313;
																			}
																		}
																	} else {
																		v715 = v614;
																		break 'b313;
																	}
																}
																'b358: {
																	v717 = cge_r(v616, splat(v555 as u32));
																	v718 = and_r(v632, v717);
																	v719 = any(&v718);
																	if v719 {
																		v740 = add_r(add_r(v436, splat(v594 as u32)), splat(2u32 as u32));
																		(v749, v750, v751) = (v718, v718, splat(v49 as u32));
																		'l357: loop {
																			v752 = any(&v749);
																			if v752 {
																				v754 = iota(cx.lid0 % 32);
																				v755 = (words8(v754)[first(&v749) & 31] as u32);
																				v757 = ceq_r(v754, splat(v755 as u32));
																				v758 = and_r(v749, v757);
																				v759 = (words8(v740)[first(&v758) & 31] as u32);
																				v760 = (words8(v616)[first(&v758) & 31] as u32);
																				v761 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v758[0], v758[1], v758[2], v758[3], v758[4], v758[5], v758[6], v758[7], v415, v759, v760, v555, v564);
																				v762 = bsl_r(v758, splat(v761 as u32), v751);
																				v763 = bic_r(v749, v758);
																				(v749, v750, v751) = (v763, v758, v762);
																				continue 'l357;
																			} else {
																				v765 = bsl_r(v718, v751, v616);
																				v743 = v765;
																				break 'b358;
																			}
																		}
																	} else {
																		v743 = v616;
																		break 'b358;
																	}
																}
																v745 = cge_r(v617, splat(v555 as u32));
																v746 = and_r(v632, v745);
																v747 = any(&v746);
																if v747 {
																	v768 = add_r(add_r(v436, splat(v594 as u32)), splat(3u32 as u32));
																	(v771, v772, v773) = (v746, v746, splat(v49 as u32));
																	'l382: loop {
																		v774 = any(&v771);
																		if v774 {
																			v776 = iota(cx.lid0 % 32);
																			v777 = (words8(v776)[first(&v771) & 31] as u32);
																			v779 = ceq_r(v776, splat(v777 as u32));
																			v780 = and_r(v771, v779);
																			v781 = (words8(v768)[first(&v780) & 31] as u32);
																			v782 = (words8(v617)[first(&v780) & 31] as u32);
																			v783 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v780[0], v780[1], v780[2], v780[3], v780[4], v780[5], v780[6], v780[7], v415, v781, v782, v555, v564);
																			v784 = bsl_r(v780, splat(v783 as u32), v773);
																			v785 = bic_r(v771, v780);
																			(v771, v772, v773) = (v785, v780, v784);
																			continue 'l382;
																		} else {
																			v787 = bsl_r(v746, v773, v617);
																			(v641, v642, v643, v644) = (v687, v715, v743, v787);
																			break 'b252;
																		}
																	}
																} else {
																	(v641, v642, v643, v644) = (v687, v715, v743, v617);
																	break 'b252;
																}
															} else {
																(v641, v642, v643, v644) = (v612, v614, v616, v617);
																break 'b252;
															}
														}
														v645 = fla((fp as u64).wrapping_add(36608), 4);
														v647 = ((v594 as u64)).wrapping_mul(4u64);
														v2083 = v647.wrapping_shl(5u64 as u32);
														{ let v = v641; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2083 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v590, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2083 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v652 = ((v594.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2085 = v652.wrapping_shl(5u64 as u32);
														{ let v = v642; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2085 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v590, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2085 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v657 = ((v594.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2087 = v657.wrapping_shl(5u64 as u32);
														{ let v = v643; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2087 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v590, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2087 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v662 = ((v594.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2089 = v662.wrapping_shl(5u64 as u32);
														{ let v = v644; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2089 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v590, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2089 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v641, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v590);
														prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v642, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v590);
														prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v643, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v590);
														prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v644, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v590);
														v681 = bic_r(v590, v440);
														v682 = any(&v681);
														if v682 {
															v789 = v591.wrapping_add(1u32);
															if v682 {
																if ((v789 < 8u32)) {
																	'b359: {
																		v795 = (((v415 as u64)) as *const u64).read_unaligned();
																		v796 = v789.wrapping_mul(4u32);
																		v797 = (v796 as u64);
																		v798 = add64(v593, splat64(v797 as u64));
																		if v682 {
																			v803 = ld_u32((0u64.wrapping_add((v797 as u64)).wrapping_add((v795 as u64))) as *const u8, ix_on(v681, v588), 1);
																			v804 = cat_w(v803, R([vdupq_n_u32(0); 8]));
																			v807 = v804;
																			break 'b359;
																		} else {
																			v807 = splat64(v62 as u64);
																			break 'b359;
																		}
																	}
																	'b385: {
																		v808 = lo::<8, 16>(v807);
																		v809 = and_r(v808, splat(255u32 as u32));
																		v811 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v808.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v813 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v808.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v814 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v808.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v816 = clt_r(v809, v811);
																		v817 = bic_r(v681, v816);
																		v818 = bsl_r(v817, v809, v811);
																		v820 = clt_r(v813, v814);
																		v821 = bic_r(v681, v820);
																		v822 = bsl_r(v821, v813, v814);
																		v824 = clt_r(v818, v822);
																		v825 = bic_r(v681, v824);
																		v828 = cge_r(bsl_r(v825, v818, v822), splat(v555 as u32));
																		v829 = and_r(v681, v828);
																		v830 = any(&v829);
																		if v830 {
																			'b393: {
																				v833 = cge_r(v809, splat(v555 as u32));
																				v834 = and_r(v829, v833);
																				v835 = any(&v834);
																				if v835 {
																					v880 = add_r(v436, splat(v796 as u32));
																					(v889, v890, v891) = (v834, v834, splat(v49 as u32));
																					'l392: loop {
																						v892 = any(&v889);
																						if v892 {
																							v894 = iota(cx.lid0 % 32);
																							v895 = (words8(v894)[first(&v889) & 31] as u32);
																							v897 = ceq_r(v894, splat(v895 as u32));
																							v898 = and_r(v889, v897);
																							v899 = (words8(v880)[first(&v898) & 31] as u32);
																							v900 = (words8(v809)[first(&v898) & 31] as u32);
																							v901 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v898[0], v898[1], v898[2], v898[3], v898[4], v898[5], v898[6], v898[7], v415, v899, v900, v555, v564);
																							v902 = bsl_r(v898, splat(v901 as u32), v891);
																							v903 = bic_r(v889, v898);
																							(v889, v890, v891) = (v903, v898, v902);
																							continue 'l392;
																						} else {
																							v905 = bsl_r(v834, v891, v809);
																							v883 = v905;
																							break 'b393;
																						}
																					}
																				} else {
																					v883 = v809;
																					break 'b393;
																				}
																			}
																			'b407: {
																				v885 = cge_r(v811, splat(v555 as u32));
																				v886 = and_r(v829, v885);
																				v887 = any(&v886);
																				if v887 {
																					v908 = add_r(add_r(v436, splat(v796 as u32)), splat(1u32 as u32));
																					(v917, v918, v919) = (v886, v886, splat(v49 as u32));
																					'l406: loop {
																						v920 = any(&v917);
																						if v920 {
																							v922 = iota(cx.lid0 % 32);
																							v923 = (words8(v922)[first(&v917) & 31] as u32);
																							v925 = ceq_r(v922, splat(v923 as u32));
																							v926 = and_r(v917, v925);
																							v927 = (words8(v908)[first(&v926) & 31] as u32);
																							v928 = (words8(v811)[first(&v926) & 31] as u32);
																							v929 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v926[0], v926[1], v926[2], v926[3], v926[4], v926[5], v926[6], v926[7], v415, v927, v928, v555, v564);
																							v930 = bsl_r(v926, splat(v929 as u32), v919);
																							v931 = bic_r(v917, v926);
																							(v917, v918, v919) = (v931, v926, v930);
																							continue 'l406;
																						} else {
																							v933 = bsl_r(v886, v919, v811);
																							v911 = v933;
																							break 'b407;
																						}
																					}
																				} else {
																					v911 = v811;
																					break 'b407;
																				}
																			}
																			'b419: {
																				v913 = cge_r(v813, splat(v555 as u32));
																				v914 = and_r(v829, v913);
																				v915 = any(&v914);
																				if v915 {
																					v936 = add_r(add_r(v436, splat(v796 as u32)), splat(2u32 as u32));
																					(v945, v946, v947) = (v914, v914, splat(v49 as u32));
																					'l418: loop {
																						v948 = any(&v945);
																						if v948 {
																							v950 = iota(cx.lid0 % 32);
																							v951 = (words8(v950)[first(&v945) & 31] as u32);
																							v953 = ceq_r(v950, splat(v951 as u32));
																							v954 = and_r(v945, v953);
																							v955 = (words8(v936)[first(&v954) & 31] as u32);
																							v956 = (words8(v813)[first(&v954) & 31] as u32);
																							v957 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v954[0], v954[1], v954[2], v954[3], v954[4], v954[5], v954[6], v954[7], v415, v955, v956, v555, v564);
																							v958 = bsl_r(v954, splat(v957 as u32), v947);
																							v959 = bic_r(v945, v954);
																							(v945, v946, v947) = (v959, v954, v958);
																							continue 'l418;
																						} else {
																							v961 = bsl_r(v914, v947, v813);
																							v939 = v961;
																							break 'b419;
																						}
																					}
																				} else {
																					v939 = v813;
																					break 'b419;
																				}
																			}
																			v941 = cge_r(v814, splat(v555 as u32));
																			v942 = and_r(v829, v941);
																			v943 = any(&v942);
																			if v943 {
																				v964 = add_r(add_r(v436, splat(v796 as u32)), splat(3u32 as u32));
																				(v967, v968, v969) = (v942, v942, splat(v49 as u32));
																				'l427: loop {
																					v970 = any(&v967);
																					if v970 {
																						v972 = iota(cx.lid0 % 32);
																						v973 = (words8(v972)[first(&v967) & 31] as u32);
																						v975 = ceq_r(v972, splat(v973 as u32));
																						v976 = and_r(v967, v975);
																						v977 = (words8(v964)[first(&v976) & 31] as u32);
																						v978 = (words8(v814)[first(&v976) & 31] as u32);
																						v979 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v976[0], v976[1], v976[2], v976[3], v976[4], v976[5], v976[6], v976[7], v415, v977, v978, v555, v564);
																						v980 = bsl_r(v976, splat(v979 as u32), v969);
																						v981 = bic_r(v967, v976);
																						(v967, v968, v969) = (v981, v976, v980);
																						continue 'l427;
																					} else {
																						v983 = bsl_r(v942, v969, v814);
																						(v838, v839, v840, v841) = (v883, v911, v939, v983);
																						break 'b385;
																					}
																				}
																			} else {
																				(v838, v839, v840, v841) = (v883, v911, v939, v814);
																				break 'b385;
																			}
																		} else {
																			(v838, v839, v840, v841) = (v809, v811, v813, v814);
																			break 'b385;
																		}
																	}
																	v843 = ((v796 as u64)).wrapping_mul(4u64);
																	v2091 = v843.wrapping_shl(5u64 as u32);
																	{ let v = v838; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2091 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v681, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2091 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v848 = ((v796.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2093 = v848.wrapping_shl(5u64 as u32);
																	{ let v = v839; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2093 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v681, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2093 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v853 = ((v796.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2095 = v853.wrapping_shl(5u64 as u32);
																	{ let v = v840; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2095 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v681, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2095 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v858 = ((v796.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2097 = v858.wrapping_shl(5u64 as u32);
																	{ let v = v841; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2097 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v681, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2097 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v838, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v681);
																	prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v839, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v681);
																	prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v840, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v681);
																	prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v841, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v681);
																	v877 = bic_r(v681, v440);
																	v878 = any(&v877);
																	if v878 {
																		v985 = v789.wrapping_add(1u32);
																		if v878 {
																			if ((v985 < 8u32)) {
																				'b420: {
																					v991 = (((v415 as u64)) as *const u64).read_unaligned();
																					v992 = v985.wrapping_mul(4u32);
																					v993 = (v992 as u64);
																					v994 = add64(v593, splat64(v993 as u64));
																					if v878 {
																						v999 = ld_u32((0u64.wrapping_add((v993 as u64)).wrapping_add((v991 as u64))) as *const u8, ix_on(v877, v588), 1);
																						v1000 = cat_w(v999, R([vdupq_n_u32(0); 8]));
																						v1003 = v1000;
																						break 'b420;
																					} else {
																						v1003 = splat64(v62 as u64);
																						break 'b420;
																					}
																				}
																				'b430: {
																					v1004 = lo::<8, 16>(v1003);
																					v1005 = and_r(v1004, splat(255u32 as u32));
																					v1007 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1004.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1009 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1004.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1010 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1004.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1012 = clt_r(v1005, v1007);
																					v1013 = bic_r(v877, v1012);
																					v1014 = bsl_r(v1013, v1005, v1007);
																					v1016 = clt_r(v1009, v1010);
																					v1017 = bic_r(v877, v1016);
																					v1018 = bsl_r(v1017, v1009, v1010);
																					v1020 = clt_r(v1014, v1018);
																					v1021 = bic_r(v877, v1020);
																					v1024 = cge_r(bsl_r(v1021, v1014, v1018), splat(v555 as u32));
																					v1025 = and_r(v877, v1024);
																					v1026 = any(&v1025);
																					if v1026 {
																						'b434: {
																							v1029 = cge_r(v1005, splat(v555 as u32));
																							v1030 = and_r(v1025, v1029);
																							v1031 = any(&v1030);
																							if v1031 {
																								v1076 = add_r(v436, splat(v992 as u32));
																								(v1085, v1086, v1087) = (v1030, v1030, splat(v49 as u32));
																								'l433: loop {
																									v1088 = any(&v1085);
																									if v1088 {
																										v1090 = iota(cx.lid0 % 32);
																										v1091 = (words8(v1090)[first(&v1085) & 31] as u32);
																										v1093 = ceq_r(v1090, splat(v1091 as u32));
																										v1094 = and_r(v1085, v1093);
																										v1095 = (words8(v1076)[first(&v1094) & 31] as u32);
																										v1096 = (words8(v1005)[first(&v1094) & 31] as u32);
																										v1097 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1094[0], v1094[1], v1094[2], v1094[3], v1094[4], v1094[5], v1094[6], v1094[7], v415, v1095, v1096, v555, v564);
																										v1098 = bsl_r(v1094, splat(v1097 as u32), v1087);
																										v1099 = bic_r(v1085, v1094);
																										(v1085, v1086, v1087) = (v1099, v1094, v1098);
																										continue 'l433;
																									} else {
																										v1101 = bsl_r(v1030, v1087, v1005);
																										v1079 = v1101;
																										break 'b434;
																									}
																								}
																							} else {
																								v1079 = v1005;
																								break 'b434;
																							}
																						}
																						'b444: {
																							v1081 = cge_r(v1007, splat(v555 as u32));
																							v1082 = and_r(v1025, v1081);
																							v1083 = any(&v1082);
																							if v1083 {
																								v1104 = add_r(add_r(v436, splat(v992 as u32)), splat(1u32 as u32));
																								(v1113, v1114, v1115) = (v1082, v1082, splat(v49 as u32));
																								'l443: loop {
																									v1116 = any(&v1113);
																									if v1116 {
																										v1118 = iota(cx.lid0 % 32);
																										v1119 = (words8(v1118)[first(&v1113) & 31] as u32);
																										v1121 = ceq_r(v1118, splat(v1119 as u32));
																										v1122 = and_r(v1113, v1121);
																										v1123 = (words8(v1104)[first(&v1122) & 31] as u32);
																										v1124 = (words8(v1007)[first(&v1122) & 31] as u32);
																										v1125 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1122[0], v1122[1], v1122[2], v1122[3], v1122[4], v1122[5], v1122[6], v1122[7], v415, v1123, v1124, v555, v564);
																										v1126 = bsl_r(v1122, splat(v1125 as u32), v1115);
																										v1127 = bic_r(v1113, v1122);
																										(v1113, v1114, v1115) = (v1127, v1122, v1126);
																										continue 'l443;
																									} else {
																										v1129 = bsl_r(v1082, v1115, v1007);
																										v1107 = v1129;
																										break 'b444;
																									}
																								}
																							} else {
																								v1107 = v1007;
																								break 'b444;
																							}
																						}
																						'b454: {
																							v1109 = cge_r(v1009, splat(v555 as u32));
																							v1110 = and_r(v1025, v1109);
																							v1111 = any(&v1110);
																							if v1111 {
																								v1132 = add_r(add_r(v436, splat(v992 as u32)), splat(2u32 as u32));
																								(v1141, v1142, v1143) = (v1110, v1110, splat(v49 as u32));
																								'l453: loop {
																									v1144 = any(&v1141);
																									if v1144 {
																										v1146 = iota(cx.lid0 % 32);
																										v1147 = (words8(v1146)[first(&v1141) & 31] as u32);
																										v1149 = ceq_r(v1146, splat(v1147 as u32));
																										v1150 = and_r(v1141, v1149);
																										v1151 = (words8(v1132)[first(&v1150) & 31] as u32);
																										v1152 = (words8(v1009)[first(&v1150) & 31] as u32);
																										v1153 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1150[0], v1150[1], v1150[2], v1150[3], v1150[4], v1150[5], v1150[6], v1150[7], v415, v1151, v1152, v555, v564);
																										v1154 = bsl_r(v1150, splat(v1153 as u32), v1143);
																										v1155 = bic_r(v1141, v1150);
																										(v1141, v1142, v1143) = (v1155, v1150, v1154);
																										continue 'l453;
																									} else {
																										v1157 = bsl_r(v1110, v1143, v1009);
																										v1135 = v1157;
																										break 'b454;
																									}
																								}
																							} else {
																								v1135 = v1009;
																								break 'b454;
																							}
																						}
																						v1137 = cge_r(v1010, splat(v555 as u32));
																						v1138 = and_r(v1025, v1137);
																						v1139 = any(&v1138);
																						if v1139 {
																							v1160 = add_r(add_r(v436, splat(v992 as u32)), splat(3u32 as u32));
																							(v1163, v1164, v1165) = (v1138, v1138, splat(v49 as u32));
																							'l462: loop {
																								v1166 = any(&v1163);
																								if v1166 {
																									v1168 = iota(cx.lid0 % 32);
																									v1169 = (words8(v1168)[first(&v1163) & 31] as u32);
																									v1171 = ceq_r(v1168, splat(v1169 as u32));
																									v1172 = and_r(v1163, v1171);
																									v1173 = (words8(v1160)[first(&v1172) & 31] as u32);
																									v1174 = (words8(v1010)[first(&v1172) & 31] as u32);
																									v1175 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1172[0], v1172[1], v1172[2], v1172[3], v1172[4], v1172[5], v1172[6], v1172[7], v415, v1173, v1174, v555, v564);
																									v1176 = bsl_r(v1172, splat(v1175 as u32), v1165);
																									v1177 = bic_r(v1163, v1172);
																									(v1163, v1164, v1165) = (v1177, v1172, v1176);
																									continue 'l462;
																								} else {
																									v1179 = bsl_r(v1138, v1165, v1010);
																									(v1034, v1035, v1036, v1037) = (v1079, v1107, v1135, v1179);
																									break 'b430;
																								}
																							}
																						} else {
																							(v1034, v1035, v1036, v1037) = (v1079, v1107, v1135, v1010);
																							break 'b430;
																						}
																					} else {
																						(v1034, v1035, v1036, v1037) = (v1005, v1007, v1009, v1010);
																						break 'b430;
																					}
																				}
																				v1039 = ((v992 as u64)).wrapping_mul(4u64);
																				v2099 = v1039.wrapping_shl(5u64 as u32);
																				{ let v = v1034; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2099 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v877, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2099 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1044 = ((v992.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2101 = v1044.wrapping_shl(5u64 as u32);
																				{ let v = v1035; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2101 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v877, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1049 = ((v992.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2103 = v1049.wrapping_shl(5u64 as u32);
																				{ let v = v1036; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v877, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1054 = ((v992.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2105 = v1054.wrapping_shl(5u64 as u32);
																				{ let v = v1037; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2105 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v877, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2105 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1034, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v877);
																				prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1035, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v877);
																				prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1036, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v877);
																				prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1037, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v877);
																				v1073 = bic_r(v877, v440);
																				v1074 = any(&v1073);
																				if v1074 {
																					v1181 = v985.wrapping_add(1u32);
																					if v1074 {
																						if ((v1181 < 8u32)) {
																							'b455: {
																								v1187 = (((v415 as u64)) as *const u64).read_unaligned();
																								v1188 = v1181.wrapping_mul(4u32);
																								v1189 = (v1188 as u64);
																								v1190 = add64(v593, splat64(v1189 as u64));
																								if v1074 {
																									v1195 = ld_u32((0u64.wrapping_add((v1189 as u64)).wrapping_add((v1187 as u64))) as *const u8, ix_on(v1073, v588), 1);
																									v1196 = cat_w(v1195, R([vdupq_n_u32(0); 8]));
																									v1199 = v1196;
																									break 'b455;
																								} else {
																									v1199 = splat64(v62 as u64);
																									break 'b455;
																								}
																							}
																							'b465: {
																								v1200 = lo::<8, 16>(v1199);
																								v1201 = and_r(v1200, splat(255u32 as u32));
																								v1203 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1200.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1205 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1200.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1206 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1200.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1208 = clt_r(v1201, v1203);
																								v1209 = bic_r(v1073, v1208);
																								v1210 = bsl_r(v1209, v1201, v1203);
																								v1212 = clt_r(v1205, v1206);
																								v1213 = bic_r(v1073, v1212);
																								v1214 = bsl_r(v1213, v1205, v1206);
																								v1216 = clt_r(v1210, v1214);
																								v1217 = bic_r(v1073, v1216);
																								v1220 = cge_r(bsl_r(v1217, v1210, v1214), splat(v555 as u32));
																								v1221 = and_r(v1073, v1220);
																								v1222 = any(&v1221);
																								if v1222 {
																									'b469: {
																										v1225 = cge_r(v1201, splat(v555 as u32));
																										v1226 = and_r(v1221, v1225);
																										v1227 = any(&v1226);
																										if v1227 {
																											v1272 = add_r(v436, splat(v1188 as u32));
																											(v1281, v1282, v1283) = (v1226, v1226, splat(v49 as u32));
																											'l468: loop {
																												v1284 = any(&v1281);
																												if v1284 {
																													v1286 = iota(cx.lid0 % 32);
																													v1287 = (words8(v1286)[first(&v1281) & 31] as u32);
																													v1289 = ceq_r(v1286, splat(v1287 as u32));
																													v1290 = and_r(v1281, v1289);
																													v1291 = (words8(v1272)[first(&v1290) & 31] as u32);
																													v1292 = (words8(v1201)[first(&v1290) & 31] as u32);
																													v1293 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1290[0], v1290[1], v1290[2], v1290[3], v1290[4], v1290[5], v1290[6], v1290[7], v415, v1291, v1292, v555, v564);
																													v1294 = bsl_r(v1290, splat(v1293 as u32), v1283);
																													v1295 = bic_r(v1281, v1290);
																													(v1281, v1282, v1283) = (v1295, v1290, v1294);
																													continue 'l468;
																												} else {
																													v1297 = bsl_r(v1226, v1283, v1201);
																													v1275 = v1297;
																													break 'b469;
																												}
																											}
																										} else {
																											v1275 = v1201;
																											break 'b469;
																										}
																									}
																									'b479: {
																										v1277 = cge_r(v1203, splat(v555 as u32));
																										v1278 = and_r(v1221, v1277);
																										v1279 = any(&v1278);
																										if v1279 {
																											v1300 = add_r(add_r(v436, splat(v1188 as u32)), splat(1u32 as u32));
																											(v1309, v1310, v1311) = (v1278, v1278, splat(v49 as u32));
																											'l478: loop {
																												v1312 = any(&v1309);
																												if v1312 {
																													v1314 = iota(cx.lid0 % 32);
																													v1315 = (words8(v1314)[first(&v1309) & 31] as u32);
																													v1317 = ceq_r(v1314, splat(v1315 as u32));
																													v1318 = and_r(v1309, v1317);
																													v1319 = (words8(v1300)[first(&v1318) & 31] as u32);
																													v1320 = (words8(v1203)[first(&v1318) & 31] as u32);
																													v1321 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1318[0], v1318[1], v1318[2], v1318[3], v1318[4], v1318[5], v1318[6], v1318[7], v415, v1319, v1320, v555, v564);
																													v1322 = bsl_r(v1318, splat(v1321 as u32), v1311);
																													v1323 = bic_r(v1309, v1318);
																													(v1309, v1310, v1311) = (v1323, v1318, v1322);
																													continue 'l478;
																												} else {
																													v1325 = bsl_r(v1278, v1311, v1203);
																													v1303 = v1325;
																													break 'b479;
																												}
																											}
																										} else {
																											v1303 = v1203;
																											break 'b479;
																										}
																									}
																									'b487: {
																										v1305 = cge_r(v1205, splat(v555 as u32));
																										v1306 = and_r(v1221, v1305);
																										v1307 = any(&v1306);
																										if v1307 {
																											v1328 = add_r(add_r(v436, splat(v1188 as u32)), splat(2u32 as u32));
																											(v1337, v1338, v1339) = (v1306, v1306, splat(v49 as u32));
																											'l486: loop {
																												v1340 = any(&v1337);
																												if v1340 {
																													v1342 = iota(cx.lid0 % 32);
																													v1343 = (words8(v1342)[first(&v1337) & 31] as u32);
																													v1345 = ceq_r(v1342, splat(v1343 as u32));
																													v1346 = and_r(v1337, v1345);
																													v1347 = (words8(v1328)[first(&v1346) & 31] as u32);
																													v1348 = (words8(v1205)[first(&v1346) & 31] as u32);
																													v1349 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1346[0], v1346[1], v1346[2], v1346[3], v1346[4], v1346[5], v1346[6], v1346[7], v415, v1347, v1348, v555, v564);
																													v1350 = bsl_r(v1346, splat(v1349 as u32), v1339);
																													v1351 = bic_r(v1337, v1346);
																													(v1337, v1338, v1339) = (v1351, v1346, v1350);
																													continue 'l486;
																												} else {
																													v1353 = bsl_r(v1306, v1339, v1205);
																													v1331 = v1353;
																													break 'b487;
																												}
																											}
																										} else {
																											v1331 = v1205;
																											break 'b487;
																										}
																									}
																									v1333 = cge_r(v1206, splat(v555 as u32));
																									v1334 = and_r(v1221, v1333);
																									v1335 = any(&v1334);
																									if v1335 {
																										v1356 = add_r(add_r(v436, splat(v1188 as u32)), splat(3u32 as u32));
																										(v1359, v1360, v1361) = (v1334, v1334, splat(v49 as u32));
																										'l492: loop {
																											v1362 = any(&v1359);
																											if v1362 {
																												v1364 = iota(cx.lid0 % 32);
																												v1365 = (words8(v1364)[first(&v1359) & 31] as u32);
																												v1367 = ceq_r(v1364, splat(v1365 as u32));
																												v1368 = and_r(v1359, v1367);
																												v1369 = (words8(v1356)[first(&v1368) & 31] as u32);
																												v1370 = (words8(v1206)[first(&v1368) & 31] as u32);
																												v1371 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1368[0], v1368[1], v1368[2], v1368[3], v1368[4], v1368[5], v1368[6], v1368[7], v415, v1369, v1370, v555, v564);
																												v1372 = bsl_r(v1368, splat(v1371 as u32), v1361);
																												v1373 = bic_r(v1359, v1368);
																												(v1359, v1360, v1361) = (v1373, v1368, v1372);
																												continue 'l492;
																											} else {
																												v1375 = bsl_r(v1334, v1361, v1206);
																												(v1230, v1231, v1232, v1233) = (v1275, v1303, v1331, v1375);
																												break 'b465;
																											}
																										}
																									} else {
																										(v1230, v1231, v1232, v1233) = (v1275, v1303, v1331, v1206);
																										break 'b465;
																									}
																								} else {
																									(v1230, v1231, v1232, v1233) = (v1201, v1203, v1205, v1206);
																									break 'b465;
																								}
																							}
																							v1235 = ((v1188 as u64)).wrapping_mul(4u64);
																							v2107 = v1235.wrapping_shl(5u64 as u32);
																							{ let v = v1230; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1073, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1240 = ((v1188.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2109 = v1240.wrapping_shl(5u64 as u32);
																							{ let v = v1231; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2109 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1073, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2109 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1245 = ((v1188.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2111 = v1245.wrapping_shl(5u64 as u32);
																							{ let v = v1232; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2111 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1073, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2111 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1250 = ((v1188.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2113 = v1250.wrapping_shl(5u64 as u32);
																							{ let v = v1233; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2113 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1073, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2113 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1230, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1073);
																							prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1231, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1073);
																							prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1232, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1073);
																							prefetch_w(add64(splat64(v450 as u64), mul64(cat_w(v1233, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1073);
																							v1269 = bic_r(v1073, v440);
																							v1270 = any(&v1269);
																							if v1270 {
																								v1377 = v1181.wrapping_add(1u32);
																								if v1270 {
																									if ((v1377 < 8u32)) {
																										(v590, v591) = (v1269, v1377);
																										continue 'l173;
																									} else {
																										break 'b174;
																									}
																								} else {
																									break 'b174;
																								}
																							} else {
																								break 'b174;
																							}
																						} else {
																							break 'b174;
																						}
																					} else {
																						break 'b174;
																					}
																				} else {
																					break 'b174;
																				}
																			} else {
																				break 'b174;
																			}
																		} else {
																			break 'b174;
																		}
																	} else {
																		break 'b174;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														} else {
															break 'b174;
														}
													}
												} else {
													break 'b174;
												}
											}
											'b210: {
												v599 = bic_r(v505, v440);
												v600 = any(&v599);
												if v600 {
													(v1385, v1386) = (v599, 0u32);
													'l209: loop {
														v1387 = fla((fp as u64).wrapping_add(36608), 4);
														v1389 = ((v1386 as u64)).wrapping_mul(4u64);
														v2115 = v1389.wrapping_shl(5u64 as u32);
														v1391 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2115 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1396 = ld_u64(base_on(&v1385, 0u64.wrapping_add((v450 as u64))), ix_on(v1385, v1391), 24);
														v1397 = fla((fp as u64).wrapping_add(40704), 4);
														v2117 = v1389.wrapping_shl(5u64 as u32);
														v1398 = add64(v1397, splat64(v2117 as u64));
														{ let v = (lo::<8, 16>(v1396)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2117 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1385, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2117 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1401 = fla((fp as u64).wrapping_add(44800), 4);
														v2119 = v1389.wrapping_shl(5u64 as u32);
														v1402 = add64(v1401, splat64(v2119 as u64));
														{ let v = (lo::<8, 16>(shr64(v1396, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2119 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1385, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2119 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1406 = bic_r(v1385, v440);
														v1407 = any(&v1406);
														if v1407 {
															v1413 = v1386.wrapping_add(1u32);
															if v1407 {
																if ((v1413 < 32u32)) {
																	v1420 = ((v1413 as u64)).wrapping_mul(4u64);
																	v2121 = v1420.wrapping_shl(5u64 as u32);
																	v1422 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2121 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1427 = ld_u64((0u64.wrapping_add((v450 as u64))) as *const u8, ix_on(v1406, v1422), 24);
																	v2123 = v1420.wrapping_shl(5u64 as u32);
																	v1428 = add64(v1397, splat64(v2123 as u64));
																	{ let v = (lo::<8, 16>(v1427)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2123 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1406, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2123 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2125 = v1420.wrapping_shl(5u64 as u32);
																	v1431 = add64(v1401, splat64(v2125 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1427, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2125 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1406, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2125 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1435 = bic_r(v1406, v440);
																	v1436 = any(&v1435);
																	if v1436 {
																		v1439 = v1413.wrapping_add(1u32);
																		if v1436 {
																			if ((v1439 < 32u32)) {
																				v1446 = ((v1439 as u64)).wrapping_mul(4u64);
																				v2127 = v1446.wrapping_shl(5u64 as u32);
																				v1448 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1453 = ld_u64((0u64.wrapping_add((v450 as u64))) as *const u8, ix_on(v1435, v1448), 24);
																				v2129 = v1446.wrapping_shl(5u64 as u32);
																				v1454 = add64(v1397, splat64(v2129 as u64));
																				{ let v = (lo::<8, 16>(v1453)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2129 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1435, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2129 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2131 = v1446.wrapping_shl(5u64 as u32);
																				v1457 = add64(v1401, splat64(v2131 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1453, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1435, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1461 = bic_r(v1435, v440);
																				v1462 = any(&v1461);
																				if v1462 {
																					v1465 = v1439.wrapping_add(1u32);
																					if v1462 {
																						if ((v1465 < 32u32)) {
																							v1472 = ((v1465 as u64)).wrapping_mul(4u64);
																							v2133 = v1472.wrapping_shl(5u64 as u32);
																							v1474 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2133 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1479 = ld_u64((0u64.wrapping_add((v450 as u64))) as *const u8, ix_on(v1461, v1474), 24);
																							v2135 = v1472.wrapping_shl(5u64 as u32);
																							v1480 = add64(v1397, splat64(v2135 as u64));
																							{ let v = (lo::<8, 16>(v1479)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2135 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1461, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2135 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2137 = v1472.wrapping_shl(5u64 as u32);
																							v1483 = add64(v1401, splat64(v2137 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1479, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2137 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1461, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2137 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1487 = bic_r(v1461, v440);
																							v1488 = any(&v1487);
																							if v1488 {
																								v1491 = v1465.wrapping_add(1u32);
																								if v1488 {
																									if ((v1491 < 32u32)) {
																										(v1385, v1386) = (v1487, v1491);
																										continue 'l209;
																									} else {
																										break 'b210;
																									}
																								} else {
																									break 'b210;
																								}
																							} else {
																								break 'b210;
																							}
																						} else {
																							break 'b210;
																						}
																					} else {
																						break 'b210;
																					}
																				} else {
																					break 'b210;
																				}
																			} else {
																				break 'b210;
																			}
																		} else {
																			break 'b210;
																		}
																	} else {
																		break 'b210;
																	}
																} else {
																	break 'b210;
																}
															} else {
																break 'b210;
															}
														} else {
															break 'b210;
														}
													}
												} else {
													break 'b210;
												}
											}
											v1409 = bic_r(v599, v440);
											v545 = v1409;
											break 'b95;
										} else {
											v545 = v505;
											break 'b95;
										}
									}
									v546 = any(&v545);
									if v546 {
										if ((0u32 < v71)) {
											(v1499, v1500) = (v545, 0u32);
											'l121: loop {
												'b152: {
													v1504 = (((base_on(&v1499, (v13.wrapping_add((((v1500 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1505 = (v1504 & 255u32);
													v1506 = v1504.wrapping_shr(8u32 as u32);
													if ((v1505 == 1u32)) {
														'b141: {
															v1517 = any(&v1499);
															if v1517 {
																(v1525, v1526, v1527) = (v1499, 0u32, splat(0u32 as u32));
																'l140: loop {
																	v1528 = fla((fp as u64).wrapping_add(40704), 4);
																	v1530 = ((v1526 as u64)).wrapping_mul(4u64);
																	v2139 = v1530.wrapping_shl(5u64 as u32);
																	v1532 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2139 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1538 = bsl_r(v1525, orr_r(v1527, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1532, splat(65535u32 as u32)), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1526 as u32) % 32) as i32))); r += 1; } R(_o) })), v1527);
																	v1539 = bic_r(v1525, v440);
																	v1540 = any(&v1539);
																	if v1540 {
																		v1547 = v1526.wrapping_add(1u32);
																		if v1540 {
																			if ((v1547 < 32u32)) {
																				v1554 = ((v1547 as u64)).wrapping_mul(4u64);
																				v2141 = v1554.wrapping_shl(5u64 as u32);
																				v1556 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2141 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1562 = bsl_r(v1539, orr_r(v1538, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1556, splat(65535u32 as u32)), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1547 as u32) % 32) as i32))); r += 1; } R(_o) })), v1538);
																				if v1540 {
																					v1565 = v1547.wrapping_add(1u32);
																					if v1540 {
																						if ((v1565 < 32u32)) {
																							v1572 = ((v1565 as u64)).wrapping_mul(4u64);
																							v2143 = v1572.wrapping_shl(5u64 as u32);
																							v1574 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2143 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1580 = bsl_r(v1539, orr_r(v1562, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1574, splat(65535u32 as u32)), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1565 as u32) % 32) as i32))); r += 1; } R(_o) })), v1538);
																							if v1540 {
																								v1583 = v1565.wrapping_add(1u32);
																								if v1540 {
																									if ((v1583 < 32u32)) {
																										v1590 = ((v1583 as u64)).wrapping_mul(4u64);
																										v2145 = v1590.wrapping_shl(5u64 as u32);
																										v1592 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1598 = bsl_r(v1539, orr_r(v1580, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1592, splat(65535u32 as u32)), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1583 as u32) % 32) as i32))); r += 1; } R(_o) })), v1538);
																										if v1540 {
																											v1601 = v1583.wrapping_add(1u32);
																											if v1540 {
																												if ((v1601 < 32u32)) {
																													(v1525, v1526, v1527) = (v1539, v1601, v1598);
																													continue 'l140;
																												} else {
																													v1542 = v1598;
																													break 'b141;
																												}
																											} else {
																												v1542 = v1598;
																												break 'b141;
																											}
																										} else {
																											v1542 = v1598;
																											break 'b141;
																										}
																									} else {
																										v1542 = v1580;
																										break 'b141;
																									}
																								} else {
																									v1542 = v1580;
																									break 'b141;
																								}
																							} else {
																								v1542 = v1580;
																								break 'b141;
																							}
																						} else {
																							v1542 = v1562;
																							break 'b141;
																						}
																					} else {
																						v1542 = v1562;
																						break 'b141;
																					}
																				} else {
																					v1542 = v1562;
																					break 'b141;
																				}
																			} else {
																				v1542 = v1538;
																				break 'b141;
																			}
																		} else {
																			v1542 = v1538;
																			break 'b141;
																		}
																	} else {
																		v1542 = v1538;
																		break 'b141;
																	}
																}
															} else {
																v1542 = splat(0u32 as u32);
																break 'b141;
															}
														}
														v1543 = bic_r(v1499, v440);
														(v1521, v1522) = (v1543, v1542);
														break 'b152;
													} else {
														if ((v1505 == 2u32)) {
															'b154: {
																v1609 = any(&v1499);
																if v1609 {
																	(v1613, v1614, v1615) = (v1499, 0u32, splat(0u32 as u32));
																	'l153: loop {
																		v1616 = fla((fp as u64).wrapping_add(40704), 4);
																		v1618 = ((v1614 as u64)).wrapping_mul(4u64);
																		v2147 = v1618.wrapping_shl(5u64 as u32);
																		v1620 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2147 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1626 = bsl_r(v1613, orr_r(v1615, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1620.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1614 as u32) % 32) as i32))); r += 1; } R(_o) })), v1615);
																		v1627 = bic_r(v1613, v440);
																		v1628 = any(&v1627);
																		if v1628 {
																			v1635 = v1614.wrapping_add(1u32);
																			if v1628 {
																				if ((v1635 < 32u32)) {
																					v1642 = ((v1635 as u64)).wrapping_mul(4u64);
																					v2149 = v1642.wrapping_shl(5u64 as u32);
																					v1644 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2149 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1650 = bsl_r(v1627, orr_r(v1626, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1644.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1635 as u32) % 32) as i32))); r += 1; } R(_o) })), v1626);
																					if v1628 {
																						v1653 = v1635.wrapping_add(1u32);
																						if v1628 {
																							if ((v1653 < 32u32)) {
																								v1660 = ((v1653 as u64)).wrapping_mul(4u64);
																								v2151 = v1660.wrapping_shl(5u64 as u32);
																								v1662 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2151 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1668 = bsl_r(v1627, orr_r(v1650, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1662.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1653 as u32) % 32) as i32))); r += 1; } R(_o) })), v1626);
																								if v1628 {
																									v1671 = v1653.wrapping_add(1u32);
																									if v1628 {
																										if ((v1671 < 32u32)) {
																											v1678 = ((v1671 as u64)).wrapping_mul(4u64);
																											v2153 = v1678.wrapping_shl(5u64 as u32);
																											v1680 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2153 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1686 = bsl_r(v1627, orr_r(v1668, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1680.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1506 as u32)), splat(1)).0[r], vdupq_n_s32((((v1671 as u32) % 32) as i32))); r += 1; } R(_o) })), v1626);
																											if v1628 {
																												v1689 = v1671.wrapping_add(1u32);
																												if v1628 {
																													if ((v1689 < 32u32)) {
																														(v1613, v1614, v1615) = (v1627, v1689, v1686);
																														continue 'l153;
																													} else {
																														v1630 = v1686;
																														break 'b154;
																													}
																												} else {
																													v1630 = v1686;
																													break 'b154;
																												}
																											} else {
																												v1630 = v1686;
																												break 'b154;
																											}
																										} else {
																											v1630 = v1668;
																											break 'b154;
																										}
																									} else {
																										v1630 = v1668;
																										break 'b154;
																									}
																								} else {
																									v1630 = v1668;
																									break 'b154;
																								}
																							} else {
																								v1630 = v1650;
																								break 'b154;
																							}
																						} else {
																							v1630 = v1650;
																							break 'b154;
																						}
																					} else {
																						v1630 = v1650;
																						break 'b154;
																					}
																				} else {
																					v1630 = v1626;
																					break 'b154;
																				}
																			} else {
																				v1630 = v1626;
																				break 'b154;
																			}
																		} else {
																			v1630 = v1626;
																			break 'b154;
																		}
																	}
																} else {
																	v1630 = splat(0u32 as u32);
																	break 'b154;
																}
															}
															v1631 = bic_r(v1499, v440);
															(v1521, v1522) = (v1631, v1630);
															break 'b152;
														} else {
															if ((v1505 == 3u32)) {
																'b168: {
																	v1697 = (v1506 & 255u32);
																	v1698 = v1506.wrapping_shr(8u32 as u32);
																	v1699 = any(&v1499);
																	if v1699 {
																		(v1703, v1704, v1705) = (v1499, 0u32, splat(0u32 as u32));
																		'l167: loop {
																			v1706 = fla((fp as u64).wrapping_add(44800), 4);
																			v1708 = ((v1704 as u64)).wrapping_mul(4u64);
																			v2155 = v1708.wrapping_shl(5u64 as u32);
																			v1710 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2155 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1711 = and_r(v1710, splat(255u32 as u32));
																			v1713 = ceq_r(and_r(v1711, splat(v1697 as u32)), splat(v1697 as u32));
																			v1720 = bsl_r(v1703, orr_r(v1705, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1713, ceq_r(and_r(v1711, splat(v1698 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1704 as u32) % 32) as i32))); r += 1; } R(_o) })), v1705);
																			v1721 = bic_r(v1703, v440);
																			v1722 = any(&v1721);
																			if v1722 {
																				v1729 = v1704.wrapping_add(1u32);
																				if v1722 {
																					if ((v1729 < 32u32)) {
																						v1736 = ((v1729 as u64)).wrapping_mul(4u64);
																						v2157 = v1736.wrapping_shl(5u64 as u32);
																						v1738 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2157 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1739 = and_r(v1738, splat(255u32 as u32));
																						v1741 = ceq_r(and_r(v1739, splat(v1697 as u32)), splat(v1697 as u32));
																						v1748 = bsl_r(v1721, orr_r(v1720, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1741, ceq_r(and_r(v1739, splat(v1698 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1729 as u32) % 32) as i32))); r += 1; } R(_o) })), v1720);
																						if v1722 {
																							v1751 = v1729.wrapping_add(1u32);
																							if v1722 {
																								if ((v1751 < 32u32)) {
																									v1758 = ((v1751 as u64)).wrapping_mul(4u64);
																									v2159 = v1758.wrapping_shl(5u64 as u32);
																									v1760 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2159 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1761 = and_r(v1760, splat(255u32 as u32));
																									v1763 = ceq_r(and_r(v1761, splat(v1697 as u32)), splat(v1697 as u32));
																									v1770 = bsl_r(v1721, orr_r(v1748, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1763, ceq_r(and_r(v1761, splat(v1698 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1751 as u32) % 32) as i32))); r += 1; } R(_o) })), v1720);
																									if v1722 {
																										v1773 = v1751.wrapping_add(1u32);
																										if v1722 {
																											if ((v1773 < 32u32)) {
																												v1780 = ((v1773 as u64)).wrapping_mul(4u64);
																												v2161 = v1780.wrapping_shl(5u64 as u32);
																												v1782 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2161 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1783 = and_r(v1782, splat(255u32 as u32));
																												v1785 = ceq_r(and_r(v1783, splat(v1697 as u32)), splat(v1697 as u32));
																												v1792 = bsl_r(v1721, orr_r(v1770, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1785, ceq_r(and_r(v1783, splat(v1698 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1773 as u32) % 32) as i32))); r += 1; } R(_o) })), v1720);
																												if v1722 {
																													v1795 = v1773.wrapping_add(1u32);
																													if v1722 {
																														if ((v1795 < 32u32)) {
																															(v1703, v1704, v1705) = (v1721, v1795, v1792);
																															continue 'l167;
																														} else {
																															v1724 = v1792;
																															break 'b168;
																														}
																													} else {
																														v1724 = v1792;
																														break 'b168;
																													}
																												} else {
																													v1724 = v1792;
																													break 'b168;
																												}
																											} else {
																												v1724 = v1770;
																												break 'b168;
																											}
																										} else {
																											v1724 = v1770;
																											break 'b168;
																										}
																									} else {
																										v1724 = v1770;
																										break 'b168;
																									}
																								} else {
																									v1724 = v1748;
																									break 'b168;
																								}
																							} else {
																								v1724 = v1748;
																								break 'b168;
																							}
																						} else {
																							v1724 = v1748;
																							break 'b168;
																						}
																					} else {
																						v1724 = v1720;
																						break 'b168;
																					}
																				} else {
																					v1724 = v1720;
																					break 'b168;
																				}
																			} else {
																				v1724 = v1720;
																				break 'b168;
																			}
																		}
																	} else {
																		v1724 = splat(0u32 as u32);
																		break 'b168;
																	}
																}
																v1725 = bic_r(v1499, v440);
																(v1521, v1522) = (v1725, v1724);
																break 'b152;
															} else {
																if ((v1505 == 18u32)) {
																	'b183: {
																		v1803 = any(&v1499);
																		if v1803 {
																			(v1807, v1808, v1809) = (v1499, 0u32, splat(0u32 as u32));
																			'l182: loop {
																				v1811 = { let c0: R<8> = add_r(v436, splat(v1808 as u32)); b2_tape_next(cx, fp.wrapping_add(52736), v1807[0], v1807[1], v1807[2], v1807[3], v1807[4], v1807[5], v1807[6], v1807[7], v415, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1816 = bsl_r(v1807, orr_r(v1809, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1811, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1808 as u32) % 32) as i32))); r += 1; } R(_o) })), v1809);
																				v1817 = bic_r(v1807, v440);
																				v1818 = any(&v1817);
																				if v1818 {
																					v1825 = v1808.wrapping_add(1u32);
																					if v1818 {
																						if ((v1825 < 32u32)) {
																							(v1807, v1808, v1809) = (v1817, v1825, v1816);
																							continue 'l182;
																						} else {
																							v1820 = v1816;
																							break 'b183;
																						}
																					} else {
																						v1820 = v1816;
																						break 'b183;
																					}
																				} else {
																					v1820 = v1816;
																					break 'b183;
																				}
																			}
																		} else {
																			v1820 = splat(0u32 as u32);
																			break 'b183;
																		}
																	}
																	v1821 = bic_r(v1499, v440);
																	(v1521, v1522) = (v1821, v1820);
																	break 'b152;
																} else {
																	if ((v1505 == 19u32)) {
																		'b203: {
																			v1833 = any(&v1499);
																			if v1833 {
																				(v1837, v1838, v1839) = (v1499, 0u32, splat(0u32 as u32));
																				'l202: loop {
																					v1841 = { let c0: R<8> = add_r(v436, splat(v1838 as u32)); b3_tape_size(cx, fp.wrapping_add(52736), v1837[0], v1837[1], v1837[2], v1837[3], v1837[4], v1837[5], v1837[6], v1837[7], v415, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1846 = bsl_r(v1837, orr_r(v1839, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1841, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1838 as u32) % 32) as i32))); r += 1; } R(_o) })), v1839);
																					v1847 = bic_r(v1837, v440);
																					v1848 = any(&v1847);
																					if v1848 {
																						v1855 = v1838.wrapping_add(1u32);
																						if v1848 {
																							if ((v1855 < 32u32)) {
																								(v1837, v1838, v1839) = (v1847, v1855, v1846);
																								continue 'l202;
																							} else {
																								v1850 = v1846;
																								break 'b203;
																							}
																						} else {
																							v1850 = v1846;
																							break 'b203;
																						}
																					} else {
																						v1850 = v1846;
																						break 'b203;
																					}
																				}
																			} else {
																				v1850 = splat(0u32 as u32);
																				break 'b203;
																			}
																		}
																		v1851 = bic_r(v1499, v440);
																		(v1521, v1522) = (v1851, v1850);
																		break 'b152;
																	} else {
																		if ((v1505 == 21u32)) {
																			'b224: {
																				v1863 = any(&v1499);
																				if v1863 {
																					(v1867, v1868, v1869) = (v1499, 0u32, splat(0u32 as u32));
																					'l223: loop {
																						v1870 = add_r(v436, splat(v1868 as u32));
																						v1871 = b4_tape_end_of(cx, fp.wrapping_add(52736), v1867[0], v1867[1], v1867[2], v1867[3], v1867[4], v1867[5], v1867[6], v1867[7], v415, v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7]);
																						v1872 = b5_tape_first_child(cx, fp.wrapping_add(52736), v1867[0], v1867[1], v1867[2], v1867[3], v1867[4], v1867[5], v1867[6], v1867[7], v415, v1870[0], v1870[1], v1870[2], v1870[3], v1870[4], v1870[5], v1870[6], v1870[7]);
																						(v1879, v1880, v1881, v1882) = (v1867, v1872, splat(if false { u32::MAX } else { 0 }), v30);
																						'l245: loop {
																							'b282: {
																								v1883 = any(&v1879);
																								if v1883 {
																									v1894 = cne_r(v1880, splat(4294967295u32 as u32));
																									v1895 = and_r(v1879, v1894);
																									v1896 = any(&v1895);
																									if v1896 {
																										v1899 = b6_tape_flags(cx, fp.wrapping_add(52736), v1895[0], v1895[1], v1895[2], v1895[3], v1895[4], v1895[5], v1895[6], v1895[7], v415, v1880[0], v1880[1], v1880[2], v1880[3], v1880[4], v1880[5], v1880[6], v1880[7]);
																										v1902 = cne_r(and_r(v1899, splat(1u32 as u32)), splat(0u32 as u32));
																										v1903 = and_r(v1895, v1902);
																										v1904 = bsl_r(v1903, splat(if true { u32::MAX } else { 0 }), v1881);
																										v1905 = orr_r(v1882, v1903);
																										v1906 = bic_r(v1895, v1905);
																										v1907 = bic_r(v1906, v440);
																										v1908 = any(&v1907);
																										if v1908 {
																											v1911 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1907[0], v1907[1], v1907[2], v1907[3], v1907[4], v1907[5], v1907[6], v1907[7], v415, v1880[0], v1880[1], v1880[2], v1880[3], v1880[4], v1880[5], v1880[6], v1880[7], v1871[0], v1871[1], v1871[2], v1871[3], v1871[4], v1871[5], v1871[6], v1871[7]);
																											(v1879, v1880, v1881, v1882) = (v1907, v1911, v1904, v1905);
																											continue 'l245;
																										} else {
																											v1885 = v1904;
																											break 'b282;
																										}
																									} else {
																										v1885 = v1881;
																										break 'b282;
																									}
																								} else {
																									v1885 = v1881;
																									break 'b282;
																								}
																							}
																							v1886 = bic_r(v1867, v440);
																							v1890 = bsl_r(v1886, orr_r(v1869, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1885, splat(1)).0[r], vdupq_n_s32((((v1868 as u32) % 32) as i32))); r += 1; } R(_o) })), v1869);
																							v1891 = any(&v1886);
																							if v1891 {
																								v1914 = v1868.wrapping_add(1u32);
																								if v1891 {
																									if ((v1914 < 32u32)) {
																										(v1867, v1868, v1869) = (v1886, v1914, v1890);
																										continue 'l223;
																									} else {
																										v1874 = v1890;
																										break 'b224;
																									}
																								} else {
																									v1874 = v1890;
																									break 'b224;
																								}
																							} else {
																								v1874 = v1890;
																								break 'b224;
																							}
																						}
																					}
																				} else {
																					v1874 = splat(0u32 as u32);
																					break 'b224;
																				}
																			}
																			v1875 = bic_r(v1499, v440);
																			(v1521, v1522) = (v1875, v1874);
																			break 'b152;
																		} else {
																			if ((v1505 == 22u32)) {
																				'b247: {
																					v1922 = any(&v1499);
																					if v1922 {
																						(v1926, v1927, v1928) = (v1499, 0u32, splat(0u32 as u32));
																						'l246: loop {
																							v1929 = add_r(v436, splat(v1927 as u32));
																							v1930 = b8_tape_siblings_end(cx, fp.wrapping_add(52736), v1926[0], v1926[1], v1926[2], v1926[3], v1926[4], v1926[5], v1926[6], v1926[7], v415, v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7]);
																							v1931 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1926[0], v1926[1], v1926[2], v1926[3], v1926[4], v1926[5], v1926[6], v1926[7], v415, v1929[0], v1929[1], v1929[2], v1929[3], v1929[4], v1929[5], v1929[6], v1929[7], v1930[0], v1930[1], v1930[2], v1930[3], v1930[4], v1930[5], v1930[6], v1930[7]);
																							(v1938, v1939, v1940, v1941) = (v1926, v1931, splat(if false { u32::MAX } else { 0 }), v30);
																							'l265: loop {
																								'b307: {
																									v1942 = any(&v1938);
																									if v1942 {
																										v1953 = cne_r(v1939, splat(4294967295u32 as u32));
																										v1954 = and_r(v1938, v1953);
																										v1955 = any(&v1954);
																										if v1955 {
																											v1958 = b6_tape_flags(cx, fp.wrapping_add(52736), v1954[0], v1954[1], v1954[2], v1954[3], v1954[4], v1954[5], v1954[6], v1954[7], v415, v1939[0], v1939[1], v1939[2], v1939[3], v1939[4], v1939[5], v1939[6], v1939[7]);
																											v1961 = cne_r(and_r(v1958, splat(1u32 as u32)), splat(0u32 as u32));
																											v1962 = and_r(v1954, v1961);
																											v1963 = bsl_r(v1962, splat(if true { u32::MAX } else { 0 }), v1940);
																											v1964 = orr_r(v1941, v1962);
																											v1965 = bic_r(v1954, v1964);
																											v1966 = bic_r(v1965, v440);
																											v1967 = any(&v1966);
																											if v1967 {
																												v1970 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1966[0], v1966[1], v1966[2], v1966[3], v1966[4], v1966[5], v1966[6], v1966[7], v415, v1939[0], v1939[1], v1939[2], v1939[3], v1939[4], v1939[5], v1939[6], v1939[7], v1930[0], v1930[1], v1930[2], v1930[3], v1930[4], v1930[5], v1930[6], v1930[7]);
																												(v1938, v1939, v1940, v1941) = (v1966, v1970, v1963, v1964);
																												continue 'l265;
																											} else {
																												v1944 = v1963;
																												break 'b307;
																											}
																										} else {
																											v1944 = v1940;
																											break 'b307;
																										}
																									} else {
																										v1944 = v1940;
																										break 'b307;
																									}
																								}
																								v1945 = bic_r(v1926, v440);
																								v1949 = bsl_r(v1945, orr_r(v1928, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1944, splat(1)).0[r], vdupq_n_s32((((v1927 as u32) % 32) as i32))); r += 1; } R(_o) })), v1928);
																								v1950 = any(&v1945);
																								if v1950 {
																									v1973 = v1927.wrapping_add(1u32);
																									if v1950 {
																										if ((v1973 < 32u32)) {
																											(v1926, v1927, v1928) = (v1945, v1973, v1949);
																											continue 'l246;
																										} else {
																											v1933 = v1949;
																											break 'b247;
																										}
																									} else {
																										v1933 = v1949;
																										break 'b247;
																									}
																								} else {
																									v1933 = v1949;
																									break 'b247;
																								}
																							}
																						}
																					} else {
																						v1933 = splat(0u32 as u32);
																						break 'b247;
																					}
																				}
																				v1934 = bic_r(v1499, v440);
																				(v1521, v1522) = (v1934, v1933);
																				break 'b152;
																			} else {
																				'b249: {
																					v1924 = any(&v1499);
																					if v1924 {
																						(v1981, v1982, v1983) = (v1499, 0u32, splat(0u32 as u32));
																						'l248: loop {
																							'b286: {
																								v1984 = fla((fp as u64).wrapping_add(44800), 4);
																								v1986 = ((v1982 as u64)).wrapping_mul(4u64);
																								v2163 = v1986.wrapping_shl(5u64 as u32);
																								v1988 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2163 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1990 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1988.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1992 = cne_r(v1990, splat(0u32 as u32));
																								v1993 = and_r(v1981, v1992);
																								v1994 = any(&v1993);
																								if v1994 {
																									v2001 = fla((fp as u64).wrapping_add(36608), 4);
																									v2165 = v1986.wrapping_shl(5u64 as u32);
																									v2003 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2165 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2006 = add64(splat64(v450 as u64), mul64(cat_w(v2003, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2013, v2014, v2015, v2016) = (v1993, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l285: loop {
																										'b332: {
																											v2017 = any(&v2013);
																											if v2017 {
																												v2027 = clt_r(splat(v2014 as u32), v1990);
																												v2028 = and_r(v2013, v2027);
																												v2029 = any(&v2028);
																												if v2029 {
																													v2032 = add64(v2006, splat64(8u64 as u64));
																													v2034 = ((v2014 as u64)).wrapping_mul(2u64);
																													v2036 = ld_u16((0u64.wrapping_add((v450 as u64)).wrapping_add(8u64).wrapping_add((v2034 as u64))) as *const u8, ix_on(v2028, v2003), 24);
																													v2037 = v2036;
																													v2039 = ceq_r(v2037, splat(v1506 as u32));
																													v2040 = and_r(v2028, v2039);
																													v2041 = bsl_r(v2040, splat(if true { u32::MAX } else { 0 }), v2015);
																													v2042 = orr_r(v2016, v2040);
																													v2043 = bic_r(v2028, v2042);
																													v2044 = bic_r(v2043, v440);
																													v2046 = cgt_r(v2037, splat(v1506 as u32));
																													v2047 = and_r(v2044, v2046);
																													v2048 = orr_r(v2042, v2047);
																													v2049 = bic_r(v2028, v2048);
																													v2050 = bic_r(v2049, v440);
																													v2051 = any(&v2050);
																													if v2051 {
																														v2054 = v2014.wrapping_add(1u32);
																														(v2013, v2014, v2015, v2016) = (v2050, v2054, v2041, v2048);
																														continue 'l285;
																													} else {
																														v2019 = v2041;
																														break 'b332;
																													}
																												} else {
																													v2019 = v2015;
																													break 'b332;
																												}
																											} else {
																												v2019 = v2015;
																												break 'b332;
																											}
																										}
																										v2020 = bic_r(v1993, v440);
																										v2024 = bsl_r(v2020, orr_r(v1983, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2019, splat(1)).0[r], vdupq_n_s32((((v1982 as u32) % 32) as i32))); r += 1; } R(_o) })), v1983);
																										v2009 = v2024;
																										break 'b286;
																									}
																								} else {
																									v2009 = v1983;
																									break 'b286;
																								}
																							}
																							v2010 = bic_r(v1981, v440);
																							v2011 = any(&v2010);
																							if v2011 {
																								v2057 = v1982.wrapping_add(1u32);
																								if v2011 {
																									if ((v2057 < 32u32)) {
																										(v1981, v1982, v1983) = (v2010, v2057, v2009);
																										continue 'l248;
																									} else {
																										v1996 = v2009;
																										break 'b249;
																									}
																								} else {
																									v1996 = v2009;
																									break 'b249;
																								}
																							} else {
																								v1996 = v2009;
																								break 'b249;
																							}
																						}
																					} else {
																						v1996 = splat(0u32 as u32);
																						break 'b249;
																					}
																				}
																				v1997 = bic_r(v1499, v440);
																				(v1521, v1522) = (v1997, v1996);
																				break 'b152;
																			}
																		}
																	}
																}
															}
														}
													}
												}
												'b177: {
													v1523 = any(&v1521);
													if v1523 {
														v2066 = v1500.wrapping_mul(v73).wrapping_add(v426);
														stj_u32(v1521, v1522, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2066 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v426 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b177;
													} else {
														break 'b177;
													}
												}
												v1514 = bic_r(v1499, v440);
												v1515 = any(&v1514);
												if v1515 {
													v2074 = v1500.wrapping_add(1u32);
													if v1515 {
														if ((v2074 < v71)) {
															(v1499, v1500) = (v1514, v2074);
															continue 'l121;
														} else {
															return;
														}
													} else {
														return;
													}
												} else {
													return;
												}
											}
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `label_leaves`'s chunk of every lane.
unsafe fn b0_label_leaves_f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v11: R<8>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<8>;
	let mut v46: u64;
	let mut v49: u32;
	let mut v62: u64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: R<8>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: bool;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: bool;
	let mut v163: R<8>;
	let mut v168: R<8>;
	let mut v169: R<8>;
	let mut v173: R<8>;
	let mut v174: R<8>;
	let mut v175: R<8>;
	let mut v176: R<8>;
	let mut v177: R<8>;
	let mut v152: bool;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v201: bool;
	let mut v214: u64;
	let mut v215: u64;
	let mut v217: u32;
	let mut v219: u64;
	let mut v223: R<8>;
	let mut v224: u64;
	let mut v203: R<8>;
	let mut v204: u32;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: R<8>;
	let mut v225: bool;
	let mut v229: u64;
	let mut v232: u64;
	let mut v234: u32;
	let mut v239: u64;
	let mut v240: u64;
	let mut v242: u32;
	let mut v245: u64;
	let mut v249: R<8>;
	let mut v250: u64;
	let mut v400: u32;
	let mut v402: u64;
	let mut v405: u64;
	let mut v251: bool;
	let mut v253: u64;
	let mut v407: u64;
	let mut v408: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v412: u64;
	let mut v418: u64;
	let mut v419: u32;
	let mut v420: u32;
	let mut v422: u32;
	let mut v424: R<8>;
	let mut v425: R<8>;
	let mut v426: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v428: R<8>;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: R<8>;
	let mut v433: R<8>;
	let mut v434: R<8>;
	let mut v435: R<8>;
	let mut v436: R<8>;
	let mut v437: bool;
	let mut v263: u64;
	let mut v264: u64;
	let mut v266: u32;
	let mut v269: u64;
	let mut v273: R<8>;
	let mut v274: u64;
	let mut v440: u64;
	let mut v441: u64;
	let mut v442: u32;
	let mut v445: u64;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: bool;
	let mut v275: bool;
	let mut v277: u64;
	let mut v454: u32;
	let mut v456: R<8>;
	let mut v459: R<8>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v461: i32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u32;
	let mut v293: u64;
	let mut v297: R<8>;
	let mut v298: u64;
	let mut v465: R<8>;
	let mut v467: R<8>;
	let mut v468: R<8>;
	let mut v469: R<8>;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v299: bool;
	let mut v301: u64;
	let mut v474: bool;
	let mut v304: u64;
	let mut v306: u32;
	let mut v476: R<8>;
	let mut v477: u32;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v481: u32;
	let mut v482: u32;
	let mut v483: u32;
	let mut v485: R<8>;
	let mut v499: R<8>;
	let mut v311: u64;
	let mut v312: u64;
	let mut v314: u32;
	let mut v317: u64;
	let mut v321: R<8>;
	let mut v322: u64;
	let mut v490: R<8>;
	let mut v491: u32;
	let mut v500: R<8>;
	let mut v501: bool;
	let mut v323: bool;
	let mut v325: u64;
	let mut v495: u32;
	let mut v496: u32;
	let mut v531: bool;
	let mut v328: u64;
	let mut v330: u32;
	let mut v534: R<8>;
	let mut v536: i32;
	let mut v537: bool;
	let mut v540: R<8>;
	let mut v335: u64;
	let mut v336: u64;
	let mut v338: u32;
	let mut v341: u64;
	let mut v345: R<8>;
	let mut v346: u64;
	let mut v508: R<8>;
	let mut v509: bool;
	let mut v550: u32;
	let mut v548: u32;
	let mut v541: bool;
	let mut v347: bool;
	let mut v349: u64;
	let mut v523: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v520: R<8>;
	let mut v559: u32;
	let mut v557: u32;
	let mut v1494: R<8>;
	let mut v1495: u32;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u32;
	let mut v365: u64;
	let mut v369: R<8>;
	let mut v370: u64;
	let mut v560: R<8>;
	let mut v561: bool;
	let mut v1499: u32;
	let mut v1500: u32;
	let mut v1501: u32;
	let mut v371: bool;
	let mut v373: u64;
	let mut v570: u32;
	let mut v568: u32;
	let mut v1512: bool;
	let mut v376: u64;
	let mut v378: u32;
	let mut v571: R<8>;
	let mut v1520: R<8>;
	let mut v1521: u32;
	let mut v1522: R<8>;
	let mut v1537: R<8>;
	let mut v1604: bool;
	let mut v383: u64;
	let mut v384: u64;
	let mut v386: u32;
	let mut v389: u64;
	let mut v393: R<8>;
	let mut v394: u64;
	let mut v580: u32;
	let mut v578: u32;
	let mut v1523: R<16>;
	let mut v1525: u64;
	let mut v2134: u64;
	let mut v1527: R<8>;
	let mut v1533: R<8>;
	let mut v1534: R<8>;
	let mut v1535: bool;
	let mut v1538: R<8>;
	let mut v1516: R<8>;
	let mut v1517: R<8>;
	let mut v1608: R<8>;
	let mut v1609: u32;
	let mut v1610: R<8>;
	let mut v1625: R<8>;
	let mut v1692: u32;
	let mut v1693: u32;
	let mut v1694: bool;
	let mut v395: u64;
	let mut v397: u64;
	let mut v581: R<8>;
	let mut v583: R<8>;
	let mut v1542: u32;
	let mut v1518: bool;
	let mut v1611: R<16>;
	let mut v1613: u64;
	let mut v2142: u64;
	let mut v1615: R<8>;
	let mut v1621: R<8>;
	let mut v1622: R<8>;
	let mut v1623: bool;
	let mut v1626: R<8>;
	let mut v1698: R<8>;
	let mut v1699: u32;
	let mut v1700: R<8>;
	let mut v1719: R<8>;
	let mut v1798: bool;
	let mut v585: R<8>;
	let mut v586: u32;
	let mut v2061: u32;
	let mut v1630: u32;
	let mut v1701: R<16>;
	let mut v1703: u64;
	let mut v2150: u64;
	let mut v1705: R<8>;
	let mut v1706: R<8>;
	let mut v1708: R<8>;
	let mut v1715: R<8>;
	let mut v1716: R<8>;
	let mut v1717: bool;
	let mut v1720: R<8>;
	let mut v1802: R<8>;
	let mut v1803: u32;
	let mut v1804: R<8>;
	let mut v1815: R<8>;
	let mut v1828: bool;
	let mut v587: u64;
	let mut v588: R<16>;
	let mut v589: u32;
	let mut v590: u64;
	let mut v591: R<16>;
	let mut v592: bool;
	let mut v594: R<8>;
	let mut v595: bool;
	let mut v1549: u64;
	let mut v2136: u64;
	let mut v1551: R<8>;
	let mut v1557: R<8>;
	let mut v1509: R<8>;
	let mut v1510: bool;
	let mut v1724: u32;
	let mut v1806: R<8>;
	let mut v1811: R<8>;
	let mut v1812: R<8>;
	let mut v1813: bool;
	let mut v1816: R<8>;
	let mut v1832: R<8>;
	let mut v1833: u32;
	let mut v1834: R<8>;
	let mut v1845: R<8>;
	let mut v1858: bool;
	let mut v601: R<8>;
	let mut v602: R<16>;
	let mut v605: R<16>;
	let mut v1380: R<8>;
	let mut v1381: u32;
	let mut v1560: u32;
	let mut v2069: u32;
	let mut v1637: u64;
	let mut v2144: u64;
	let mut v1639: R<8>;
	let mut v1645: R<8>;
	let mut v1820: u32;
	let mut v1836: R<8>;
	let mut v1841: R<8>;
	let mut v1842: R<8>;
	let mut v1843: bool;
	let mut v1846: R<8>;
	let mut v1862: R<8>;
	let mut v1863: u32;
	let mut v1864: R<8>;
	let mut v1869: R<8>;
	let mut v1917: bool;
	let mut v1919: bool;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v609: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v628: bool;
	let mut v1382: R<16>;
	let mut v1384: u64;
	let mut v2110: u64;
	let mut v1386: R<8>;
	let mut v1391: R<16>;
	let mut v1392: R<16>;
	let mut v2112: u64;
	let mut v1393: R<16>;
	let mut v1396: R<16>;
	let mut v2114: u64;
	let mut v1397: R<16>;
	let mut v1401: R<8>;
	let mut v1402: bool;
	let mut v1404: R<8>;
	let mut v1648: u32;
	let mut v1731: u64;
	let mut v2152: u64;
	let mut v1733: R<8>;
	let mut v1734: R<8>;
	let mut v1736: R<8>;
	let mut v1743: R<8>;
	let mut v1850: u32;
	let mut v1865: R<8>;
	let mut v1866: R<8>;
	let mut v1867: R<8>;
	let mut v1874: R<8>;
	let mut v1875: R<8>;
	let mut v1876: R<8>;
	let mut v1877: R<8>;
	let mut v1870: R<8>;
	let mut v1921: R<8>;
	let mut v1922: u32;
	let mut v1923: R<8>;
	let mut v1928: R<8>;
	let mut v1976: R<8>;
	let mut v1977: u32;
	let mut v1978: R<8>;
	let mut v1991: R<8>;
	let mut v631: R<8>;
	let mut v632: R<8>;
	let mut v633: bool;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v1408: u32;
	let mut v1567: u64;
	let mut v2138: u64;
	let mut v1569: R<8>;
	let mut v1575: R<8>;
	let mut v1746: u32;
	let mut v1878: bool;
	let mut v1924: R<8>;
	let mut v1925: R<8>;
	let mut v1926: R<8>;
	let mut v1933: R<8>;
	let mut v1934: R<8>;
	let mut v1935: R<8>;
	let mut v1936: R<8>;
	let mut v1929: R<8>;
	let mut v1979: R<16>;
	let mut v1981: u64;
	let mut v2158: u64;
	let mut v1983: R<8>;
	let mut v1985: R<8>;
	let mut v1987: R<8>;
	let mut v1988: R<8>;
	let mut v1989: bool;
	let mut v1992: R<8>;
	let mut v679: R<8>;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v682: R<8>;
	let mut v640: R<16>;
	let mut v642: u64;
	let mut v2078: u64;
	let mut v647: u64;
	let mut v2080: u64;
	let mut v652: u64;
	let mut v2082: u64;
	let mut v657: u64;
	let mut v2084: u64;
	let mut v676: R<8>;
	let mut v677: bool;
	let mut v1578: u32;
	let mut v1655: u64;
	let mut v2146: u64;
	let mut v1657: R<8>;
	let mut v1663: R<8>;
	let mut v1889: R<8>;
	let mut v1890: R<8>;
	let mut v1891: bool;
	let mut v1880: R<8>;
	let mut v1937: bool;
	let mut v1996: R<16>;
	let mut v2160: u64;
	let mut v1998: R<8>;
	let mut v2001: R<16>;
	let mut v2008: R<8>;
	let mut v2009: u32;
	let mut v2010: R<8>;
	let mut v2011: R<8>;
	let mut v2004: R<8>;
	let mut v691: bool;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: bool;
	let mut v784: u32;
	let mut v1415: u64;
	let mut v2116: u64;
	let mut v1417: R<8>;
	let mut v1422: R<16>;
	let mut v2118: u64;
	let mut v1423: R<16>;
	let mut v2120: u64;
	let mut v1426: R<16>;
	let mut v1430: R<8>;
	let mut v1431: bool;
	let mut v1666: u32;
	let mut v1753: u64;
	let mut v2154: u64;
	let mut v1755: R<8>;
	let mut v1756: R<8>;
	let mut v1758: R<8>;
	let mut v1765: R<8>;
	let mut v1894: R<8>;
	let mut v1897: R<8>;
	let mut v1898: R<8>;
	let mut v1899: R<8>;
	let mut v1900: R<8>;
	let mut v1901: R<8>;
	let mut v1902: R<8>;
	let mut v1903: bool;
	let mut v1881: R<8>;
	let mut v1885: R<8>;
	let mut v1886: bool;
	let mut v1948: R<8>;
	let mut v1949: R<8>;
	let mut v1950: bool;
	let mut v1939: R<8>;
	let mut v2012: bool;
	let mut v2005: R<8>;
	let mut v2006: bool;
	let mut v693: R<8>;
	let mut v694: u32;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v704: R<8>;
	let mut v707: R<8>;
	let mut v716: R<8>;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v710: R<8>;
	let mut v1434: u32;
	let mut v1585: u64;
	let mut v2140: u64;
	let mut v1587: R<8>;
	let mut v1593: R<8>;
	let mut v1768: u32;
	let mut v1906: R<8>;
	let mut v1909: u32;
	let mut v1953: R<8>;
	let mut v1956: R<8>;
	let mut v1957: R<8>;
	let mut v1958: R<8>;
	let mut v1959: R<8>;
	let mut v1960: R<8>;
	let mut v1961: R<8>;
	let mut v1962: bool;
	let mut v1940: R<8>;
	let mut v1944: R<8>;
	let mut v1945: bool;
	let mut v2022: R<8>;
	let mut v2023: R<8>;
	let mut v2024: bool;
	let mut v2014: R<8>;
	let mut v2052: u32;
	let mut v719: bool;
	let mut v712: R<8>;
	let mut v713: R<8>;
	let mut v714: bool;
	let mut v790: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v793: R<16>;
	let mut v1596: u32;
	let mut v1673: u64;
	let mut v2148: u64;
	let mut v1675: R<8>;
	let mut v1681: R<8>;
	let mut v1965: R<8>;
	let mut v1968: u32;
	let mut v2027: R<16>;
	let mut v2029: u64;
	let mut v2031: R<8>;
	let mut v2032: R<8>;
	let mut v2034: R<8>;
	let mut v2035: R<8>;
	let mut v2036: R<8>;
	let mut v2037: R<8>;
	let mut v2038: R<8>;
	let mut v2039: R<8>;
	let mut v2041: R<8>;
	let mut v2042: R<8>;
	let mut v2043: R<8>;
	let mut v2044: R<8>;
	let mut v2045: R<8>;
	let mut v2046: bool;
	let mut v2015: R<8>;
	let mut v2019: R<8>;
	let mut v721: R<8>;
	let mut v722: u32;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v726: u32;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: R<8>;
	let mut v730: R<8>;
	let mut v732: R<8>;
	let mut v735: R<8>;
	let mut v744: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v738: R<8>;
	let mut v798: R<8>;
	let mut v799: R<16>;
	let mut v802: R<16>;
	let mut v1441: u64;
	let mut v2122: u64;
	let mut v1443: R<8>;
	let mut v1448: R<16>;
	let mut v2124: u64;
	let mut v1449: R<16>;
	let mut v2126: u64;
	let mut v1452: R<16>;
	let mut v1456: R<8>;
	let mut v1457: bool;
	let mut v1684: u32;
	let mut v1775: u64;
	let mut v2156: u64;
	let mut v1777: R<8>;
	let mut v1778: R<8>;
	let mut v1780: R<8>;
	let mut v1787: R<8>;
	let mut v2049: u32;
	let mut v747: bool;
	let mut v740: R<8>;
	let mut v741: R<8>;
	let mut v742: bool;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v806: R<8>;
	let mut v808: R<8>;
	let mut v809: R<8>;
	let mut v811: R<8>;
	let mut v812: R<8>;
	let mut v813: R<8>;
	let mut v815: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v1460: u32;
	let mut v1790: u32;
	let mut v749: R<8>;
	let mut v750: u32;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: u32;
	let mut v755: u32;
	let mut v756: u32;
	let mut v757: R<8>;
	let mut v758: R<8>;
	let mut v760: R<8>;
	let mut v763: R<8>;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v768: R<8>;
	let mut v828: R<8>;
	let mut v829: R<8>;
	let mut v830: bool;
	let mut v833: R<8>;
	let mut v834: R<8>;
	let mut v835: R<8>;
	let mut v836: R<8>;
	let mut v769: bool;
	let mut v875: R<8>;
	let mut v884: R<8>;
	let mut v885: R<8>;
	let mut v886: R<8>;
	let mut v878: R<8>;
	let mut v838: u64;
	let mut v2086: u64;
	let mut v843: u64;
	let mut v2088: u64;
	let mut v848: u64;
	let mut v2090: u64;
	let mut v853: u64;
	let mut v2092: u64;
	let mut v872: R<8>;
	let mut v873: bool;
	let mut v1467: u64;
	let mut v2128: u64;
	let mut v1469: R<8>;
	let mut v1474: R<16>;
	let mut v2130: u64;
	let mut v1475: R<16>;
	let mut v2132: u64;
	let mut v1478: R<16>;
	let mut v1482: R<8>;
	let mut v1483: bool;
	let mut v771: R<8>;
	let mut v772: u32;
	let mut v774: R<8>;
	let mut v775: R<8>;
	let mut v776: u32;
	let mut v777: u32;
	let mut v778: u32;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v782: R<8>;
	let mut v887: bool;
	let mut v880: R<8>;
	let mut v881: R<8>;
	let mut v882: bool;
	let mut v980: u32;
	let mut v1486: u32;
	let mut v889: R<8>;
	let mut v890: u32;
	let mut v892: R<8>;
	let mut v893: R<8>;
	let mut v894: u32;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: R<8>;
	let mut v898: R<8>;
	let mut v900: R<8>;
	let mut v903: R<8>;
	let mut v912: R<8>;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v906: R<8>;
	let mut v915: bool;
	let mut v908: R<8>;
	let mut v909: R<8>;
	let mut v910: bool;
	let mut v986: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v989: R<16>;
	let mut v917: R<8>;
	let mut v918: u32;
	let mut v920: R<8>;
	let mut v921: R<8>;
	let mut v922: u32;
	let mut v923: u32;
	let mut v924: u32;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v928: R<8>;
	let mut v931: R<8>;
	let mut v940: R<8>;
	let mut v941: R<8>;
	let mut v942: R<8>;
	let mut v934: R<8>;
	let mut v994: R<8>;
	let mut v995: R<16>;
	let mut v998: R<16>;
	let mut v943: bool;
	let mut v936: R<8>;
	let mut v937: R<8>;
	let mut v938: bool;
	let mut v999: R<8>;
	let mut v1000: R<8>;
	let mut v1002: R<8>;
	let mut v1004: R<8>;
	let mut v1005: R<8>;
	let mut v1007: R<8>;
	let mut v1008: R<8>;
	let mut v1009: R<8>;
	let mut v1011: R<8>;
	let mut v1012: R<8>;
	let mut v1013: R<8>;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1019: R<8>;
	let mut v1020: R<8>;
	let mut v1021: bool;
	let mut v945: R<8>;
	let mut v946: u32;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v950: u32;
	let mut v951: u32;
	let mut v952: u32;
	let mut v953: R<8>;
	let mut v954: R<8>;
	let mut v956: R<8>;
	let mut v959: R<8>;
	let mut v962: R<8>;
	let mut v963: R<8>;
	let mut v964: R<8>;
	let mut v1024: R<8>;
	let mut v1025: R<8>;
	let mut v1026: bool;
	let mut v1029: R<8>;
	let mut v1030: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<8>;
	let mut v965: bool;
	let mut v1071: R<8>;
	let mut v1080: R<8>;
	let mut v1081: R<8>;
	let mut v1082: R<8>;
	let mut v1074: R<8>;
	let mut v1034: u64;
	let mut v2094: u64;
	let mut v1039: u64;
	let mut v2096: u64;
	let mut v1044: u64;
	let mut v2098: u64;
	let mut v1049: u64;
	let mut v2100: u64;
	let mut v1068: R<8>;
	let mut v1069: bool;
	let mut v967: R<8>;
	let mut v968: u32;
	let mut v970: R<8>;
	let mut v971: R<8>;
	let mut v972: u32;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: R<8>;
	let mut v976: R<8>;
	let mut v978: R<8>;
	let mut v1083: bool;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1078: bool;
	let mut v1176: u32;
	let mut v1085: R<8>;
	let mut v1086: u32;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: u32;
	let mut v1093: R<8>;
	let mut v1094: R<8>;
	let mut v1096: R<8>;
	let mut v1099: R<8>;
	let mut v1108: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1102: R<8>;
	let mut v1111: bool;
	let mut v1104: R<8>;
	let mut v1105: R<8>;
	let mut v1106: bool;
	let mut v1182: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1185: R<16>;
	let mut v1113: R<8>;
	let mut v1114: u32;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: u32;
	let mut v1119: u32;
	let mut v1120: u32;
	let mut v1121: R<8>;
	let mut v1122: R<8>;
	let mut v1124: R<8>;
	let mut v1127: R<8>;
	let mut v1136: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1130: R<8>;
	let mut v1190: R<8>;
	let mut v1191: R<16>;
	let mut v1194: R<16>;
	let mut v1139: bool;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: bool;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1198: R<8>;
	let mut v1200: R<8>;
	let mut v1201: R<8>;
	let mut v1203: R<8>;
	let mut v1204: R<8>;
	let mut v1205: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: R<8>;
	let mut v1211: R<8>;
	let mut v1212: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1217: bool;
	let mut v1141: R<8>;
	let mut v1142: u32;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1146: u32;
	let mut v1147: u32;
	let mut v1148: u32;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1152: R<8>;
	let mut v1155: R<8>;
	let mut v1158: R<8>;
	let mut v1159: R<8>;
	let mut v1160: R<8>;
	let mut v1220: R<8>;
	let mut v1221: R<8>;
	let mut v1222: bool;
	let mut v1225: R<8>;
	let mut v1226: R<8>;
	let mut v1227: R<8>;
	let mut v1228: R<8>;
	let mut v1161: bool;
	let mut v1267: R<8>;
	let mut v1276: R<8>;
	let mut v1277: R<8>;
	let mut v1278: R<8>;
	let mut v1270: R<8>;
	let mut v1230: u64;
	let mut v2102: u64;
	let mut v1235: u64;
	let mut v2104: u64;
	let mut v1240: u64;
	let mut v2106: u64;
	let mut v1245: u64;
	let mut v2108: u64;
	let mut v1264: R<8>;
	let mut v1265: bool;
	let mut v1163: R<8>;
	let mut v1164: u32;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1168: u32;
	let mut v1169: u32;
	let mut v1170: u32;
	let mut v1171: R<8>;
	let mut v1172: R<8>;
	let mut v1174: R<8>;
	let mut v1279: bool;
	let mut v1272: R<8>;
	let mut v1273: R<8>;
	let mut v1274: bool;
	let mut v1372: u32;
	let mut v1281: R<8>;
	let mut v1282: u32;
	let mut v1284: R<8>;
	let mut v1285: R<8>;
	let mut v1286: u32;
	let mut v1287: u32;
	let mut v1288: u32;
	let mut v1289: R<8>;
	let mut v1290: R<8>;
	let mut v1292: R<8>;
	let mut v1295: R<8>;
	let mut v1304: R<8>;
	let mut v1305: R<8>;
	let mut v1306: R<8>;
	let mut v1298: R<8>;
	let mut v1307: bool;
	let mut v1300: R<8>;
	let mut v1301: R<8>;
	let mut v1302: bool;
	let mut v1309: R<8>;
	let mut v1310: u32;
	let mut v1312: R<8>;
	let mut v1313: R<8>;
	let mut v1314: u32;
	let mut v1315: u32;
	let mut v1316: u32;
	let mut v1317: R<8>;
	let mut v1318: R<8>;
	let mut v1320: R<8>;
	let mut v1323: R<8>;
	let mut v1332: R<8>;
	let mut v1333: R<8>;
	let mut v1334: R<8>;
	let mut v1326: R<8>;
	let mut v1335: bool;
	let mut v1328: R<8>;
	let mut v1329: R<8>;
	let mut v1330: bool;
	let mut v1337: R<8>;
	let mut v1338: u32;
	let mut v1340: R<8>;
	let mut v1341: R<8>;
	let mut v1342: u32;
	let mut v1343: u32;
	let mut v1344: u32;
	let mut v1345: R<8>;
	let mut v1346: R<8>;
	let mut v1348: R<8>;
	let mut v1351: R<8>;
	let mut v1354: R<8>;
	let mut v1355: R<8>;
	let mut v1356: R<8>;
	let mut v1357: bool;
	let mut v1359: R<8>;
	let mut v1360: u32;
	let mut v1362: R<8>;
	let mut v1363: R<8>;
	let mut v1364: u32;
	let mut v1365: u32;
	let mut v1366: u32;
	let mut v1367: R<8>;
	let mut v1368: R<8>;
	let mut v1370: R<8>;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 8]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v46 = 0u64;
		v49 = 0u32;
		v62 = 0u64;
		v69 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
	v104 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v105 = (fp as u64).wrapping_add(11776);
	v106 = (fp as u64).wrapping_add(57344);
	(((v106.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v106.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v106.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v106.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v106.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v106.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v106.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v106.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v106.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v125 = (fp as u64).wrapping_add(52736);
	core::ptr::copy((v106 as u64) as *const u8, (v125 as u64) as *mut u8, 72);
	v127 = (fp as u64).wrapping_add(55552);
	core::ptr::copy((v106 as u64) as *const u8, (v127 as u64) as *mut u8, 72);
	v131 = (((v69 as u64)).wrapping_mul(140u64)).wrapping_add(63u64);
	v135 = v12.wrapping_add(((((v131 & ((!63u64)))) as u64)));
	v136 = (fp as u64).wrapping_add(58368);
	v137 = v136.wrapping_add(0u64);
	v138 = v127.wrapping_add(0u64);
	core::ptr::copy((v138 as u64) as *const u8, (v137 as u64) as *mut u8, 72);
	(((v136.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v135);
	core::ptr::copy((v136 as u64) as *const u8, (v105 as u64) as *mut u8, 80);
	if ((v69 == 0u32)) {
		return;
	} else {
		(v147, v148, v149) = (v11, splat(v69 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v150 = any(&v147);
				if v150 {
					v157 = cgt_r(sub_r(v148, v149), splat(1u32 as u32));
					v158 = and_r(v147, v157);
					v159 = any(&v158);
					if v159 {
						v163 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v149, v148).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v168 = ld_u32((0u64.wrapping_add((v12 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v158, v163), 140);
						v169 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v168.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v173 = cle_r(add_r(v169, mul_r(splat(2u32 as u32), v163)), v104);
						v174 = and_r(v158, v173);
						v175 = bic_r(v158, v173);
						v176 = bsl_r(v174, v163, v149);
						v177 = bsl_r(v175, v163, v148);
						(v147, v148, v149) = (v158, v177, v176);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v152 = all_eq_r(&v149, &v11);
			if ((!v152)) {
				(v199, v200) = (v11, v11);
				'l20: loop {
					v201 = any(&v199);
					if v201 {
						v203 = iota(cx.lid0 % 32);
						v204 = (words8(v203)[first(&v199) & 31] as u32);
						v206 = ceq_r(v203, splat(v204 as u32));
						v207 = and_r(v199, v206);
						v208 = (words8(v149)[first(&v207) & 31] as u32);
						v209 = (words8(v104)[first(&v207) & 31] as u32);
						b12_label_leaves_mixed(cx, fp.wrapping_add(52736), v207[0], v207[1], v207[2], v207[3], v207[4], v207[5], v207[6], v207[7], v105, v208, v209);
						v211 = bic_r(v199, v207);
						(v199, v200) = (v211, v207);
						continue 'l20;
					} else {
						return;
					}
				}
			} else {
				'b30: {
					'b25: {
						v181 = (words8(v149)[first(&v11) & 31] as u32);
						v182 = (fp as u64).wrapping_add(20224);
						v185 = v12.wrapping_add((((v181 as u64)).wrapping_mul(140u64)));
						core::ptr::copy((v185 as u64) as *const u8, (v182 as u64) as *mut u8, 140);
						v187 = (fp as u64).wrapping_add(52992);
						core::ptr::copy((v185 as u64) as *const u8, (v187 as u64) as *mut u8, 140);
						v189 = (fp as u64).wrapping_add(68352);
						core::ptr::copy((v185 as u64) as *const u8, (v189 as u64) as *mut u8, 140);
						v191 = (fp as u64).wrapping_add(68476);
						v192 = (((v191 as u64)) as *const u32).read_unaligned();
						v193 = v105.wrapping_add(64u64);
						v194 = (((v193 as u64)) as *const u64).read_unaligned();
						v196 = (((v194.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v196 == v192)) {
							v214 = (((v105 as u64)) as *const u64).read_unaligned();
							v215 = (((v193 as u64)) as *const u64).read_unaligned();
							v217 = (((v215.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v219 = v214.wrapping_sub(((v217 as u64)));
							(v223, v224) = (v30, v219);
							break 'b25;
						} else {
							if ((v196 == 0u32)) {
								v229 = 0u64;
								break 'b30;
							} else {
								(v223, v224) = (v11, v46);
								break 'b25;
							}
						}
					}
					v225 = any(&v223);
					if v225 {
						'b35: {
							v232 = (((v193 as u64)) as *const u64).read_unaligned();
							v234 = (((v232.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v234 == v192)) {
								v239 = (((v105.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v240 = (((v193 as u64)) as *const u64).read_unaligned();
								v242 = (((v240.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v245 = if any(&v223) { v239.wrapping_sub(((v242 as u64))) } else { v224 };
								(v249, v250) = (v30, v245);
								break 'b35;
							} else {
								if ((v234 == 0u32)) {
									v253 = if any(&v223) { 0u64 } else { v224 };
									v229 = v253;
									break 'b30;
								} else {
									(v249, v250) = (v223, v224);
									break 'b35;
								}
							}
						}
						v251 = any(&v249);
						if v251 {
							'b47: {
								v256 = (((v193 as u64)) as *const u64).read_unaligned();
								v258 = (((v256.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								if ((v258 == v192)) {
									v263 = (((v105.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v264 = (((v193 as u64)) as *const u64).read_unaligned();
									v266 = (((v264.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v269 = if any(&v249) { v263.wrapping_sub(((v266 as u64))) } else { v250 };
									(v273, v274) = (v30, v269);
									break 'b47;
								} else {
									if ((v258 == 0u32)) {
										v277 = if any(&v249) { 0u64 } else { v250 };
										v229 = v277;
										break 'b30;
									} else {
										(v273, v274) = (v249, v250);
										break 'b47;
									}
								}
							}
							v275 = any(&v273);
							if v275 {
								'b59: {
									v280 = (((v193 as u64)) as *const u64).read_unaligned();
									v282 = (((v280.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									if ((v282 == v192)) {
										v287 = (((v105.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v288 = (((v193 as u64)) as *const u64).read_unaligned();
										v290 = (((v288.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
										v293 = if any(&v273) { v287.wrapping_sub(((v290 as u64))) } else { v274 };
										(v297, v298) = (v30, v293);
										break 'b59;
									} else {
										if ((v282 == 0u32)) {
											v301 = if any(&v273) { 0u64 } else { v274 };
											v229 = v301;
											break 'b30;
										} else {
											(v297, v298) = (v273, v274);
											break 'b59;
										}
									}
								}
								v299 = any(&v297);
								if v299 {
									'b76: {
										v304 = (((v193 as u64)) as *const u64).read_unaligned();
										v306 = (((v304.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										if ((v306 == v192)) {
											v311 = (((v105.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
											v312 = (((v193 as u64)) as *const u64).read_unaligned();
											v314 = (((v312.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v317 = if any(&v297) { v311.wrapping_sub(((v314 as u64))) } else { v298 };
											(v321, v322) = (v30, v317);
											break 'b76;
										} else {
											if ((v306 == 0u32)) {
												v325 = if any(&v297) { 0u64 } else { v298 };
												v229 = v325;
												break 'b30;
											} else {
												(v321, v322) = (v297, v298);
												break 'b76;
											}
										}
									}
									v323 = any(&v321);
									if v323 {
										'b96: {
											v328 = (((v193 as u64)) as *const u64).read_unaligned();
											v330 = (((v328.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											if ((v330 == v192)) {
												v335 = (((v105.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
												v336 = (((v193 as u64)) as *const u64).read_unaligned();
												v338 = (((v336.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
												v341 = if any(&v321) { v335.wrapping_sub(((v338 as u64))) } else { v322 };
												(v345, v346) = (v30, v341);
												break 'b96;
											} else {
												if ((v330 == 0u32)) {
													v349 = if any(&v321) { 0u64 } else { v322 };
													v229 = v349;
													break 'b30;
												} else {
													(v345, v346) = (v321, v322);
													break 'b96;
												}
											}
										}
										v347 = any(&v345);
										if v347 {
											'b122: {
												v352 = (((v193 as u64)) as *const u64).read_unaligned();
												v354 = (((v352.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												if ((v354 == v192)) {
													v359 = (((v105.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
													v360 = (((v193 as u64)) as *const u64).read_unaligned();
													v362 = (((v360.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
													v365 = if any(&v345) { v359.wrapping_sub(((v362 as u64))) } else { v346 };
													(v369, v370) = (v30, v365);
													break 'b122;
												} else {
													if ((v354 == 0u32)) {
														v373 = if any(&v345) { 0u64 } else { v346 };
														v229 = v373;
														break 'b30;
													} else {
														(v369, v370) = (v345, v346);
														break 'b122;
													}
												}
											}
											v371 = any(&v369);
											if v371 {
												'b146: {
													v376 = (((v193 as u64)) as *const u64).read_unaligned();
													v378 = (((v376.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
													if ((v378 == v192)) {
														v383 = (((v105.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
														v384 = (((v193 as u64)) as *const u64).read_unaligned();
														v386 = (((v384.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
														v389 = if any(&v369) { v383.wrapping_sub(((v386 as u64))) } else { v370 };
														(v393, v394) = (v30, v389);
														break 'b146;
													} else {
														if ((v378 == 0u32)) {
															v397 = if any(&v369) { 0u64 } else { v370 };
															v229 = v397;
															break 'b30;
														} else {
															(v393, v394) = (v369, v370);
															break 'b146;
														}
													}
												}
												v395 = if any(&v393) { 0u64 } else { v394 };
												v229 = v395;
												break 'b30;
											} else {
												v229 = v370;
												break 'b30;
											}
										} else {
											v229 = v346;
											break 'b30;
										}
									} else {
										v229 = v322;
										break 'b30;
									}
								} else {
									v229 = v298;
									break 'b30;
								}
							} else {
								v229 = v274;
								break 'b30;
							}
						} else {
							v229 = v250;
							break 'b30;
						}
					} else {
						v229 = v224;
						break 'b30;
					}
				}
				'b38: {
					if ((v229 != 0u64)) {
						v400 = (((v189 as u64)) as *const u32).read_unaligned();
						v402 = v229.wrapping_add(((v400 as u64)));
						v405 = v402;
						break 'b38;
					} else {
						v405 = v229;
						break 'b38;
					}
				}
				v407 = (((v105.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				v408 = (fp as u64).wrapping_add(57600);
				v409 = v408.wrapping_add(16u64);
				core::ptr::copy((v187 as u64) as *const u8, (v409 as u64) as *mut u8, 140);
				v411 = (fp as u64).wrapping_add(24832);
				v412 = v411.wrapping_add(16u64);
				core::ptr::copy((v187 as u64) as *const u8, (v412 as u64) as *mut u8, 140);
				(((v411.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v405);
				(((v411.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v407);
				v418 = (fp as u64).wrapping_add(20232);
				v419 = (((v418 as u64)) as *const u32).read_unaligned();
				v420 = v419.checked_div(32u32).unwrap_or(0);
				v422 = v420.wrapping_add(2u32.wrapping_mul(v181));
				v424 = clt_r(v104, splat(v422 as u32));
				v425 = bic_r(v11, v424);
				v426 = any(&v425);
				if v426 {
					v428 = sub_r(v104, splat(v422 as u32));
					v429 = (fp as u64).wrapping_add(20228);
					v430 = (((v429 as u64)) as *const u32).read_unaligned();
					v431 = mul_r(v428, splat(32u32 as u32));
					v433 = cge_r(v431, splat(v430 as u32));
					v434 = and_r(v425, v433);
					v435 = orr_r(v424, v434);
					v436 = bic_r(v425, v435);
					v437 = any(&v436);
					if v437 {
						'b54: {
							v440 = (((v411 as u64)) as *const u64).read_unaligned();
							v441 = (fp as u64).wrapping_add(20308);
							v442 = (((v441 as u64)) as *const u32).read_unaligned();
							v445 = v440.wrapping_add(((((v442 as i32)) as u64)));
							v448 = cle_r(add_r(v431, splat(32u32 as u32)), splat(v430 as u32));
							v449 = bic_r(v436, v448);
							v450 = bsl_r(v449, splat(0u32 as u32), splat(1u32 as u32));
							v451 = all_eq_r(&v450, &v436);
							if v451 {
								v454 = (words8(v450)[first(&v436) & 31] as u32);
								v456 = bsl_r(v436, splat(if ((v454 != 0u32)) { u32::MAX } else { 0 }), splat(if v451 { u32::MAX } else { 0 }));
								v459 = v456;
								break 'b54;
							} else {
								v459 = splat(if v451 { u32::MAX } else { 0 });
								break 'b54;
							}
						}
						v461 = (words8(and_r(v459, splat(1)))[first(&v436) & 31] as i32);
						if ((!((v461 != 0)))) {
							v465 = sub_r(splat(v430 as u32), v431);
							v467 = clt_r(splat(32u32 as u32), v465);
							v468 = bic_r(v436, v467);
							v469 = bsl_r(v468, v465, splat(32u32 as u32));
							(v472, v473) = (v436, v436);
							'l62: loop {
								v474 = any(&v472);
								if v474 {
									v476 = iota(cx.lid0 % 32);
									v477 = (words8(v476)[first(&v472) & 31] as u32);
									v479 = ceq_r(v476, splat(v477 as u32));
									v480 = and_r(v472, v479);
									v481 = (words8(v428)[first(&v480) & 31] as u32);
									v482 = (words8(v431)[first(&v480) & 31] as u32);
									v483 = (words8(v469)[first(&v480) & 31] as u32);
									b13_label_leaves_tail(cx, fp.wrapping_add(52736), v480[0], v480[1], v480[2], v480[3], v480[4], v480[5], v480[6], v480[7], v411, v445, v422, v481, v482, v483);
									v485 = bic_r(v472, v480);
									(v472, v473) = (v485, v480);
									continue 'l62;
								} else {
									return;
								}
							}
						} else {
							if v437 {
								'b75: {
									if v437 {
										if ((0u32 < v71)) {
											(v490, v491) = (v436, 0u32);
											'l79: loop {
												'b92: {
													v495 = (((base_on(&v490, (v13.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v496 = (v495 & 255u32);
													if ((v496 != 18u32)) {
														if ((v496 != 19u32)) {
															if ((v496 != 21u32)) {
																if ((v496 != 22u32)) {
																	v520 = bsl_r(v490, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
																	v499 = v520;
																	break 'b75;
																} else {
																	break 'b92;
																}
															} else {
																break 'b92;
															}
														} else {
															break 'b92;
														}
													} else {
														break 'b92;
													}
												}
												v508 = bic_r(v490, v435);
												v509 = any(&v508);
												if v509 {
													v523 = v491.wrapping_add(1u32);
													if v509 {
														if ((v523 < v71)) {
															(v490, v491) = (v508, v523);
															continue 'l79;
														} else {
															v499 = splat(if false { u32::MAX } else { 0 });
															break 'b75;
														}
													} else {
														v499 = splat(if false { u32::MAX } else { 0 });
														break 'b75;
													}
												} else {
													v499 = splat(if false { u32::MAX } else { 0 });
													break 'b75;
												}
											}
										} else {
											v499 = splat(if false { u32::MAX } else { 0 });
											break 'b75;
										}
									} else {
										v499 = splat(if false { u32::MAX } else { 0 });
										break 'b75;
									}
								}
								v500 = bic_r(v436, v435);
								v501 = any(&v500);
								if v501 {
									'b95: {
										v531 = (words8(v499)[first(&v500) & 31] != 0);
										if v531 {
											'b103: {
												v534 = bsl_r(v500, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
												v536 = (words8(and_r(v534, splat(1)))[first(&v500) & 31] as i32);
												v537 = (v536 != 0);
												if v537 {
													v550 = 16u32;
													break 'b103;
												} else {
													v548 = (((v412.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v550 = v548;
													break 'b103;
												}
											}
											'b120: {
												if v537 {
													v559 = 16u32;
													break 'b120;
												} else {
													v557 = (((v412.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v559 = v557;
													break 'b120;
												}
											}
											'b131: {
												v560 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v431.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v561 = false;
												if v561 {
													v570 = 16u32;
													break 'b131;
												} else {
													v568 = (((v412.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v570 = v568;
													break 'b131;
												}
											}
											'b149: {
												v571 = mul_r(v560, splat(v570 as u32));
												if v561 {
													v580 = 16u32;
													break 'b149;
												} else {
													v578 = (((v412.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v580 = v578;
													break 'b149;
												}
											}
											'b174: {
												v581 = add_r(v571, splat(v580 as u32));
												v583 = add_r(v581, and_r(v431, splat(1023u32 as u32)));
												if v501 {
													(v585, v586) = (v500, 0u32);
													'l173: loop {
														'b208: {
															v587 = (((base_on(&v585, (v411 as u64)) as u64)) as *const u64).read_unaligned();
															v588 = cat_w(v583, R([vdupq_n_u32(0); 8]));
															v589 = v586.wrapping_mul(4u32);
															v590 = (v589 as u64);
															v591 = add64(v588, splat64(v590 as u64));
															v592 = any(&v585);
															if v592 {
																v601 = ld_u32((0u64.wrapping_add((v590 as u64)).wrapping_add((v587 as u64))) as *const u8, ix_on(v585, v583), 1);
																v602 = cat_w(v601, R([vdupq_n_u32(0); 8]));
																v605 = v602;
																break 'b208;
															} else {
																v605 = splat64(v62 as u64);
																break 'b208;
															}
														}
														'b252: {
															v606 = lo::<8, 16>(v605);
															v607 = and_r(v606, splat(255u32 as u32));
															v609 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v611 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
															v612 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v606.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v614 = clt_r(v607, v609);
															v615 = bic_r(v585, v614);
															v616 = bsl_r(v615, v607, v609);
															v618 = clt_r(v611, v612);
															v619 = bic_r(v585, v618);
															v620 = bsl_r(v619, v611, v612);
															v622 = clt_r(v616, v620);
															v623 = bic_r(v585, v622);
															v626 = cge_r(bsl_r(v623, v616, v620), splat(v550 as u32));
															v627 = and_r(v585, v626);
															v628 = any(&v627);
															if v628 {
																'b269: {
																	v631 = cge_r(v607, splat(v550 as u32));
																	v632 = and_r(v627, v631);
																	v633 = any(&v632);
																	if v633 {
																		v679 = add_r(v431, splat(v589 as u32));
																		(v688, v689, v690) = (v632, v632, splat(v49 as u32));
																		'l268: loop {
																			v691 = any(&v688);
																			if v691 {
																				v693 = iota(cx.lid0 % 32);
																				v694 = (words8(v693)[first(&v688) & 31] as u32);
																				v696 = ceq_r(v693, splat(v694 as u32));
																				v697 = and_r(v688, v696);
																				v698 = (words8(v679)[first(&v697) & 31] as u32);
																				v699 = (words8(v607)[first(&v697) & 31] as u32);
																				v700 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v697[0], v697[1], v697[2], v697[3], v697[4], v697[5], v697[6], v697[7], v411, v698, v699, v550, v559);
																				v701 = bsl_r(v697, splat(v700 as u32), v690);
																				v702 = bic_r(v688, v697);
																				(v688, v689, v690) = (v702, v697, v701);
																				continue 'l268;
																			} else {
																				v704 = bsl_r(v632, v690, v607);
																				v682 = v704;
																				break 'b269;
																			}
																		}
																	} else {
																		v682 = v607;
																		break 'b269;
																	}
																}
																'b313: {
																	v684 = cge_r(v609, splat(v550 as u32));
																	v685 = and_r(v627, v684);
																	v686 = any(&v685);
																	if v686 {
																		v707 = add_r(add_r(v431, splat(v589 as u32)), splat(1u32 as u32));
																		(v716, v717, v718) = (v685, v685, splat(v49 as u32));
																		'l312: loop {
																			v719 = any(&v716);
																			if v719 {
																				v721 = iota(cx.lid0 % 32);
																				v722 = (words8(v721)[first(&v716) & 31] as u32);
																				v724 = ceq_r(v721, splat(v722 as u32));
																				v725 = and_r(v716, v724);
																				v726 = (words8(v707)[first(&v725) & 31] as u32);
																				v727 = (words8(v609)[first(&v725) & 31] as u32);
																				v728 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v725[0], v725[1], v725[2], v725[3], v725[4], v725[5], v725[6], v725[7], v411, v726, v727, v550, v559);
																				v729 = bsl_r(v725, splat(v728 as u32), v718);
																				v730 = bic_r(v716, v725);
																				(v716, v717, v718) = (v730, v725, v729);
																				continue 'l312;
																			} else {
																				v732 = bsl_r(v685, v718, v609);
																				v710 = v732;
																				break 'b313;
																			}
																		}
																	} else {
																		v710 = v609;
																		break 'b313;
																	}
																}
																'b358: {
																	v712 = cge_r(v611, splat(v550 as u32));
																	v713 = and_r(v627, v712);
																	v714 = any(&v713);
																	if v714 {
																		v735 = add_r(add_r(v431, splat(v589 as u32)), splat(2u32 as u32));
																		(v744, v745, v746) = (v713, v713, splat(v49 as u32));
																		'l357: loop {
																			v747 = any(&v744);
																			if v747 {
																				v749 = iota(cx.lid0 % 32);
																				v750 = (words8(v749)[first(&v744) & 31] as u32);
																				v752 = ceq_r(v749, splat(v750 as u32));
																				v753 = and_r(v744, v752);
																				v754 = (words8(v735)[first(&v753) & 31] as u32);
																				v755 = (words8(v611)[first(&v753) & 31] as u32);
																				v756 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v753[0], v753[1], v753[2], v753[3], v753[4], v753[5], v753[6], v753[7], v411, v754, v755, v550, v559);
																				v757 = bsl_r(v753, splat(v756 as u32), v746);
																				v758 = bic_r(v744, v753);
																				(v744, v745, v746) = (v758, v753, v757);
																				continue 'l357;
																			} else {
																				v760 = bsl_r(v713, v746, v611);
																				v738 = v760;
																				break 'b358;
																			}
																		}
																	} else {
																		v738 = v611;
																		break 'b358;
																	}
																}
																v740 = cge_r(v612, splat(v550 as u32));
																v741 = and_r(v627, v740);
																v742 = any(&v741);
																if v742 {
																	v763 = add_r(add_r(v431, splat(v589 as u32)), splat(3u32 as u32));
																	(v766, v767, v768) = (v741, v741, splat(v49 as u32));
																	'l382: loop {
																		v769 = any(&v766);
																		if v769 {
																			v771 = iota(cx.lid0 % 32);
																			v772 = (words8(v771)[first(&v766) & 31] as u32);
																			v774 = ceq_r(v771, splat(v772 as u32));
																			v775 = and_r(v766, v774);
																			v776 = (words8(v763)[first(&v775) & 31] as u32);
																			v777 = (words8(v612)[first(&v775) & 31] as u32);
																			v778 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v775[0], v775[1], v775[2], v775[3], v775[4], v775[5], v775[6], v775[7], v411, v776, v777, v550, v559);
																			v779 = bsl_r(v775, splat(v778 as u32), v768);
																			v780 = bic_r(v766, v775);
																			(v766, v767, v768) = (v780, v775, v779);
																			continue 'l382;
																		} else {
																			v782 = bsl_r(v741, v768, v612);
																			(v636, v637, v638, v639) = (v682, v710, v738, v782);
																			break 'b252;
																		}
																	}
																} else {
																	(v636, v637, v638, v639) = (v682, v710, v738, v612);
																	break 'b252;
																}
															} else {
																(v636, v637, v638, v639) = (v607, v609, v611, v612);
																break 'b252;
															}
														}
														v640 = fla((fp as u64).wrapping_add(36608), 4);
														v642 = ((v589 as u64)).wrapping_mul(4u64);
														v2078 = v642.wrapping_shl(5u64 as u32);
														{ let v = v636; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2078 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2078 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v647 = ((v589.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
														v2080 = v647.wrapping_shl(5u64 as u32);
														{ let v = v637; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2080 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2080 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v652 = ((v589.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
														v2082 = v652.wrapping_shl(5u64 as u32);
														{ let v = v638; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2082 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2082 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v657 = ((v589.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
														v2084 = v657.wrapping_shl(5u64 as u32);
														{ let v = v639; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2084 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v585, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2084 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v636, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v637, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v638, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v639, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v585);
														v676 = bic_r(v585, v435);
														v677 = any(&v676);
														if v677 {
															v784 = v586.wrapping_add(1u32);
															if v677 {
																if ((v784 < 8u32)) {
																	'b359: {
																		v790 = (((v411 as u64)) as *const u64).read_unaligned();
																		v791 = v784.wrapping_mul(4u32);
																		v792 = (v791 as u64);
																		v793 = add64(v588, splat64(v792 as u64));
																		if v677 {
																			v798 = ld_u32((0u64.wrapping_add((v792 as u64)).wrapping_add((v790 as u64))) as *const u8, ix_on(v676, v583), 1);
																			v799 = cat_w(v798, R([vdupq_n_u32(0); 8]));
																			v802 = v799;
																			break 'b359;
																		} else {
																			v802 = splat64(v62 as u64);
																			break 'b359;
																		}
																	}
																	'b385: {
																		v803 = lo::<8, 16>(v802);
																		v804 = and_r(v803, splat(255u32 as u32));
																		v806 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v808 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																		v809 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v803.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v811 = clt_r(v804, v806);
																		v812 = bic_r(v676, v811);
																		v813 = bsl_r(v812, v804, v806);
																		v815 = clt_r(v808, v809);
																		v816 = bic_r(v676, v815);
																		v817 = bsl_r(v816, v808, v809);
																		v819 = clt_r(v813, v817);
																		v820 = bic_r(v676, v819);
																		v823 = cge_r(bsl_r(v820, v813, v817), splat(v550 as u32));
																		v824 = and_r(v676, v823);
																		v825 = any(&v824);
																		if v825 {
																			'b393: {
																				v828 = cge_r(v804, splat(v550 as u32));
																				v829 = and_r(v824, v828);
																				v830 = any(&v829);
																				if v830 {
																					v875 = add_r(v431, splat(v791 as u32));
																					(v884, v885, v886) = (v829, v829, splat(v49 as u32));
																					'l392: loop {
																						v887 = any(&v884);
																						if v887 {
																							v889 = iota(cx.lid0 % 32);
																							v890 = (words8(v889)[first(&v884) & 31] as u32);
																							v892 = ceq_r(v889, splat(v890 as u32));
																							v893 = and_r(v884, v892);
																							v894 = (words8(v875)[first(&v893) & 31] as u32);
																							v895 = (words8(v804)[first(&v893) & 31] as u32);
																							v896 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v893[0], v893[1], v893[2], v893[3], v893[4], v893[5], v893[6], v893[7], v411, v894, v895, v550, v559);
																							v897 = bsl_r(v893, splat(v896 as u32), v886);
																							v898 = bic_r(v884, v893);
																							(v884, v885, v886) = (v898, v893, v897);
																							continue 'l392;
																						} else {
																							v900 = bsl_r(v829, v886, v804);
																							v878 = v900;
																							break 'b393;
																						}
																					}
																				} else {
																					v878 = v804;
																					break 'b393;
																				}
																			}
																			'b407: {
																				v880 = cge_r(v806, splat(v550 as u32));
																				v881 = and_r(v824, v880);
																				v882 = any(&v881);
																				if v882 {
																					v903 = add_r(add_r(v431, splat(v791 as u32)), splat(1u32 as u32));
																					(v912, v913, v914) = (v881, v881, splat(v49 as u32));
																					'l406: loop {
																						v915 = any(&v912);
																						if v915 {
																							v917 = iota(cx.lid0 % 32);
																							v918 = (words8(v917)[first(&v912) & 31] as u32);
																							v920 = ceq_r(v917, splat(v918 as u32));
																							v921 = and_r(v912, v920);
																							v922 = (words8(v903)[first(&v921) & 31] as u32);
																							v923 = (words8(v806)[first(&v921) & 31] as u32);
																							v924 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v921[0], v921[1], v921[2], v921[3], v921[4], v921[5], v921[6], v921[7], v411, v922, v923, v550, v559);
																							v925 = bsl_r(v921, splat(v924 as u32), v914);
																							v926 = bic_r(v912, v921);
																							(v912, v913, v914) = (v926, v921, v925);
																							continue 'l406;
																						} else {
																							v928 = bsl_r(v881, v914, v806);
																							v906 = v928;
																							break 'b407;
																						}
																					}
																				} else {
																					v906 = v806;
																					break 'b407;
																				}
																			}
																			'b419: {
																				v908 = cge_r(v808, splat(v550 as u32));
																				v909 = and_r(v824, v908);
																				v910 = any(&v909);
																				if v910 {
																					v931 = add_r(add_r(v431, splat(v791 as u32)), splat(2u32 as u32));
																					(v940, v941, v942) = (v909, v909, splat(v49 as u32));
																					'l418: loop {
																						v943 = any(&v940);
																						if v943 {
																							v945 = iota(cx.lid0 % 32);
																							v946 = (words8(v945)[first(&v940) & 31] as u32);
																							v948 = ceq_r(v945, splat(v946 as u32));
																							v949 = and_r(v940, v948);
																							v950 = (words8(v931)[first(&v949) & 31] as u32);
																							v951 = (words8(v808)[first(&v949) & 31] as u32);
																							v952 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v949[0], v949[1], v949[2], v949[3], v949[4], v949[5], v949[6], v949[7], v411, v950, v951, v550, v559);
																							v953 = bsl_r(v949, splat(v952 as u32), v942);
																							v954 = bic_r(v940, v949);
																							(v940, v941, v942) = (v954, v949, v953);
																							continue 'l418;
																						} else {
																							v956 = bsl_r(v909, v942, v808);
																							v934 = v956;
																							break 'b419;
																						}
																					}
																				} else {
																					v934 = v808;
																					break 'b419;
																				}
																			}
																			v936 = cge_r(v809, splat(v550 as u32));
																			v937 = and_r(v824, v936);
																			v938 = any(&v937);
																			if v938 {
																				v959 = add_r(add_r(v431, splat(v791 as u32)), splat(3u32 as u32));
																				(v962, v963, v964) = (v937, v937, splat(v49 as u32));
																				'l427: loop {
																					v965 = any(&v962);
																					if v965 {
																						v967 = iota(cx.lid0 % 32);
																						v968 = (words8(v967)[first(&v962) & 31] as u32);
																						v970 = ceq_r(v967, splat(v968 as u32));
																						v971 = and_r(v962, v970);
																						v972 = (words8(v959)[first(&v971) & 31] as u32);
																						v973 = (words8(v809)[first(&v971) & 31] as u32);
																						v974 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v971[0], v971[1], v971[2], v971[3], v971[4], v971[5], v971[6], v971[7], v411, v972, v973, v550, v559);
																						v975 = bsl_r(v971, splat(v974 as u32), v964);
																						v976 = bic_r(v962, v971);
																						(v962, v963, v964) = (v976, v971, v975);
																						continue 'l427;
																					} else {
																						v978 = bsl_r(v937, v964, v809);
																						(v833, v834, v835, v836) = (v878, v906, v934, v978);
																						break 'b385;
																					}
																				}
																			} else {
																				(v833, v834, v835, v836) = (v878, v906, v934, v809);
																				break 'b385;
																			}
																		} else {
																			(v833, v834, v835, v836) = (v804, v806, v808, v809);
																			break 'b385;
																		}
																	}
																	v838 = ((v791 as u64)).wrapping_mul(4u64);
																	v2086 = v838.wrapping_shl(5u64 as u32);
																	{ let v = v833; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2086 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2086 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v843 = ((v791.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																	v2088 = v843.wrapping_shl(5u64 as u32);
																	{ let v = v834; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2088 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2088 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v848 = ((v791.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																	v2090 = v848.wrapping_shl(5u64 as u32);
																	{ let v = v835; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2090 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2090 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v853 = ((v791.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																	v2092 = v853.wrapping_shl(5u64 as u32);
																	{ let v = v836; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2092 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v676, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2092 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v833, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v834, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v835, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v676);
																	v872 = bic_r(v676, v435);
																	v873 = any(&v872);
																	if v873 {
																		v980 = v784.wrapping_add(1u32);
																		if v873 {
																			if ((v980 < 8u32)) {
																				'b420: {
																					v986 = (((v411 as u64)) as *const u64).read_unaligned();
																					v987 = v980.wrapping_mul(4u32);
																					v988 = (v987 as u64);
																					v989 = add64(v588, splat64(v988 as u64));
																					if v873 {
																						v994 = ld_u32((0u64.wrapping_add((v988 as u64)).wrapping_add((v986 as u64))) as *const u8, ix_on(v872, v583), 1);
																						v995 = cat_w(v994, R([vdupq_n_u32(0); 8]));
																						v998 = v995;
																						break 'b420;
																					} else {
																						v998 = splat64(v62 as u64);
																						break 'b420;
																					}
																				}
																				'b430: {
																					v999 = lo::<8, 16>(v998);
																					v1000 = and_r(v999, splat(255u32 as u32));
																					v1002 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1004 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1005 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v999.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																					v1007 = clt_r(v1000, v1002);
																					v1008 = bic_r(v872, v1007);
																					v1009 = bsl_r(v1008, v1000, v1002);
																					v1011 = clt_r(v1004, v1005);
																					v1012 = bic_r(v872, v1011);
																					v1013 = bsl_r(v1012, v1004, v1005);
																					v1015 = clt_r(v1009, v1013);
																					v1016 = bic_r(v872, v1015);
																					v1019 = cge_r(bsl_r(v1016, v1009, v1013), splat(v550 as u32));
																					v1020 = and_r(v872, v1019);
																					v1021 = any(&v1020);
																					if v1021 {
																						'b434: {
																							v1024 = cge_r(v1000, splat(v550 as u32));
																							v1025 = and_r(v1020, v1024);
																							v1026 = any(&v1025);
																							if v1026 {
																								v1071 = add_r(v431, splat(v987 as u32));
																								(v1080, v1081, v1082) = (v1025, v1025, splat(v49 as u32));
																								'l433: loop {
																									v1083 = any(&v1080);
																									if v1083 {
																										v1085 = iota(cx.lid0 % 32);
																										v1086 = (words8(v1085)[first(&v1080) & 31] as u32);
																										v1088 = ceq_r(v1085, splat(v1086 as u32));
																										v1089 = and_r(v1080, v1088);
																										v1090 = (words8(v1071)[first(&v1089) & 31] as u32);
																										v1091 = (words8(v1000)[first(&v1089) & 31] as u32);
																										v1092 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1089[0], v1089[1], v1089[2], v1089[3], v1089[4], v1089[5], v1089[6], v1089[7], v411, v1090, v1091, v550, v559);
																										v1093 = bsl_r(v1089, splat(v1092 as u32), v1082);
																										v1094 = bic_r(v1080, v1089);
																										(v1080, v1081, v1082) = (v1094, v1089, v1093);
																										continue 'l433;
																									} else {
																										v1096 = bsl_r(v1025, v1082, v1000);
																										v1074 = v1096;
																										break 'b434;
																									}
																								}
																							} else {
																								v1074 = v1000;
																								break 'b434;
																							}
																						}
																						'b444: {
																							v1076 = cge_r(v1002, splat(v550 as u32));
																							v1077 = and_r(v1020, v1076);
																							v1078 = any(&v1077);
																							if v1078 {
																								v1099 = add_r(add_r(v431, splat(v987 as u32)), splat(1u32 as u32));
																								(v1108, v1109, v1110) = (v1077, v1077, splat(v49 as u32));
																								'l443: loop {
																									v1111 = any(&v1108);
																									if v1111 {
																										v1113 = iota(cx.lid0 % 32);
																										v1114 = (words8(v1113)[first(&v1108) & 31] as u32);
																										v1116 = ceq_r(v1113, splat(v1114 as u32));
																										v1117 = and_r(v1108, v1116);
																										v1118 = (words8(v1099)[first(&v1117) & 31] as u32);
																										v1119 = (words8(v1002)[first(&v1117) & 31] as u32);
																										v1120 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1117[0], v1117[1], v1117[2], v1117[3], v1117[4], v1117[5], v1117[6], v1117[7], v411, v1118, v1119, v550, v559);
																										v1121 = bsl_r(v1117, splat(v1120 as u32), v1110);
																										v1122 = bic_r(v1108, v1117);
																										(v1108, v1109, v1110) = (v1122, v1117, v1121);
																										continue 'l443;
																									} else {
																										v1124 = bsl_r(v1077, v1110, v1002);
																										v1102 = v1124;
																										break 'b444;
																									}
																								}
																							} else {
																								v1102 = v1002;
																								break 'b444;
																							}
																						}
																						'b454: {
																							v1104 = cge_r(v1004, splat(v550 as u32));
																							v1105 = and_r(v1020, v1104);
																							v1106 = any(&v1105);
																							if v1106 {
																								v1127 = add_r(add_r(v431, splat(v987 as u32)), splat(2u32 as u32));
																								(v1136, v1137, v1138) = (v1105, v1105, splat(v49 as u32));
																								'l453: loop {
																									v1139 = any(&v1136);
																									if v1139 {
																										v1141 = iota(cx.lid0 % 32);
																										v1142 = (words8(v1141)[first(&v1136) & 31] as u32);
																										v1144 = ceq_r(v1141, splat(v1142 as u32));
																										v1145 = and_r(v1136, v1144);
																										v1146 = (words8(v1127)[first(&v1145) & 31] as u32);
																										v1147 = (words8(v1004)[first(&v1145) & 31] as u32);
																										v1148 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1145[0], v1145[1], v1145[2], v1145[3], v1145[4], v1145[5], v1145[6], v1145[7], v411, v1146, v1147, v550, v559);
																										v1149 = bsl_r(v1145, splat(v1148 as u32), v1138);
																										v1150 = bic_r(v1136, v1145);
																										(v1136, v1137, v1138) = (v1150, v1145, v1149);
																										continue 'l453;
																									} else {
																										v1152 = bsl_r(v1105, v1138, v1004);
																										v1130 = v1152;
																										break 'b454;
																									}
																								}
																							} else {
																								v1130 = v1004;
																								break 'b454;
																							}
																						}
																						v1132 = cge_r(v1005, splat(v550 as u32));
																						v1133 = and_r(v1020, v1132);
																						v1134 = any(&v1133);
																						if v1134 {
																							v1155 = add_r(add_r(v431, splat(v987 as u32)), splat(3u32 as u32));
																							(v1158, v1159, v1160) = (v1133, v1133, splat(v49 as u32));
																							'l462: loop {
																								v1161 = any(&v1158);
																								if v1161 {
																									v1163 = iota(cx.lid0 % 32);
																									v1164 = (words8(v1163)[first(&v1158) & 31] as u32);
																									v1166 = ceq_r(v1163, splat(v1164 as u32));
																									v1167 = and_r(v1158, v1166);
																									v1168 = (words8(v1155)[first(&v1167) & 31] as u32);
																									v1169 = (words8(v1005)[first(&v1167) & 31] as u32);
																									v1170 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1167[0], v1167[1], v1167[2], v1167[3], v1167[4], v1167[5], v1167[6], v1167[7], v411, v1168, v1169, v550, v559);
																									v1171 = bsl_r(v1167, splat(v1170 as u32), v1160);
																									v1172 = bic_r(v1158, v1167);
																									(v1158, v1159, v1160) = (v1172, v1167, v1171);
																									continue 'l462;
																								} else {
																									v1174 = bsl_r(v1133, v1160, v1005);
																									(v1029, v1030, v1031, v1032) = (v1074, v1102, v1130, v1174);
																									break 'b430;
																								}
																							}
																						} else {
																							(v1029, v1030, v1031, v1032) = (v1074, v1102, v1130, v1005);
																							break 'b430;
																						}
																					} else {
																						(v1029, v1030, v1031, v1032) = (v1000, v1002, v1004, v1005);
																						break 'b430;
																					}
																				}
																				v1034 = ((v987 as u64)).wrapping_mul(4u64);
																				v2094 = v1034.wrapping_shl(5u64 as u32);
																				{ let v = v1029; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2094 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2094 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1039 = ((v987.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																				v2096 = v1039.wrapping_shl(5u64 as u32);
																				{ let v = v1030; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2096 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2096 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1044 = ((v987.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																				v2098 = v1044.wrapping_shl(5u64 as u32);
																				{ let v = v1031; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2098 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2098 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1049 = ((v987.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																				v2100 = v1049.wrapping_shl(5u64 as u32);
																				{ let v = v1032; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v872, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1029, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1030, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1031, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1032, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v872);
																				v1068 = bic_r(v872, v435);
																				v1069 = any(&v1068);
																				if v1069 {
																					v1176 = v980.wrapping_add(1u32);
																					if v1069 {
																						if ((v1176 < 8u32)) {
																							'b455: {
																								v1182 = (((v411 as u64)) as *const u64).read_unaligned();
																								v1183 = v1176.wrapping_mul(4u32);
																								v1184 = (v1183 as u64);
																								v1185 = add64(v588, splat64(v1184 as u64));
																								if v1069 {
																									v1190 = ld_u32((0u64.wrapping_add((v1184 as u64)).wrapping_add((v1182 as u64))) as *const u8, ix_on(v1068, v583), 1);
																									v1191 = cat_w(v1190, R([vdupq_n_u32(0); 8]));
																									v1194 = v1191;
																									break 'b455;
																								} else {
																									v1194 = splat64(v62 as u64);
																									break 'b455;
																								}
																							}
																							'b465: {
																								v1195 = lo::<8, 16>(v1194);
																								v1196 = and_r(v1195, splat(255u32 as u32));
																								v1198 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1200 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1201 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1195.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																								v1203 = clt_r(v1196, v1198);
																								v1204 = bic_r(v1068, v1203);
																								v1205 = bsl_r(v1204, v1196, v1198);
																								v1207 = clt_r(v1200, v1201);
																								v1208 = bic_r(v1068, v1207);
																								v1209 = bsl_r(v1208, v1200, v1201);
																								v1211 = clt_r(v1205, v1209);
																								v1212 = bic_r(v1068, v1211);
																								v1215 = cge_r(bsl_r(v1212, v1205, v1209), splat(v550 as u32));
																								v1216 = and_r(v1068, v1215);
																								v1217 = any(&v1216);
																								if v1217 {
																									'b469: {
																										v1220 = cge_r(v1196, splat(v550 as u32));
																										v1221 = and_r(v1216, v1220);
																										v1222 = any(&v1221);
																										if v1222 {
																											v1267 = add_r(v431, splat(v1183 as u32));
																											(v1276, v1277, v1278) = (v1221, v1221, splat(v49 as u32));
																											'l468: loop {
																												v1279 = any(&v1276);
																												if v1279 {
																													v1281 = iota(cx.lid0 % 32);
																													v1282 = (words8(v1281)[first(&v1276) & 31] as u32);
																													v1284 = ceq_r(v1281, splat(v1282 as u32));
																													v1285 = and_r(v1276, v1284);
																													v1286 = (words8(v1267)[first(&v1285) & 31] as u32);
																													v1287 = (words8(v1196)[first(&v1285) & 31] as u32);
																													v1288 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1285[0], v1285[1], v1285[2], v1285[3], v1285[4], v1285[5], v1285[6], v1285[7], v411, v1286, v1287, v550, v559);
																													v1289 = bsl_r(v1285, splat(v1288 as u32), v1278);
																													v1290 = bic_r(v1276, v1285);
																													(v1276, v1277, v1278) = (v1290, v1285, v1289);
																													continue 'l468;
																												} else {
																													v1292 = bsl_r(v1221, v1278, v1196);
																													v1270 = v1292;
																													break 'b469;
																												}
																											}
																										} else {
																											v1270 = v1196;
																											break 'b469;
																										}
																									}
																									'b479: {
																										v1272 = cge_r(v1198, splat(v550 as u32));
																										v1273 = and_r(v1216, v1272);
																										v1274 = any(&v1273);
																										if v1274 {
																											v1295 = add_r(add_r(v431, splat(v1183 as u32)), splat(1u32 as u32));
																											(v1304, v1305, v1306) = (v1273, v1273, splat(v49 as u32));
																											'l478: loop {
																												v1307 = any(&v1304);
																												if v1307 {
																													v1309 = iota(cx.lid0 % 32);
																													v1310 = (words8(v1309)[first(&v1304) & 31] as u32);
																													v1312 = ceq_r(v1309, splat(v1310 as u32));
																													v1313 = and_r(v1304, v1312);
																													v1314 = (words8(v1295)[first(&v1313) & 31] as u32);
																													v1315 = (words8(v1198)[first(&v1313) & 31] as u32);
																													v1316 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1313[0], v1313[1], v1313[2], v1313[3], v1313[4], v1313[5], v1313[6], v1313[7], v411, v1314, v1315, v550, v559);
																													v1317 = bsl_r(v1313, splat(v1316 as u32), v1306);
																													v1318 = bic_r(v1304, v1313);
																													(v1304, v1305, v1306) = (v1318, v1313, v1317);
																													continue 'l478;
																												} else {
																													v1320 = bsl_r(v1273, v1306, v1198);
																													v1298 = v1320;
																													break 'b479;
																												}
																											}
																										} else {
																											v1298 = v1198;
																											break 'b479;
																										}
																									}
																									'b487: {
																										v1300 = cge_r(v1200, splat(v550 as u32));
																										v1301 = and_r(v1216, v1300);
																										v1302 = any(&v1301);
																										if v1302 {
																											v1323 = add_r(add_r(v431, splat(v1183 as u32)), splat(2u32 as u32));
																											(v1332, v1333, v1334) = (v1301, v1301, splat(v49 as u32));
																											'l486: loop {
																												v1335 = any(&v1332);
																												if v1335 {
																													v1337 = iota(cx.lid0 % 32);
																													v1338 = (words8(v1337)[first(&v1332) & 31] as u32);
																													v1340 = ceq_r(v1337, splat(v1338 as u32));
																													v1341 = and_r(v1332, v1340);
																													v1342 = (words8(v1323)[first(&v1341) & 31] as u32);
																													v1343 = (words8(v1200)[first(&v1341) & 31] as u32);
																													v1344 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1341[0], v1341[1], v1341[2], v1341[3], v1341[4], v1341[5], v1341[6], v1341[7], v411, v1342, v1343, v550, v559);
																													v1345 = bsl_r(v1341, splat(v1344 as u32), v1334);
																													v1346 = bic_r(v1332, v1341);
																													(v1332, v1333, v1334) = (v1346, v1341, v1345);
																													continue 'l486;
																												} else {
																													v1348 = bsl_r(v1301, v1334, v1200);
																													v1326 = v1348;
																													break 'b487;
																												}
																											}
																										} else {
																											v1326 = v1200;
																											break 'b487;
																										}
																									}
																									v1328 = cge_r(v1201, splat(v550 as u32));
																									v1329 = and_r(v1216, v1328);
																									v1330 = any(&v1329);
																									if v1330 {
																										v1351 = add_r(add_r(v431, splat(v1183 as u32)), splat(3u32 as u32));
																										(v1354, v1355, v1356) = (v1329, v1329, splat(v49 as u32));
																										'l492: loop {
																											v1357 = any(&v1354);
																											if v1357 {
																												v1359 = iota(cx.lid0 % 32);
																												v1360 = (words8(v1359)[first(&v1354) & 31] as u32);
																												v1362 = ceq_r(v1359, splat(v1360 as u32));
																												v1363 = and_r(v1354, v1362);
																												v1364 = (words8(v1351)[first(&v1363) & 31] as u32);
																												v1365 = (words8(v1201)[first(&v1363) & 31] as u32);
																												v1366 = b17_label_f16_escape(cx, fp.wrapping_add(52736), v1363[0], v1363[1], v1363[2], v1363[3], v1363[4], v1363[5], v1363[6], v1363[7], v411, v1364, v1365, v550, v559);
																												v1367 = bsl_r(v1363, splat(v1366 as u32), v1356);
																												v1368 = bic_r(v1354, v1363);
																												(v1354, v1355, v1356) = (v1368, v1363, v1367);
																												continue 'l492;
																											} else {
																												v1370 = bsl_r(v1329, v1356, v1201);
																												(v1225, v1226, v1227, v1228) = (v1270, v1298, v1326, v1370);
																												break 'b465;
																											}
																										}
																									} else {
																										(v1225, v1226, v1227, v1228) = (v1270, v1298, v1326, v1201);
																										break 'b465;
																									}
																								} else {
																									(v1225, v1226, v1227, v1228) = (v1196, v1198, v1200, v1201);
																									break 'b465;
																								}
																							}
																							v1230 = ((v1183 as u64)).wrapping_mul(4u64);
																							v2102 = v1230.wrapping_shl(5u64 as u32);
																							{ let v = v1225; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2102 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2102 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1235 = ((v1183.wrapping_add(1u32) as u64)).wrapping_mul(4u64);
																							v2104 = v1235.wrapping_shl(5u64 as u32);
																							{ let v = v1226; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1240 = ((v1183.wrapping_add(2u32) as u64)).wrapping_mul(4u64);
																							v2106 = v1240.wrapping_shl(5u64 as u32);
																							{ let v = v1227; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2106 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2106 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1245 = ((v1183.wrapping_add(3u32) as u64)).wrapping_mul(4u64);
																							v2108 = v1245.wrapping_shl(5u64 as u32);
																							{ let v = v1228; { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1068, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1225, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1226, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1227, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							prefetch_w(add64(splat64(v445 as u64), mul64(cat_w(v1228, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64))), v1068);
																							v1264 = bic_r(v1068, v435);
																							v1265 = any(&v1264);
																							if v1265 {
																								v1372 = v1176.wrapping_add(1u32);
																								if v1265 {
																									if ((v1372 < 8u32)) {
																										(v585, v586) = (v1264, v1372);
																										continue 'l173;
																									} else {
																										break 'b174;
																									}
																								} else {
																									break 'b174;
																								}
																							} else {
																								break 'b174;
																							}
																						} else {
																							break 'b174;
																						}
																					} else {
																						break 'b174;
																					}
																				} else {
																					break 'b174;
																				}
																			} else {
																				break 'b174;
																			}
																		} else {
																			break 'b174;
																		}
																	} else {
																		break 'b174;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														} else {
															break 'b174;
														}
													}
												} else {
													break 'b174;
												}
											}
											'b210: {
												v594 = bic_r(v500, v435);
												v595 = any(&v594);
												if v595 {
													(v1380, v1381) = (v594, 0u32);
													'l209: loop {
														v1382 = fla((fp as u64).wrapping_add(36608), 4);
														v1384 = ((v1381 as u64)).wrapping_mul(4u64);
														v2110 = v1384.wrapping_shl(5u64 as u32);
														v1386 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2110 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v1391 = ld_u64(base_on(&v1380, 0u64.wrapping_add((v445 as u64))), ix_on(v1380, v1386), 24);
														v1392 = fla((fp as u64).wrapping_add(40704), 4);
														v2112 = v1384.wrapping_shl(5u64 as u32);
														v1393 = add64(v1392, splat64(v2112 as u64));
														{ let v = (lo::<8, 16>(v1391)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1380, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1396 = fla((fp as u64).wrapping_add(44800), 4);
														v2114 = v1384.wrapping_shl(5u64 as u32);
														v1397 = add64(v1396, splat64(v2114 as u64));
														{ let v = (lo::<8, 16>(shr64(v1391, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1380, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v1401 = bic_r(v1380, v435);
														v1402 = any(&v1401);
														if v1402 {
															v1408 = v1381.wrapping_add(1u32);
															if v1402 {
																if ((v1408 < 32u32)) {
																	v1415 = ((v1408 as u64)).wrapping_mul(4u64);
																	v2116 = v1415.wrapping_shl(5u64 as u32);
																	v1417 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2116 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1422 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1401, v1417), 24);
																	v2118 = v1415.wrapping_shl(5u64 as u32);
																	v1423 = add64(v1392, splat64(v2118 as u64));
																	{ let v = (lo::<8, 16>(v1422)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1401, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2118 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v2120 = v1415.wrapping_shl(5u64 as u32);
																	v1426 = add64(v1396, splat64(v2120 as u64));
																	{ let v = (lo::<8, 16>(shr64(v1422, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1401, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2120 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1430 = bic_r(v1401, v435);
																	v1431 = any(&v1430);
																	if v1431 {
																		v1434 = v1408.wrapping_add(1u32);
																		if v1431 {
																			if ((v1434 < 32u32)) {
																				v1441 = ((v1434 as u64)).wrapping_mul(4u64);
																				v2122 = v1441.wrapping_shl(5u64 as u32);
																				v1443 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2122 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1448 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1430, v1443), 24);
																				v2124 = v1441.wrapping_shl(5u64 as u32);
																				v1449 = add64(v1392, splat64(v2124 as u64));
																				{ let v = (lo::<8, 16>(v1448)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2124 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1430, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2124 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v2126 = v1441.wrapping_shl(5u64 as u32);
																				v1452 = add64(v1396, splat64(v2126 as u64));
																				{ let v = (lo::<8, 16>(shr64(v1448, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2126 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1430, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2126 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																				v1456 = bic_r(v1430, v435);
																				v1457 = any(&v1456);
																				if v1457 {
																					v1460 = v1434.wrapping_add(1u32);
																					if v1457 {
																						if ((v1460 < 32u32)) {
																							v1467 = ((v1460 as u64)).wrapping_mul(4u64);
																							v2128 = v1467.wrapping_shl(5u64 as u32);
																							v1469 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2128 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1474 = ld_u64((0u64.wrapping_add((v445 as u64))) as *const u8, ix_on(v1456, v1469), 24);
																							v2130 = v1467.wrapping_shl(5u64 as u32);
																							v1475 = add64(v1392, splat64(v2130 as u64));
																							{ let v = (lo::<8, 16>(v1474)); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2130 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1456, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v2132 = v1467.wrapping_shl(5u64 as u32);
																							v1478 = add64(v1396, splat64(v2132 as u64));
																							{ let v = (lo::<8, 16>(shr64(v1474, (32u64 as u32) % 64))); { let o: R<8> = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2132 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<8> = bsl_r(v1456, v, o); for r in 0..8 { vst1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2132 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							v1482 = bic_r(v1456, v435);
																							v1483 = any(&v1482);
																							if v1483 {
																								v1486 = v1460.wrapping_add(1u32);
																								if v1483 {
																									if ((v1486 < 32u32)) {
																										(v1380, v1381) = (v1482, v1486);
																										continue 'l209;
																									} else {
																										break 'b210;
																									}
																								} else {
																									break 'b210;
																								}
																							} else {
																								break 'b210;
																							}
																						} else {
																							break 'b210;
																						}
																					} else {
																						break 'b210;
																					}
																				} else {
																					break 'b210;
																				}
																			} else {
																				break 'b210;
																			}
																		} else {
																			break 'b210;
																		}
																	} else {
																		break 'b210;
																	}
																} else {
																	break 'b210;
																}
															} else {
																break 'b210;
															}
														} else {
															break 'b210;
														}
													}
												} else {
													break 'b210;
												}
											}
											v1404 = bic_r(v594, v435);
											v540 = v1404;
											break 'b95;
										} else {
											v540 = v500;
											break 'b95;
										}
									}
									v541 = any(&v540);
									if v541 {
										if ((0u32 < v71)) {
											(v1494, v1495) = (v540, 0u32);
											'l121: loop {
												'b152: {
													v1499 = (((base_on(&v1494, (v13.wrapping_add((((v1495 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v1500 = (v1499 & 255u32);
													v1501 = v1499.wrapping_shr(8u32 as u32);
													if ((v1500 == 1u32)) {
														'b141: {
															v1512 = any(&v1494);
															if v1512 {
																(v1520, v1521, v1522) = (v1494, 0u32, splat(0u32 as u32));
																'l140: loop {
																	v1523 = fla((fp as u64).wrapping_add(40704), 4);
																	v1525 = ((v1521 as u64)).wrapping_mul(4u64);
																	v2134 = v1525.wrapping_shl(5u64 as u32);
																	v1527 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2134 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1533 = bsl_r(v1520, orr_r(v1522, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1527, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1521 as u32) % 32) as i32))); r += 1; } R(_o) })), v1522);
																	v1534 = bic_r(v1520, v435);
																	v1535 = any(&v1534);
																	if v1535 {
																		v1542 = v1521.wrapping_add(1u32);
																		if v1535 {
																			if ((v1542 < 32u32)) {
																				v1549 = ((v1542 as u64)).wrapping_mul(4u64);
																				v2136 = v1549.wrapping_shl(5u64 as u32);
																				v1551 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2136 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v1557 = bsl_r(v1534, orr_r(v1533, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1551, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1542 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																				if v1535 {
																					v1560 = v1542.wrapping_add(1u32);
																					if v1535 {
																						if ((v1560 < 32u32)) {
																							v1567 = ((v1560 as u64)).wrapping_mul(4u64);
																							v2138 = v1567.wrapping_shl(5u64 as u32);
																							v1569 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v1575 = bsl_r(v1534, orr_r(v1557, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1569, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1560 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																							if v1535 {
																								v1578 = v1560.wrapping_add(1u32);
																								if v1535 {
																									if ((v1578 < 32u32)) {
																										v1585 = ((v1578 as u64)).wrapping_mul(4u64);
																										v2140 = v1585.wrapping_shl(5u64 as u32);
																										v1587 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2140 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																										v1593 = bsl_r(v1534, orr_r(v1575, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(and_r(v1587, splat(65535u32 as u32)), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1578 as u32) % 32) as i32))); r += 1; } R(_o) })), v1533);
																										if v1535 {
																											v1596 = v1578.wrapping_add(1u32);
																											if v1535 {
																												if ((v1596 < 32u32)) {
																													(v1520, v1521, v1522) = (v1534, v1596, v1593);
																													continue 'l140;
																												} else {
																													v1537 = v1593;
																													break 'b141;
																												}
																											} else {
																												v1537 = v1593;
																												break 'b141;
																											}
																										} else {
																											v1537 = v1593;
																											break 'b141;
																										}
																									} else {
																										v1537 = v1575;
																										break 'b141;
																									}
																								} else {
																									v1537 = v1575;
																									break 'b141;
																								}
																							} else {
																								v1537 = v1575;
																								break 'b141;
																							}
																						} else {
																							v1537 = v1557;
																							break 'b141;
																						}
																					} else {
																						v1537 = v1557;
																						break 'b141;
																					}
																				} else {
																					v1537 = v1557;
																					break 'b141;
																				}
																			} else {
																				v1537 = v1533;
																				break 'b141;
																			}
																		} else {
																			v1537 = v1533;
																			break 'b141;
																		}
																	} else {
																		v1537 = v1533;
																		break 'b141;
																	}
																}
															} else {
																v1537 = splat(0u32 as u32);
																break 'b141;
															}
														}
														v1538 = bic_r(v1494, v435);
														(v1516, v1517) = (v1538, v1537);
														break 'b152;
													} else {
														if ((v1500 == 2u32)) {
															'b154: {
																v1604 = any(&v1494);
																if v1604 {
																	(v1608, v1609, v1610) = (v1494, 0u32, splat(0u32 as u32));
																	'l153: loop {
																		v1611 = fla((fp as u64).wrapping_add(40704), 4);
																		v1613 = ((v1609 as u64)).wrapping_mul(4u64);
																		v2142 = v1613.wrapping_shl(5u64 as u32);
																		v1615 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v1621 = bsl_r(v1608, orr_r(v1610, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1615.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1609 as u32) % 32) as i32))); r += 1; } R(_o) })), v1610);
																		v1622 = bic_r(v1608, v435);
																		v1623 = any(&v1622);
																		if v1623 {
																			v1630 = v1609.wrapping_add(1u32);
																			if v1623 {
																				if ((v1630 < 32u32)) {
																					v1637 = ((v1630 as u64)).wrapping_mul(4u64);
																					v2144 = v1637.wrapping_shl(5u64 as u32);
																					v1639 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2144 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v1645 = bsl_r(v1622, orr_r(v1621, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1639.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1630 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																					if v1623 {
																						v1648 = v1630.wrapping_add(1u32);
																						if v1623 {
																							if ((v1648 < 32u32)) {
																								v1655 = ((v1648 as u64)).wrapping_mul(4u64);
																								v2146 = v1655.wrapping_shl(5u64 as u32);
																								v1657 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2146 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1663 = bsl_r(v1622, orr_r(v1645, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1657.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1648 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																								if v1623 {
																									v1666 = v1648.wrapping_add(1u32);
																									if v1623 {
																										if ((v1666 < 32u32)) {
																											v1673 = ((v1666 as u64)).wrapping_mul(4u64);
																											v2148 = v1673.wrapping_shl(5u64 as u32);
																											v1675 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(40704).wrapping_add((v2148 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																											v1681 = bsl_r(v1622, orr_r(v1663, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(ceq_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1675.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(v1501 as u32)), splat(1)).0[r], vdupq_n_s32((((v1666 as u32) % 32) as i32))); r += 1; } R(_o) })), v1621);
																											if v1623 {
																												v1684 = v1666.wrapping_add(1u32);
																												if v1623 {
																													if ((v1684 < 32u32)) {
																														(v1608, v1609, v1610) = (v1622, v1684, v1681);
																														continue 'l153;
																													} else {
																														v1625 = v1681;
																														break 'b154;
																													}
																												} else {
																													v1625 = v1681;
																													break 'b154;
																												}
																											} else {
																												v1625 = v1681;
																												break 'b154;
																											}
																										} else {
																											v1625 = v1663;
																											break 'b154;
																										}
																									} else {
																										v1625 = v1663;
																										break 'b154;
																									}
																								} else {
																									v1625 = v1663;
																									break 'b154;
																								}
																							} else {
																								v1625 = v1645;
																								break 'b154;
																							}
																						} else {
																							v1625 = v1645;
																							break 'b154;
																						}
																					} else {
																						v1625 = v1645;
																						break 'b154;
																					}
																				} else {
																					v1625 = v1621;
																					break 'b154;
																				}
																			} else {
																				v1625 = v1621;
																				break 'b154;
																			}
																		} else {
																			v1625 = v1621;
																			break 'b154;
																		}
																	}
																} else {
																	v1625 = splat(0u32 as u32);
																	break 'b154;
																}
															}
															v1626 = bic_r(v1494, v435);
															(v1516, v1517) = (v1626, v1625);
															break 'b152;
														} else {
															if ((v1500 == 3u32)) {
																'b168: {
																	v1692 = (v1501 & 255u32);
																	v1693 = v1501.wrapping_shr(8u32 as u32);
																	v1694 = any(&v1494);
																	if v1694 {
																		(v1698, v1699, v1700) = (v1494, 0u32, splat(0u32 as u32));
																		'l167: loop {
																			v1701 = fla((fp as u64).wrapping_add(44800), 4);
																			v1703 = ((v1699 as u64)).wrapping_mul(4u64);
																			v2150 = v1703.wrapping_shl(5u64 as u32);
																			v1705 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2150 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1706 = and_r(v1705, splat(255u32 as u32));
																			v1708 = ceq_r(and_r(v1706, splat(v1692 as u32)), splat(v1692 as u32));
																			v1715 = bsl_r(v1698, orr_r(v1700, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1708, ceq_r(and_r(v1706, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1699 as u32) % 32) as i32))); r += 1; } R(_o) })), v1700);
																			v1716 = bic_r(v1698, v435);
																			v1717 = any(&v1716);
																			if v1717 {
																				v1724 = v1699.wrapping_add(1u32);
																				if v1717 {
																					if ((v1724 < 32u32)) {
																						v1731 = ((v1724 as u64)).wrapping_mul(4u64);
																						v2152 = v1731.wrapping_shl(5u64 as u32);
																						v1733 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2152 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v1734 = and_r(v1733, splat(255u32 as u32));
																						v1736 = ceq_r(and_r(v1734, splat(v1692 as u32)), splat(v1692 as u32));
																						v1743 = bsl_r(v1716, orr_r(v1715, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1736, ceq_r(and_r(v1734, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1724 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																						if v1717 {
																							v1746 = v1724.wrapping_add(1u32);
																							if v1717 {
																								if ((v1746 < 32u32)) {
																									v1753 = ((v1746 as u64)).wrapping_mul(4u64);
																									v2154 = v1753.wrapping_shl(5u64 as u32);
																									v1755 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2154 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v1756 = and_r(v1755, splat(255u32 as u32));
																									v1758 = ceq_r(and_r(v1756, splat(v1692 as u32)), splat(v1692 as u32));
																									v1765 = bsl_r(v1716, orr_r(v1743, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1758, ceq_r(and_r(v1756, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1746 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																									if v1717 {
																										v1768 = v1746.wrapping_add(1u32);
																										if v1717 {
																											if ((v1768 < 32u32)) {
																												v1775 = ((v1768 as u64)).wrapping_mul(4u64);
																												v2156 = v1775.wrapping_shl(5u64 as u32);
																												v1777 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2156 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																												v1778 = and_r(v1777, splat(255u32 as u32));
																												v1780 = ceq_r(and_r(v1778, splat(v1692 as u32)), splat(v1692 as u32));
																												v1787 = bsl_r(v1716, orr_r(v1765, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(and_r(v1780, ceq_r(and_r(v1778, splat(v1693 as u32)), splat(0u32 as u32))), splat(1)).0[r], vdupq_n_s32((((v1768 as u32) % 32) as i32))); r += 1; } R(_o) })), v1715);
																												if v1717 {
																													v1790 = v1768.wrapping_add(1u32);
																													if v1717 {
																														if ((v1790 < 32u32)) {
																															(v1698, v1699, v1700) = (v1716, v1790, v1787);
																															continue 'l167;
																														} else {
																															v1719 = v1787;
																															break 'b168;
																														}
																													} else {
																														v1719 = v1787;
																														break 'b168;
																													}
																												} else {
																													v1719 = v1787;
																													break 'b168;
																												}
																											} else {
																												v1719 = v1765;
																												break 'b168;
																											}
																										} else {
																											v1719 = v1765;
																											break 'b168;
																										}
																									} else {
																										v1719 = v1765;
																										break 'b168;
																									}
																								} else {
																									v1719 = v1743;
																									break 'b168;
																								}
																							} else {
																								v1719 = v1743;
																								break 'b168;
																							}
																						} else {
																							v1719 = v1743;
																							break 'b168;
																						}
																					} else {
																						v1719 = v1715;
																						break 'b168;
																					}
																				} else {
																					v1719 = v1715;
																					break 'b168;
																				}
																			} else {
																				v1719 = v1715;
																				break 'b168;
																			}
																		}
																	} else {
																		v1719 = splat(0u32 as u32);
																		break 'b168;
																	}
																}
																v1720 = bic_r(v1494, v435);
																(v1516, v1517) = (v1720, v1719);
																break 'b152;
															} else {
																if ((v1500 == 18u32)) {
																	'b183: {
																		v1798 = any(&v1494);
																		if v1798 {
																			(v1802, v1803, v1804) = (v1494, 0u32, splat(0u32 as u32));
																			'l182: loop {
																				v1806 = { let c0: R<8> = add_r(v431, splat(v1803 as u32)); b2_tape_next(cx, fp.wrapping_add(52736), v1802[0], v1802[1], v1802[2], v1802[3], v1802[4], v1802[5], v1802[6], v1802[7], v411, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																				v1811 = bsl_r(v1802, orr_r(v1804, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cne_r(v1806, splat(4294967295u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1803 as u32) % 32) as i32))); r += 1; } R(_o) })), v1804);
																				v1812 = bic_r(v1802, v435);
																				v1813 = any(&v1812);
																				if v1813 {
																					v1820 = v1803.wrapping_add(1u32);
																					if v1813 {
																						if ((v1820 < 32u32)) {
																							(v1802, v1803, v1804) = (v1812, v1820, v1811);
																							continue 'l182;
																						} else {
																							v1815 = v1811;
																							break 'b183;
																						}
																					} else {
																						v1815 = v1811;
																						break 'b183;
																					}
																				} else {
																					v1815 = v1811;
																					break 'b183;
																				}
																			}
																		} else {
																			v1815 = splat(0u32 as u32);
																			break 'b183;
																		}
																	}
																	v1816 = bic_r(v1494, v435);
																	(v1516, v1517) = (v1816, v1815);
																	break 'b152;
																} else {
																	if ((v1500 == 19u32)) {
																		'b203: {
																			v1828 = any(&v1494);
																			if v1828 {
																				(v1832, v1833, v1834) = (v1494, 0u32, splat(0u32 as u32));
																				'l202: loop {
																					v1836 = { let c0: R<8> = add_r(v431, splat(v1833 as u32)); b3_tape_size(cx, fp.wrapping_add(52736), v1832[0], v1832[1], v1832[2], v1832[3], v1832[4], v1832[5], v1832[6], v1832[7], v411, c0[0], c0[1], c0[2], c0[3], c0[4], c0[5], c0[6], c0[7]) };
																					v1841 = bsl_r(v1832, orr_r(v1834, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(cgt_r(v1836, splat(1u32 as u32)), splat(1)).0[r], vdupq_n_s32((((v1833 as u32) % 32) as i32))); r += 1; } R(_o) })), v1834);
																					v1842 = bic_r(v1832, v435);
																					v1843 = any(&v1842);
																					if v1843 {
																						v1850 = v1833.wrapping_add(1u32);
																						if v1843 {
																							if ((v1850 < 32u32)) {
																								(v1832, v1833, v1834) = (v1842, v1850, v1841);
																								continue 'l202;
																							} else {
																								v1845 = v1841;
																								break 'b203;
																							}
																						} else {
																							v1845 = v1841;
																							break 'b203;
																						}
																					} else {
																						v1845 = v1841;
																						break 'b203;
																					}
																				}
																			} else {
																				v1845 = splat(0u32 as u32);
																				break 'b203;
																			}
																		}
																		v1846 = bic_r(v1494, v435);
																		(v1516, v1517) = (v1846, v1845);
																		break 'b152;
																	} else {
																		if ((v1500 == 21u32)) {
																			'b224: {
																				v1858 = any(&v1494);
																				if v1858 {
																					(v1862, v1863, v1864) = (v1494, 0u32, splat(0u32 as u32));
																					'l223: loop {
																						v1865 = add_r(v431, splat(v1863 as u32));
																						v1866 = b4_tape_end_of(cx, fp.wrapping_add(52736), v1862[0], v1862[1], v1862[2], v1862[3], v1862[4], v1862[5], v1862[6], v1862[7], v411, v1865[0], v1865[1], v1865[2], v1865[3], v1865[4], v1865[5], v1865[6], v1865[7]);
																						v1867 = b5_tape_first_child(cx, fp.wrapping_add(52736), v1862[0], v1862[1], v1862[2], v1862[3], v1862[4], v1862[5], v1862[6], v1862[7], v411, v1865[0], v1865[1], v1865[2], v1865[3], v1865[4], v1865[5], v1865[6], v1865[7]);
																						(v1874, v1875, v1876, v1877) = (v1862, v1867, splat(if false { u32::MAX } else { 0 }), v30);
																						'l245: loop {
																							'b282: {
																								v1878 = any(&v1874);
																								if v1878 {
																									v1889 = cne_r(v1875, splat(4294967295u32 as u32));
																									v1890 = and_r(v1874, v1889);
																									v1891 = any(&v1890);
																									if v1891 {
																										v1894 = b6_tape_flags(cx, fp.wrapping_add(52736), v1890[0], v1890[1], v1890[2], v1890[3], v1890[4], v1890[5], v1890[6], v1890[7], v411, v1875[0], v1875[1], v1875[2], v1875[3], v1875[4], v1875[5], v1875[6], v1875[7]);
																										v1897 = cne_r(and_r(v1894, splat(1u32 as u32)), splat(0u32 as u32));
																										v1898 = and_r(v1890, v1897);
																										v1899 = bsl_r(v1898, splat(if true { u32::MAX } else { 0 }), v1876);
																										v1900 = orr_r(v1877, v1898);
																										v1901 = bic_r(v1890, v1900);
																										v1902 = bic_r(v1901, v435);
																										v1903 = any(&v1902);
																										if v1903 {
																											v1906 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1902[0], v1902[1], v1902[2], v1902[3], v1902[4], v1902[5], v1902[6], v1902[7], v411, v1875[0], v1875[1], v1875[2], v1875[3], v1875[4], v1875[5], v1875[6], v1875[7], v1866[0], v1866[1], v1866[2], v1866[3], v1866[4], v1866[5], v1866[6], v1866[7]);
																											(v1874, v1875, v1876, v1877) = (v1902, v1906, v1899, v1900);
																											continue 'l245;
																										} else {
																											v1880 = v1899;
																											break 'b282;
																										}
																									} else {
																										v1880 = v1876;
																										break 'b282;
																									}
																								} else {
																									v1880 = v1876;
																									break 'b282;
																								}
																							}
																							v1881 = bic_r(v1862, v435);
																							v1885 = bsl_r(v1881, orr_r(v1864, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1880, splat(1)).0[r], vdupq_n_s32((((v1863 as u32) % 32) as i32))); r += 1; } R(_o) })), v1864);
																							v1886 = any(&v1881);
																							if v1886 {
																								v1909 = v1863.wrapping_add(1u32);
																								if v1886 {
																									if ((v1909 < 32u32)) {
																										(v1862, v1863, v1864) = (v1881, v1909, v1885);
																										continue 'l223;
																									} else {
																										v1869 = v1885;
																										break 'b224;
																									}
																								} else {
																									v1869 = v1885;
																									break 'b224;
																								}
																							} else {
																								v1869 = v1885;
																								break 'b224;
																							}
																						}
																					}
																				} else {
																					v1869 = splat(0u32 as u32);
																					break 'b224;
																				}
																			}
																			v1870 = bic_r(v1494, v435);
																			(v1516, v1517) = (v1870, v1869);
																			break 'b152;
																		} else {
																			if ((v1500 == 22u32)) {
																				'b247: {
																					v1917 = any(&v1494);
																					if v1917 {
																						(v1921, v1922, v1923) = (v1494, 0u32, splat(0u32 as u32));
																						'l246: loop {
																							v1924 = add_r(v431, splat(v1922 as u32));
																							v1925 = b8_tape_siblings_end(cx, fp.wrapping_add(52736), v1921[0], v1921[1], v1921[2], v1921[3], v1921[4], v1921[5], v1921[6], v1921[7], v411, v1924[0], v1924[1], v1924[2], v1924[3], v1924[4], v1924[5], v1924[6], v1924[7]);
																							v1926 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1921[0], v1921[1], v1921[2], v1921[3], v1921[4], v1921[5], v1921[6], v1921[7], v411, v1924[0], v1924[1], v1924[2], v1924[3], v1924[4], v1924[5], v1924[6], v1924[7], v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7]);
																							(v1933, v1934, v1935, v1936) = (v1921, v1926, splat(if false { u32::MAX } else { 0 }), v30);
																							'l265: loop {
																								'b307: {
																									v1937 = any(&v1933);
																									if v1937 {
																										v1948 = cne_r(v1934, splat(4294967295u32 as u32));
																										v1949 = and_r(v1933, v1948);
																										v1950 = any(&v1949);
																										if v1950 {
																											v1953 = b6_tape_flags(cx, fp.wrapping_add(52736), v1949[0], v1949[1], v1949[2], v1949[3], v1949[4], v1949[5], v1949[6], v1949[7], v411, v1934[0], v1934[1], v1934[2], v1934[3], v1934[4], v1934[5], v1934[6], v1934[7]);
																											v1956 = cne_r(and_r(v1953, splat(1u32 as u32)), splat(0u32 as u32));
																											v1957 = and_r(v1949, v1956);
																											v1958 = bsl_r(v1957, splat(if true { u32::MAX } else { 0 }), v1935);
																											v1959 = orr_r(v1936, v1957);
																											v1960 = bic_r(v1949, v1959);
																											v1961 = bic_r(v1960, v435);
																											v1962 = any(&v1961);
																											if v1962 {
																												v1965 = b7_tape_next_in(cx, fp.wrapping_add(52736), v1961[0], v1961[1], v1961[2], v1961[3], v1961[4], v1961[5], v1961[6], v1961[7], v411, v1934[0], v1934[1], v1934[2], v1934[3], v1934[4], v1934[5], v1934[6], v1934[7], v1925[0], v1925[1], v1925[2], v1925[3], v1925[4], v1925[5], v1925[6], v1925[7]);
																												(v1933, v1934, v1935, v1936) = (v1961, v1965, v1958, v1959);
																												continue 'l265;
																											} else {
																												v1939 = v1958;
																												break 'b307;
																											}
																										} else {
																											v1939 = v1935;
																											break 'b307;
																										}
																									} else {
																										v1939 = v1935;
																										break 'b307;
																									}
																								}
																								v1940 = bic_r(v1921, v435);
																								v1944 = bsl_r(v1940, orr_r(v1923, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v1939, splat(1)).0[r], vdupq_n_s32((((v1922 as u32) % 32) as i32))); r += 1; } R(_o) })), v1923);
																								v1945 = any(&v1940);
																								if v1945 {
																									v1968 = v1922.wrapping_add(1u32);
																									if v1945 {
																										if ((v1968 < 32u32)) {
																											(v1921, v1922, v1923) = (v1940, v1968, v1944);
																											continue 'l246;
																										} else {
																											v1928 = v1944;
																											break 'b247;
																										}
																									} else {
																										v1928 = v1944;
																										break 'b247;
																									}
																								} else {
																									v1928 = v1944;
																									break 'b247;
																								}
																							}
																						}
																					} else {
																						v1928 = splat(0u32 as u32);
																						break 'b247;
																					}
																				}
																				v1929 = bic_r(v1494, v435);
																				(v1516, v1517) = (v1929, v1928);
																				break 'b152;
																			} else {
																				'b249: {
																					v1919 = any(&v1494);
																					if v1919 {
																						(v1976, v1977, v1978) = (v1494, 0u32, splat(0u32 as u32));
																						'l248: loop {
																							'b286: {
																								v1979 = fla((fp as u64).wrapping_add(44800), 4);
																								v1981 = ((v1977 as u64)).wrapping_mul(4u64);
																								v2158 = v1981.wrapping_shl(5u64 as u32);
																								v1983 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800).wrapping_add((v2158 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v1985 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1983.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1987 = cne_r(v1985, splat(0u32 as u32));
																								v1988 = and_r(v1976, v1987);
																								v1989 = any(&v1988);
																								if v1989 {
																									v1996 = fla((fp as u64).wrapping_add(36608), 4);
																									v2160 = v1981.wrapping_shl(5u64 as u32);
																									v1998 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(36608).wrapping_add((v2160 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2001 = add64(splat64(v445 as u64), mul64(cat_w(v1998, R([vdupq_n_u32(0); 8])), splat64(24u64 as u64)));
																									(v2008, v2009, v2010, v2011) = (v1988, 0u32, splat(if false { u32::MAX } else { 0 }), v30);
																									'l285: loop {
																										'b332: {
																											v2012 = any(&v2008);
																											if v2012 {
																												v2022 = clt_r(splat(v2009 as u32), v1985);
																												v2023 = and_r(v2008, v2022);
																												v2024 = any(&v2023);
																												if v2024 {
																													v2027 = add64(v2001, splat64(8u64 as u64));
																													v2029 = ((v2009 as u64)).wrapping_mul(2u64);
																													v2031 = ld_u16((0u64.wrapping_add((v445 as u64)).wrapping_add(8u64).wrapping_add((v2029 as u64))) as *const u8, ix_on(v2023, v1998), 24);
																													v2032 = v2031;
																													v2034 = ceq_r(v2032, splat(v1501 as u32));
																													v2035 = and_r(v2023, v2034);
																													v2036 = bsl_r(v2035, splat(if true { u32::MAX } else { 0 }), v2010);
																													v2037 = orr_r(v2011, v2035);
																													v2038 = bic_r(v2023, v2037);
																													v2039 = bic_r(v2038, v435);
																													v2041 = cgt_r(v2032, splat(v1501 as u32));
																													v2042 = and_r(v2039, v2041);
																													v2043 = orr_r(v2037, v2042);
																													v2044 = bic_r(v2023, v2043);
																													v2045 = bic_r(v2044, v435);
																													v2046 = any(&v2045);
																													if v2046 {
																														v2049 = v2009.wrapping_add(1u32);
																														(v2008, v2009, v2010, v2011) = (v2045, v2049, v2036, v2043);
																														continue 'l285;
																													} else {
																														v2014 = v2036;
																														break 'b332;
																													}
																												} else {
																													v2014 = v2010;
																													break 'b332;
																												}
																											} else {
																												v2014 = v2010;
																												break 'b332;
																											}
																										}
																										v2015 = bic_r(v1988, v435);
																										v2019 = bsl_r(v2015, orr_r(v1978, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(and_r(v2014, splat(1)).0[r], vdupq_n_s32((((v1977 as u32) % 32) as i32))); r += 1; } R(_o) })), v1978);
																										v2004 = v2019;
																										break 'b286;
																									}
																								} else {
																									v2004 = v1978;
																									break 'b286;
																								}
																							}
																							v2005 = bic_r(v1976, v435);
																							v2006 = any(&v2005);
																							if v2006 {
																								v2052 = v1977.wrapping_add(1u32);
																								if v2006 {
																									if ((v2052 < 32u32)) {
																										(v1976, v1977, v1978) = (v2005, v2052, v2004);
																										continue 'l248;
																									} else {
																										v1991 = v2004;
																										break 'b249;
																									}
																								} else {
																									v1991 = v2004;
																									break 'b249;
																								}
																							} else {
																								v1991 = v2004;
																								break 'b249;
																							}
																						}
																					} else {
																						v1991 = splat(0u32 as u32);
																						break 'b249;
																					}
																				}
																				v1992 = bic_r(v1494, v435);
																				(v1516, v1517) = (v1992, v1991);
																				break 'b152;
																			}
																		}
																	}
																}
															}
														}
													}
												}
												'b177: {
													v1518 = any(&v1516);
													if v1518 {
														v2061 = v1495.wrapping_mul(v73).wrapping_add(v422);
														stj_u32(v1516, v1517, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((v2061 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_sub((v422 as u64)))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
														break 'b177;
													} else {
														break 'b177;
													}
												}
												v1509 = bic_r(v1494, v435);
												v1510 = any(&v1509);
												if v1510 {
													v2069 = v1495.wrapping_add(1u32);
													if v1510 {
														if ((v2069 < v71)) {
															(v1494, v1495) = (v1509, v2069);
															continue 'l121;
														} else {
															return;
														}
													} else {
														return;
													}
												} else {
													return;
												}
											}
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				} else {
					return;
				}
			}
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn label_leaves_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 0 + 136192);
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		fill(fp, argv, &[(0, 0, 8, true, true), (9, 4352, 8, true, true)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_label_leaves_f(cx);
		} else {
			b0_label_leaves_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
