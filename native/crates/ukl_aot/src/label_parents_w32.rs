//! `label_parents` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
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

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b1_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a0_8: uint32x4_t, a0_9: uint32x4_t, a0_10: uint32x4_t, a0_11: uint32x4_t, a0_12: uint32x4_t, a0_13: uint32x4_t, a0_14: uint32x4_t, a0_15: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a1_4: uint32x4_t, a1_5: uint32x4_t, a1_6: uint32x4_t, a1_7: uint32x4_t, a1_8: uint32x4_t, a1_9: uint32x4_t, a1_10: uint32x4_t, a1_11: uint32x4_t, a1_12: uint32x4_t, a1_13: uint32x4_t, a1_14: uint32x4_t, a1_15: uint32x4_t, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7, a0_8, a0_9, a0_10, a0_11, a0_12, a0_13, a0_14, a0_15]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3, a1_4, a1_5, a1_6, a1_7, a1_8, a1_9, a1_10, a1_11, a1_12, a1_13, a1_14, a1_15]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: R<8>;
	let mut v38: u32;
	let mut v40: R<8>;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: R<8>;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: R<16>;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v90: R<16>;
	let mut v91: R<16>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: bool;
	let mut v105: R<8>;
	let mut v103: R<8>;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v114: bool;
	let mut v117: R<16>;
	let mut v107: R<8>;
	let mut v127: R<8>;
	let mut v125: R<8>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v131: bool;
	let mut v140: R<8>;
	let mut v138: R<8>;
	let mut v141: R<8>;
	let mut v142: R<16>;
	let mut v144: R<16>;
	let mut v148: R<8>;
	let mut v149: R<16>;
	let mut v152: R<16>;
	let mut v154: u64;
	let mut v156: R<8>;
	let mut v159: R<16>;
	let mut v163: R<8>;
	let mut v164: R<16>;
	let mut v167: R<16>;
	let mut v169: R<8>;
	let mut v171: bool;
	let mut v180: R<8>;
	let mut v178: R<8>;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: bool;
	let mut v197: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: R<16>;
	let mut v204: R<16>;
	let mut v207: R<8>;
	let mut v220: R<16>;
	let mut v209: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: R<16>;
	let mut v216: R<16>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v223: R<8>;
	let mut v233: R<16>;
	let mut v244: R<8>;
	let mut v245: R<16>;
	let mut v235: R<8>;
	let mut v237: R<8>;
	let mut v240: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v251: bool;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v253: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v270: R<16>;
	let mut v271: R<16>;
	let mut v274: R<16>;
	let mut v276: R<16>;
	let mut v278: R<16>;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v309: R<8>;
	let mut v307: R<8>;
	let mut v311: u32;
	let mut v313: R<8>;
	let mut v316: R<8>;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v322: R<16>;
	let mut v326: R<16>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v329: R<8>;
	let mut v331: R<8>;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v340: R<16>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v349: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v47 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v48 = mul_r(v42, v47);
		v53 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v54 = add_r(v48, v53);
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v64 = sub_r(v62, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v105 = splat(16u32 as u32);
					break 'b8;
				} else {
					v103 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v105 = v103;
					break 'b8;
				}
			}
			v107 = add_r(v54, mul_r(v68, v105));
			v73 = v107;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v90 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 8])))), v10);
		v91 = and_r(v90, v82);
		v93 = eq64(v91, v82);
		v94 = and_r(v10, v93);
		v95 = bic_r(v10, v93);
		v96 = any(&v94);
		if v96 {
			'b12: {
				v110 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v111 = 44u32.wrapping_add(v110);
				v112 = (v111 == 12u32);
				v114 = v112;
				if v114 {
					v127 = splat(16u32 as u32);
					break 'b12;
				} else {
					v125 = lda_u32(add64(a1, splat64((((v111.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v94);
					v127 = v125;
					break 'b12;
				}
			}
			'b15: {
				v128 = 60u32.wrapping_add(v110);
				v129 = (v128 == 12u32);
				v131 = v129;
				if v131 {
					v140 = splat(16u32 as u32);
					break 'b15;
				} else {
					v138 = lda_u32(add64(a1, splat64((((v128.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v94);
					v140 = v138;
					break 'b15;
				}
			}
			'b18: {
				v141 = mul_r(v42, splat(4u32 as u32));
				v142 = cat_w(v140, R([vdupq_n_u32(0); 8]));
				v144 = add64(v142, cat_w(v141, R([vdupq_n_u32(0); 8])));
				if v96 {
					v148 = lda_u32(add64(a0, v144), v94);
					v149 = cat_w(v148, R([vdupq_n_u32(0); 8]));
					v152 = v149;
					break 'b18;
				} else {
					v152 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v154 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v156 = lo::<8, 16>(and_r(v152, splat64(v154 as u64)));
				v159 = add64(v142, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v96 {
					v163 = lda_u32(add64(a0, v159), v94);
					v164 = cat_w(v163, R([vdupq_n_u32(0); 8]));
					v167 = v164;
					break 'b21;
				} else {
					v167 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v169 = lo::<8, 16>(and_r(v167, splat64(v154 as u64)));
				v171 = false;
				if v171 {
					v180 = splat(16u32 as u32);
					break 'b24;
				} else {
					v178 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v94);
					v180 = v178;
					break 'b24;
				}
			}
			'b29: {
				v183 = sub_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v180, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v141);
				v185 = clt_r(splat(4u32 as u32), v183);
				v186 = bic_r(v94, v185);
				v187 = bsl_r(v186, v183, splat(4u32 as u32));
				v189 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v191 = ceq_r(v189, splat(0u32 as u32));
				v192 = bic_r(v94, v191);
				v193 = any(&v192);
				if v193 {
					'b32: {
						v197 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v189, splat(1u32 as u32))));
						v199 = clt_r(v197, v169);
						v200 = bic_r(v192, v199);
						v201 = bsl_r(v200, v169, v197);
						v202 = cat_w(v127, R([vdupq_n_u32(0); 8]));
						v204 = add64(v202, cat_w(v201, R([vdupq_n_u32(0); 8])));
						if v193 {
							if v193 {
								v227 = lda_u16(add64(a0, v204), v192);
								v228 = cat_w(v227, R([vdupq_n_u32(0); 8]));
								v220 = v228;
								break 'b32;
							} else {
								v220 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v220 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v223 = bsl_r(v192, (lo::<8, 16>(and_r(v220, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v207 = v223;
					break 'b29;
				} else {
					v207 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v209 = add_r(v156, mul_r(splat(2u32 as u32), v189));
				v211 = clt_r(v209, v169);
				v212 = bic_r(v94, v211);
				v213 = bsl_r(v212, v169, v209);
				v214 = cat_w(v127, R([vdupq_n_u32(0); 8]));
				v216 = add64(v214, cat_w(v213, R([vdupq_n_u32(0); 8])));
				if v96 {
					if v96 {
						v244 = lda_u16(add64(a0, v216), v94);
						v245 = cat_w(v244, R([vdupq_n_u32(0); 8]));
						v233 = v245;
						break 'b37;
					} else {
						v233 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v233 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v235 = lo::<8, 16>(and_r(v233, splat64(65535u64 as u64)));
			v237 = add_r(v156, mul_r(splat(2u32 as u32), v187));
			v240 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v248, v249, v250) = (v94, v207, v207);
			'l38: loop {
				'b43: {
					v251 = any(&v248);
					if v251 {
						v256 = clt_r(v249, v235);
						v257 = and_r(v248, v256);
						v258 = any(&v257);
						if v258 {
							v261 = add_r(v237, v249);
							v263 = clt_r(v261, v169);
							v264 = bic_r(v257, v263);
							v270 = lda_u64(add64(a0, add64(v214, cat_w(bsl_r(v264, v169, v261), R([vdupq_n_u32(0); 8])))), v257);
							v271 = orr_r(v270, splat64(9259542123273814144u64 as u64));
							v274 = sub64(v271, and_r(v240, splat64(((!9259542123273814144u64)) as u64)));
							v276 = and_r(mvn_r(v270), v240);
							v278 = mvn_r(eor_r(v270, v240));
							v282 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v276, and_r(v278, mvn_r(v274))));
							v283 = sub_r(v235, v249);
							v285 = cge_r(v283, splat(8u32 as u32));
							v286 = bic_r(v257, v285);
							v292 = bsl_w(v286, and_r(v282, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v283), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v282);
							v293 = { let w0 = l64(v292); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v296 = bsl_r(v257, add_r(v250, (lo::<8, 16>(v293))), v250);
							if v258 {
								v299 = add_r(v249, splat(8u32 as u32));
								(v248, v249, v250) = (v257, v299, v296);
								continue 'l38;
							} else {
								v253 = v296;
								break 'b43;
							}
						} else {
							v253 = v250;
							break 'b43;
						}
					} else {
						v253 = v250;
						break 'b43;
					}
				}
				'b48: {
					if v171 {
						v309 = splat(16u32 as u32);
						break 'b48;
					} else {
						v307 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v94);
						v309 = v307;
						break 'b48;
					}
				}
				'b53: {
					v311 = (v110.wrapping_add(16u32) & 31u32);
					v313 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v309.0[r], vdupq_n_s32(-(((v311 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
					v316 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v187, splat(1u32 as u32))));
					v318 = clt_r(v316, v169);
					v319 = bic_r(v94, v318);
					v322 = add64(v214, cat_w(bsl_r(v319, v169, v316), R([vdupq_n_u32(0); 8])));
					if v96 {
						if v96 {
							v353 = lda_u16(add64(a0, v322), v94);
							v354 = cat_w(v353, R([vdupq_n_u32(0); 8]));
							v326 = v354;
							break 'b53;
						} else {
							v326 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v326 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v329 = add_r(v237, (lo::<8, 16>(and_r(v326, splat64(65535u64 as u64)))));
				v331 = add_r(v329, mul_r(v253, v313));
				v333 = clt_r(v331, v169);
				v334 = bic_r(v94, v333);
				v340 = lda_u64(add64(a0, add64(v214, cat_w(bsl_r(v334, v169, v331), R([vdupq_n_u32(0); 8])))), v94);
				v342 = cge_r(v313, splat(8u32 as u32));
				v343 = bic_r(v94, v342);
				v349 = and_r(v340, bsl_w(v343, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v313, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v117 = v349;
				break 'b11;
			}
		} else {
			v117 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v95, v91, v117);
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b2_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v53: u32;
	let mut v54: R<8>;
	let mut v73: R<8>;
	let mut v62: u32;
	let mut v64: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v70: u32;
	let mut v75: R<8>;
	let mut v76: R<8>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<8>;
	let mut v85: R<16>;
	let mut v90: R<16>;
	let mut v91: R<16>;
	let mut v93: R<8>;
	let mut v94: R<8>;
	let mut v95: R<8>;
	let mut v96: bool;
	let mut v105: u32;
	let mut v103: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v114: bool;
	let mut v117: R<16>;
	let mut v107: R<8>;
	let mut v127: u32;
	let mut v125: u32;
	let mut v128: u32;
	let mut v129: bool;
	let mut v131: bool;
	let mut v140: u32;
	let mut v138: u32;
	let mut v141: R<8>;
	let mut v142: u64;
	let mut v144: R<16>;
	let mut v148: R<8>;
	let mut v149: R<16>;
	let mut v152: R<16>;
	let mut v154: u64;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v159: R<16>;
	let mut v163: R<8>;
	let mut v164: R<16>;
	let mut v167: R<16>;
	let mut v169: R<8>;
	let mut v171: bool;
	let mut v180: u32;
	let mut v178: u32;
	let mut v183: R<8>;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: bool;
	let mut v197: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v201: R<8>;
	let mut v202: u64;
	let mut v204: R<16>;
	let mut v207: R<8>;
	let mut v220: R<16>;
	let mut v209: R<8>;
	let mut v211: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v214: u64;
	let mut v216: R<16>;
	let mut v227: R<8>;
	let mut v228: R<16>;
	let mut v223: R<8>;
	let mut v233: R<16>;
	let mut v244: R<8>;
	let mut v245: R<16>;
	let mut v235: R<8>;
	let mut v237: R<8>;
	let mut v240: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v250: R<8>;
	let mut v251: bool;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: bool;
	let mut v253: R<8>;
	let mut v261: R<8>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v270: R<16>;
	let mut v271: R<16>;
	let mut v274: R<16>;
	let mut v276: R<16>;
	let mut v278: R<16>;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v285: R<8>;
	let mut v286: R<8>;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v309: u32;
	let mut v307: u32;
	let mut v313: u32;
	let mut v316: R<8>;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v320: R<8>;
	let mut v322: R<16>;
	let mut v326: R<16>;
	let mut v353: R<8>;
	let mut v354: R<16>;
	let mut v329: R<8>;
	let mut v331: R<8>;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: R<8>;
	let mut v340: R<16>;
	let mut v342: R<8>;
	let mut v343: R<8>;
	let mut v349: R<16>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v47 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v48 = mul_r(v42, splat(v47 as u32));
		v53 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v54 = add_r(v48, splat(v53 as u32));
		if ((v41 == 0u32)) {
			v73 = v54;
			break 'b3;
		} else {
			'b8: {
				v62 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v64 = sub_r(splat(v62 as u32), ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v105 = 16u32;
					break 'b8;
				} else {
					v103 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = v103;
					break 'b8;
				}
			}
			v107 = add_r(v54, mul_r(v68, splat(v105 as u32)));
			v73 = v107;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v85 = cat_w(v73, R([vdupq_n_u32(0); 8]));
		v90 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 8])))), v10);
		v91 = and_r(v90, splat64(v82 as u64));
		v93 = eq64(v91, splat64(v82 as u64));
		v94 = and_r(v10, v93);
		v95 = bic_r(v10, v93);
		v96 = any(&v94);
		if v96 {
			'b12: {
				v110 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v111 = 44u32.wrapping_add(v110);
				v112 = (v111 == 12u32);
				v114 = v112;
				if v114 {
					v127 = 16u32;
					break 'b12;
				} else {
					v125 = (((a1.wrapping_add((((v111.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = v125;
					break 'b12;
				}
			}
			'b15: {
				v128 = 60u32.wrapping_add(v110);
				v129 = (v128 == 12u32);
				v131 = v129;
				if v131 {
					v140 = 16u32;
					break 'b15;
				} else {
					v138 = (((a1.wrapping_add((((v128.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v140 = v138;
					break 'b15;
				}
			}
			'b18: {
				v141 = mul_r(v42, splat(4u32 as u32));
				v142 = (v140 as u64);
				v144 = add64(splat64(v142 as u64), cat_w(v141, R([vdupq_n_u32(0); 8])));
				if v96 {
					v148 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v94, v141), 1);
					v149 = cat_w(v148, R([vdupq_n_u32(0); 8]));
					v152 = v149;
					break 'b18;
				} else {
					v152 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v154 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v156 = lo::<8, 16>(and_r(v152, splat64(v154 as u64)));
				v157 = add_r(v141, splat(4u32 as u32));
				v159 = add64(splat64(v142 as u64), cat_w(v157, R([vdupq_n_u32(0); 8])));
				if v96 {
					v163 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v94, v157), 1);
					v164 = cat_w(v163, R([vdupq_n_u32(0); 8]));
					v167 = v164;
					break 'b21;
				} else {
					v167 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v169 = lo::<8, 16>(and_r(v167, splat64(v154 as u64)));
				v171 = false;
				if v171 {
					v180 = 16u32;
					break 'b24;
				} else {
					v178 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v180 = v178;
					break 'b24;
				}
			}
			'b29: {
				v183 = sub_r(splat(v180.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v141);
				v185 = clt_r(splat(4u32 as u32), v183);
				v186 = bic_r(v94, v185);
				v187 = bsl_r(v186, v183, splat(4u32 as u32));
				v189 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v191 = ceq_r(v189, splat(0u32 as u32));
				v192 = bic_r(v94, v191);
				v193 = any(&v192);
				if v193 {
					'b32: {
						v197 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v189, splat(1u32 as u32))));
						v199 = clt_r(v197, v169);
						v200 = bic_r(v192, v199);
						v201 = bsl_r(v200, v169, v197);
						v202 = (v127 as u64);
						v204 = add64(splat64(v202 as u64), cat_w(v201, R([vdupq_n_u32(0); 8])));
						if v193 {
							if v193 {
								v227 = ld_u16((0u64.wrapping_add((v202 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v192, v201), 1);
								v228 = cat_w(v227, R([vdupq_n_u32(0); 8]));
								v220 = v228;
								break 'b32;
							} else {
								v220 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v220 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v223 = bsl_r(v192, (lo::<8, 16>(and_r(v220, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v207 = v223;
					break 'b29;
				} else {
					v207 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v209 = add_r(v156, mul_r(splat(2u32 as u32), v189));
				v211 = clt_r(v209, v169);
				v212 = bic_r(v94, v211);
				v213 = bsl_r(v212, v169, v209);
				v214 = (v127 as u64);
				v216 = add64(splat64(v214 as u64), cat_w(v213, R([vdupq_n_u32(0); 8])));
				if v96 {
					if v96 {
						v244 = ld_u16((0u64.wrapping_add((v214 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v94, v213), 1);
						v245 = cat_w(v244, R([vdupq_n_u32(0); 8]));
						v233 = v245;
						break 'b37;
					} else {
						v233 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v233 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v235 = lo::<8, 16>(and_r(v233, splat64(65535u64 as u64)));
			v237 = add_r(v156, mul_r(splat(2u32 as u32), v187));
			v240 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v248, v249, v250) = (v94, v207, v207);
			'l38: loop {
				'b43: {
					v251 = any(&v248);
					if v251 {
						v256 = clt_r(v249, v235);
						v257 = and_r(v248, v256);
						v258 = any(&v257);
						if v258 {
							v261 = add_r(v237, v249);
							v263 = clt_r(v261, v169);
							v264 = bic_r(v257, v263);
							v265 = bsl_r(v264, v169, v261);
							v270 = ld_u64((0u64.wrapping_add((v214 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v257, v265), 1);
							v271 = orr_r(v270, splat64(9259542123273814144u64 as u64));
							v274 = sub64(v271, and_r(v240, splat64(((!9259542123273814144u64)) as u64)));
							v276 = and_r(mvn_r(v270), v240);
							v278 = mvn_r(eor_r(v270, v240));
							v282 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v276, and_r(v278, mvn_r(v274))));
							v283 = sub_r(v235, v249);
							v285 = cge_r(v283, splat(8u32 as u32));
							v286 = bic_r(v257, v285);
							v292 = bsl_w(v286, and_r(v282, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v283), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v282);
							v293 = { let w0 = l64(v292); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v296 = bsl_r(v257, add_r(v250, (lo::<8, 16>(v293))), v250);
							if v258 {
								v299 = add_r(v249, splat(8u32 as u32));
								(v248, v249, v250) = (v257, v299, v296);
								continue 'l38;
							} else {
								v253 = v296;
								break 'b43;
							}
						} else {
							v253 = v250;
							break 'b43;
						}
					} else {
						v253 = v250;
						break 'b43;
					}
				}
				'b48: {
					if v171 {
						v309 = 16u32;
						break 'b48;
					} else {
						v307 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v309 = v307;
						break 'b48;
					}
				}
				'b53: {
					v313 = (v309.wrapping_shr(((v110.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v316 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v187, splat(1u32 as u32))));
					v318 = clt_r(v316, v169);
					v319 = bic_r(v94, v318);
					v320 = bsl_r(v319, v169, v316);
					v322 = add64(splat64(v214 as u64), cat_w(v320, R([vdupq_n_u32(0); 8])));
					if v96 {
						if v96 {
							v353 = ld_u16((0u64.wrapping_add((v214 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v94, v320), 1);
							v354 = cat_w(v353, R([vdupq_n_u32(0); 8]));
							v326 = v354;
							break 'b53;
						} else {
							v326 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v326 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v329 = add_r(v237, (lo::<8, 16>(and_r(v326, splat64(65535u64 as u64)))));
				v331 = add_r(v329, mul_r(v253, splat(v313 as u32)));
				v333 = clt_r(v331, v169);
				v334 = bic_r(v94, v333);
				v335 = bsl_r(v334, v169, v331);
				v340 = ld_u64((0u64.wrapping_add((v214 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v94, v335), 1);
				v342 = splat(if ((v313 >= 8u32)) { u32::MAX } else { 0 });
				v343 = bic_r(v94, v342);
				v349 = and_r(v340, bsl_w(v343, splat64(1u64.wrapping_shl(((v313.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
				v117 = v349;
				break 'b11;
			}
		} else {
			v117 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v95, v91, v117);
}

/// `label_parents`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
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
	let mut v31: u64;
	let mut v32: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<8>;
	let mut v90: u32;
	let mut v91: R<8>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v138: R<8>;
	let mut v139: R<8>;
	let mut v140: R<8>;
	let mut v141: bool;
	let mut v185: R<8>;
	let mut v186: R<8>;
	let mut v187: bool;
	let mut v191: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v201: R<8>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v145: R<16>;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v165: R<8>;
	let mut v166: R<8>;
	let mut v171: R<8>;
	let mut v173: R<8>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u32;
	let mut v179: R<8>;
	let mut v180: R<8>;
	let mut v181: bool;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u64;
	let mut v216: R<8>;
	let mut v217: u64;
	let mut v218: R<8>;
	let mut v221: R<16>;
	let mut v225: R<16>;
	let mut v223: bool;
	let mut v226: R<8>;
	let mut v228: R<16>;
	let mut v229: u32;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: bool;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: R<8>;
	let mut v240: R<8>;
	let mut v241: bool;
	let mut v439: R<8>;
	let mut v245: u64;
	let mut v246: u64;
	let mut v248: u32;
	let mut v251: R<16>;
	let mut v252: R<8>;
	let mut v255: R<8>;
	let mut v256: R<16>;
	let mut v444: u32;
	let mut v257: R<8>;
	let mut v260: R<16>;
	let mut v262: bool;
	let mut v264: u64;
	let mut v266: u32;
	let mut v268: R<8>;
	let mut v269: R<8>;
	let mut v270: bool;
	let mut v274: u64;
	let mut v275: u64;
	let mut v277: u32;
	let mut v280: R<16>;
	let mut v281: R<8>;
	let mut v284: R<8>;
	let mut v285: R<16>;
	let mut v286: R<8>;
	let mut v289: R<16>;
	let mut v291: bool;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<8>;
	let mut v298: R<8>;
	let mut v299: bool;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: u32;
	let mut v309: R<16>;
	let mut v310: R<8>;
	let mut v313: R<8>;
	let mut v314: R<16>;
	let mut v315: R<8>;
	let mut v318: R<16>;
	let mut v320: bool;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<8>;
	let mut v327: R<8>;
	let mut v328: bool;
	let mut v332: u64;
	let mut v333: u64;
	let mut v335: u32;
	let mut v338: R<16>;
	let mut v339: R<8>;
	let mut v342: R<8>;
	let mut v343: R<16>;
	let mut v344: R<8>;
	let mut v347: R<16>;
	let mut v349: bool;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<8>;
	let mut v356: R<8>;
	let mut v357: bool;
	let mut v361: u64;
	let mut v362: u64;
	let mut v364: u32;
	let mut v367: R<16>;
	let mut v368: R<8>;
	let mut v371: R<8>;
	let mut v372: R<16>;
	let mut v373: R<8>;
	let mut v376: R<16>;
	let mut v378: bool;
	let mut v380: u64;
	let mut v382: u32;
	let mut v384: R<8>;
	let mut v385: R<8>;
	let mut v386: bool;
	let mut v390: u64;
	let mut v391: u64;
	let mut v393: u32;
	let mut v396: R<16>;
	let mut v397: R<8>;
	let mut v400: R<8>;
	let mut v401: R<16>;
	let mut v402: R<8>;
	let mut v405: R<16>;
	let mut v407: bool;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<8>;
	let mut v414: R<8>;
	let mut v415: bool;
	let mut v419: u64;
	let mut v420: u64;
	let mut v422: u32;
	let mut v425: R<16>;
	let mut v426: R<8>;
	let mut v429: R<8>;
	let mut v430: R<16>;
	let mut v431: R<8>;
	let mut v434: R<16>;
	let mut v436: R<16>;
	'b5: {
		v12 = k;
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as u64);
		v16 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v50 = 0u64;
		v56 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (fp as u64).wrapping_add(12032);
	v93 = (fp as u64).wrapping_add(31744);
	(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v93.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v93.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v93.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v93.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v112 = (fp as u64).wrapping_add(17152);
	v114 = (fp as u64).wrapping_add(27136);
	v116 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v93 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v120 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v124 = v13.wrapping_add(((((v120 & ((!63u64)))) as u64)));
	v125 = (fp as u64).wrapping_add(32768);
	v126 = v125.wrapping_add(0u64);
	v127 = v116.wrapping_add(0u64);
	core::ptr::copy((v127 as u64) as *const u8, (v126 as u64) as *mut u8, 72);
	(((v125.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v124);
	v131 = (fp as u64).wrapping_add(14592);
	core::ptr::copy((v125 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v138, v139, v140) = (v12, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v185 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v186 = and_r(v138, v185);
					v187 = any(&v186);
					if v187 {
						v191 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v196 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v186, v191), 136);
						v197 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v196.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v201 = cle_r(add_r(v197, mul_r(splat(2u32 as u32), v191)), v89);
						v202 = and_r(v186, v201);
						v203 = bic_r(v186, v201);
						v204 = bsl_r(v202, v191, v140);
						v205 = bsl_r(v203, v191, v139);
						(v138, v139, v140) = (v186, v205, v204);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v145 = add64(splat64(v13 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v147 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v12, v140), 136);
				v148 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v147.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v150 = add_r(v148, mul_r(splat(2u32 as u32), v140));
				v152 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v12, v140), 136);
				v153 = sub_r(v89, v150);
				v154 = cge_r(v89, v150);
				v155 = clt_r(v89, splat(v58 as u32));
				v156 = and_r(v154, v155);
				v157 = mul_r(v153, splat(32u32 as u32));
				v161 = ceq_r(and_r(v156, clt_r(v157, v152)), R([vdupq_n_u32(0); 8]));
				v162 = bic_r(v12, v161);
				v165 = cle_r(add_r(v157, splat(32u32 as u32)), v152);
				v166 = bic_r(v162, v165);
				v171 = bsl_r(v162, bsl_r(v166, sub_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v152, v157).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v173 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v12, v140), 136);
				v174 = v92.wrapping_add(64u64);
				v175 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (((v175.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ceq_r(splat(v177 as u32), v173);
				v180 = and_r(v12, v179);
				v181 = any(&v180);
				if v181 {
					v208 = (((v92 as u64)) as *const u64).read_unaligned();
					v209 = (((v174 as u64)) as *const u64).read_unaligned();
					v211 = (((v209.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v213 = v208.wrapping_sub(((v211 as u64)));
					(v216, v217) = (v180, v213);
					break 'b20;
				} else {
					(v216, v217) = (v30, v50);
					break 'b20;
				}
			}
			'b23: {
				v218 = bic_r(v12, v216);
				if ((v177 == 0u32)) {
					v221 = bsl_w(v218, splat64(0u64 as u64), splat64(v217 as u64));
					v225 = v221;
					break 'b23;
				} else {
					v223 = any(&v218);
					if v223 {
						'b31: {
							v235 = (((v174 as u64)) as *const u64).read_unaligned();
							v237 = (((v235.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v239 = ceq_r(splat(v237 as u32), v173);
							v240 = and_r(v218, v239);
							v241 = any(&v240);
							if v241 {
								v245 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v246 = (((v174 as u64)) as *const u64).read_unaligned();
								v248 = (((v246.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v251 = bsl_w(v240, splat64(v245.wrapping_sub(((v248 as u64))) as u64), splat64(v217 as u64));
								v252 = orr_r(v216, v240);
								(v255, v256) = (v252, v251);
								break 'b31;
							} else {
								(v255, v256) = (v216, splat64(v217 as u64));
								break 'b31;
							}
						}
						v257 = bic_r(v218, v255);
						if ((v237 == 0u32)) {
							v260 = bsl_w(v257, splat64(0u64 as u64), v256);
							v225 = v260;
							break 'b23;
						} else {
							v262 = any(&v257);
							if v262 {
								'b38: {
									v264 = (((v174 as u64)) as *const u64).read_unaligned();
									v266 = (((v264.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v268 = ceq_r(splat(v266 as u32), v173);
									v269 = and_r(v257, v268);
									v270 = any(&v269);
									if v270 {
										v274 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v275 = (((v174 as u64)) as *const u64).read_unaligned();
										v277 = (((v275.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v280 = bsl_w(v269, splat64(v274.wrapping_sub(((v277 as u64))) as u64), v256);
										v281 = orr_r(v255, v269);
										(v284, v285) = (v281, v280);
										break 'b38;
									} else {
										(v284, v285) = (v255, v256);
										break 'b38;
									}
								}
								v286 = bic_r(v257, v284);
								if ((v266 == 0u32)) {
									v289 = bsl_w(v286, splat64(0u64 as u64), v285);
									v225 = v289;
									break 'b23;
								} else {
									v291 = any(&v286);
									if v291 {
										'b45: {
											v293 = (((v174 as u64)) as *const u64).read_unaligned();
											v295 = (((v293.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v297 = ceq_r(splat(v295 as u32), v173);
											v298 = and_r(v286, v297);
											v299 = any(&v298);
											if v299 {
												v303 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v304 = (((v174 as u64)) as *const u64).read_unaligned();
												v306 = (((v304.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v309 = bsl_w(v298, splat64(v303.wrapping_sub(((v306 as u64))) as u64), v285);
												v310 = orr_r(v284, v298);
												(v313, v314) = (v310, v309);
												break 'b45;
											} else {
												(v313, v314) = (v284, v285);
												break 'b45;
											}
										}
										v315 = bic_r(v286, v313);
										if ((v295 == 0u32)) {
											v318 = bsl_w(v315, splat64(0u64 as u64), v314);
											v225 = v318;
											break 'b23;
										} else {
											v320 = any(&v315);
											if v320 {
												'b52: {
													v322 = (((v174 as u64)) as *const u64).read_unaligned();
													v324 = (((v322.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v326 = ceq_r(splat(v324 as u32), v173);
													v327 = and_r(v315, v326);
													v328 = any(&v327);
													if v328 {
														v332 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v333 = (((v174 as u64)) as *const u64).read_unaligned();
														v335 = (((v333.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v338 = bsl_w(v327, splat64(v332.wrapping_sub(((v335 as u64))) as u64), v314);
														v339 = orr_r(v313, v327);
														(v342, v343) = (v339, v338);
														break 'b52;
													} else {
														(v342, v343) = (v313, v314);
														break 'b52;
													}
												}
												v344 = bic_r(v315, v342);
												if ((v324 == 0u32)) {
													v347 = bsl_w(v344, splat64(0u64 as u64), v343);
													v225 = v347;
													break 'b23;
												} else {
													v349 = any(&v344);
													if v349 {
														'b59: {
															v351 = (((v174 as u64)) as *const u64).read_unaligned();
															v353 = (((v351.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v355 = ceq_r(splat(v353 as u32), v173);
															v356 = and_r(v344, v355);
															v357 = any(&v356);
															if v357 {
																v361 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v362 = (((v174 as u64)) as *const u64).read_unaligned();
																v364 = (((v362.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v367 = bsl_w(v356, splat64(v361.wrapping_sub(((v364 as u64))) as u64), v343);
																v368 = orr_r(v342, v356);
																(v371, v372) = (v368, v367);
																break 'b59;
															} else {
																(v371, v372) = (v342, v343);
																break 'b59;
															}
														}
														v373 = bic_r(v344, v371);
														if ((v353 == 0u32)) {
															v376 = bsl_w(v373, splat64(0u64 as u64), v372);
															v225 = v376;
															break 'b23;
														} else {
															v378 = any(&v373);
															if v378 {
																'b66: {
																	v380 = (((v174 as u64)) as *const u64).read_unaligned();
																	v382 = (((v380.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v384 = ceq_r(splat(v382 as u32), v173);
																	v385 = and_r(v373, v384);
																	v386 = any(&v385);
																	if v386 {
																		v390 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v391 = (((v174 as u64)) as *const u64).read_unaligned();
																		v393 = (((v391.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v396 = bsl_w(v385, splat64(v390.wrapping_sub(((v393 as u64))) as u64), v372);
																		v397 = orr_r(v371, v385);
																		(v400, v401) = (v397, v396);
																		break 'b66;
																	} else {
																		(v400, v401) = (v371, v372);
																		break 'b66;
																	}
																}
																v402 = bic_r(v373, v400);
																if ((v382 == 0u32)) {
																	v405 = bsl_w(v402, splat64(0u64 as u64), v401);
																	v225 = v405;
																	break 'b23;
																} else {
																	v407 = any(&v402);
																	if v407 {
																		'b73: {
																			v409 = (((v174 as u64)) as *const u64).read_unaligned();
																			v411 = (((v409.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v413 = ceq_r(splat(v411 as u32), v173);
																			v414 = and_r(v402, v413);
																			v415 = any(&v414);
																			if v415 {
																				v419 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v420 = (((v174 as u64)) as *const u64).read_unaligned();
																				v422 = (((v420.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v425 = bsl_w(v414, splat64(v419.wrapping_sub(((v422 as u64))) as u64), v401);
																				v426 = orr_r(v400, v414);
																				(v429, v430) = (v426, v425);
																				break 'b73;
																			} else {
																				(v429, v430) = (v400, v401);
																				break 'b73;
																			}
																		}
																		v431 = bic_r(v402, v429);
																		if ((v411 == 0u32)) {
																			v434 = bsl_w(v431, splat64(0u64 as u64), v430);
																			v225 = v434;
																			break 'b23;
																		} else {
																			v436 = bsl_w(v431, splat64(0u64 as u64), v430);
																			v225 = v436;
																			break 'b23;
																		}
																	} else {
																		v225 = v401;
																		break 'b23;
																	}
																}
															} else {
																v225 = v372;
																break 'b23;
															}
														}
													} else {
														v225 = v343;
														break 'b23;
													}
												}
											} else {
												v225 = v314;
												break 'b23;
											}
										}
									} else {
										v225 = v285;
										break 'b23;
									}
								}
							} else {
								v225 = v256;
								break 'b23;
							}
						}
					} else {
						v225 = splat64(v217 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v226 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v12, v140), 136);
				v228 = add64(v225, cat_w(v226, R([vdupq_n_u32(0); 8])));
				v229 = v90.wrapping_mul(64u32);
				v231 = ceq_r(v91, splat(0u32 as u32));
				v232 = and_r(v12, v231);
				v233 = any(&v232);
				if v233 {
					{ let mut b = bits(&v232); if b != 0 { let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<8>).write_unaligned(v12);
			(st.add(144) as *mut u32).write_unaligned(v56);
			(st.add(160) as *mut u64).write_unaligned(v92);
			(st.add(176) as *mut R<16>).write_unaligned(v145);
			(st.add(432) as *mut R<8>).write_unaligned(v150);
			(st.add(560) as *mut R<8>).write_unaligned(v155);
			(st.add(688) as *mut R<8>).write_unaligned(v157);
			(st.add(816) as *mut R<8>).write_unaligned(v171);
			(st.add(944) as *mut u64).write_unaligned(v174);
			(st.add(960) as *mut R<16>).write_unaligned(v228);
			(st.add(1216) as *mut u32).write_unaligned(v229);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(442, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v145: R<16>;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v157: R<8>;
	let mut v171: R<8>;
	let mut v174: u64;
	let mut v228: R<16>;
	let mut v229: u32;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v444: u32;
	let mut v445: R<8>;
	let mut v448: R<8>;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: bool;
	let mut v460: u64;
	let mut v461: u64;
	let mut v462: R<8>;
	let mut v463: u64;
	let mut v465: R<8>;
	let mut v466: R<8>;
	let mut v467: u64;
	let mut v469: R<8>;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: bool;
	let mut v475: R<8>;
	let mut v484: R<16>;
	let mut v488: R<16>;
	let mut v486: R<16>;
	let mut v476: u32;
	let mut v482: bool;
	let mut v489: R<8>;
	let mut v492: R<8>;
	let mut v493: R<8>;
	let mut v496: R<8>;
	let mut v497: R<8>;
	let mut v499: R<8>;
	let mut v503: R<8>;
	let mut v505: R<8>;
	let mut v506: R<8>;
	let mut v507: R<8>;
	let mut v509: R<8>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v516: bool;
	let mut v691: u32;
	let mut v519: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v524: bool;
	let mut v457: u32;
	let mut v529: R<16>;
	let mut v535: bool;
	let mut v537: u64;
	let mut v539: R<8>;
	let mut v540: R<8>;
	let mut v541: u64;
	let mut v542: R<8>;
	let mut v543: bool;
	let mut v546: R<8>;
	let mut v547: u64;
	let mut v549: R<8>;
	let mut v550: R<8>;
	let mut v551: u64;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: R<8>;
	let mut v556: bool;
	let mut v606: R<8>;
	let mut v607: R<16>;
	let mut v559: R<16>;
	let mut v563: R<16>;
	let mut v561: R<16>;
	let mut v608: bool;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v569: R<16>;
	let mut v570: R<8>;
	let mut v571: R<8>;
	let mut v572: bool;
	let mut v613: u64;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v618: bool;
	let mut v575: R<8>;
	let mut v578: R<8>;
	let mut v579: R<8>;
	let mut v580: R<16>;
	let mut v581: R<8>;
	let mut v582: R<8>;
	let mut v583: bool;
	let mut v621: R<8>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: bool;
	let mut v611: R<8>;
	let mut v586: R<8>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: R<16>;
	let mut v592: R<16>;
	let mut v593: R<8>;
	let mut v594: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<16>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v603: R<16>;
	let mut v629: R<8>;
	let mut v630: u64;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v634: u64;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: bool;
	let mut v642: R<16>;
	let mut v645: R<16>;
	let mut v649: R<16>;
	let mut v647: R<16>;
	let mut v643: R<16>;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v655: R<16>;
	let mut v656: R<8>;
	let mut v657: R<8>;
	let mut v658: bool;
	let mut v661: R<8>;
	let mut v664: R<8>;
	let mut v665: R<8>;
	let mut v666: R<16>;
	let mut v667: R<8>;
	let mut v668: R<8>;
	let mut v669: bool;
	let mut v672: R<8>;
	let mut v675: R<8>;
	let mut v676: R<8>;
	let mut v677: R<16>;
	let mut v678: R<16>;
	let mut v679: R<8>;
	let mut v680: R<8>;
	let mut v682: R<8>;
	let mut v683: R<8>;
	let mut v684: R<16>;
	let mut v685: R<8>;
	let mut v686: R<8>;
	let mut v688: R<16>;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v56 = (st.add(144) as *const u32).read_unaligned();
	v92 = (st.add(160) as *const u64).read_unaligned();
	v145 = (st.add(176) as *const R<16>).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v157 = (st.add(688) as *const R<8>).read_unaligned();
	v171 = (st.add(816) as *const R<8>).read_unaligned();
	v174 = (st.add(944) as *const u64).read_unaligned();
	v228 = (st.add(960) as *const R<16>).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v444 = 0u32;
	'l1: loop {
		'b6: {
			v445 = add_r(v157, splat(v444 as u32));
			v448 = cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32(-(((v444 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
			v451 = and_r(v448, cgt_r(v445, splat(0u32 as u32)));
			v452 = and_r(v12, v451);
			v453 = any(&v452);
			if v453 {
				'b7: {
					v460 = v92.wrapping_add(72u64);
					v461 = (((v460 as u64)) as *const u64).read_unaligned();
					v462 = sub_r(v445, splat(1u32 as u32));
					v463 = (l64(v228)[first(&v452) & 31] as u64);
					v465 = eq64(v228, splat64(v463 as u64));
					v466 = bic_r(v452, v465);
					v467 = (l64(v145)[first(&v452) & 31] as u64);
					v469 = eq64(v145, splat64(v467 as u64));
					v470 = bic_r(v452, v469);
					v471 = orr_r(v466, v470);
					v472 = any(&v471);
					if v472 {
						v484 = b1_clif_f16_get(cx, fp.wrapping_add(44032), v452[0], v452[1], v452[2], v452[3], v452[4], v452[5], v452[6], v452[7], v228[0], v228[1], v228[2], v228[3], v228[4], v228[5], v228[6], v228[7], v228[8], v228[9], v228[10], v228[11], v228[12], v228[13], v228[14], v228[15], v145[0], v145[1], v145[2], v145[3], v145[4], v145[5], v145[6], v145[7], v145[8], v145[9], v145[10], v145[11], v145[12], v145[13], v145[14], v145[15], v461, 0u32, v462[0], v462[1], v462[2], v462[3], v462[4], v462[5], v462[6], v462[7]);
						v488 = v484;
						break 'b7;
					} else {
						v486 = b2_clif_f16_get(cx, fp.wrapping_add(44032), v452[0], v452[1], v452[2], v452[3], v452[4], v452[5], v452[6], v452[7], v463, v467, v461, 0u32, v462[0], v462[1], v462[2], v462[3], v462[4], v462[5], v462[6], v462[7]);
						v488 = v486;
						break 'b7;
					}
				}
				v489 = lo::<8, 16>(v488);
				v492 = ceq_r(and_r(v489, splat(1u32 as u32)), splat(0u32 as u32));
				v493 = bic_r(v452, v492);
				v496 = cne_r(and_r(v489, splat(2u32 as u32)), splat(0u32 as u32));
				v497 = bic_r(v493, v496);
				v499 = sub_r(v445, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v489.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v503 = bsl_r(v452, bsl_r(v493, bsl_r(v497, orr_r(splat(2147483648u32 as u32), v499), v499), v462), splat(4294967295u32 as u32));
				v505 = cne_r(and_r(v503, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v506 = v505;
				v507 = and_r(v452, v506);
				v509 = and_r(v503, splat(((!2147483648u32)) as u32));
				v514 = and_r(v505, clt_r(add_r(v150, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v509.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) })), splat(v229 as u32)));
				v515 = and_r(v452, v514);
				v516 = any(&v515);
				if v516 {
					'b19: {
						v519 = { let b = bits(&v515); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
						v521 = clt_r(v519, splat(256u32 as u32));
						v522 = and_r(v515, v521);
						v523 = bic_r(v515, v521);
						v524 = any(&v522);
						if v524 {
							v529 = add64(splat64(v32 as u64), mul64(cat_w(v519, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v519); stj_u32(v522, add_r(mul_r(v91, splat(32u32 as u32)), splat(v444 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v535 = any(&v523);
					if v535 {
						'b26: {
							v537 = (((v460 as u64)) as *const u64).read_unaligned();
							v539 = ceq_r(v509, splat(0u32 as u32));
							v540 = and_r(v523, v539);
							v541 = (4294967295u32 as u64);
							v542 = bic_r(v523, v540);
							v543 = any(&v542);
							if v543 {
								'b27: {
									v546 = sub_r(v509, splat(1u32 as u32));
									v547 = (l64(v228)[first(&v542) & 31] as u64);
									v549 = eq64(v228, splat64(v547 as u64));
									v550 = bic_r(v542, v549);
									v551 = (l64(v145)[first(&v542) & 31] as u64);
									v553 = eq64(v145, splat64(v551 as u64));
									v554 = bic_r(v542, v553);
									v555 = orr_r(v550, v554);
									v556 = any(&v555);
									if v556 {
										v559 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v542[0], v542[1], v542[2], v542[3], v542[4], v542[5], v542[6], v542[7], v228[0], v228[1], v228[2], v228[3], v228[4], v228[5], v228[6], v228[7], v228[8], v228[9], v228[10], v228[11], v228[12], v228[13], v228[14], v228[15], v145[0], v145[1], v145[2], v145[3], v145[4], v145[5], v145[6], v145[7], v145[8], v145[9], v145[10], v145[11], v145[12], v145[13], v145[14], v145[15], v537, 0u32, v546[0], v546[1], v546[2], v546[3], v546[4], v546[5], v546[6], v546[7]);
										v563 = v559;
										break 'b27;
									} else {
										v561 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v542[0], v542[1], v542[2], v542[3], v542[4], v542[5], v542[6], v542[7], v547, v551, v537, 0u32, v546[0], v546[1], v546[2], v546[3], v546[4], v546[5], v546[6], v546[7]);
										v563 = v561;
										break 'b27;
									}
								}
								v566 = eq64(and_r(v563, splat64(1u64 as u64)), splat64(0u64 as u64));
								v567 = and_r(v542, v566);
								v569 = bsl_w(v567, cat_w(v546, R([vdupq_n_u32(0); 8])), splat64(v541 as u64));
								v570 = orr_r(v540, v567);
								v571 = bic_r(v542, v570);
								v572 = any(&v571);
								if v572 {
									v575 = lo::<8, 16>(shr64(v563, (2u64 as u32) % 64));
									v578 = cge_r(sub_r(v575, splat(1u32 as u32)), v509);
									v579 = and_r(v571, v578);
									v580 = bsl_w(v579, splat64(v541 as u64), v569);
									v581 = orr_r(v570, v579);
									v582 = bic_r(v571, v581);
									v583 = any(&v582);
									if v583 {
										v586 = sub_r(v509, v575);
										v589 = ne64(and_r(v563, splat64(2u64 as u64)), splat64(0u64 as u64));
										v590 = and_r(v582, v589);
										v591 = cat_w(v586, R([vdupq_n_u32(0); 8]));
										v592 = bsl_w(v590, v591, v580);
										v593 = orr_r(v581, v590);
										v594 = bic_r(v582, v593);
										v596 = ceq_r(v586, splat(0u32 as u32));
										v597 = and_r(v594, v596);
										v598 = bsl_w(v597, splat64(v541 as u64), v592);
										v599 = orr_r(v593, v597);
										v600 = bic_r(v594, v599);
										v603 = bsl_w(v600, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v591), v598);
										(v606, v607) = (v523, v603);
										break 'b26;
									} else {
										(v606, v607) = (v523, v580);
										break 'b26;
									}
								} else {
									(v606, v607) = (v523, v569);
									break 'b26;
								}
							} else {
								(v606, v607) = (v523, splat64(v541 as u64));
								break 'b26;
							}
						}
						'l26: loop {
							'b34: {
								v608 = any(&v606);
								if v608 {
									v613 = 1u64.wrapping_shl(32u64 as u32);
									v616 = ne64(and_r(v607, splat64(v613 as u64)), splat64(0u64 as u64));
									v617 = and_r(v606, v616);
									v618 = any(&v617);
									if v618 {
										'b41: {
											v621 = lo::<8, 16>(v607);
											v623 = ceq_r(v621, splat(0u32 as u32));
											v624 = and_r(v617, v623);
											v625 = bic_r(v617, v624);
											v626 = any(&v625);
											if v626 {
												'b42: {
													v629 = sub_r(v621, splat(1u32 as u32));
													v630 = (l64(v228)[first(&v625) & 31] as u64);
													v632 = eq64(v228, splat64(v630 as u64));
													v633 = bic_r(v625, v632);
													v634 = (l64(v145)[first(&v625) & 31] as u64);
													v636 = eq64(v145, splat64(v634 as u64));
													v637 = bic_r(v625, v636);
													v638 = orr_r(v633, v637);
													v639 = any(&v638);
													if v639 {
														v645 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v625[0], v625[1], v625[2], v625[3], v625[4], v625[5], v625[6], v625[7], v228[0], v228[1], v228[2], v228[3], v228[4], v228[5], v228[6], v228[7], v228[8], v228[9], v228[10], v228[11], v228[12], v228[13], v228[14], v228[15], v145[0], v145[1], v145[2], v145[3], v145[4], v145[5], v145[6], v145[7], v145[8], v145[9], v145[10], v145[11], v145[12], v145[13], v145[14], v145[15], v537, 0u32, v629[0], v629[1], v629[2], v629[3], v629[4], v629[5], v629[6], v629[7]);
														v649 = v645;
														break 'b42;
													} else {
														v647 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v625[0], v625[1], v625[2], v625[3], v625[4], v625[5], v625[6], v625[7], v630, v634, v537, 0u32, v629[0], v629[1], v629[2], v629[3], v629[4], v629[5], v629[6], v629[7]);
														v649 = v647;
														break 'b42;
													}
												}
												v652 = eq64(and_r(v649, splat64(1u64 as u64)), splat64(0u64 as u64));
												v653 = and_r(v625, v652);
												v655 = bsl_w(v653, cat_w(v629, R([vdupq_n_u32(0); 8])), splat64(v541 as u64));
												v656 = orr_r(v624, v653);
												v657 = bic_r(v625, v656);
												v658 = any(&v657);
												if v658 {
													v661 = lo::<8, 16>(shr64(v649, (2u64 as u32) % 64));
													v664 = cge_r(sub_r(v661, splat(1u32 as u32)), v621);
													v665 = and_r(v657, v664);
													v666 = bsl_w(v665, splat64(v541 as u64), v655);
													v667 = orr_r(v656, v665);
													v668 = bic_r(v657, v667);
													v669 = any(&v668);
													if v669 {
														v672 = sub_r(v621, v661);
														v675 = ne64(and_r(v649, splat64(2u64 as u64)), splat64(0u64 as u64));
														v676 = and_r(v668, v675);
														v677 = cat_w(v672, R([vdupq_n_u32(0); 8]));
														v678 = bsl_w(v676, v677, v666);
														v679 = orr_r(v667, v676);
														v680 = bic_r(v668, v679);
														v682 = ceq_r(v672, splat(0u32 as u32));
														v683 = and_r(v680, v682);
														v684 = bsl_w(v683, splat64(v541 as u64), v678);
														v685 = orr_r(v679, v683);
														v686 = bic_r(v680, v685);
														v688 = bsl_w(v686, orr_r(splat64(v613 as u64), v677), v684);
														v642 = v688;
														break 'b41;
													} else {
														v642 = v666;
														break 'b41;
													}
												} else {
													v642 = v655;
													break 'b41;
												}
											} else {
												v642 = splat64(v541 as u64);
												break 'b41;
											}
										}
										v643 = bsl_w(v617, v642, v607);
										(v606, v607) = (v617, v643);
										continue 'l26;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v611 = bsl_r(v523, (lo::<8, 16>(v607)), v503);
							v475 = v611;
							break 'b6;
						}
					} else {
						v475 = v503;
						break 'b6;
					}
				} else {
					v475 = v503;
					break 'b6;
				}
			} else {
				v475 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		'b14: {
			v476 = v444.wrapping_mul(64u32);
			stj_u32(v12, v475, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v476 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v482 = any(&v12);
			if v482 {
				v691 = v444.wrapping_add(1u32);
				if v482 {
					if ((v691 < 32u32)) {
						v444 = v691;
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(144) as *mut u32).write_unaligned(v56);
		(st.add(160) as *mut u64).write_unaligned(v92);
		(st.add(432) as *mut R<8>).write_unaligned(v150);
		(st.add(560) as *mut R<8>).write_unaligned(v155);
		(st.add(944) as *mut u64).write_unaligned(v174);
		(st.add(1216) as *mut u32).write_unaligned(v229);
		(st.add(1232) as *mut bool).write_unaligned(v482);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(455, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v56: u32;
	let mut v92: u64;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v174: u64;
	let mut v229: u32;
	let mut v482: bool;
	let mut v32: u64;
	let mut v91: R<8>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v50: u64;
	let mut v457: u32;
	let mut v701: u32;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v705: bool;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v712: bool;
	let mut v718: R<8>;
	let mut v719: R<8>;
	let mut v720: R<8>;
	let mut v723: R<8>;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v1156: u32;
	let mut v726: bool;
	let mut v749: R<8>;
	let mut v750: R<8>;
	let mut v751: bool;
	let mut v755: R<8>;
	let mut v760: R<8>;
	let mut v761: R<8>;
	let mut v765: R<8>;
	let mut v766: R<8>;
	let mut v767: R<8>;
	let mut v768: R<8>;
	let mut v769: R<8>;
	let mut v730: R<16>;
	let mut v733: R<8>;
	let mut v736: R<16>;
	let mut v738: R<8>;
	let mut v739: u64;
	let mut v741: u32;
	let mut v743: R<8>;
	let mut v744: R<8>;
	let mut v745: bool;
	let mut v772: u64;
	let mut v773: u64;
	let mut v775: u32;
	let mut v777: u64;
	let mut v780: R<8>;
	let mut v781: u64;
	let mut v782: R<8>;
	let mut v785: R<16>;
	let mut v789: R<16>;
	let mut v787: bool;
	let mut v790: R<8>;
	let mut v792: R<16>;
	let mut v794: u64;
	let mut v795: R<8>;
	let mut v797: R<8>;
	let mut v799: R<8>;
	let mut v800: R<8>;
	let mut v801: u64;
	let mut v802: R<8>;
	let mut v803: bool;
	let mut v805: u64;
	let mut v807: u32;
	let mut v809: R<8>;
	let mut v810: R<8>;
	let mut v811: bool;
	let mut v1008: R<8>;
	let mut v1009: u64;
	let mut v1011: R<8>;
	let mut v1012: R<8>;
	let mut v1013: u64;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1018: bool;
	let mut v1068: R<8>;
	let mut v1069: R<16>;
	let mut v815: u64;
	let mut v816: u64;
	let mut v818: u32;
	let mut v821: R<16>;
	let mut v822: R<8>;
	let mut v825: R<8>;
	let mut v826: R<16>;
	let mut v1021: R<16>;
	let mut v1025: R<16>;
	let mut v1023: R<16>;
	let mut v1070: bool;
	let mut v827: R<8>;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1031: R<16>;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: bool;
	let mut v1075: u64;
	let mut v1078: R<8>;
	let mut v1079: R<8>;
	let mut v1080: bool;
	let mut v830: R<16>;
	let mut v832: bool;
	let mut v1037: R<8>;
	let mut v1040: R<8>;
	let mut v1041: R<8>;
	let mut v1042: R<16>;
	let mut v1043: R<8>;
	let mut v1044: R<8>;
	let mut v1045: bool;
	let mut v1083: R<8>;
	let mut v1085: R<8>;
	let mut v1086: R<8>;
	let mut v1087: R<8>;
	let mut v1088: bool;
	let mut v834: u64;
	let mut v836: u32;
	let mut v838: R<8>;
	let mut v839: R<8>;
	let mut v840: bool;
	let mut v1048: R<8>;
	let mut v1051: R<8>;
	let mut v1052: R<8>;
	let mut v1053: R<16>;
	let mut v1054: R<16>;
	let mut v1055: R<8>;
	let mut v1056: R<8>;
	let mut v1058: R<8>;
	let mut v1059: R<8>;
	let mut v1060: R<16>;
	let mut v1061: R<8>;
	let mut v1062: R<8>;
	let mut v1065: R<16>;
	let mut v1091: R<8>;
	let mut v1092: u64;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1096: u64;
	let mut v1098: R<8>;
	let mut v1099: R<8>;
	let mut v1100: R<8>;
	let mut v1101: bool;
	let mut v1104: R<16>;
	let mut v1153: R<8>;
	let mut v844: u64;
	let mut v845: u64;
	let mut v847: u32;
	let mut v850: R<16>;
	let mut v851: R<8>;
	let mut v854: R<8>;
	let mut v855: R<16>;
	let mut v1107: R<16>;
	let mut v1111: R<16>;
	let mut v1109: R<16>;
	let mut v1105: R<16>;
	let mut v856: R<8>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1117: R<16>;
	let mut v1118: R<8>;
	let mut v1119: R<8>;
	let mut v1120: bool;
	let mut v859: R<16>;
	let mut v861: bool;
	let mut v1123: R<8>;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1128: R<16>;
	let mut v1129: R<8>;
	let mut v1130: R<8>;
	let mut v1131: bool;
	let mut v863: u64;
	let mut v865: u32;
	let mut v867: R<8>;
	let mut v868: R<8>;
	let mut v869: bool;
	let mut v1134: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1139: R<16>;
	let mut v1140: R<16>;
	let mut v1141: R<8>;
	let mut v1142: R<8>;
	let mut v1144: R<8>;
	let mut v1145: R<8>;
	let mut v1146: R<16>;
	let mut v1147: R<8>;
	let mut v1148: R<8>;
	let mut v1150: R<16>;
	let mut v873: u64;
	let mut v874: u64;
	let mut v876: u32;
	let mut v879: R<16>;
	let mut v880: R<8>;
	let mut v883: R<8>;
	let mut v884: R<16>;
	let mut v885: R<8>;
	let mut v888: R<16>;
	let mut v890: bool;
	let mut v892: u64;
	let mut v894: u32;
	let mut v896: R<8>;
	let mut v897: R<8>;
	let mut v898: bool;
	let mut v902: u64;
	let mut v903: u64;
	let mut v905: u32;
	let mut v908: R<16>;
	let mut v909: R<8>;
	let mut v912: R<8>;
	let mut v913: R<16>;
	let mut v914: R<8>;
	let mut v917: R<16>;
	let mut v919: bool;
	let mut v921: u64;
	let mut v923: u32;
	let mut v925: R<8>;
	let mut v926: R<8>;
	let mut v927: bool;
	let mut v931: u64;
	let mut v932: u64;
	let mut v934: u32;
	let mut v937: R<16>;
	let mut v938: R<8>;
	let mut v941: R<8>;
	let mut v942: R<16>;
	let mut v943: R<8>;
	let mut v946: R<16>;
	let mut v948: bool;
	let mut v950: u64;
	let mut v952: u32;
	let mut v954: R<8>;
	let mut v955: R<8>;
	let mut v956: bool;
	let mut v960: u64;
	let mut v961: u64;
	let mut v963: u32;
	let mut v966: R<16>;
	let mut v967: R<8>;
	let mut v970: R<8>;
	let mut v971: R<16>;
	let mut v972: R<8>;
	let mut v975: R<16>;
	let mut v977: bool;
	let mut v979: u64;
	let mut v981: u32;
	let mut v983: R<8>;
	let mut v984: R<8>;
	let mut v985: bool;
	let mut v989: u64;
	let mut v990: u64;
	let mut v992: u32;
	let mut v995: R<16>;
	let mut v996: R<8>;
	let mut v999: R<8>;
	let mut v1000: R<16>;
	let mut v1001: R<8>;
	let mut v1004: R<16>;
	let mut v1006: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v91 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v50 = 0u64;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v56 = (st.add(144) as *const u32).read_unaligned();
	v92 = (st.add(160) as *const u64).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v174 = (st.add(944) as *const u64).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v482 = (st.add(1232) as *const bool).read_unaligned();
	'b3: {
		v457 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v457 < 256u32)) {
			v701 = v457;
			break 'b3;
		} else {
			v701 = 256u32;
			break 'b3;
		}
	}
	(v703, v704) = (v12, v91);
	'l4: loop {
		'b9: {
			v705 = any(&v703);
			if v705 {
				v710 = clt_r(v704, splat(v701 as u32));
				v711 = and_r(v703, v710);
				v712 = any(&v711);
				if v712 {
					v718 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v711, v704), 4);
					v719 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v718.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
					v720 = add_r(splat(v229 as u32), v719);
					(v723, v724, v725) = (v711, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v726 = any(&v723);
							if v726 {
								v749 = cgt_r(sub_r(v724, v725), splat(1u32 as u32));
								v750 = and_r(v723, v749);
								v751 = any(&v750);
								if v751 {
									v755 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v725, v724).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
									v760 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v750, v755), 136);
									v761 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v760.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
									v765 = cle_r(add_r(v761, mul_r(splat(2u32 as u32), v755)), v720);
									v766 = and_r(v750, v765);
									v767 = bic_r(v750, v765);
									v768 = bsl_r(v766, v755, v725);
									v769 = bsl_r(v767, v755, v724);
									(v723, v724, v725) = (v750, v769, v768);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v730 = add64(splat64(v13 as u64), mul64(cat_w(v725, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
							v733 = add_r(mul_r(and_r(v718, splat(31)), splat(64u32 as u32)), v719);
							v736 = add64(splat64(v31 as u64), mul64(cat_w(v733, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v738 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v711, v725), 136);
							v739 = (((v174 as u64)) as *const u64).read_unaligned();
							v741 = (((v739.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v743 = ceq_r(splat(v741 as u32), v738);
							v744 = and_r(v711, v743);
							v745 = any(&v744);
							if v745 {
								v772 = (((v92 as u64)) as *const u64).read_unaligned();
								v773 = (((v174 as u64)) as *const u64).read_unaligned();
								v775 = (((v773.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v777 = v772.wrapping_sub(((v775 as u64)));
								(v780, v781) = (v744, v777);
								break 'b18;
							} else {
								(v780, v781) = (v30, v50);
								break 'b18;
							}
						}
						'b21: {
							v782 = bic_r(v711, v780);
							if ((v741 == 0u32)) {
								v785 = bsl_w(v782, splat64(0u64 as u64), splat64(v781 as u64));
								v789 = v785;
								break 'b21;
							} else {
								v787 = any(&v782);
								if v787 {
									'b31: {
										v805 = (((v174 as u64)) as *const u64).read_unaligned();
										v807 = (((v805.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v809 = ceq_r(splat(v807 as u32), v738);
										v810 = and_r(v782, v809);
										v811 = any(&v810);
										if v811 {
											v815 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v816 = (((v174 as u64)) as *const u64).read_unaligned();
											v818 = (((v816.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v821 = bsl_w(v810, splat64(v815.wrapping_sub(((v818 as u64))) as u64), splat64(v781 as u64));
											v822 = orr_r(v780, v810);
											(v825, v826) = (v822, v821);
											break 'b31;
										} else {
											(v825, v826) = (v780, splat64(v781 as u64));
											break 'b31;
										}
									}
									v827 = bic_r(v782, v825);
									if ((v807 == 0u32)) {
										v830 = bsl_w(v827, splat64(0u64 as u64), v826);
										v789 = v830;
										break 'b21;
									} else {
										v832 = any(&v827);
										if v832 {
											'b55: {
												v834 = (((v174 as u64)) as *const u64).read_unaligned();
												v836 = (((v834.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v838 = ceq_r(splat(v836 as u32), v738);
												v839 = and_r(v827, v838);
												v840 = any(&v839);
												if v840 {
													v844 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v845 = (((v174 as u64)) as *const u64).read_unaligned();
													v847 = (((v845.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v850 = bsl_w(v839, splat64(v844.wrapping_sub(((v847 as u64))) as u64), v826);
													v851 = orr_r(v825, v839);
													(v854, v855) = (v851, v850);
													break 'b55;
												} else {
													(v854, v855) = (v825, v826);
													break 'b55;
												}
											}
											v856 = bic_r(v827, v854);
											if ((v836 == 0u32)) {
												v859 = bsl_w(v856, splat64(0u64 as u64), v855);
												v789 = v859;
												break 'b21;
											} else {
												v861 = any(&v856);
												if v861 {
													'b67: {
														v863 = (((v174 as u64)) as *const u64).read_unaligned();
														v865 = (((v863.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v867 = ceq_r(splat(v865 as u32), v738);
														v868 = and_r(v856, v867);
														v869 = any(&v868);
														if v869 {
															v873 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v874 = (((v174 as u64)) as *const u64).read_unaligned();
															v876 = (((v874.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v879 = bsl_w(v868, splat64(v873.wrapping_sub(((v876 as u64))) as u64), v855);
															v880 = orr_r(v854, v868);
															(v883, v884) = (v880, v879);
															break 'b67;
														} else {
															(v883, v884) = (v854, v855);
															break 'b67;
														}
													}
													v885 = bic_r(v856, v883);
													if ((v865 == 0u32)) {
														v888 = bsl_w(v885, splat64(0u64 as u64), v884);
														v789 = v888;
														break 'b21;
													} else {
														v890 = any(&v885);
														if v890 {
															'b74: {
																v892 = (((v174 as u64)) as *const u64).read_unaligned();
																v894 = (((v892.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v896 = ceq_r(splat(v894 as u32), v738);
																v897 = and_r(v885, v896);
																v898 = any(&v897);
																if v898 {
																	v902 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v903 = (((v174 as u64)) as *const u64).read_unaligned();
																	v905 = (((v903.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v908 = bsl_w(v897, splat64(v902.wrapping_sub(((v905 as u64))) as u64), v884);
																	v909 = orr_r(v883, v897);
																	(v912, v913) = (v909, v908);
																	break 'b74;
																} else {
																	(v912, v913) = (v883, v884);
																	break 'b74;
																}
															}
															v914 = bic_r(v885, v912);
															if ((v894 == 0u32)) {
																v917 = bsl_w(v914, splat64(0u64 as u64), v913);
																v789 = v917;
																break 'b21;
															} else {
																v919 = any(&v914);
																if v919 {
																	'b81: {
																		v921 = (((v174 as u64)) as *const u64).read_unaligned();
																		v923 = (((v921.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v925 = ceq_r(splat(v923 as u32), v738);
																		v926 = and_r(v914, v925);
																		v927 = any(&v926);
																		if v927 {
																			v931 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v932 = (((v174 as u64)) as *const u64).read_unaligned();
																			v934 = (((v932.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v937 = bsl_w(v926, splat64(v931.wrapping_sub(((v934 as u64))) as u64), v913);
																			v938 = orr_r(v912, v926);
																			(v941, v942) = (v938, v937);
																			break 'b81;
																		} else {
																			(v941, v942) = (v912, v913);
																			break 'b81;
																		}
																	}
																	v943 = bic_r(v914, v941);
																	if ((v923 == 0u32)) {
																		v946 = bsl_w(v943, splat64(0u64 as u64), v942);
																		v789 = v946;
																		break 'b21;
																	} else {
																		v948 = any(&v943);
																		if v948 {
																			'b88: {
																				v950 = (((v174 as u64)) as *const u64).read_unaligned();
																				v952 = (((v950.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v954 = ceq_r(splat(v952 as u32), v738);
																				v955 = and_r(v943, v954);
																				v956 = any(&v955);
																				if v956 {
																					v960 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v961 = (((v174 as u64)) as *const u64).read_unaligned();
																					v963 = (((v961.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v966 = bsl_w(v955, splat64(v960.wrapping_sub(((v963 as u64))) as u64), v942);
																					v967 = orr_r(v941, v955);
																					(v970, v971) = (v967, v966);
																					break 'b88;
																				} else {
																					(v970, v971) = (v941, v942);
																					break 'b88;
																				}
																			}
																			v972 = bic_r(v943, v970);
																			if ((v952 == 0u32)) {
																				v975 = bsl_w(v972, splat64(0u64 as u64), v971);
																				v789 = v975;
																				break 'b21;
																			} else {
																				v977 = any(&v972);
																				if v977 {
																					'b95: {
																						v979 = (((v174 as u64)) as *const u64).read_unaligned();
																						v981 = (((v979.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v983 = ceq_r(splat(v981 as u32), v738);
																						v984 = and_r(v972, v983);
																						v985 = any(&v984);
																						if v985 {
																							v989 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v990 = (((v174 as u64)) as *const u64).read_unaligned();
																							v992 = (((v990.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v995 = bsl_w(v984, splat64(v989.wrapping_sub(((v992 as u64))) as u64), v971);
																							v996 = orr_r(v970, v984);
																							(v999, v1000) = (v996, v995);
																							break 'b95;
																						} else {
																							(v999, v1000) = (v970, v971);
																							break 'b95;
																						}
																					}
																					v1001 = bic_r(v972, v999);
																					if ((v981 == 0u32)) {
																						v1004 = bsl_w(v1001, splat64(0u64 as u64), v1000);
																						v789 = v1004;
																						break 'b21;
																					} else {
																						v1006 = bsl_w(v1001, splat64(0u64 as u64), v1000);
																						v789 = v1006;
																						break 'b21;
																					}
																				} else {
																					v789 = v971;
																					break 'b21;
																				}
																			}
																		} else {
																			v789 = v942;
																			break 'b21;
																		}
																	}
																} else {
																	v789 = v913;
																	break 'b21;
																}
															}
														} else {
															v789 = v884;
															break 'b21;
														}
													}
												} else {
													v789 = v855;
													break 'b21;
												}
											}
										} else {
											v789 = v826;
											break 'b21;
										}
									}
								} else {
									v789 = splat64(v781 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v790 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v711, v725), 136);
							v792 = add64(v789, cat_w(v790, R([vdupq_n_u32(0); 8])));
							v794 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v795 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v711, v733), 4);
							v797 = and_r(v795, splat(((!2147483648u32)) as u32));
							v799 = ceq_r(v797, splat(0u32 as u32));
							v800 = and_r(v711, v799);
							v801 = (4294967295u32 as u64);
							v802 = bic_r(v711, v800);
							v803 = any(&v802);
							if v803 {
								'b32: {
									v1008 = sub_r(v797, splat(1u32 as u32));
									v1009 = (l64(v792)[first(&v802) & 31] as u64);
									v1011 = eq64(v792, splat64(v1009 as u64));
									v1012 = bic_r(v802, v1011);
									v1013 = (l64(v730)[first(&v802) & 31] as u64);
									v1015 = eq64(v730, splat64(v1013 as u64));
									v1016 = bic_r(v802, v1015);
									v1017 = orr_r(v1012, v1016);
									v1018 = any(&v1017);
									if v1018 {
										v1021 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v802[0], v802[1], v802[2], v802[3], v802[4], v802[5], v802[6], v802[7], v792[0], v792[1], v792[2], v792[3], v792[4], v792[5], v792[6], v792[7], v792[8], v792[9], v792[10], v792[11], v792[12], v792[13], v792[14], v792[15], v730[0], v730[1], v730[2], v730[3], v730[4], v730[5], v730[6], v730[7], v730[8], v730[9], v730[10], v730[11], v730[12], v730[13], v730[14], v730[15], v794, 0u32, v1008[0], v1008[1], v1008[2], v1008[3], v1008[4], v1008[5], v1008[6], v1008[7]);
										v1025 = v1021;
										break 'b32;
									} else {
										v1023 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v802[0], v802[1], v802[2], v802[3], v802[4], v802[5], v802[6], v802[7], v1009, v1013, v794, 0u32, v1008[0], v1008[1], v1008[2], v1008[3], v1008[4], v1008[5], v1008[6], v1008[7]);
										v1025 = v1023;
										break 'b32;
									}
								}
								v1028 = eq64(and_r(v1025, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1029 = and_r(v802, v1028);
								v1031 = bsl_w(v1029, cat_w(v1008, R([vdupq_n_u32(0); 8])), splat64(v801 as u64));
								v1032 = orr_r(v800, v1029);
								v1033 = bic_r(v802, v1032);
								v1034 = any(&v1033);
								if v1034 {
									v1037 = lo::<8, 16>(shr64(v1025, (2u64 as u32) % 64));
									v1040 = cge_r(sub_r(v1037, splat(1u32 as u32)), v797);
									v1041 = and_r(v1033, v1040);
									v1042 = bsl_w(v1041, splat64(v801 as u64), v1031);
									v1043 = orr_r(v1032, v1041);
									v1044 = bic_r(v1033, v1043);
									v1045 = any(&v1044);
									if v1045 {
										v1048 = sub_r(v797, v1037);
										v1051 = ne64(and_r(v1025, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1052 = and_r(v1044, v1051);
										v1053 = cat_w(v1048, R([vdupq_n_u32(0); 8]));
										v1054 = bsl_w(v1052, v1053, v1042);
										v1055 = orr_r(v1043, v1052);
										v1056 = bic_r(v1044, v1055);
										v1058 = ceq_r(v1048, splat(0u32 as u32));
										v1059 = and_r(v1056, v1058);
										v1060 = bsl_w(v1059, splat64(v801 as u64), v1054);
										v1061 = orr_r(v1055, v1059);
										v1062 = bic_r(v1056, v1061);
										v1065 = bsl_w(v1062, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1053), v1060);
										(v1068, v1069) = (v711, v1065);
										break 'b30;
									} else {
										(v1068, v1069) = (v711, v1042);
										break 'b30;
									}
								} else {
									(v1068, v1069) = (v711, v1031);
									break 'b30;
								}
							} else {
								(v1068, v1069) = (v711, splat64(v801 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1070 = any(&v1068);
								if v1070 {
									v1075 = 1u64.wrapping_shl(32u64 as u32);
									v1078 = ne64(and_r(v1069, splat64(v1075 as u64)), splat64(0u64 as u64));
									v1079 = and_r(v1068, v1078);
									v1080 = any(&v1079);
									if v1080 {
										'b54: {
											v1083 = lo::<8, 16>(v1069);
											v1085 = ceq_r(v1083, splat(0u32 as u32));
											v1086 = and_r(v1079, v1085);
											v1087 = bic_r(v1079, v1086);
											v1088 = any(&v1087);
											if v1088 {
												'b56: {
													v1091 = sub_r(v1083, splat(1u32 as u32));
													v1092 = (l64(v792)[first(&v1087) & 31] as u64);
													v1094 = eq64(v792, splat64(v1092 as u64));
													v1095 = bic_r(v1087, v1094);
													v1096 = (l64(v730)[first(&v1087) & 31] as u64);
													v1098 = eq64(v730, splat64(v1096 as u64));
													v1099 = bic_r(v1087, v1098);
													v1100 = orr_r(v1095, v1099);
													v1101 = any(&v1100);
													if v1101 {
														v1107 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v1087[0], v1087[1], v1087[2], v1087[3], v1087[4], v1087[5], v1087[6], v1087[7], v792[0], v792[1], v792[2], v792[3], v792[4], v792[5], v792[6], v792[7], v792[8], v792[9], v792[10], v792[11], v792[12], v792[13], v792[14], v792[15], v730[0], v730[1], v730[2], v730[3], v730[4], v730[5], v730[6], v730[7], v730[8], v730[9], v730[10], v730[11], v730[12], v730[13], v730[14], v730[15], v794, 0u32, v1091[0], v1091[1], v1091[2], v1091[3], v1091[4], v1091[5], v1091[6], v1091[7]);
														v1111 = v1107;
														break 'b56;
													} else {
														v1109 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v1087[0], v1087[1], v1087[2], v1087[3], v1087[4], v1087[5], v1087[6], v1087[7], v1092, v1096, v794, 0u32, v1091[0], v1091[1], v1091[2], v1091[3], v1091[4], v1091[5], v1091[6], v1091[7]);
														v1111 = v1109;
														break 'b56;
													}
												}
												v1114 = eq64(and_r(v1111, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1115 = and_r(v1087, v1114);
												v1117 = bsl_w(v1115, cat_w(v1091, R([vdupq_n_u32(0); 8])), splat64(v801 as u64));
												v1118 = orr_r(v1086, v1115);
												v1119 = bic_r(v1087, v1118);
												v1120 = any(&v1119);
												if v1120 {
													v1123 = lo::<8, 16>(shr64(v1111, (2u64 as u32) % 64));
													v1126 = cge_r(sub_r(v1123, splat(1u32 as u32)), v1083);
													v1127 = and_r(v1119, v1126);
													v1128 = bsl_w(v1127, splat64(v801 as u64), v1117);
													v1129 = orr_r(v1118, v1127);
													v1130 = bic_r(v1119, v1129);
													v1131 = any(&v1130);
													if v1131 {
														v1134 = sub_r(v1083, v1123);
														v1137 = ne64(and_r(v1111, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1138 = and_r(v1130, v1137);
														v1139 = cat_w(v1134, R([vdupq_n_u32(0); 8]));
														v1140 = bsl_w(v1138, v1139, v1128);
														v1141 = orr_r(v1129, v1138);
														v1142 = bic_r(v1130, v1141);
														v1144 = ceq_r(v1134, splat(0u32 as u32));
														v1145 = and_r(v1142, v1144);
														v1146 = bsl_w(v1145, splat64(v801 as u64), v1140);
														v1147 = orr_r(v1141, v1145);
														v1148 = bic_r(v1142, v1147);
														v1150 = bsl_w(v1148, orr_r(splat64(v1075 as u64), v1139), v1146);
														v1104 = v1150;
														break 'b54;
													} else {
														v1104 = v1128;
														break 'b54;
													}
												} else {
													v1104 = v1117;
													break 'b54;
												}
											} else {
												v1104 = splat64(v801 as u64);
												break 'b54;
											}
										}
										v1105 = bsl_w(v1079, v1104, v1069);
										(v1068, v1069) = (v1079, v1105);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words8(v733); stj_u32(v711, (lo::<8, 16>(v1069)), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v712 {
								v1153 = add_r(v704, splat(64u32 as u32));
								(v703, v704) = (v711, v1153);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v150);
		(st.add(560) as *mut R<8>).write_unaligned(v155);
		(st.add(1216) as *mut u32).write_unaligned(v229);
		(st.add(1232) as *mut bool).write_unaligned(v482);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(707, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v229: u32;
	let mut v482: bool;
	let mut v1156: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v482 = (st.add(1232) as *const bool).read_unaligned();
	v1156 = 0u32;
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v150);
	(st.add(560) as *mut R<8>).write_unaligned(v155);
	(st.add(1216) as *mut u32).write_unaligned(v229);
	(st.add(1232) as *mut bool).write_unaligned(v482);
	(st.add(1248) as *mut u32).write_unaligned(v1156);
	return 4;
}

/// `label_parents`'s region 4 (Join(219)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v229: u32;
	let mut v482: bool;
	let mut v1156: u32;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v1163: u32;
	let mut v1164: u32;
	let mut v1165: R<8>;
	let mut v1168: R<16>;
	let mut v1169: R<8>;
	let mut v1170: R<8>;
	let mut v1174: R<8>;
	let mut v1175: R<8>;
	let mut v1176: R<8>;
	let mut v1177: bool;
	let mut v1184: R<8>;
	let mut v1186: R<8>;
	let mut v1187: R<8>;
	let mut v1191: R<8>;
	let mut v1192: R<8>;
	let mut v1193: bool;
	let mut v1197: R<8>;
	let mut v1199: R<8>;
	let mut v1203: R<8>;
	let mut v1207: u32;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v482 = (st.add(1232) as *const bool).read_unaligned();
	v1156 = (st.add(1248) as *const u32).read_unaligned();
	'b4: {
		if v482 {
			v1163 = 0u32;
			'l3: loop {
				'b11: {
					v1164 = v1163.wrapping_mul(64u32);
					v1165 = add_r(splat(v1164 as u32), v91);
					v1168 = add64(splat64(v31 as u64), mul64(cat_w(v1165, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1169 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v12, v1165), 4);
					v1170 = ceq_r(v1169, splat(4294967295u32 as u32));
					v1174 = orr_r(v1170, ceq_r(and_r(v1169, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1175 = and_r(v12, v1174);
					v1176 = bic_r(v12, v1175);
					v1177 = any(&v1176);
					if v1177 {
						v1184 = and_r(v1169, splat(((!2147483648u32)) as u32));
						v1186 = add_r(v150, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1184.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) }));
						v1187 = cge_r(v1186, splat(v229 as u32));
						v1191 = and_r(v1187, clt_r(v1186, splat(v229.wrapping_add(64u32) as u32)));
						v1192 = and_r(v1176, v1191);
						v1193 = any(&v1192);
						if v1193 {
							v1197 = mul_r(and_r(v1184, splat(31)), splat(64u32 as u32));
							v1199 = add_r(v1197, sub_r(v1186, splat(v229 as u32)));
							v1203 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1192, v1199), 4);
							stj_u32(v1192, v1203, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v1164 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v482 {
					v1207 = v1163.wrapping_add(1u32);
					if v482 {
						if ((v1207 < 32u32)) {
							v1163 = v1207;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	if v482 {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v150);
		(st.add(560) as *mut R<8>).write_unaligned(v155);
		(st.add(1216) as *mut u32).write_unaligned(v229);
		(st.add(1232) as *mut bool).write_unaligned(v482);
		(st.add(1248) as *mut u32).write_unaligned(v1156);
		return 6;
	} else {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v150);
		(st.add(560) as *mut R<8>).write_unaligned(v155);
		(st.add(1216) as *mut u32).write_unaligned(v229);
		(st.add(1232) as *mut bool).write_unaligned(v482);
		(st.add(1248) as *mut u32).write_unaligned(v1156);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v229: u32;
	let mut v482: bool;
	let mut v1156: u32;
	let mut v89: R<8>;
	let mut v14: u64;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v1218: u32;
	let mut v1158: R<8>;
	let mut v1159: R<8>;
	let mut v1160: bool;
	let mut v1228: u32;
	let mut v1233: R<16>;
	let mut v1234: u32;
	let mut v1235: R<8>;
	let mut v1239: R<8>;
	let mut v1244: u32;
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v482 = (st.add(1232) as *const bool).read_unaligned();
	v1156 = (st.add(1248) as *const u32).read_unaligned();
	'b5: {
		if v482 {
			v1218 = v1156.wrapping_add(1u32);
			if v482 {
				if ((v1218 < 3u32)) {
					v1156 = v1218;
					(st.add(16) as *mut R<8>).write_unaligned(v12);
					(st.add(432) as *mut R<8>).write_unaligned(v150);
					(st.add(560) as *mut R<8>).write_unaligned(v155);
					(st.add(1216) as *mut u32).write_unaligned(v229);
					(st.add(1232) as *mut bool).write_unaligned(v482);
					(st.add(1248) as *mut u32).write_unaligned(v1156);
					return 4;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v1158 = v155;
	v1159 = and_r(v12, v1158);
	v1160 = any(&v1159);
	if v1160 {
		if v1160 {
			v1228 = 0u32;
			'l12: loop {
				v1233 = add64(splat64(v14 as u64), mul64(cat_w(add_r(mul_r(v89, splat(32u32 as u32)), splat(v1228 as u32)), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				v1234 = v1228.wrapping_mul(64u32);
				v1235 = add_r(splat(v1234 as u32), v91);
				v1239 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1159, v1235), 4);
				stj_u32(v1159, v1239, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(32).wrapping_add((v1228 as u64))) as u32).wrapping_add(j as u32 * 32) as u64) * 4)) as *mut u8);
				if v1160 {
					v1244 = v1228.wrapping_add(1u32);
					if v1160 {
						if ((v1244 < 32u32)) {
							v1228 = v1244;
							continue 'l12;
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				} else {
					return 4294967295;
				}
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `label_parents`'s region 6 (Split(1215, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v150: R<8>;
	let mut v155: R<8>;
	let mut v229: u32;
	let mut v482: bool;
	let mut v1156: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v150 = (st.add(432) as *const R<8>).read_unaligned();
	v155 = (st.add(560) as *const R<8>).read_unaligned();
	v229 = (st.add(1216) as *const u32).read_unaligned();
	v482 = (st.add(1232) as *const bool).read_unaligned();
	v1156 = (st.add(1248) as *const u32).read_unaligned();
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v150);
	(st.add(560) as *mut R<8>).write_unaligned(v155);
	(st.add(1216) as *mut u32).write_unaligned(v229);
	(st.add(1232) as *mut bool).write_unaligned(v482);
	(st.add(1248) as *mut u32).write_unaligned(v1156);
	return 5;
}

/// `label_parents`'s chunk of some lanes: its next region.
unsafe fn b0_label_parents_p(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_p0(cx, k, st),
		1 => b0_label_parents_p1(cx, k, st),
		2 => b0_label_parents_p2(cx, k, st),
		3 => b0_label_parents_p3(cx, k, st),
		4 => b0_label_parents_p4(cx, k, st),
		5 => b0_label_parents_p5(cx, k, st),
		6 => b0_label_parents_p6(cx, k, st),
		_ => 4294967295,
	}
}

/// `label_parents`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f0(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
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
	let mut v31: u64;
	let mut v32: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<8>;
	let mut v90: u32;
	let mut v91: R<8>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v112: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v79: u32;
	let mut v84: u32;
	let mut v132: R<8>;
	let mut v133: R<8>;
	let mut v134: R<8>;
	let mut v135: bool;
	let mut v178: R<8>;
	let mut v179: R<8>;
	let mut v180: bool;
	let mut v184: R<8>;
	let mut v189: R<8>;
	let mut v190: R<8>;
	let mut v194: R<8>;
	let mut v195: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v139: R<16>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v144: R<8>;
	let mut v146: R<8>;
	let mut v147: R<8>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v159: R<8>;
	let mut v160: R<8>;
	let mut v165: R<8>;
	let mut v167: R<8>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<8>;
	let mut v174: bool;
	let mut v201: u64;
	let mut v202: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v209: R<8>;
	let mut v210: u64;
	let mut v211: R<8>;
	let mut v214: R<16>;
	let mut v218: R<16>;
	let mut v216: bool;
	let mut v219: R<8>;
	let mut v221: R<16>;
	let mut v222: u32;
	let mut v224: R<8>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v233: bool;
	let mut v431: R<8>;
	let mut v237: u64;
	let mut v238: u64;
	let mut v240: u32;
	let mut v243: R<16>;
	let mut v244: R<8>;
	let mut v247: R<8>;
	let mut v248: R<16>;
	let mut v436: u32;
	let mut v249: R<8>;
	let mut v252: R<16>;
	let mut v254: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v269: u32;
	let mut v272: R<16>;
	let mut v273: R<8>;
	let mut v276: R<8>;
	let mut v277: R<16>;
	let mut v278: R<8>;
	let mut v281: R<16>;
	let mut v283: bool;
	let mut v285: u64;
	let mut v287: u32;
	let mut v289: R<8>;
	let mut v290: R<8>;
	let mut v291: bool;
	let mut v295: u64;
	let mut v296: u64;
	let mut v298: u32;
	let mut v301: R<16>;
	let mut v302: R<8>;
	let mut v305: R<8>;
	let mut v306: R<16>;
	let mut v307: R<8>;
	let mut v310: R<16>;
	let mut v312: bool;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: R<8>;
	let mut v319: R<8>;
	let mut v320: bool;
	let mut v324: u64;
	let mut v325: u64;
	let mut v327: u32;
	let mut v330: R<16>;
	let mut v331: R<8>;
	let mut v334: R<8>;
	let mut v335: R<16>;
	let mut v336: R<8>;
	let mut v339: R<16>;
	let mut v341: bool;
	let mut v343: u64;
	let mut v345: u32;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v349: bool;
	let mut v353: u64;
	let mut v354: u64;
	let mut v356: u32;
	let mut v359: R<16>;
	let mut v360: R<8>;
	let mut v363: R<8>;
	let mut v364: R<16>;
	let mut v365: R<8>;
	let mut v368: R<16>;
	let mut v370: bool;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<8>;
	let mut v377: R<8>;
	let mut v378: bool;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u32;
	let mut v388: R<16>;
	let mut v389: R<8>;
	let mut v392: R<8>;
	let mut v393: R<16>;
	let mut v394: R<8>;
	let mut v397: R<16>;
	let mut v399: bool;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<8>;
	let mut v406: R<8>;
	let mut v407: bool;
	let mut v411: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v417: R<16>;
	let mut v418: R<8>;
	let mut v421: R<8>;
	let mut v422: R<16>;
	let mut v423: R<8>;
	let mut v426: R<16>;
	let mut v428: R<16>;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 8]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as u64);
		v16 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v30 = R([vdupq_n_u32(0); 8]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v50 = 0u64;
		v56 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (fp as u64).wrapping_add(12032);
	v93 = (fp as u64).wrapping_add(31744);
	(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v93.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v93.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v93.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v93.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v112 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v93 as u64) as *const u8, (v112 as u64) as *mut u8, 72);
	v116 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v120 = v13.wrapping_add(((((v116 & ((!63u64)))) as u64)));
	v121 = (fp as u64).wrapping_add(32768);
	v122 = v121.wrapping_add(0u64);
	v123 = v112.wrapping_add(0u64);
	core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 72);
	(((v121.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v120);
	core::ptr::copy((v121 as u64) as *const u8, (v92 as u64) as *mut u8, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v132, v133, v134) = (v12, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v135 = any(&v132);
				if v135 {
					v178 = cgt_r(sub_r(v133, v134), splat(1u32 as u32));
					v179 = and_r(v132, v178);
					v180 = any(&v179);
					if v180 {
						v184 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v134, v133).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v189 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v179, v184), 136);
						v190 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v189.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v194 = cle_r(add_r(v190, mul_r(splat(2u32 as u32), v184)), v89);
						v195 = and_r(v179, v194);
						v196 = bic_r(v179, v194);
						v197 = bsl_r(v195, v184, v134);
						v198 = bsl_r(v196, v184, v133);
						(v132, v133, v134) = (v179, v198, v197);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v139 = add64(splat64(v13 as u64), mul64(cat_w(v134, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v141 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, v134, 136);
				v142 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v141.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v144 = add_r(v142, mul_r(splat(2u32 as u32), v134));
				v146 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, v134, 136);
				v147 = sub_r(v89, v144);
				v148 = cge_r(v89, v144);
				v149 = clt_r(v89, splat(v58 as u32));
				v150 = and_r(v148, v149);
				v151 = mul_r(v147, splat(32u32 as u32));
				v155 = ceq_r(and_r(v150, clt_r(v151, v146)), R([vdupq_n_u32(0); 8]));
				v156 = bic_r(v12, v155);
				v159 = cle_r(add_r(v151, splat(32u32 as u32)), v146);
				v160 = bic_r(v156, v159);
				v165 = bsl_r(v156, bsl_r(v160, sub_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v146, v151).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v167 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, v134, 136);
				v168 = v92.wrapping_add(64u64);
				v169 = (((v168 as u64)) as *const u64).read_unaligned();
				v171 = (((v169.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v173 = ceq_r(splat(v171 as u32), v167);
				v174 = any(&v173);
				if v174 {
					v201 = (((v92 as u64)) as *const u64).read_unaligned();
					v202 = (((v168 as u64)) as *const u64).read_unaligned();
					v204 = (((v202.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v206 = v201.wrapping_sub(((v204 as u64)));
					(v209, v210) = (v173, v206);
					break 'b20;
				} else {
					(v209, v210) = (v30, v50);
					break 'b20;
				}
			}
			'b23: {
				v211 = bic_r(v12, v209);
				if ((v171 == 0u32)) {
					v214 = bsl_w(v211, splat64(0u64 as u64), splat64(v210 as u64));
					v218 = v214;
					break 'b23;
				} else {
					v216 = any(&v211);
					if v216 {
						'b31: {
							v227 = (((v168 as u64)) as *const u64).read_unaligned();
							v229 = (((v227.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v231 = ceq_r(splat(v229 as u32), v167);
							v232 = and_r(v211, v231);
							v233 = any(&v232);
							if v233 {
								v237 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v238 = (((v168 as u64)) as *const u64).read_unaligned();
								v240 = (((v238.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v243 = bsl_w(v232, splat64(v237.wrapping_sub(((v240 as u64))) as u64), splat64(v210 as u64));
								v244 = orr_r(v209, v232);
								(v247, v248) = (v244, v243);
								break 'b31;
							} else {
								(v247, v248) = (v209, splat64(v210 as u64));
								break 'b31;
							}
						}
						v249 = bic_r(v211, v247);
						if ((v229 == 0u32)) {
							v252 = bsl_w(v249, splat64(0u64 as u64), v248);
							v218 = v252;
							break 'b23;
						} else {
							v254 = any(&v249);
							if v254 {
								'b38: {
									v256 = (((v168 as u64)) as *const u64).read_unaligned();
									v258 = (((v256.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v260 = ceq_r(splat(v258 as u32), v167);
									v261 = and_r(v249, v260);
									v262 = any(&v261);
									if v262 {
										v266 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v267 = (((v168 as u64)) as *const u64).read_unaligned();
										v269 = (((v267.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v272 = bsl_w(v261, splat64(v266.wrapping_sub(((v269 as u64))) as u64), v248);
										v273 = orr_r(v247, v261);
										(v276, v277) = (v273, v272);
										break 'b38;
									} else {
										(v276, v277) = (v247, v248);
										break 'b38;
									}
								}
								v278 = bic_r(v249, v276);
								if ((v258 == 0u32)) {
									v281 = bsl_w(v278, splat64(0u64 as u64), v277);
									v218 = v281;
									break 'b23;
								} else {
									v283 = any(&v278);
									if v283 {
										'b45: {
											v285 = (((v168 as u64)) as *const u64).read_unaligned();
											v287 = (((v285.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v289 = ceq_r(splat(v287 as u32), v167);
											v290 = and_r(v278, v289);
											v291 = any(&v290);
											if v291 {
												v295 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v296 = (((v168 as u64)) as *const u64).read_unaligned();
												v298 = (((v296.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v301 = bsl_w(v290, splat64(v295.wrapping_sub(((v298 as u64))) as u64), v277);
												v302 = orr_r(v276, v290);
												(v305, v306) = (v302, v301);
												break 'b45;
											} else {
												(v305, v306) = (v276, v277);
												break 'b45;
											}
										}
										v307 = bic_r(v278, v305);
										if ((v287 == 0u32)) {
											v310 = bsl_w(v307, splat64(0u64 as u64), v306);
											v218 = v310;
											break 'b23;
										} else {
											v312 = any(&v307);
											if v312 {
												'b52: {
													v314 = (((v168 as u64)) as *const u64).read_unaligned();
													v316 = (((v314.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v318 = ceq_r(splat(v316 as u32), v167);
													v319 = and_r(v307, v318);
													v320 = any(&v319);
													if v320 {
														v324 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v325 = (((v168 as u64)) as *const u64).read_unaligned();
														v327 = (((v325.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v330 = bsl_w(v319, splat64(v324.wrapping_sub(((v327 as u64))) as u64), v306);
														v331 = orr_r(v305, v319);
														(v334, v335) = (v331, v330);
														break 'b52;
													} else {
														(v334, v335) = (v305, v306);
														break 'b52;
													}
												}
												v336 = bic_r(v307, v334);
												if ((v316 == 0u32)) {
													v339 = bsl_w(v336, splat64(0u64 as u64), v335);
													v218 = v339;
													break 'b23;
												} else {
													v341 = any(&v336);
													if v341 {
														'b59: {
															v343 = (((v168 as u64)) as *const u64).read_unaligned();
															v345 = (((v343.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v347 = ceq_r(splat(v345 as u32), v167);
															v348 = and_r(v336, v347);
															v349 = any(&v348);
															if v349 {
																v353 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v354 = (((v168 as u64)) as *const u64).read_unaligned();
																v356 = (((v354.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v359 = bsl_w(v348, splat64(v353.wrapping_sub(((v356 as u64))) as u64), v335);
																v360 = orr_r(v334, v348);
																(v363, v364) = (v360, v359);
																break 'b59;
															} else {
																(v363, v364) = (v334, v335);
																break 'b59;
															}
														}
														v365 = bic_r(v336, v363);
														if ((v345 == 0u32)) {
															v368 = bsl_w(v365, splat64(0u64 as u64), v364);
															v218 = v368;
															break 'b23;
														} else {
															v370 = any(&v365);
															if v370 {
																'b66: {
																	v372 = (((v168 as u64)) as *const u64).read_unaligned();
																	v374 = (((v372.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v376 = ceq_r(splat(v374 as u32), v167);
																	v377 = and_r(v365, v376);
																	v378 = any(&v377);
																	if v378 {
																		v382 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v383 = (((v168 as u64)) as *const u64).read_unaligned();
																		v385 = (((v383.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v388 = bsl_w(v377, splat64(v382.wrapping_sub(((v385 as u64))) as u64), v364);
																		v389 = orr_r(v363, v377);
																		(v392, v393) = (v389, v388);
																		break 'b66;
																	} else {
																		(v392, v393) = (v363, v364);
																		break 'b66;
																	}
																}
																v394 = bic_r(v365, v392);
																if ((v374 == 0u32)) {
																	v397 = bsl_w(v394, splat64(0u64 as u64), v393);
																	v218 = v397;
																	break 'b23;
																} else {
																	v399 = any(&v394);
																	if v399 {
																		'b73: {
																			v401 = (((v168 as u64)) as *const u64).read_unaligned();
																			v403 = (((v401.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v405 = ceq_r(splat(v403 as u32), v167);
																			v406 = and_r(v394, v405);
																			v407 = any(&v406);
																			if v407 {
																				v411 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v412 = (((v168 as u64)) as *const u64).read_unaligned();
																				v414 = (((v412.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v417 = bsl_w(v406, splat64(v411.wrapping_sub(((v414 as u64))) as u64), v393);
																				v418 = orr_r(v392, v406);
																				(v421, v422) = (v418, v417);
																				break 'b73;
																			} else {
																				(v421, v422) = (v392, v393);
																				break 'b73;
																			}
																		}
																		v423 = bic_r(v394, v421);
																		if ((v403 == 0u32)) {
																			v426 = bsl_w(v423, splat64(0u64 as u64), v422);
																			v218 = v426;
																			break 'b23;
																		} else {
																			v428 = bsl_w(v423, splat64(0u64 as u64), v422);
																			v218 = v428;
																			break 'b23;
																		}
																	} else {
																		v218 = v393;
																		break 'b23;
																	}
																}
															} else {
																v218 = v364;
																break 'b23;
															}
														}
													} else {
														v218 = v335;
														break 'b23;
													}
												}
											} else {
												v218 = v306;
												break 'b23;
											}
										}
									} else {
										v218 = v277;
										break 'b23;
									}
								}
							} else {
								v218 = v248;
								break 'b23;
							}
						}
					} else {
						v218 = splat64(v210 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v219 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, v134, 136);
				v221 = add64(v218, cat_w(v219, R([vdupq_n_u32(0); 8])));
				v222 = v90.wrapping_mul(64u32);
				v224 = ceq_r(v91, splat(0u32 as u32));
				v225 = any(&v224);
				if v225 {
					{ let mut b = bits(&v224); if b != 0 { let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(1264) as *mut u32).write_unaligned(v56);
			(st.add(1280) as *mut u64).write_unaligned(v92);
			(st.add(1296) as *mut R<16>).write_unaligned(v139);
			(st.add(1552) as *mut R<8>).write_unaligned(v144);
			(st.add(1680) as *mut R<8>).write_unaligned(v149);
			(st.add(1808) as *mut R<8>).write_unaligned(v151);
			(st.add(1936) as *mut R<8>).write_unaligned(v165);
			(st.add(2064) as *mut u64).write_unaligned(v168);
			(st.add(2080) as *mut R<16>).write_unaligned(v221);
			(st.add(2336) as *mut u32).write_unaligned(v222);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(434, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v56: u32;
	let mut v92: u64;
	let mut v139: R<16>;
	let mut v144: R<8>;
	let mut v149: R<8>;
	let mut v151: R<8>;
	let mut v165: R<8>;
	let mut v168: u64;
	let mut v221: R<16>;
	let mut v222: u32;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v32: u64;
	let mut v436: u32;
	let mut v437: R<8>;
	let mut v440: R<8>;
	let mut v443: R<8>;
	let mut v444: bool;
	let mut v446: u64;
	let mut v447: u64;
	let mut v448: R<8>;
	let mut v449: u64;
	let mut v451: R<8>;
	let mut v452: R<8>;
	let mut v453: u64;
	let mut v455: R<8>;
	let mut v456: R<8>;
	let mut v457: R<8>;
	let mut v458: bool;
	let mut v461: R<8>;
	let mut v471: R<16>;
	let mut v475: R<16>;
	let mut v473: R<16>;
	let mut v462: u32;
	let mut v468: u32;
	let mut v476: R<8>;
	let mut v479: R<8>;
	let mut v480: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v486: R<8>;
	let mut v490: R<8>;
	let mut v492: R<8>;
	let mut v493: R<8>;
	let mut v494: R<8>;
	let mut v496: R<8>;
	let mut v501: R<8>;
	let mut v502: R<8>;
	let mut v503: bool;
	let mut v681: u32;
	let mut v506: R<8>;
	let mut v508: R<8>;
	let mut v509: R<8>;
	let mut v510: R<8>;
	let mut v511: bool;
	let mut v516: R<16>;
	let mut v522: bool;
	let mut v524: u64;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v528: u64;
	let mut v529: R<8>;
	let mut v530: bool;
	let mut v533: R<8>;
	let mut v534: u64;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v538: u64;
	let mut v540: R<8>;
	let mut v541: R<8>;
	let mut v542: R<8>;
	let mut v543: bool;
	let mut v593: R<8>;
	let mut v594: R<16>;
	let mut v546: R<16>;
	let mut v550: R<16>;
	let mut v548: R<16>;
	let mut v595: bool;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v556: R<16>;
	let mut v557: R<8>;
	let mut v558: R<8>;
	let mut v559: bool;
	let mut v600: u64;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: bool;
	let mut v562: R<8>;
	let mut v565: R<8>;
	let mut v566: R<8>;
	let mut v567: R<16>;
	let mut v568: R<8>;
	let mut v569: R<8>;
	let mut v570: bool;
	let mut v608: R<8>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: bool;
	let mut v598: R<8>;
	let mut v573: R<8>;
	let mut v576: R<8>;
	let mut v577: R<8>;
	let mut v578: R<16>;
	let mut v579: R<16>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v583: R<8>;
	let mut v584: R<8>;
	let mut v585: R<16>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v590: R<16>;
	let mut v616: R<8>;
	let mut v617: u64;
	let mut v619: R<8>;
	let mut v620: R<8>;
	let mut v621: u64;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v625: R<8>;
	let mut v626: bool;
	let mut v629: R<16>;
	let mut v632: R<16>;
	let mut v636: R<16>;
	let mut v634: R<16>;
	let mut v630: R<16>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v642: R<16>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: bool;
	let mut v648: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: R<16>;
	let mut v654: R<8>;
	let mut v655: R<8>;
	let mut v656: bool;
	let mut v659: R<8>;
	let mut v662: R<8>;
	let mut v663: R<8>;
	let mut v664: R<16>;
	let mut v665: R<16>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: R<16>;
	let mut v672: R<8>;
	let mut v673: R<8>;
	let mut v675: R<16>;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v56 = (st.add(1264) as *const u32).read_unaligned();
	v92 = (st.add(1280) as *const u64).read_unaligned();
	v139 = (st.add(1296) as *const R<16>).read_unaligned();
	v144 = (st.add(1552) as *const R<8>).read_unaligned();
	v149 = (st.add(1680) as *const R<8>).read_unaligned();
	v151 = (st.add(1808) as *const R<8>).read_unaligned();
	v165 = (st.add(1936) as *const R<8>).read_unaligned();
	v168 = (st.add(2064) as *const u64).read_unaligned();
	v221 = (st.add(2080) as *const R<16>).read_unaligned();
	v222 = (st.add(2336) as *const u32).read_unaligned();
	v436 = 0u32;
	'l1: loop {
		'b6: {
			v437 = add_r(v151, splat(v436 as u32));
			v440 = cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v165.0[r], vdupq_n_s32(-(((v436 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
			v443 = and_r(v440, cgt_r(v437, splat(0u32 as u32)));
			v444 = any(&v443);
			if v444 {
				'b7: {
					v446 = v92.wrapping_add(72u64);
					v447 = (((v446 as u64)) as *const u64).read_unaligned();
					v448 = sub_r(v437, splat(1u32 as u32));
					v449 = (l64(v221)[first(&v443) & 31] as u64);
					v451 = eq64(v221, splat64(v449 as u64));
					v452 = bic_r(v443, v451);
					v453 = (l64(v139)[first(&v443) & 31] as u64);
					v455 = eq64(v139, splat64(v453 as u64));
					v456 = bic_r(v443, v455);
					v457 = orr_r(v452, v456);
					v458 = any(&v457);
					if v458 {
						v471 = b1_clif_f16_get(cx, fp.wrapping_add(44032), v443[0], v443[1], v443[2], v443[3], v443[4], v443[5], v443[6], v443[7], v221[0], v221[1], v221[2], v221[3], v221[4], v221[5], v221[6], v221[7], v221[8], v221[9], v221[10], v221[11], v221[12], v221[13], v221[14], v221[15], v139[0], v139[1], v139[2], v139[3], v139[4], v139[5], v139[6], v139[7], v139[8], v139[9], v139[10], v139[11], v139[12], v139[13], v139[14], v139[15], v447, 0u32, v448[0], v448[1], v448[2], v448[3], v448[4], v448[5], v448[6], v448[7]);
						v475 = v471;
						break 'b7;
					} else {
						v473 = b2_clif_f16_get(cx, fp.wrapping_add(44032), v443[0], v443[1], v443[2], v443[3], v443[4], v443[5], v443[6], v443[7], v449, v453, v447, 0u32, v448[0], v448[1], v448[2], v448[3], v448[4], v448[5], v448[6], v448[7]);
						v475 = v473;
						break 'b7;
					}
				}
				v476 = lo::<8, 16>(v475);
				v479 = ceq_r(and_r(v476, splat(1u32 as u32)), splat(0u32 as u32));
				v480 = bic_r(v443, v479);
				v483 = cne_r(and_r(v476, splat(2u32 as u32)), splat(0u32 as u32));
				v484 = bic_r(v480, v483);
				v486 = sub_r(v437, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v476.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v490 = bsl_r(v443, bsl_r(v480, bsl_r(v484, orr_r(splat(2147483648u32 as u32), v486), v486), v448), splat(4294967295u32 as u32));
				v492 = cne_r(and_r(v490, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v493 = v492;
				v494 = and_r(v443, v493);
				v496 = and_r(v490, splat(((!2147483648u32)) as u32));
				v501 = and_r(v492, clt_r(add_r(v144, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v496.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) })), splat(v222 as u32)));
				v502 = and_r(v443, v501);
				v503 = any(&v502);
				if v503 {
					'b14: {
						v506 = { let b = bits(&v502); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
						v508 = clt_r(v506, splat(256u32 as u32));
						v509 = and_r(v502, v508);
						v510 = bic_r(v502, v508);
						v511 = any(&v509);
						if v511 {
							v516 = add64(splat64(v32 as u64), mul64(cat_w(v506, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v506); stj_u32(v509, add_r(mul_r(v91, splat(32u32 as u32)), splat(v436 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v522 = any(&v510);
					if v522 {
						'b21: {
							v524 = (((v446 as u64)) as *const u64).read_unaligned();
							v526 = ceq_r(v496, splat(0u32 as u32));
							v527 = and_r(v510, v526);
							v528 = (4294967295u32 as u64);
							v529 = bic_r(v510, v527);
							v530 = any(&v529);
							if v530 {
								'b22: {
									v533 = sub_r(v496, splat(1u32 as u32));
									v534 = (l64(v221)[first(&v529) & 31] as u64);
									v536 = eq64(v221, splat64(v534 as u64));
									v537 = bic_r(v529, v536);
									v538 = (l64(v139)[first(&v529) & 31] as u64);
									v540 = eq64(v139, splat64(v538 as u64));
									v541 = bic_r(v529, v540);
									v542 = orr_r(v537, v541);
									v543 = any(&v542);
									if v543 {
										v546 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v529[0], v529[1], v529[2], v529[3], v529[4], v529[5], v529[6], v529[7], v221[0], v221[1], v221[2], v221[3], v221[4], v221[5], v221[6], v221[7], v221[8], v221[9], v221[10], v221[11], v221[12], v221[13], v221[14], v221[15], v139[0], v139[1], v139[2], v139[3], v139[4], v139[5], v139[6], v139[7], v139[8], v139[9], v139[10], v139[11], v139[12], v139[13], v139[14], v139[15], v524, 0u32, v533[0], v533[1], v533[2], v533[3], v533[4], v533[5], v533[6], v533[7]);
										v550 = v546;
										break 'b22;
									} else {
										v548 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v529[0], v529[1], v529[2], v529[3], v529[4], v529[5], v529[6], v529[7], v534, v538, v524, 0u32, v533[0], v533[1], v533[2], v533[3], v533[4], v533[5], v533[6], v533[7]);
										v550 = v548;
										break 'b22;
									}
								}
								v553 = eq64(and_r(v550, splat64(1u64 as u64)), splat64(0u64 as u64));
								v554 = and_r(v529, v553);
								v556 = bsl_w(v554, cat_w(v533, R([vdupq_n_u32(0); 8])), splat64(v528 as u64));
								v557 = orr_r(v527, v554);
								v558 = bic_r(v529, v557);
								v559 = any(&v558);
								if v559 {
									v562 = lo::<8, 16>(shr64(v550, (2u64 as u32) % 64));
									v565 = cge_r(sub_r(v562, splat(1u32 as u32)), v496);
									v566 = and_r(v558, v565);
									v567 = bsl_w(v566, splat64(v528 as u64), v556);
									v568 = orr_r(v557, v566);
									v569 = bic_r(v558, v568);
									v570 = any(&v569);
									if v570 {
										v573 = sub_r(v496, v562);
										v576 = ne64(and_r(v550, splat64(2u64 as u64)), splat64(0u64 as u64));
										v577 = and_r(v569, v576);
										v578 = cat_w(v573, R([vdupq_n_u32(0); 8]));
										v579 = bsl_w(v577, v578, v567);
										v580 = orr_r(v568, v577);
										v581 = bic_r(v569, v580);
										v583 = ceq_r(v573, splat(0u32 as u32));
										v584 = and_r(v581, v583);
										v585 = bsl_w(v584, splat64(v528 as u64), v579);
										v586 = orr_r(v580, v584);
										v587 = bic_r(v581, v586);
										v590 = bsl_w(v587, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v578), v585);
										(v593, v594) = (v510, v590);
										break 'b21;
									} else {
										(v593, v594) = (v510, v567);
										break 'b21;
									}
								} else {
									(v593, v594) = (v510, v556);
									break 'b21;
								}
							} else {
								(v593, v594) = (v510, splat64(v528 as u64));
								break 'b21;
							}
						}
						'l21: loop {
							'b29: {
								v595 = any(&v593);
								if v595 {
									v600 = 1u64.wrapping_shl(32u64 as u32);
									v603 = ne64(and_r(v594, splat64(v600 as u64)), splat64(0u64 as u64));
									v604 = and_r(v593, v603);
									v605 = any(&v604);
									if v605 {
										'b36: {
											v608 = lo::<8, 16>(v594);
											v610 = ceq_r(v608, splat(0u32 as u32));
											v611 = and_r(v604, v610);
											v612 = bic_r(v604, v611);
											v613 = any(&v612);
											if v613 {
												'b37: {
													v616 = sub_r(v608, splat(1u32 as u32));
													v617 = (l64(v221)[first(&v612) & 31] as u64);
													v619 = eq64(v221, splat64(v617 as u64));
													v620 = bic_r(v612, v619);
													v621 = (l64(v139)[first(&v612) & 31] as u64);
													v623 = eq64(v139, splat64(v621 as u64));
													v624 = bic_r(v612, v623);
													v625 = orr_r(v620, v624);
													v626 = any(&v625);
													if v626 {
														v632 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v612[0], v612[1], v612[2], v612[3], v612[4], v612[5], v612[6], v612[7], v221[0], v221[1], v221[2], v221[3], v221[4], v221[5], v221[6], v221[7], v221[8], v221[9], v221[10], v221[11], v221[12], v221[13], v221[14], v221[15], v139[0], v139[1], v139[2], v139[3], v139[4], v139[5], v139[6], v139[7], v139[8], v139[9], v139[10], v139[11], v139[12], v139[13], v139[14], v139[15], v524, 0u32, v616[0], v616[1], v616[2], v616[3], v616[4], v616[5], v616[6], v616[7]);
														v636 = v632;
														break 'b37;
													} else {
														v634 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v612[0], v612[1], v612[2], v612[3], v612[4], v612[5], v612[6], v612[7], v617, v621, v524, 0u32, v616[0], v616[1], v616[2], v616[3], v616[4], v616[5], v616[6], v616[7]);
														v636 = v634;
														break 'b37;
													}
												}
												v639 = eq64(and_r(v636, splat64(1u64 as u64)), splat64(0u64 as u64));
												v640 = and_r(v612, v639);
												v642 = bsl_w(v640, cat_w(v616, R([vdupq_n_u32(0); 8])), splat64(v528 as u64));
												v643 = orr_r(v611, v640);
												v644 = bic_r(v612, v643);
												v645 = any(&v644);
												if v645 {
													v648 = lo::<8, 16>(shr64(v636, (2u64 as u32) % 64));
													v651 = cge_r(sub_r(v648, splat(1u32 as u32)), v608);
													v652 = and_r(v644, v651);
													v653 = bsl_w(v652, splat64(v528 as u64), v642);
													v654 = orr_r(v643, v652);
													v655 = bic_r(v644, v654);
													v656 = any(&v655);
													if v656 {
														v659 = sub_r(v608, v648);
														v662 = ne64(and_r(v636, splat64(2u64 as u64)), splat64(0u64 as u64));
														v663 = and_r(v655, v662);
														v664 = cat_w(v659, R([vdupq_n_u32(0); 8]));
														v665 = bsl_w(v663, v664, v653);
														v666 = orr_r(v654, v663);
														v667 = bic_r(v655, v666);
														v669 = ceq_r(v659, splat(0u32 as u32));
														v670 = and_r(v667, v669);
														v671 = bsl_w(v670, splat64(v528 as u64), v665);
														v672 = orr_r(v666, v670);
														v673 = bic_r(v667, v672);
														v675 = bsl_w(v673, orr_r(splat64(v600 as u64), v664), v671);
														v629 = v675;
														break 'b36;
													} else {
														v629 = v653;
														break 'b36;
													}
												} else {
													v629 = v642;
													break 'b36;
												}
											} else {
												v629 = splat64(v528 as u64);
												break 'b36;
											}
										}
										v630 = bsl_w(v604, v629, v594);
										(v593, v594) = (v604, v630);
										continue 'l21;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v598 = bsl_r(v510, (lo::<8, 16>(v594)), v490);
							v461 = v598;
							break 'b6;
						}
					} else {
						v461 = v490;
						break 'b6;
					}
				} else {
					v461 = v490;
					break 'b6;
				}
			} else {
				v461 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		v462 = v436.wrapping_mul(64u32);
		{ let v: R<8> = v461; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v462 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
		v468 = v436.wrapping_add(1u32);
		if ((v468 < 32u32)) {
			v436 = v468;
			continue 'l1;
		} else {
			(st.add(1264) as *mut u32).write_unaligned(v56);
			(st.add(1280) as *mut u64).write_unaligned(v92);
			(st.add(1552) as *mut R<8>).write_unaligned(v144);
			(st.add(1680) as *mut R<8>).write_unaligned(v149);
			(st.add(2064) as *mut u64).write_unaligned(v168);
			(st.add(2336) as *mut u32).write_unaligned(v222);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(679, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v56: u32;
	let mut v92: u64;
	let mut v144: R<8>;
	let mut v149: R<8>;
	let mut v168: u64;
	let mut v222: u32;
	let mut v32: u64;
	let mut v12: R<8>;
	let mut v91: R<8>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v50: u64;
	let mut v681: u32;
	let mut v686: u32;
	let mut v688: R<8>;
	let mut v689: R<8>;
	let mut v690: bool;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: bool;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v705: R<8>;
	let mut v708: R<8>;
	let mut v709: R<8>;
	let mut v710: R<8>;
	let mut v1141: u32;
	let mut v711: bool;
	let mut v734: R<8>;
	let mut v735: R<8>;
	let mut v736: bool;
	let mut v740: R<8>;
	let mut v745: R<8>;
	let mut v746: R<8>;
	let mut v750: R<8>;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: R<8>;
	let mut v715: R<16>;
	let mut v718: R<8>;
	let mut v721: R<16>;
	let mut v723: R<8>;
	let mut v724: u64;
	let mut v726: u32;
	let mut v728: R<8>;
	let mut v729: R<8>;
	let mut v730: bool;
	let mut v757: u64;
	let mut v758: u64;
	let mut v760: u32;
	let mut v762: u64;
	let mut v765: R<8>;
	let mut v766: u64;
	let mut v767: R<8>;
	let mut v770: R<16>;
	let mut v774: R<16>;
	let mut v772: bool;
	let mut v775: R<8>;
	let mut v777: R<16>;
	let mut v779: u64;
	let mut v780: R<8>;
	let mut v782: R<8>;
	let mut v784: R<8>;
	let mut v785: R<8>;
	let mut v786: u64;
	let mut v787: R<8>;
	let mut v788: bool;
	let mut v790: u64;
	let mut v792: u32;
	let mut v794: R<8>;
	let mut v795: R<8>;
	let mut v796: bool;
	let mut v993: R<8>;
	let mut v994: u64;
	let mut v996: R<8>;
	let mut v997: R<8>;
	let mut v998: u64;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1002: R<8>;
	let mut v1003: bool;
	let mut v1053: R<8>;
	let mut v1054: R<16>;
	let mut v800: u64;
	let mut v801: u64;
	let mut v803: u32;
	let mut v806: R<16>;
	let mut v807: R<8>;
	let mut v810: R<8>;
	let mut v811: R<16>;
	let mut v1006: R<16>;
	let mut v1010: R<16>;
	let mut v1008: R<16>;
	let mut v1055: bool;
	let mut v812: R<8>;
	let mut v1013: R<8>;
	let mut v1014: R<8>;
	let mut v1016: R<16>;
	let mut v1017: R<8>;
	let mut v1018: R<8>;
	let mut v1019: bool;
	let mut v1060: u64;
	let mut v1063: R<8>;
	let mut v1064: R<8>;
	let mut v1065: bool;
	let mut v815: R<16>;
	let mut v817: bool;
	let mut v1022: R<8>;
	let mut v1025: R<8>;
	let mut v1026: R<8>;
	let mut v1027: R<16>;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1030: bool;
	let mut v1068: R<8>;
	let mut v1070: R<8>;
	let mut v1071: R<8>;
	let mut v1072: R<8>;
	let mut v1073: bool;
	let mut v819: u64;
	let mut v821: u32;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: bool;
	let mut v1033: R<8>;
	let mut v1036: R<8>;
	let mut v1037: R<8>;
	let mut v1038: R<16>;
	let mut v1039: R<16>;
	let mut v1040: R<8>;
	let mut v1041: R<8>;
	let mut v1043: R<8>;
	let mut v1044: R<8>;
	let mut v1045: R<16>;
	let mut v1046: R<8>;
	let mut v1047: R<8>;
	let mut v1050: R<16>;
	let mut v1076: R<8>;
	let mut v1077: u64;
	let mut v1079: R<8>;
	let mut v1080: R<8>;
	let mut v1081: u64;
	let mut v1083: R<8>;
	let mut v1084: R<8>;
	let mut v1085: R<8>;
	let mut v1086: bool;
	let mut v1089: R<16>;
	let mut v1138: R<8>;
	let mut v829: u64;
	let mut v830: u64;
	let mut v832: u32;
	let mut v835: R<16>;
	let mut v836: R<8>;
	let mut v839: R<8>;
	let mut v840: R<16>;
	let mut v1092: R<16>;
	let mut v1096: R<16>;
	let mut v1094: R<16>;
	let mut v1090: R<16>;
	let mut v841: R<8>;
	let mut v1099: R<8>;
	let mut v1100: R<8>;
	let mut v1102: R<16>;
	let mut v1103: R<8>;
	let mut v1104: R<8>;
	let mut v1105: bool;
	let mut v844: R<16>;
	let mut v846: bool;
	let mut v1108: R<8>;
	let mut v1111: R<8>;
	let mut v1112: R<8>;
	let mut v1113: R<16>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1116: bool;
	let mut v848: u64;
	let mut v850: u32;
	let mut v852: R<8>;
	let mut v853: R<8>;
	let mut v854: bool;
	let mut v1119: R<8>;
	let mut v1122: R<8>;
	let mut v1123: R<8>;
	let mut v1124: R<16>;
	let mut v1125: R<16>;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1129: R<8>;
	let mut v1130: R<8>;
	let mut v1131: R<16>;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1135: R<16>;
	let mut v858: u64;
	let mut v859: u64;
	let mut v861: u32;
	let mut v864: R<16>;
	let mut v865: R<8>;
	let mut v868: R<8>;
	let mut v869: R<16>;
	let mut v870: R<8>;
	let mut v873: R<16>;
	let mut v875: bool;
	let mut v877: u64;
	let mut v879: u32;
	let mut v881: R<8>;
	let mut v882: R<8>;
	let mut v883: bool;
	let mut v887: u64;
	let mut v888: u64;
	let mut v890: u32;
	let mut v893: R<16>;
	let mut v894: R<8>;
	let mut v897: R<8>;
	let mut v898: R<16>;
	let mut v899: R<8>;
	let mut v902: R<16>;
	let mut v904: bool;
	let mut v906: u64;
	let mut v908: u32;
	let mut v910: R<8>;
	let mut v911: R<8>;
	let mut v912: bool;
	let mut v916: u64;
	let mut v917: u64;
	let mut v919: u32;
	let mut v922: R<16>;
	let mut v923: R<8>;
	let mut v926: R<8>;
	let mut v927: R<16>;
	let mut v928: R<8>;
	let mut v931: R<16>;
	let mut v933: bool;
	let mut v935: u64;
	let mut v937: u32;
	let mut v939: R<8>;
	let mut v940: R<8>;
	let mut v941: bool;
	let mut v945: u64;
	let mut v946: u64;
	let mut v948: u32;
	let mut v951: R<16>;
	let mut v952: R<8>;
	let mut v955: R<8>;
	let mut v956: R<16>;
	let mut v957: R<8>;
	let mut v960: R<16>;
	let mut v962: bool;
	let mut v964: u64;
	let mut v966: u32;
	let mut v968: R<8>;
	let mut v969: R<8>;
	let mut v970: bool;
	let mut v974: u64;
	let mut v975: u64;
	let mut v977: u32;
	let mut v980: R<16>;
	let mut v981: R<8>;
	let mut v984: R<8>;
	let mut v985: R<16>;
	let mut v986: R<8>;
	let mut v989: R<16>;
	let mut v991: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v91 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v50 = 0u64;
	v56 = (st.add(1264) as *const u32).read_unaligned();
	v92 = (st.add(1280) as *const u64).read_unaligned();
	v144 = (st.add(1552) as *const R<8>).read_unaligned();
	v149 = (st.add(1680) as *const R<8>).read_unaligned();
	v168 = (st.add(2064) as *const u64).read_unaligned();
	v222 = (st.add(2336) as *const u32).read_unaligned();
	'b3: {
		v681 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v681 < 256u32)) {
			v686 = v681;
			break 'b3;
		} else {
			v686 = 256u32;
			break 'b3;
		}
	}
	(v688, v689) = (v12, v91);
	'l4: loop {
		'b9: {
			v690 = any(&v688);
			if v690 {
				v695 = clt_r(v689, splat(v686 as u32));
				v696 = and_r(v688, v695);
				v697 = any(&v696);
				if v697 {
					v703 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v696, v689), 4);
					v704 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v703.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
					v705 = add_r(splat(v222 as u32), v704);
					(v708, v709, v710) = (v696, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v711 = any(&v708);
							if v711 {
								v734 = cgt_r(sub_r(v709, v710), splat(1u32 as u32));
								v735 = and_r(v708, v734);
								v736 = any(&v735);
								if v736 {
									v740 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v710, v709).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
									v745 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v735, v740), 136);
									v746 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v745.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
									v750 = cle_r(add_r(v746, mul_r(splat(2u32 as u32), v740)), v705);
									v751 = and_r(v735, v750);
									v752 = bic_r(v735, v750);
									v753 = bsl_r(v751, v740, v710);
									v754 = bsl_r(v752, v740, v709);
									(v708, v709, v710) = (v735, v754, v753);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v715 = add64(splat64(v13 as u64), mul64(cat_w(v710, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
							v718 = add_r(mul_r(and_r(v703, splat(31)), splat(64u32 as u32)), v704);
							v721 = add64(splat64(v31 as u64), mul64(cat_w(v718, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v723 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v696, v710), 136);
							v724 = (((v168 as u64)) as *const u64).read_unaligned();
							v726 = (((v724.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v728 = ceq_r(splat(v726 as u32), v723);
							v729 = and_r(v696, v728);
							v730 = any(&v729);
							if v730 {
								v757 = (((v92 as u64)) as *const u64).read_unaligned();
								v758 = (((v168 as u64)) as *const u64).read_unaligned();
								v760 = (((v758.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v762 = v757.wrapping_sub(((v760 as u64)));
								(v765, v766) = (v729, v762);
								break 'b18;
							} else {
								(v765, v766) = (v30, v50);
								break 'b18;
							}
						}
						'b21: {
							v767 = bic_r(v696, v765);
							if ((v726 == 0u32)) {
								v770 = bsl_w(v767, splat64(0u64 as u64), splat64(v766 as u64));
								v774 = v770;
								break 'b21;
							} else {
								v772 = any(&v767);
								if v772 {
									'b31: {
										v790 = (((v168 as u64)) as *const u64).read_unaligned();
										v792 = (((v790.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v794 = ceq_r(splat(v792 as u32), v723);
										v795 = and_r(v767, v794);
										v796 = any(&v795);
										if v796 {
											v800 = (((v92.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v801 = (((v168 as u64)) as *const u64).read_unaligned();
											v803 = (((v801.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v806 = bsl_w(v795, splat64(v800.wrapping_sub(((v803 as u64))) as u64), splat64(v766 as u64));
											v807 = orr_r(v765, v795);
											(v810, v811) = (v807, v806);
											break 'b31;
										} else {
											(v810, v811) = (v765, splat64(v766 as u64));
											break 'b31;
										}
									}
									v812 = bic_r(v767, v810);
									if ((v792 == 0u32)) {
										v815 = bsl_w(v812, splat64(0u64 as u64), v811);
										v774 = v815;
										break 'b21;
									} else {
										v817 = any(&v812);
										if v817 {
											'b55: {
												v819 = (((v168 as u64)) as *const u64).read_unaligned();
												v821 = (((v819.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v823 = ceq_r(splat(v821 as u32), v723);
												v824 = and_r(v812, v823);
												v825 = any(&v824);
												if v825 {
													v829 = (((v92.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v830 = (((v168 as u64)) as *const u64).read_unaligned();
													v832 = (((v830.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v835 = bsl_w(v824, splat64(v829.wrapping_sub(((v832 as u64))) as u64), v811);
													v836 = orr_r(v810, v824);
													(v839, v840) = (v836, v835);
													break 'b55;
												} else {
													(v839, v840) = (v810, v811);
													break 'b55;
												}
											}
											v841 = bic_r(v812, v839);
											if ((v821 == 0u32)) {
												v844 = bsl_w(v841, splat64(0u64 as u64), v840);
												v774 = v844;
												break 'b21;
											} else {
												v846 = any(&v841);
												if v846 {
													'b67: {
														v848 = (((v168 as u64)) as *const u64).read_unaligned();
														v850 = (((v848.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v852 = ceq_r(splat(v850 as u32), v723);
														v853 = and_r(v841, v852);
														v854 = any(&v853);
														if v854 {
															v858 = (((v92.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v859 = (((v168 as u64)) as *const u64).read_unaligned();
															v861 = (((v859.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v864 = bsl_w(v853, splat64(v858.wrapping_sub(((v861 as u64))) as u64), v840);
															v865 = orr_r(v839, v853);
															(v868, v869) = (v865, v864);
															break 'b67;
														} else {
															(v868, v869) = (v839, v840);
															break 'b67;
														}
													}
													v870 = bic_r(v841, v868);
													if ((v850 == 0u32)) {
														v873 = bsl_w(v870, splat64(0u64 as u64), v869);
														v774 = v873;
														break 'b21;
													} else {
														v875 = any(&v870);
														if v875 {
															'b74: {
																v877 = (((v168 as u64)) as *const u64).read_unaligned();
																v879 = (((v877.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v881 = ceq_r(splat(v879 as u32), v723);
																v882 = and_r(v870, v881);
																v883 = any(&v882);
																if v883 {
																	v887 = (((v92.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v888 = (((v168 as u64)) as *const u64).read_unaligned();
																	v890 = (((v888.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v893 = bsl_w(v882, splat64(v887.wrapping_sub(((v890 as u64))) as u64), v869);
																	v894 = orr_r(v868, v882);
																	(v897, v898) = (v894, v893);
																	break 'b74;
																} else {
																	(v897, v898) = (v868, v869);
																	break 'b74;
																}
															}
															v899 = bic_r(v870, v897);
															if ((v879 == 0u32)) {
																v902 = bsl_w(v899, splat64(0u64 as u64), v898);
																v774 = v902;
																break 'b21;
															} else {
																v904 = any(&v899);
																if v904 {
																	'b81: {
																		v906 = (((v168 as u64)) as *const u64).read_unaligned();
																		v908 = (((v906.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v910 = ceq_r(splat(v908 as u32), v723);
																		v911 = and_r(v899, v910);
																		v912 = any(&v911);
																		if v912 {
																			v916 = (((v92.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v917 = (((v168 as u64)) as *const u64).read_unaligned();
																			v919 = (((v917.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v922 = bsl_w(v911, splat64(v916.wrapping_sub(((v919 as u64))) as u64), v898);
																			v923 = orr_r(v897, v911);
																			(v926, v927) = (v923, v922);
																			break 'b81;
																		} else {
																			(v926, v927) = (v897, v898);
																			break 'b81;
																		}
																	}
																	v928 = bic_r(v899, v926);
																	if ((v908 == 0u32)) {
																		v931 = bsl_w(v928, splat64(0u64 as u64), v927);
																		v774 = v931;
																		break 'b21;
																	} else {
																		v933 = any(&v928);
																		if v933 {
																			'b88: {
																				v935 = (((v168 as u64)) as *const u64).read_unaligned();
																				v937 = (((v935.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v939 = ceq_r(splat(v937 as u32), v723);
																				v940 = and_r(v928, v939);
																				v941 = any(&v940);
																				if v941 {
																					v945 = (((v92.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v946 = (((v168 as u64)) as *const u64).read_unaligned();
																					v948 = (((v946.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v951 = bsl_w(v940, splat64(v945.wrapping_sub(((v948 as u64))) as u64), v927);
																					v952 = orr_r(v926, v940);
																					(v955, v956) = (v952, v951);
																					break 'b88;
																				} else {
																					(v955, v956) = (v926, v927);
																					break 'b88;
																				}
																			}
																			v957 = bic_r(v928, v955);
																			if ((v937 == 0u32)) {
																				v960 = bsl_w(v957, splat64(0u64 as u64), v956);
																				v774 = v960;
																				break 'b21;
																			} else {
																				v962 = any(&v957);
																				if v962 {
																					'b95: {
																						v964 = (((v168 as u64)) as *const u64).read_unaligned();
																						v966 = (((v964.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v968 = ceq_r(splat(v966 as u32), v723);
																						v969 = and_r(v957, v968);
																						v970 = any(&v969);
																						if v970 {
																							v974 = (((v92.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v975 = (((v168 as u64)) as *const u64).read_unaligned();
																							v977 = (((v975.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v980 = bsl_w(v969, splat64(v974.wrapping_sub(((v977 as u64))) as u64), v956);
																							v981 = orr_r(v955, v969);
																							(v984, v985) = (v981, v980);
																							break 'b95;
																						} else {
																							(v984, v985) = (v955, v956);
																							break 'b95;
																						}
																					}
																					v986 = bic_r(v957, v984);
																					if ((v966 == 0u32)) {
																						v989 = bsl_w(v986, splat64(0u64 as u64), v985);
																						v774 = v989;
																						break 'b21;
																					} else {
																						v991 = bsl_w(v986, splat64(0u64 as u64), v985);
																						v774 = v991;
																						break 'b21;
																					}
																				} else {
																					v774 = v956;
																					break 'b21;
																				}
																			}
																		} else {
																			v774 = v927;
																			break 'b21;
																		}
																	}
																} else {
																	v774 = v898;
																	break 'b21;
																}
															}
														} else {
															v774 = v869;
															break 'b21;
														}
													}
												} else {
													v774 = v840;
													break 'b21;
												}
											}
										} else {
											v774 = v811;
											break 'b21;
										}
									}
								} else {
									v774 = splat64(v766 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v775 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v696, v710), 136);
							v777 = add64(v774, cat_w(v775, R([vdupq_n_u32(0); 8])));
							v779 = (((v92.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v780 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v696, v718), 4);
							v782 = and_r(v780, splat(((!2147483648u32)) as u32));
							v784 = ceq_r(v782, splat(0u32 as u32));
							v785 = and_r(v696, v784);
							v786 = (4294967295u32 as u64);
							v787 = bic_r(v696, v785);
							v788 = any(&v787);
							if v788 {
								'b32: {
									v993 = sub_r(v782, splat(1u32 as u32));
									v994 = (l64(v777)[first(&v787) & 31] as u64);
									v996 = eq64(v777, splat64(v994 as u64));
									v997 = bic_r(v787, v996);
									v998 = (l64(v715)[first(&v787) & 31] as u64);
									v1000 = eq64(v715, splat64(v998 as u64));
									v1001 = bic_r(v787, v1000);
									v1002 = orr_r(v997, v1001);
									v1003 = any(&v1002);
									if v1003 {
										v1006 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v787[0], v787[1], v787[2], v787[3], v787[4], v787[5], v787[6], v787[7], v777[0], v777[1], v777[2], v777[3], v777[4], v777[5], v777[6], v777[7], v777[8], v777[9], v777[10], v777[11], v777[12], v777[13], v777[14], v777[15], v715[0], v715[1], v715[2], v715[3], v715[4], v715[5], v715[6], v715[7], v715[8], v715[9], v715[10], v715[11], v715[12], v715[13], v715[14], v715[15], v779, 0u32, v993[0], v993[1], v993[2], v993[3], v993[4], v993[5], v993[6], v993[7]);
										v1010 = v1006;
										break 'b32;
									} else {
										v1008 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v787[0], v787[1], v787[2], v787[3], v787[4], v787[5], v787[6], v787[7], v994, v998, v779, 0u32, v993[0], v993[1], v993[2], v993[3], v993[4], v993[5], v993[6], v993[7]);
										v1010 = v1008;
										break 'b32;
									}
								}
								v1013 = eq64(and_r(v1010, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1014 = and_r(v787, v1013);
								v1016 = bsl_w(v1014, cat_w(v993, R([vdupq_n_u32(0); 8])), splat64(v786 as u64));
								v1017 = orr_r(v785, v1014);
								v1018 = bic_r(v787, v1017);
								v1019 = any(&v1018);
								if v1019 {
									v1022 = lo::<8, 16>(shr64(v1010, (2u64 as u32) % 64));
									v1025 = cge_r(sub_r(v1022, splat(1u32 as u32)), v782);
									v1026 = and_r(v1018, v1025);
									v1027 = bsl_w(v1026, splat64(v786 as u64), v1016);
									v1028 = orr_r(v1017, v1026);
									v1029 = bic_r(v1018, v1028);
									v1030 = any(&v1029);
									if v1030 {
										v1033 = sub_r(v782, v1022);
										v1036 = ne64(and_r(v1010, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1037 = and_r(v1029, v1036);
										v1038 = cat_w(v1033, R([vdupq_n_u32(0); 8]));
										v1039 = bsl_w(v1037, v1038, v1027);
										v1040 = orr_r(v1028, v1037);
										v1041 = bic_r(v1029, v1040);
										v1043 = ceq_r(v1033, splat(0u32 as u32));
										v1044 = and_r(v1041, v1043);
										v1045 = bsl_w(v1044, splat64(v786 as u64), v1039);
										v1046 = orr_r(v1040, v1044);
										v1047 = bic_r(v1041, v1046);
										v1050 = bsl_w(v1047, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1038), v1045);
										(v1053, v1054) = (v696, v1050);
										break 'b30;
									} else {
										(v1053, v1054) = (v696, v1027);
										break 'b30;
									}
								} else {
									(v1053, v1054) = (v696, v1016);
									break 'b30;
								}
							} else {
								(v1053, v1054) = (v696, splat64(v786 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1055 = any(&v1053);
								if v1055 {
									v1060 = 1u64.wrapping_shl(32u64 as u32);
									v1063 = ne64(and_r(v1054, splat64(v1060 as u64)), splat64(0u64 as u64));
									v1064 = and_r(v1053, v1063);
									v1065 = any(&v1064);
									if v1065 {
										'b54: {
											v1068 = lo::<8, 16>(v1054);
											v1070 = ceq_r(v1068, splat(0u32 as u32));
											v1071 = and_r(v1064, v1070);
											v1072 = bic_r(v1064, v1071);
											v1073 = any(&v1072);
											if v1073 {
												'b56: {
													v1076 = sub_r(v1068, splat(1u32 as u32));
													v1077 = (l64(v777)[first(&v1072) & 31] as u64);
													v1079 = eq64(v777, splat64(v1077 as u64));
													v1080 = bic_r(v1072, v1079);
													v1081 = (l64(v715)[first(&v1072) & 31] as u64);
													v1083 = eq64(v715, splat64(v1081 as u64));
													v1084 = bic_r(v1072, v1083);
													v1085 = orr_r(v1080, v1084);
													v1086 = any(&v1085);
													if v1086 {
														v1092 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v1072[0], v1072[1], v1072[2], v1072[3], v1072[4], v1072[5], v1072[6], v1072[7], v777[0], v777[1], v777[2], v777[3], v777[4], v777[5], v777[6], v777[7], v777[8], v777[9], v777[10], v777[11], v777[12], v777[13], v777[14], v777[15], v715[0], v715[1], v715[2], v715[3], v715[4], v715[5], v715[6], v715[7], v715[8], v715[9], v715[10], v715[11], v715[12], v715[13], v715[14], v715[15], v779, 0u32, v1076[0], v1076[1], v1076[2], v1076[3], v1076[4], v1076[5], v1076[6], v1076[7]);
														v1096 = v1092;
														break 'b56;
													} else {
														v1094 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v1072[0], v1072[1], v1072[2], v1072[3], v1072[4], v1072[5], v1072[6], v1072[7], v1077, v1081, v779, 0u32, v1076[0], v1076[1], v1076[2], v1076[3], v1076[4], v1076[5], v1076[6], v1076[7]);
														v1096 = v1094;
														break 'b56;
													}
												}
												v1099 = eq64(and_r(v1096, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1100 = and_r(v1072, v1099);
												v1102 = bsl_w(v1100, cat_w(v1076, R([vdupq_n_u32(0); 8])), splat64(v786 as u64));
												v1103 = orr_r(v1071, v1100);
												v1104 = bic_r(v1072, v1103);
												v1105 = any(&v1104);
												if v1105 {
													v1108 = lo::<8, 16>(shr64(v1096, (2u64 as u32) % 64));
													v1111 = cge_r(sub_r(v1108, splat(1u32 as u32)), v1068);
													v1112 = and_r(v1104, v1111);
													v1113 = bsl_w(v1112, splat64(v786 as u64), v1102);
													v1114 = orr_r(v1103, v1112);
													v1115 = bic_r(v1104, v1114);
													v1116 = any(&v1115);
													if v1116 {
														v1119 = sub_r(v1068, v1108);
														v1122 = ne64(and_r(v1096, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1123 = and_r(v1115, v1122);
														v1124 = cat_w(v1119, R([vdupq_n_u32(0); 8]));
														v1125 = bsl_w(v1123, v1124, v1113);
														v1126 = orr_r(v1114, v1123);
														v1127 = bic_r(v1115, v1126);
														v1129 = ceq_r(v1119, splat(0u32 as u32));
														v1130 = and_r(v1127, v1129);
														v1131 = bsl_w(v1130, splat64(v786 as u64), v1125);
														v1132 = orr_r(v1126, v1130);
														v1133 = bic_r(v1127, v1132);
														v1135 = bsl_w(v1133, orr_r(splat64(v1060 as u64), v1124), v1131);
														v1089 = v1135;
														break 'b54;
													} else {
														v1089 = v1113;
														break 'b54;
													}
												} else {
													v1089 = v1102;
													break 'b54;
												}
											} else {
												v1089 = splat64(v786 as u64);
												break 'b54;
											}
										}
										v1090 = bsl_w(v1064, v1089, v1054);
										(v1053, v1054) = (v1064, v1090);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words8(v718); stj_u32(v696, (lo::<8, 16>(v1054)), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v697 {
								v1138 = add_r(v689, splat(64u32 as u32));
								(v688, v689) = (v696, v1138);
								continue 'l4;
							} else {
								break 'b9;
							}
						}
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		(st.add(1552) as *mut R<8>).write_unaligned(v144);
		(st.add(1680) as *mut R<8>).write_unaligned(v149);
		(st.add(2336) as *mut u32).write_unaligned(v222);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(692, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v144: R<8>;
	let mut v149: R<8>;
	let mut v222: u32;
	let mut v1141: u32;
	v144 = (st.add(1552) as *const R<8>).read_unaligned();
	v149 = (st.add(1680) as *const R<8>).read_unaligned();
	v222 = (st.add(2336) as *const u32).read_unaligned();
	v1141 = 0u32;
	(st.add(1552) as *mut R<8>).write_unaligned(v144);
	(st.add(1680) as *mut R<8>).write_unaligned(v149);
	(st.add(2336) as *mut u32).write_unaligned(v222);
	(st.add(2352) as *mut u32).write_unaligned(v1141);
	return 4;
}

/// `label_parents`'s region 4 (Join(214)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v144: R<8>;
	let mut v149: R<8>;
	let mut v222: u32;
	let mut v1141: u32;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v1143: u32;
	let mut v1144: u32;
	let mut v1148: R<16>;
	let mut v1149: R<8>;
	let mut v1150: R<8>;
	let mut v1154: R<8>;
	let mut v1155: R<8>;
	let mut v1156: bool;
	let mut v1159: R<8>;
	let mut v1161: R<8>;
	let mut v1162: R<8>;
	let mut v1166: R<8>;
	let mut v1167: R<8>;
	let mut v1168: bool;
	let mut v1172: R<8>;
	let mut v1174: R<8>;
	let mut v1178: R<8>;
	let mut v1182: u32;
	let mut v1187: u32;
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v144 = (st.add(1552) as *const R<8>).read_unaligned();
	v149 = (st.add(1680) as *const R<8>).read_unaligned();
	v222 = (st.add(2336) as *const u32).read_unaligned();
	v1141 = (st.add(2352) as *const u32).read_unaligned();
	v1143 = 0u32;
	'l1: loop {
		'b6: {
			v1144 = v1143.wrapping_mul(64u32);
			v1148 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1144 as u32), v91), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			v1149 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1144 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v1150 = ceq_r(v1149, splat(4294967295u32 as u32));
			v1154 = orr_r(v1150, ceq_r(and_r(v1149, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1155 = bic_r(v12, v1154);
			v1156 = any(&v1155);
			if v1156 {
				v1159 = and_r(v1149, splat(((!2147483648u32)) as u32));
				v1161 = add_r(v144, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1159.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) }));
				v1162 = cge_r(v1161, splat(v222 as u32));
				v1166 = and_r(v1162, clt_r(v1161, splat(v222.wrapping_add(64u32) as u32)));
				v1167 = and_r(v1155, v1166);
				v1168 = any(&v1167);
				if v1168 {
					v1172 = mul_r(and_r(v1159, splat(31)), splat(64u32 as u32));
					v1174 = add_r(v1172, sub_r(v1161, splat(v222 as u32)));
					v1178 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1167, v1174), 4);
					{ let v: R<8> = bsl_r(v1167, v1178, v1149); for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1144 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1182 = v1143.wrapping_add(1u32);
		if ((v1182 < 32u32)) {
			v1143 = v1182;
			continue 'l1;
		} else {
			(st.add(1552) as *mut R<8>).write_unaligned(v144);
			(st.add(1680) as *mut R<8>).write_unaligned(v149);
			(st.add(2336) as *mut u32).write_unaligned(v222);
			(st.add(2352) as *mut u32).write_unaligned(v1141);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1186, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v144: R<8>;
	let mut v149: R<8>;
	let mut v222: u32;
	let mut v1141: u32;
	let mut v12: R<8>;
	let mut v89: R<8>;
	let mut v14: u64;
	let mut v91: R<8>;
	let mut v31: u64;
	let mut v1187: u32;
	let mut v1191: R<8>;
	let mut v1192: bool;
	let mut v1196: u32;
	let mut v1201: R<16>;
	let mut v1202: u32;
	let mut v1203: R<8>;
	let mut v1207: R<8>;
	let mut v1212: u32;
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v144 = (st.add(1552) as *const R<8>).read_unaligned();
	v149 = (st.add(1680) as *const R<8>).read_unaligned();
	v222 = (st.add(2336) as *const u32).read_unaligned();
	v1141 = (st.add(2352) as *const u32).read_unaligned();
	v1187 = v1141.wrapping_add(1u32);
	if ((v1187 < 3u32)) {
		v1141 = v1187;
		(st.add(1552) as *mut R<8>).write_unaligned(v144);
		(st.add(1680) as *mut R<8>).write_unaligned(v149);
		(st.add(2336) as *mut u32).write_unaligned(v222);
		(st.add(2352) as *mut u32).write_unaligned(v1141);
		return 4;
	} else {
		v1191 = v149;
		v1192 = any(&v1191);
		if v1192 {
			if v1192 {
				v1196 = 0u32;
				'l7: loop {
					v1201 = add64(splat64(v14 as u64), mul64(cat_w(add_r(mul_r(v89, splat(32u32 as u32)), splat(v1196 as u32)), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1202 = v1196.wrapping_mul(64u32);
					v1203 = add_r(splat(v1202 as u32), v91);
					v1207 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1191, v1203), 4);
					stj_u32(v1191, v1207, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(32).wrapping_add((v1196 as u64))) as u32).wrapping_add(j as u32 * 32) as u64) * 4)) as *mut u8);
					if v1192 {
						v1212 = v1196.wrapping_add(1u32);
						if v1192 {
							if ((v1212 < 32u32)) {
								v1196 = v1212;
								continue 'l7;
							} else {
								return 4294967295;
							}
						} else {
							return 4294967295;
						}
					} else {
						return 4294967295;
					}
				}
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	}
}

/// `label_parents`'s chunk of every lane: its next region.
unsafe fn b0_label_parents_f(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => b0_label_parents_f0(cx, st),
		1 => b0_label_parents_f1(cx, st),
		2 => b0_label_parents_f2(cx, st),
		3 => b0_label_parents_f3(cx, st),
		4 => b0_label_parents_f4(cx, st),
		5 => b0_label_parents_f5(cx, st),
		_ => 4294967295,
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn label_parents_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1153]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 67392 + 65024);
	let states = frames.add(n.div_ceil(32) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 2368) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(32) as usize {
			let lid0 = (c * 32) as u32;
			let st = states.add(c * 2368);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 65024), tg, argv };
			let next = if lid0 + 32 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
