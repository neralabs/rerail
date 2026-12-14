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
	let mut v11: R<8>;
	let mut v16: R<8>;
	let mut v27: u32;
	let mut v29: u64;
	let mut v43: R<8>;
	let mut v44: u32;
	let mut v46: R<8>;
	let mut v47: u32;
	let mut v48: R<8>;
	let mut v53: R<8>;
	let mut v54: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v79: R<8>;
	let mut v68: R<8>;
	let mut v70: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v76: u32;
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: u64;
	let mut v88: R<16>;
	let mut v90: R<8>;
	let mut v91: R<16>;
	let mut v96: R<16>;
	let mut v97: R<16>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v111: R<8>;
	let mut v109: R<8>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: bool;
	let mut v120: bool;
	let mut v123: R<16>;
	let mut v113: R<8>;
	let mut v133: R<8>;
	let mut v131: R<8>;
	let mut v134: u32;
	let mut v135: bool;
	let mut v137: bool;
	let mut v146: R<8>;
	let mut v144: R<8>;
	let mut v147: R<8>;
	let mut v148: R<16>;
	let mut v150: R<16>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v158: R<16>;
	let mut v160: u64;
	let mut v162: R<8>;
	let mut v165: R<16>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v173: R<16>;
	let mut v175: R<8>;
	let mut v177: bool;
	let mut v186: R<8>;
	let mut v184: R<8>;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v193: R<16>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v202: R<8>;
	let mut v203: u64;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v210: R<8>;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v220: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v224: bool;
	let mut v234: R<8>;
	let mut v232: R<8>;
	let mut v237: R<16>;
	let mut v239: R<16>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: bool;
	let mut v246: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v264: R<16>;
	let mut v265: R<16>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: bool;
	let mut v277: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v285: R<16>;
	let mut v288: R<8>;
	let mut v303: R<16>;
	let mut v291: R<16>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v296: R<8>;
	let mut v297: R<16>;
	let mut v299: R<16>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v306: R<8>;
	let mut v316: R<16>;
	let mut v328: R<8>;
	let mut v329: R<16>;
	let mut v318: R<8>;
	let mut v321: R<16>;
	let mut v324: R<16>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: bool;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: bool;
	let mut v337: R<8>;
	let mut v350: R<16>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v360: R<16>;
	let mut v361: R<16>;
	let mut v364: R<16>;
	let mut v366: R<16>;
	let mut v368: R<16>;
	let mut v372: R<16>;
	let mut v373: R<8>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v382: R<16>;
	let mut v383: R<16>;
	let mut v386: R<8>;
	let mut v387: R<8>;
	let mut v388: bool;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v341: bool;
	let mut v391: R<8>;
	let mut v401: R<8>;
	let mut v399: R<8>;
	let mut v403: u32;
	let mut v405: R<8>;
	let mut v409: R<16>;
	let mut v411: R<8>;
	let mut v412: R<8>;
	let mut v416: R<16>;
	let mut v417: bool;
	let mut v421: R<16>;
	let mut v453: R<8>;
	let mut v454: R<16>;
	let mut v425: R<16>;
	let mut v426: R<16>;
	let mut v429: R<16>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v439: R<16>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v449: R<16>;
	'b3: {
		v11 = k;
		v16 = R([vdupq_n_u32(0); 8]);
		v27 = 0u32;
		v29 = 0u64;
		v43 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v11);
		v44 = 4u32.wrapping_mul(a3);
		v46 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v43.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
		v47 = 1u32.wrapping_add(a3);
		v48 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v53 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v11);
		v54 = mul_r(v48, v53);
		v59 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v11);
		v60 = add_r(v54, v59);
		if ((v47 == 0u32)) {
			v79 = v60;
			break 'b3;
		} else {
			'b8: {
				v68 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v11);
				v70 = sub_r(v68, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v48.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v72 = clt_r(v70, splat(1024u32 as u32));
				v73 = bic_r(v11, v72);
				v74 = bsl_r(v73, splat(1024u32 as u32), v70);
				v76 = 20u32.wrapping_add(4u32.wrapping_mul(v47));
				if ((v76 == 12u32)) {
					v111 = splat(16u32 as u32);
					break 'b8;
				} else {
					v109 = lda_u32(add64(a1, splat64((((v76.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v11);
					v111 = v109;
					break 'b8;
				}
			}
			v113 = add_r(v60, mul_r(v74, v111));
			v79 = v113;
			break 'b3;
		}
	}
	'b11: {
		v81 = cge_r(v46, splat(8u32 as u32));
		v82 = bic_r(v11, v81);
		v83 = (!0u64);
		v88 = bsl_w(v82, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v83 as u64));
		v90 = mul_r(and_r(a4, splat(1023u32 as u32)), v46);
		v91 = cat_w(v79, R([vdupq_n_u32(0); 8]));
		v96 = lda_u64(add64(a0, add64(v91, cat_w(v90, R([vdupq_n_u32(0); 8])))), v11);
		v97 = and_r(v96, v88);
		v99 = eq64(v97, v88);
		v100 = and_r(v11, v99);
		v101 = bic_r(v11, v99);
		v102 = any(&v100);
		if v102 {
			'b12: {
				v116 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v117 = 44u32.wrapping_add(v116);
				v118 = (v117 == 12u32);
				v120 = v118;
				if v120 {
					v133 = splat(16u32 as u32);
					break 'b12;
				} else {
					v131 = lda_u32(add64(a1, splat64((((v117.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v100);
					v133 = v131;
					break 'b12;
				}
			}
			'b15: {
				v134 = 60u32.wrapping_add(v116);
				v135 = (v134 == 12u32);
				v137 = v135;
				if v137 {
					v146 = splat(16u32 as u32);
					break 'b15;
				} else {
					v144 = lda_u32(add64(a1, splat64((((v134.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v100);
					v146 = v144;
					break 'b15;
				}
			}
			'b18: {
				v147 = mul_r(v48, splat(4u32 as u32));
				v148 = cat_w(v146, R([vdupq_n_u32(0); 8]));
				v150 = add64(v148, cat_w(v147, R([vdupq_n_u32(0); 8])));
				if v102 {
					v154 = lda_u32(add64(a0, v150), v100);
					v155 = cat_w(v154, R([vdupq_n_u32(0); 8]));
					v158 = v155;
					break 'b18;
				} else {
					v158 = splat64(v29 as u64);
					break 'b18;
				}
			}
			'b21: {
				v160 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v162 = lo::<8, 16>(and_r(v158, splat64(v160 as u64)));
				v165 = add64(v148, cat_w(add_r(v147, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v102 {
					v169 = lda_u32(add64(a0, v165), v100);
					v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
					v173 = v170;
					break 'b21;
				} else {
					v173 = splat64(v29 as u64);
					break 'b21;
				}
			}
			'b24: {
				v175 = lo::<8, 16>(and_r(v173, splat64(v160 as u64)));
				v177 = false;
				if v177 {
					v186 = splat(16u32 as u32);
					break 'b24;
				} else {
					v184 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v100);
					v186 = v184;
					break 'b24;
				}
			}
			'b29: {
				v188 = cne_r(v186, splat(0u32 as u32));
				v189 = and_r(v100, v188);
				v190 = any(&v189);
				if v190 {
					v193 = add64(cat_w(v133, R([vdupq_n_u32(0); 8])), splat64(8u64 as u64));
					v196 = lt64(cat_w(v186, R([vdupq_n_u32(0); 8])), v193);
					v197 = and_r(v189, v196);
					v198 = bic_r(v189, v197);
					v199 = any(&v198);
					if v199 {
						v210 = sub_r(sub_r(v186, v133), splat(8u32 as u32));
						v212 = clt_r(v175, v210);
						v213 = bic_r(v198, v212);
						v215 = bsl_r(v198, bsl_r(v213, v210, v175), v175);
						v217 = clt_r(v162, v215);
						v218 = bic_r(v198, v217);
						v220 = bsl_r(v198, bsl_r(v218, v215, v162), v162);
						(v202, v203, v204, v205) = (v197, 0u64, v220, v215);
						break 'b29;
					} else {
						(v202, v203, v204, v205) = (v197, 0u64, v162, v175);
						break 'b29;
					}
				} else {
					(v202, v203, v204, v205) = (v16, v29, v162, v175);
					break 'b29;
				}
			}
			v206 = bic_r(v100, v202);
			v207 = any(&v206);
			if v207 {
				'b34: {
					v224 = false;
					if v224 {
						v234 = splat(16u32 as u32);
						break 'b34;
					} else {
						v232 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v206);
						v234 = v232;
						break 'b34;
					}
				}
				'b37: {
					v237 = shr64(add64(cat_w(v234, R([vdupq_n_u32(0); 8])), splat64(255u64 as u64)), (8u64 as u32) % 64);
					v239 = mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
					v241 = lt64(v239, v237);
					v242 = and_r(v206, v241);
					v243 = bic_r(v206, v241);
					v244 = any(&v242);
					if v244 {
						v246 = sub64(v237, v239);
						v248 = lt64(splat64(4u64 as u64), v246);
						v249 = bic_r(v242, v248);
						v251 = lo::<8, 16>(bsl_w(v249, v246, splat64(4u64 as u64)));
						v254 = v251;
						break 'b37;
					} else {
						v254 = splat(v27 as u32);
						break 'b37;
					}
				}
				v255 = bsl_r(v243, splat(0u32 as u32), v254);
				v257 = ceq_r(v255, splat(0u32 as u32));
				v258 = and_r(v206, v257);
				v259 = bsl_w(v258, splat64(0u64 as u64), splat64(v203 as u64));
				v260 = orr_r(v202, v258);
				v261 = bic_r(v206, v260);
				v262 = any(&v261);
				if v262 {
					'b44: {
						v264 = cat_w(v204, R([vdupq_n_u32(0); 8]));
						v265 = cat_w(v205, R([vdupq_n_u32(0); 8]));
						v267 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v269 = ceq_r(v267, splat(0u32 as u32));
						v270 = bic_r(v261, v269);
						v271 = any(&v270);
						if v271 {
							'b47: {
								v277 = add64(v264, mul64(splat64(2u64 as u64), cat_w(sub_r(v267, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
								v279 = lt64(v277, v265);
								v280 = bic_r(v270, v279);
								v282 = lo::<8, 16>(bsl_w(v280, v265, v277));
								v283 = cat_w(v133, R([vdupq_n_u32(0); 8]));
								v285 = add64(v283, cat_w(v282, R([vdupq_n_u32(0); 8])));
								if v271 {
									if v271 {
										v310 = lda_u16(add64(a0, v285), v270);
										v311 = cat_w(v310, R([vdupq_n_u32(0); 8]));
										v303 = v311;
										break 'b47;
									} else {
										v303 = splat64(v29 as u64);
										break 'b47;
									}
								} else {
									v303 = splat64(v29 as u64);
									break 'b47;
								}
							}
							v306 = bsl_r(v270, (lo::<8, 16>(and_r(v303, splat64(65535u64 as u64)))), splat(0u32 as u32));
							v288 = v306;
							break 'b44;
						} else {
							v288 = splat(0u32 as u32);
							break 'b44;
						}
					}
					'b52: {
						v291 = add64(v264, mul64(splat64(2u64 as u64), cat_w(v267, R([vdupq_n_u32(0); 8]))));
						v293 = lt64(v291, v265);
						v294 = bic_r(v261, v293);
						v296 = lo::<8, 16>(bsl_w(v294, v265, v291));
						v297 = cat_w(v133, R([vdupq_n_u32(0); 8]));
						v299 = add64(v297, cat_w(v296, R([vdupq_n_u32(0); 8])));
						if v262 {
							if v262 {
								v328 = lda_u16(add64(a0, v299), v261);
								v329 = cat_w(v328, R([vdupq_n_u32(0); 8]));
								v316 = v329;
								break 'b52;
							} else {
								v316 = splat64(v29 as u64);
								break 'b52;
							}
						} else {
							v316 = splat64(v29 as u64);
							break 'b52;
						}
					}
					v318 = lo::<8, 16>(and_r(v316, splat64(65535u64 as u64)));
					v321 = add64(v264, mul64(splat64(2u64 as u64), cat_w(v255, R([vdupq_n_u32(0); 8]))));
					v324 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
					(v332, v333, v334) = (v261, v288, v288);
					'l53: loop {
						'b58: {
							v335 = any(&v332);
							if v335 {
								v344 = clt_r(v333, v318);
								v345 = and_r(v332, v344);
								v346 = any(&v345);
								if v346 {
									v350 = add64(v321, cat_w(v333, R([vdupq_n_u32(0); 8])));
									v352 = lt64(v350, v265);
									v353 = bic_r(v345, v352);
									v360 = lda_u64(add64(a0, add64(v297, cat_w((lo::<8, 16>(bsl_w(v353, v265, v350))), R([vdupq_n_u32(0); 8])))), v345);
									v361 = orr_r(v360, splat64(9259542123273814144u64 as u64));
									v364 = sub64(v361, and_r(v324, splat64(((!9259542123273814144u64)) as u64)));
									v366 = and_r(mvn_r(v360), v324);
									v368 = mvn_r(eor_r(v360, v324));
									v372 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v366, and_r(v368, mvn_r(v364))));
									v373 = sub_r(v318, v333);
									v375 = cge_r(v373, splat(8u32 as u32));
									v376 = bic_r(v345, v375);
									v382 = bsl_w(v376, and_r(v372, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v373), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v372);
									v383 = { let w0 = l64(v382); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v386 = bsl_r(v345, add_r(v334, (lo::<8, 16>(v383))), v334);
									v387 = bic_r(v345, v260);
									v388 = any(&v387);
									if v388 {
										v391 = add_r(v333, splat(8u32 as u32));
										(v332, v333, v334) = (v387, v391, v386);
										continue 'l53;
									} else {
										v337 = v386;
										break 'b58;
									}
								} else {
									v337 = v334;
									break 'b58;
								}
							} else {
								v337 = v334;
								break 'b58;
							}
						}
						'b63: {
							v338 = bic_r(v261, v260);
							v339 = bsl_r(v338, v337, v288);
							v341 = false;
							if v341 {
								v401 = splat(16u32 as u32);
								break 'b63;
							} else {
								v399 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v338);
								v401 = v399;
								break 'b63;
							}
						}
						'b68: {
							v403 = (v116.wrapping_add(16u32) & 31u32);
							v405 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v401.0[r], vdupq_n_s32(-(((v403 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
							v409 = add64(v264, mul64(splat64(2u64 as u64), cat_w(sub_r(v255, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
							v411 = lt64(v409, v265);
							v412 = bic_r(v338, v411);
							v416 = add64(v297, cat_w((lo::<8, 16>(bsl_w(v412, v265, v409))), R([vdupq_n_u32(0); 8])));
							v417 = any(&v338);
							if v417 {
								if v417 {
									v453 = lda_u16(add64(a0, v416), v338);
									v454 = cat_w(v453, R([vdupq_n_u32(0); 8]));
									v421 = v454;
									break 'b68;
								} else {
									v421 = splat64(v29 as u64);
									break 'b68;
								}
							} else {
								v421 = splat64(v29 as u64);
								break 'b68;
							}
						}
						v425 = add64(v321, cat_w((lo::<8, 16>(and_r(v421, splat64(65535u64 as u64)))), R([vdupq_n_u32(0); 8])));
						v426 = cat_w(v339, R([vdupq_n_u32(0); 8]));
						v429 = add64(v425, mul64(v426, cat_w(v405, R([vdupq_n_u32(0); 8]))));
						v431 = lt64(v429, v265);
						v432 = bic_r(v338, v431);
						v439 = lda_u64(add64(a0, add64(v297, cat_w((lo::<8, 16>(bsl_w(v432, v265, v429))), R([vdupq_n_u32(0); 8])))), v338);
						v441 = cge_r(v405, splat(8u32 as u32));
						v442 = bic_r(v338, v441);
						v449 = bsl_w(v338, and_r(v439, bsl_w(v442, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v405, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v83 as u64))), v259);
						v123 = v449;
						break 'b11;
					}
				} else {
					v123 = v259;
					break 'b11;
				}
			} else {
				v123 = splat64(v203 as u64);
				break 'b11;
			}
		} else {
			v123 = splat64(v29 as u64);
			break 'b11;
		}
	}
	return bsl_w(v101, v97, v123);
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b2_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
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
	let mut v81: R<8>;
	let mut v82: R<8>;
	let mut v83: u64;
	let mut v88: u64;
	let mut v90: R<8>;
	let mut v91: R<16>;
	let mut v96: R<16>;
	let mut v97: R<16>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: R<8>;
	let mut v102: bool;
	let mut v111: u32;
	let mut v109: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: bool;
	let mut v120: bool;
	let mut v123: R<16>;
	let mut v113: R<8>;
	let mut v133: u32;
	let mut v131: u32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v137: bool;
	let mut v146: u32;
	let mut v144: u32;
	let mut v147: R<8>;
	let mut v148: u64;
	let mut v150: R<16>;
	let mut v154: R<8>;
	let mut v155: R<16>;
	let mut v158: R<16>;
	let mut v160: u64;
	let mut v162: R<8>;
	let mut v163: R<8>;
	let mut v165: R<16>;
	let mut v169: R<8>;
	let mut v170: R<16>;
	let mut v173: R<16>;
	let mut v175: R<8>;
	let mut v177: bool;
	let mut v186: u32;
	let mut v184: u32;
	let mut v188: R<8>;
	let mut v189: R<8>;
	let mut v190: bool;
	let mut v193: u64;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v202: R<8>;
	let mut v203: u64;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v210: u32;
	let mut v212: R<8>;
	let mut v213: R<8>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v220: R<8>;
	let mut v206: R<8>;
	let mut v207: bool;
	let mut v224: bool;
	let mut v234: u32;
	let mut v232: u32;
	let mut v237: u64;
	let mut v239: R<16>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: R<8>;
	let mut v244: bool;
	let mut v246: R<16>;
	let mut v248: R<8>;
	let mut v249: R<8>;
	let mut v251: R<8>;
	let mut v254: R<8>;
	let mut v255: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<8>;
	let mut v261: R<8>;
	let mut v262: bool;
	let mut v264: R<16>;
	let mut v265: R<16>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v270: R<8>;
	let mut v271: bool;
	let mut v277: R<16>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: u64;
	let mut v285: R<16>;
	let mut v288: R<8>;
	let mut v303: R<16>;
	let mut v291: R<16>;
	let mut v293: R<8>;
	let mut v294: R<8>;
	let mut v296: R<8>;
	let mut v297: u64;
	let mut v299: R<16>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v306: R<8>;
	let mut v316: R<16>;
	let mut v328: R<8>;
	let mut v329: R<16>;
	let mut v318: R<8>;
	let mut v321: R<16>;
	let mut v324: R<16>;
	let mut v332: R<8>;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: bool;
	let mut v344: R<8>;
	let mut v345: R<8>;
	let mut v346: bool;
	let mut v337: R<8>;
	let mut v350: R<16>;
	let mut v352: R<8>;
	let mut v353: R<8>;
	let mut v355: R<8>;
	let mut v360: R<16>;
	let mut v361: R<16>;
	let mut v364: R<16>;
	let mut v366: R<16>;
	let mut v368: R<16>;
	let mut v372: R<16>;
	let mut v373: R<8>;
	let mut v375: R<8>;
	let mut v376: R<8>;
	let mut v382: R<16>;
	let mut v383: R<16>;
	let mut v386: R<8>;
	let mut v387: R<8>;
	let mut v388: bool;
	let mut v338: R<8>;
	let mut v339: R<8>;
	let mut v341: bool;
	let mut v391: R<8>;
	let mut v401: u32;
	let mut v399: u32;
	let mut v405: u32;
	let mut v409: R<16>;
	let mut v411: R<8>;
	let mut v412: R<8>;
	let mut v414: R<8>;
	let mut v416: R<16>;
	let mut v417: bool;
	let mut v421: R<16>;
	let mut v453: R<8>;
	let mut v454: R<16>;
	let mut v425: R<16>;
	let mut v426: R<16>;
	let mut v429: R<16>;
	let mut v431: R<8>;
	let mut v432: R<8>;
	let mut v434: R<8>;
	let mut v439: R<16>;
	let mut v441: R<8>;
	let mut v442: R<8>;
	let mut v449: R<16>;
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
					v111 = 16u32;
					break 'b8;
				} else {
					v109 = (((a1.wrapping_add((((v76.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = v109;
					break 'b8;
				}
			}
			v113 = add_r(v60, mul_r(v74, splat(v111 as u32)));
			v79 = v113;
			break 'b3;
		}
	}
	'b11: {
		v81 = splat(if ((v46 >= 8u32)) { u32::MAX } else { 0 });
		v82 = bic_r(v11, v81);
		v83 = (!0u64);
		v88 = if any(&v82) { 1u64.wrapping_shl(((v46.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v83 };
		v90 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v46 as u32));
		v91 = cat_w(v79, R([vdupq_n_u32(0); 8]));
		v96 = lda_u64(add64(splat64(a0 as u64), add64(v91, cat_w(v90, R([vdupq_n_u32(0); 8])))), v11);
		v97 = and_r(v96, splat64(v88 as u64));
		v99 = eq64(v97, splat64(v88 as u64));
		v100 = and_r(v11, v99);
		v101 = bic_r(v11, v99);
		v102 = any(&v100);
		if v102 {
			'b12: {
				v116 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v117 = 44u32.wrapping_add(v116);
				v118 = (v117 == 12u32);
				v120 = v118;
				if v120 {
					v133 = 16u32;
					break 'b12;
				} else {
					v131 = (((a1.wrapping_add((((v117.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = v131;
					break 'b12;
				}
			}
			'b15: {
				v134 = 60u32.wrapping_add(v116);
				v135 = (v134 == 12u32);
				v137 = v135;
				if v137 {
					v146 = 16u32;
					break 'b15;
				} else {
					v144 = (((a1.wrapping_add((((v134.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v146 = v144;
					break 'b15;
				}
			}
			'b18: {
				v147 = mul_r(v48, splat(4u32 as u32));
				v148 = (v146 as u64);
				v150 = add64(splat64(v148 as u64), cat_w(v147, R([vdupq_n_u32(0); 8])));
				if v102 {
					v154 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v147), 1);
					v155 = cat_w(v154, R([vdupq_n_u32(0); 8]));
					v158 = v155;
					break 'b18;
				} else {
					v158 = splat64(v29 as u64);
					break 'b18;
				}
			}
			'b21: {
				v160 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v162 = lo::<8, 16>(and_r(v158, splat64(v160 as u64)));
				v163 = add_r(v147, splat(4u32 as u32));
				v165 = add64(splat64(v148 as u64), cat_w(v163, R([vdupq_n_u32(0); 8])));
				if v102 {
					v169 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v163), 1);
					v170 = cat_w(v169, R([vdupq_n_u32(0); 8]));
					v173 = v170;
					break 'b21;
				} else {
					v173 = splat64(v29 as u64);
					break 'b21;
				}
			}
			'b24: {
				v175 = lo::<8, 16>(and_r(v173, splat64(v160 as u64)));
				v177 = false;
				if v177 {
					v186 = 16u32;
					break 'b24;
				} else {
					v184 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v186 = v184;
					break 'b24;
				}
			}
			'b29: {
				v188 = splat(if ((v186 != 0u32)) { u32::MAX } else { 0 });
				v189 = and_r(v100, v188);
				v190 = any(&v189);
				if v190 {
					v193 = ((v133 as u64)).wrapping_add(8u64);
					v196 = splat(if ((v193 > ((v186 as u64)))) { u32::MAX } else { 0 });
					v197 = and_r(v189, v196);
					v198 = bic_r(v189, v197);
					v199 = any(&v198);
					if v199 {
						v210 = v186.wrapping_sub(v133).wrapping_sub(8u32);
						v212 = clt_r(v175, splat(v210 as u32));
						v213 = bic_r(v198, v212);
						v215 = bsl_r(v198, bsl_r(v213, splat(v210 as u32), v175), v175);
						v217 = clt_r(v162, v215);
						v218 = bic_r(v198, v217);
						v220 = bsl_r(v198, bsl_r(v218, v215, v162), v162);
						(v202, v203, v204, v205) = (v197, 0u64, v220, v215);
						break 'b29;
					} else {
						(v202, v203, v204, v205) = (v197, 0u64, v162, v175);
						break 'b29;
					}
				} else {
					(v202, v203, v204, v205) = (v16, v29, v162, v175);
					break 'b29;
				}
			}
			v206 = bic_r(v100, v202);
			v207 = any(&v206);
			if v207 {
				'b34: {
					v224 = false;
					if v224 {
						v234 = 16u32;
						break 'b34;
					} else {
						v232 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v234 = v232;
						break 'b34;
					}
				}
				'b37: {
					v237 = (((v234 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
					v239 = mul64(cat_w(v48, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64));
					v241 = lt64(v239, splat64(v237 as u64));
					v242 = and_r(v206, v241);
					v243 = bic_r(v206, v241);
					v244 = any(&v242);
					if v244 {
						v246 = sub64(splat64(v237 as u64), v239);
						v248 = lt64(splat64(4u64 as u64), v246);
						v249 = bic_r(v242, v248);
						v251 = lo::<8, 16>(bsl_w(v249, v246, splat64(4u64 as u64)));
						v254 = v251;
						break 'b37;
					} else {
						v254 = splat(v27 as u32);
						break 'b37;
					}
				}
				v255 = bsl_r(v243, splat(0u32 as u32), v254);
				v257 = ceq_r(v255, splat(0u32 as u32));
				v258 = and_r(v206, v257);
				v259 = bsl_w(v258, splat64(0u64 as u64), splat64(v203 as u64));
				v260 = orr_r(v202, v258);
				v261 = bic_r(v206, v260);
				v262 = any(&v261);
				if v262 {
					'b44: {
						v264 = cat_w(v204, R([vdupq_n_u32(0); 8]));
						v265 = cat_w(v205, R([vdupq_n_u32(0); 8]));
						v267 = and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v269 = ceq_r(v267, splat(0u32 as u32));
						v270 = bic_r(v261, v269);
						v271 = any(&v270);
						if v271 {
							'b47: {
								v277 = add64(v264, mul64(splat64(2u64 as u64), cat_w(sub_r(v267, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
								v279 = lt64(v277, v265);
								v280 = bic_r(v270, v279);
								v282 = lo::<8, 16>(bsl_w(v280, v265, v277));
								v283 = (v133 as u64);
								v285 = add64(splat64(v283 as u64), cat_w(v282, R([vdupq_n_u32(0); 8])));
								if v271 {
									if v271 {
										v310 = ld_u16((0u64.wrapping_add((v283 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v270, v282), 1);
										v311 = cat_w(v310, R([vdupq_n_u32(0); 8]));
										v303 = v311;
										break 'b47;
									} else {
										v303 = splat64(v29 as u64);
										break 'b47;
									}
								} else {
									v303 = splat64(v29 as u64);
									break 'b47;
								}
							}
							v306 = bsl_r(v270, (lo::<8, 16>(and_r(v303, splat64(65535u64 as u64)))), splat(0u32 as u32));
							v288 = v306;
							break 'b44;
						} else {
							v288 = splat(0u32 as u32);
							break 'b44;
						}
					}
					'b52: {
						v291 = add64(v264, mul64(splat64(2u64 as u64), cat_w(v267, R([vdupq_n_u32(0); 8]))));
						v293 = lt64(v291, v265);
						v294 = bic_r(v261, v293);
						v296 = lo::<8, 16>(bsl_w(v294, v265, v291));
						v297 = (v133 as u64);
						v299 = add64(splat64(v297 as u64), cat_w(v296, R([vdupq_n_u32(0); 8])));
						if v262 {
							if v262 {
								v328 = ld_u16((0u64.wrapping_add((v297 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v296), 1);
								v329 = cat_w(v328, R([vdupq_n_u32(0); 8]));
								v316 = v329;
								break 'b52;
							} else {
								v316 = splat64(v29 as u64);
								break 'b52;
							}
						} else {
							v316 = splat64(v29 as u64);
							break 'b52;
						}
					}
					v318 = lo::<8, 16>(and_r(v316, splat64(65535u64 as u64)));
					v321 = add64(v264, mul64(splat64(2u64 as u64), cat_w(v255, R([vdupq_n_u32(0); 8]))));
					v324 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
					(v332, v333, v334) = (v261, v288, v288);
					'l53: loop {
						'b58: {
							v335 = any(&v332);
							if v335 {
								v344 = clt_r(v333, v318);
								v345 = and_r(v332, v344);
								v346 = any(&v345);
								if v346 {
									v350 = add64(v321, cat_w(v333, R([vdupq_n_u32(0); 8])));
									v352 = lt64(v350, v265);
									v353 = bic_r(v345, v352);
									v355 = lo::<8, 16>(bsl_w(v353, v265, v350));
									v360 = ld_u64((0u64.wrapping_add((v297 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v345, v355), 1);
									v361 = orr_r(v360, splat64(9259542123273814144u64 as u64));
									v364 = sub64(v361, and_r(v324, splat64(((!9259542123273814144u64)) as u64)));
									v366 = and_r(mvn_r(v360), v324);
									v368 = mvn_r(eor_r(v360, v324));
									v372 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v366, and_r(v368, mvn_r(v364))));
									v373 = sub_r(v318, v333);
									v375 = cge_r(v373, splat(8u32 as u32));
									v376 = bic_r(v345, v375);
									v382 = bsl_w(v376, and_r(v372, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v373), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v372);
									v383 = { let w0 = l64(v382); r64({ let mut _o = [0u64; 32]; let mut j = 0usize; while j < 32 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v386 = bsl_r(v345, add_r(v334, (lo::<8, 16>(v383))), v334);
									v387 = bic_r(v345, v260);
									v388 = any(&v387);
									if v388 {
										v391 = add_r(v333, splat(8u32 as u32));
										(v332, v333, v334) = (v387, v391, v386);
										continue 'l53;
									} else {
										v337 = v386;
										break 'b58;
									}
								} else {
									v337 = v334;
									break 'b58;
								}
							} else {
								v337 = v334;
								break 'b58;
							}
						}
						'b63: {
							v338 = bic_r(v261, v260);
							v339 = bsl_r(v338, v337, v288);
							v341 = false;
							if v341 {
								v401 = 16u32;
								break 'b63;
							} else {
								v399 = (((base_on(&v338, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v401 = v399;
								break 'b63;
							}
						}
						'b68: {
							v405 = (v401.wrapping_shr(((v116.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v409 = add64(v264, mul64(splat64(2u64 as u64), cat_w(sub_r(v255, splat(1u32 as u32)), R([vdupq_n_u32(0); 8]))));
							v411 = lt64(v409, v265);
							v412 = bic_r(v338, v411);
							v414 = lo::<8, 16>(bsl_w(v412, v265, v409));
							v416 = add64(splat64(v297 as u64), cat_w(v414, R([vdupq_n_u32(0); 8])));
							v417 = any(&v338);
							if v417 {
								if v417 {
									v453 = ld_u16((0u64.wrapping_add((v297 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v338, v414), 1);
									v454 = cat_w(v453, R([vdupq_n_u32(0); 8]));
									v421 = v454;
									break 'b68;
								} else {
									v421 = splat64(v29 as u64);
									break 'b68;
								}
							} else {
								v421 = splat64(v29 as u64);
								break 'b68;
							}
						}
						v425 = add64(v321, cat_w((lo::<8, 16>(and_r(v421, splat64(65535u64 as u64)))), R([vdupq_n_u32(0); 8])));
						v426 = cat_w(v339, R([vdupq_n_u32(0); 8]));
						v429 = add64(v425, mul64(v426, splat64(((v405 as u64)) as u64)));
						v431 = lt64(v429, v265);
						v432 = bic_r(v338, v431);
						v434 = lo::<8, 16>(bsl_w(v432, v265, v429));
						v439 = ld_u64(base_on(&v338, 0u64.wrapping_add((v297 as u64)).wrapping_add((a0 as u64))), ix_on(v338, v434), 1);
						v441 = splat(if ((v405 >= 8u32)) { u32::MAX } else { 0 });
						v442 = bic_r(v338, v441);
						v449 = bsl_w(v338, and_r(v439, bsl_w(v442, splat64(1u64.wrapping_shl(((v405.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v83 as u64))), v259);
						v123 = v449;
						break 'b11;
					}
				} else {
					v123 = v259;
					break 'b11;
				}
			} else {
				v123 = splat64(v203 as u64);
				break 'b11;
			}
		} else {
			v123 = splat64(v29 as u64);
			break 'b11;
		}
	}
	return bsl_w(v101, v97, v123);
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
	let mut v48: u32;
	let mut v51: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: R<8>;
	let mut v92: u32;
	let mut v93: R<8>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v140: R<8>;
	let mut v141: R<8>;
	let mut v142: R<8>;
	let mut v143: bool;
	let mut v187: R<8>;
	let mut v188: R<8>;
	let mut v189: bool;
	let mut v193: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v147: R<16>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v152: R<8>;
	let mut v154: R<8>;
	let mut v155: R<8>;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v159: R<8>;
	let mut v163: R<8>;
	let mut v164: R<8>;
	let mut v167: R<8>;
	let mut v168: R<8>;
	let mut v173: R<8>;
	let mut v175: R<8>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: R<8>;
	let mut v182: R<8>;
	let mut v183: bool;
	let mut v210: u64;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: u64;
	let mut v218: R<8>;
	let mut v219: u64;
	let mut v220: R<8>;
	let mut v223: R<16>;
	let mut v227: R<16>;
	let mut v225: bool;
	let mut v229: R<8>;
	let mut v230: R<8>;
	let mut v231: R<8>;
	let mut v232: R<8>;
	let mut v235: R<16>;
	let mut v236: u32;
	let mut v238: R<8>;
	let mut v239: R<8>;
	let mut v240: bool;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: R<8>;
	let mut v247: R<8>;
	let mut v248: bool;
	let mut v446: R<8>;
	let mut v252: u64;
	let mut v253: u64;
	let mut v255: u32;
	let mut v258: R<16>;
	let mut v259: R<8>;
	let mut v262: R<8>;
	let mut v263: R<16>;
	let mut v451: u32;
	let mut v264: R<8>;
	let mut v267: R<16>;
	let mut v269: bool;
	let mut v271: u64;
	let mut v273: u32;
	let mut v275: R<8>;
	let mut v276: R<8>;
	let mut v277: bool;
	let mut v281: u64;
	let mut v282: u64;
	let mut v284: u32;
	let mut v287: R<16>;
	let mut v288: R<8>;
	let mut v291: R<8>;
	let mut v292: R<16>;
	let mut v293: R<8>;
	let mut v296: R<16>;
	let mut v298: bool;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<8>;
	let mut v305: R<8>;
	let mut v306: bool;
	let mut v310: u64;
	let mut v311: u64;
	let mut v313: u32;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v320: R<8>;
	let mut v321: R<16>;
	let mut v322: R<8>;
	let mut v325: R<16>;
	let mut v327: bool;
	let mut v329: u64;
	let mut v331: u32;
	let mut v333: R<8>;
	let mut v334: R<8>;
	let mut v335: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v342: u32;
	let mut v345: R<16>;
	let mut v346: R<8>;
	let mut v349: R<8>;
	let mut v350: R<16>;
	let mut v351: R<8>;
	let mut v354: R<16>;
	let mut v356: bool;
	let mut v358: u64;
	let mut v360: u32;
	let mut v362: R<8>;
	let mut v363: R<8>;
	let mut v364: bool;
	let mut v368: u64;
	let mut v369: u64;
	let mut v371: u32;
	let mut v374: R<16>;
	let mut v375: R<8>;
	let mut v378: R<8>;
	let mut v379: R<16>;
	let mut v380: R<8>;
	let mut v383: R<16>;
	let mut v385: bool;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<8>;
	let mut v392: R<8>;
	let mut v393: bool;
	let mut v397: u64;
	let mut v398: u64;
	let mut v400: u32;
	let mut v403: R<16>;
	let mut v404: R<8>;
	let mut v407: R<8>;
	let mut v408: R<16>;
	let mut v409: R<8>;
	let mut v412: R<16>;
	let mut v414: bool;
	let mut v416: u64;
	let mut v418: u32;
	let mut v420: R<8>;
	let mut v421: R<8>;
	let mut v422: bool;
	let mut v426: u64;
	let mut v427: u64;
	let mut v429: u32;
	let mut v432: R<16>;
	let mut v433: R<8>;
	let mut v436: R<8>;
	let mut v437: R<16>;
	let mut v438: R<8>;
	let mut v441: R<16>;
	let mut v443: R<16>;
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
		v48 = 0u32;
		v51 = 0u64;
		v58 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return 4294967295;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return 4294967295;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (fp as u64).wrapping_add(12032);
	v95 = (fp as u64).wrapping_add(31744);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v114 = (fp as u64).wrapping_add(17152);
	v116 = (fp as u64).wrapping_add(27136);
	v118 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v95 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(140u64)).wrapping_add(63u64);
	v126 = v13.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(32768);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14592);
	core::ptr::copy((v127 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v140, v141, v142) = (v12, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v187 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v188 = and_r(v140, v187);
					v189 = any(&v188);
					if v189 {
						v193 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v198 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v188, v193), 140);
						v199 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v198.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v203 = cle_r(add_r(v199, mul_r(splat(2u32 as u32), v193)), v91);
						v204 = and_r(v188, v203);
						v205 = bic_r(v188, v203);
						v206 = bsl_r(v204, v193, v142);
						v207 = bsl_r(v205, v193, v141);
						(v140, v141, v142) = (v188, v207, v206);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v147 = add64(splat64(v13 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(140u64 as u64)));
				v149 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v12, v142), 140);
				v150 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v152 = add_r(v150, mul_r(splat(2u32 as u32), v142));
				v154 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v12, v142), 140);
				v155 = sub_r(v91, v152);
				v156 = cge_r(v91, v152);
				v157 = clt_r(v91, splat(v60 as u32));
				v158 = and_r(v156, v157);
				v159 = mul_r(v155, splat(32u32 as u32));
				v163 = ceq_r(and_r(v158, clt_r(v159, v154)), R([vdupq_n_u32(0); 8]));
				v164 = bic_r(v12, v163);
				v167 = cle_r(add_r(v159, splat(32u32 as u32)), v154);
				v168 = bic_r(v164, v167);
				v173 = bsl_r(v164, bsl_r(v168, sub_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v154, v159).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v175 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v12, v142), 140);
				v176 = v94.wrapping_add(64u64);
				v177 = (((v176 as u64)) as *const u64).read_unaligned();
				v179 = (((v177.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ceq_r(splat(v179 as u32), v175);
				v182 = and_r(v12, v181);
				v183 = any(&v182);
				if v183 {
					v210 = (((v94 as u64)) as *const u64).read_unaligned();
					v211 = (((v176 as u64)) as *const u64).read_unaligned();
					v213 = (((v211.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v215 = v210.wrapping_sub(((v213 as u64)));
					(v218, v219) = (v182, v215);
					break 'b20;
				} else {
					(v218, v219) = (v30, v51);
					break 'b20;
				}
			}
			'b23: {
				v220 = bic_r(v12, v218);
				if ((v179 == 0u32)) {
					v223 = bsl_w(v220, splat64(0u64 as u64), splat64(v219 as u64));
					v227 = v223;
					break 'b23;
				} else {
					v225 = any(&v220);
					if v225 {
						'b31: {
							v242 = (((v176 as u64)) as *const u64).read_unaligned();
							v244 = (((v242.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v246 = ceq_r(splat(v244 as u32), v175);
							v247 = and_r(v220, v246);
							v248 = any(&v247);
							if v248 {
								v252 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v253 = (((v176 as u64)) as *const u64).read_unaligned();
								v255 = (((v253.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v258 = bsl_w(v247, splat64(v252.wrapping_sub(((v255 as u64))) as u64), splat64(v219 as u64));
								v259 = orr_r(v218, v247);
								(v262, v263) = (v259, v258);
								break 'b31;
							} else {
								(v262, v263) = (v218, splat64(v219 as u64));
								break 'b31;
							}
						}
						v264 = bic_r(v220, v262);
						if ((v244 == 0u32)) {
							v267 = bsl_w(v264, splat64(0u64 as u64), v263);
							v227 = v267;
							break 'b23;
						} else {
							v269 = any(&v264);
							if v269 {
								'b38: {
									v271 = (((v176 as u64)) as *const u64).read_unaligned();
									v273 = (((v271.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v275 = ceq_r(splat(v273 as u32), v175);
									v276 = and_r(v264, v275);
									v277 = any(&v276);
									if v277 {
										v281 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v282 = (((v176 as u64)) as *const u64).read_unaligned();
										v284 = (((v282.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v287 = bsl_w(v276, splat64(v281.wrapping_sub(((v284 as u64))) as u64), v263);
										v288 = orr_r(v262, v276);
										(v291, v292) = (v288, v287);
										break 'b38;
									} else {
										(v291, v292) = (v262, v263);
										break 'b38;
									}
								}
								v293 = bic_r(v264, v291);
								if ((v273 == 0u32)) {
									v296 = bsl_w(v293, splat64(0u64 as u64), v292);
									v227 = v296;
									break 'b23;
								} else {
									v298 = any(&v293);
									if v298 {
										'b45: {
											v300 = (((v176 as u64)) as *const u64).read_unaligned();
											v302 = (((v300.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v304 = ceq_r(splat(v302 as u32), v175);
											v305 = and_r(v293, v304);
											v306 = any(&v305);
											if v306 {
												v310 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v311 = (((v176 as u64)) as *const u64).read_unaligned();
												v313 = (((v311.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v316 = bsl_w(v305, splat64(v310.wrapping_sub(((v313 as u64))) as u64), v292);
												v317 = orr_r(v291, v305);
												(v320, v321) = (v317, v316);
												break 'b45;
											} else {
												(v320, v321) = (v291, v292);
												break 'b45;
											}
										}
										v322 = bic_r(v293, v320);
										if ((v302 == 0u32)) {
											v325 = bsl_w(v322, splat64(0u64 as u64), v321);
											v227 = v325;
											break 'b23;
										} else {
											v327 = any(&v322);
											if v327 {
												'b52: {
													v329 = (((v176 as u64)) as *const u64).read_unaligned();
													v331 = (((v329.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v333 = ceq_r(splat(v331 as u32), v175);
													v334 = and_r(v322, v333);
													v335 = any(&v334);
													if v335 {
														v339 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v340 = (((v176 as u64)) as *const u64).read_unaligned();
														v342 = (((v340.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v345 = bsl_w(v334, splat64(v339.wrapping_sub(((v342 as u64))) as u64), v321);
														v346 = orr_r(v320, v334);
														(v349, v350) = (v346, v345);
														break 'b52;
													} else {
														(v349, v350) = (v320, v321);
														break 'b52;
													}
												}
												v351 = bic_r(v322, v349);
												if ((v331 == 0u32)) {
													v354 = bsl_w(v351, splat64(0u64 as u64), v350);
													v227 = v354;
													break 'b23;
												} else {
													v356 = any(&v351);
													if v356 {
														'b59: {
															v358 = (((v176 as u64)) as *const u64).read_unaligned();
															v360 = (((v358.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v362 = ceq_r(splat(v360 as u32), v175);
															v363 = and_r(v351, v362);
															v364 = any(&v363);
															if v364 {
																v368 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v369 = (((v176 as u64)) as *const u64).read_unaligned();
																v371 = (((v369.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v374 = bsl_w(v363, splat64(v368.wrapping_sub(((v371 as u64))) as u64), v350);
																v375 = orr_r(v349, v363);
																(v378, v379) = (v375, v374);
																break 'b59;
															} else {
																(v378, v379) = (v349, v350);
																break 'b59;
															}
														}
														v380 = bic_r(v351, v378);
														if ((v360 == 0u32)) {
															v383 = bsl_w(v380, splat64(0u64 as u64), v379);
															v227 = v383;
															break 'b23;
														} else {
															v385 = any(&v380);
															if v385 {
																'b66: {
																	v387 = (((v176 as u64)) as *const u64).read_unaligned();
																	v389 = (((v387.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v391 = ceq_r(splat(v389 as u32), v175);
																	v392 = and_r(v380, v391);
																	v393 = any(&v392);
																	if v393 {
																		v397 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v398 = (((v176 as u64)) as *const u64).read_unaligned();
																		v400 = (((v398.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v403 = bsl_w(v392, splat64(v397.wrapping_sub(((v400 as u64))) as u64), v379);
																		v404 = orr_r(v378, v392);
																		(v407, v408) = (v404, v403);
																		break 'b66;
																	} else {
																		(v407, v408) = (v378, v379);
																		break 'b66;
																	}
																}
																v409 = bic_r(v380, v407);
																if ((v389 == 0u32)) {
																	v412 = bsl_w(v409, splat64(0u64 as u64), v408);
																	v227 = v412;
																	break 'b23;
																} else {
																	v414 = any(&v409);
																	if v414 {
																		'b73: {
																			v416 = (((v176 as u64)) as *const u64).read_unaligned();
																			v418 = (((v416.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v420 = ceq_r(splat(v418 as u32), v175);
																			v421 = and_r(v409, v420);
																			v422 = any(&v421);
																			if v422 {
																				v426 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v427 = (((v176 as u64)) as *const u64).read_unaligned();
																				v429 = (((v427.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v432 = bsl_w(v421, splat64(v426.wrapping_sub(((v429 as u64))) as u64), v408);
																				v433 = orr_r(v407, v421);
																				(v436, v437) = (v433, v432);
																				break 'b73;
																			} else {
																				(v436, v437) = (v407, v408);
																				break 'b73;
																			}
																		}
																		v438 = bic_r(v409, v436);
																		if ((v418 == 0u32)) {
																			v441 = bsl_w(v438, splat64(0u64 as u64), v437);
																			v227 = v441;
																			break 'b23;
																		} else {
																			v443 = bsl_w(v438, splat64(0u64 as u64), v437);
																			v227 = v443;
																			break 'b23;
																		}
																	} else {
																		v227 = v408;
																		break 'b23;
																	}
																}
															} else {
																v227 = v379;
																break 'b23;
															}
														}
													} else {
														v227 = v350;
														break 'b23;
													}
												}
											} else {
												v227 = v321;
												break 'b23;
											}
										}
									} else {
										v227 = v292;
										break 'b23;
									}
								}
							} else {
								v227 = v263;
								break 'b23;
							}
						}
					} else {
						v227 = splat64(v219 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v229 = ne64(v227, splat64(0u64 as u64));
				v230 = and_r(v12, v229);
				v231 = bic_r(v12, v229);
				v232 = ld_u32(base_on(&v230, 0u64.wrapping_add((v13 as u64))), ix_on(v230, v142), 140);
				v235 = bsl_w(v231, v227, add64(v227, cat_w(v232, R([vdupq_n_u32(0); 8]))));
				v236 = v92.wrapping_mul(64u32);
				v238 = ceq_r(v93, splat(0u32 as u32));
				v239 = and_r(v12, v238);
				v240 = any(&v239);
				if v240 {
					{ let mut b = bits(&v239); if b != 0 { let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<8>).write_unaligned(v12);
			(st.add(144) as *mut u32).write_unaligned(v58);
			(st.add(160) as *mut u64).write_unaligned(v94);
			(st.add(176) as *mut R<16>).write_unaligned(v147);
			(st.add(432) as *mut R<8>).write_unaligned(v152);
			(st.add(560) as *mut R<8>).write_unaligned(v157);
			(st.add(688) as *mut R<8>).write_unaligned(v159);
			(st.add(816) as *mut R<8>).write_unaligned(v173);
			(st.add(944) as *mut u64).write_unaligned(v176);
			(st.add(960) as *mut R<16>).write_unaligned(v235);
			(st.add(1216) as *mut u32).write_unaligned(v236);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(449, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v147: R<16>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v159: R<8>;
	let mut v173: R<8>;
	let mut v176: u64;
	let mut v235: R<16>;
	let mut v236: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v48: u32;
	let mut v30: R<8>;
	let mut v451: u32;
	let mut v452: R<8>;
	let mut v455: R<8>;
	let mut v458: R<8>;
	let mut v459: R<8>;
	let mut v460: bool;
	let mut v467: u64;
	let mut v468: u64;
	let mut v469: R<8>;
	let mut v470: u64;
	let mut v472: R<8>;
	let mut v473: R<8>;
	let mut v474: u64;
	let mut v476: R<8>;
	let mut v477: R<8>;
	let mut v478: R<8>;
	let mut v479: bool;
	let mut v482: R<8>;
	let mut v491: R<16>;
	let mut v495: R<16>;
	let mut v493: R<16>;
	let mut v483: u32;
	let mut v489: bool;
	let mut v496: R<8>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v503: R<8>;
	let mut v504: R<8>;
	let mut v506: R<8>;
	let mut v510: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v514: R<8>;
	let mut v516: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v523: bool;
	let mut v719: u32;
	let mut v526: R<8>;
	let mut v528: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: bool;
	let mut v464: u32;
	let mut v536: R<16>;
	let mut v542: bool;
	let mut v544: u64;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: u64;
	let mut v549: R<8>;
	let mut v550: bool;
	let mut v553: R<8>;
	let mut v554: u64;
	let mut v556: R<8>;
	let mut v557: R<8>;
	let mut v558: u64;
	let mut v560: R<8>;
	let mut v561: R<8>;
	let mut v562: R<8>;
	let mut v563: bool;
	let mut v613: R<8>;
	let mut v614: R<16>;
	let mut v615: R<8>;
	let mut v616: R<8>;
	let mut v617: R<8>;
	let mut v566: R<16>;
	let mut v570: R<16>;
	let mut v568: R<16>;
	let mut v618: bool;
	let mut v573: R<8>;
	let mut v574: R<8>;
	let mut v576: R<16>;
	let mut v577: R<8>;
	let mut v578: R<8>;
	let mut v579: bool;
	let mut v625: u64;
	let mut v628: R<8>;
	let mut v629: R<8>;
	let mut v630: bool;
	let mut v582: R<8>;
	let mut v585: R<8>;
	let mut v586: R<8>;
	let mut v587: R<16>;
	let mut v588: R<8>;
	let mut v589: R<8>;
	let mut v590: bool;
	let mut v633: u32;
	let mut v620: R<8>;
	let mut v623: R<8>;
	let mut v593: R<8>;
	let mut v596: R<8>;
	let mut v597: R<8>;
	let mut v598: R<16>;
	let mut v599: R<16>;
	let mut v600: R<8>;
	let mut v601: R<8>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: R<16>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v610: R<16>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v641: R<8>;
	let mut v642: R<16>;
	let mut v643: R<8>;
	let mut v644: R<8>;
	let mut v645: R<8>;
	let mut v648: R<8>;
	let mut v649: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v654: bool;
	let mut v657: R<8>;
	let mut v658: u64;
	let mut v660: R<8>;
	let mut v661: R<8>;
	let mut v662: u64;
	let mut v664: R<8>;
	let mut v665: R<8>;
	let mut v666: R<8>;
	let mut v667: bool;
	let mut v670: R<16>;
	let mut v673: R<16>;
	let mut v677: R<16>;
	let mut v675: R<16>;
	let mut v671: R<16>;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v683: R<16>;
	let mut v684: R<8>;
	let mut v685: R<8>;
	let mut v686: bool;
	let mut v689: R<8>;
	let mut v692: R<8>;
	let mut v693: R<8>;
	let mut v694: R<16>;
	let mut v695: R<8>;
	let mut v696: R<8>;
	let mut v697: bool;
	let mut v700: R<8>;
	let mut v703: R<8>;
	let mut v704: R<8>;
	let mut v705: R<16>;
	let mut v706: R<16>;
	let mut v707: R<8>;
	let mut v708: R<8>;
	let mut v710: R<8>;
	let mut v711: R<8>;
	let mut v712: R<16>;
	let mut v713: R<8>;
	let mut v714: R<8>;
	let mut v716: R<16>;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v48 = 0u32;
	v30 = R([vdupq_n_u32(0); 8]);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v58 = (st.add(144) as *const u32).read_unaligned();
	v94 = (st.add(160) as *const u64).read_unaligned();
	v147 = (st.add(176) as *const R<16>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v159 = (st.add(688) as *const R<8>).read_unaligned();
	v173 = (st.add(816) as *const R<8>).read_unaligned();
	v176 = (st.add(944) as *const u64).read_unaligned();
	v235 = (st.add(960) as *const R<16>).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v451 = 0u32;
	'l1: loop {
		'b6: {
			v452 = add_r(v159, splat(v451 as u32));
			v455 = cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32(-(((v451 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
			v458 = and_r(v455, cgt_r(v452, splat(0u32 as u32)));
			v459 = and_r(v12, v458);
			v460 = any(&v459);
			if v460 {
				'b7: {
					v467 = v94.wrapping_add(72u64);
					v468 = (((v467 as u64)) as *const u64).read_unaligned();
					v469 = sub_r(v452, splat(1u32 as u32));
					v470 = (l64(v235)[first(&v459) & 31] as u64);
					v472 = eq64(v235, splat64(v470 as u64));
					v473 = bic_r(v459, v472);
					v474 = (l64(v147)[first(&v459) & 31] as u64);
					v476 = eq64(v147, splat64(v474 as u64));
					v477 = bic_r(v459, v476);
					v478 = orr_r(v473, v477);
					v479 = any(&v478);
					if v479 {
						v491 = b1_clif_f16_get(cx, fp.wrapping_add(44544), v459[0], v459[1], v459[2], v459[3], v459[4], v459[5], v459[6], v459[7], v235[0], v235[1], v235[2], v235[3], v235[4], v235[5], v235[6], v235[7], v235[8], v235[9], v235[10], v235[11], v235[12], v235[13], v235[14], v235[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v468, 0u32, v469[0], v469[1], v469[2], v469[3], v469[4], v469[5], v469[6], v469[7]);
						v495 = v491;
						break 'b7;
					} else {
						v493 = b2_clif_f16_get(cx, fp.wrapping_add(44544), v459[0], v459[1], v459[2], v459[3], v459[4], v459[5], v459[6], v459[7], v470, v474, v468, 0u32, v469[0], v469[1], v469[2], v469[3], v469[4], v469[5], v469[6], v469[7]);
						v495 = v493;
						break 'b7;
					}
				}
				v496 = lo::<8, 16>(v495);
				v499 = ceq_r(and_r(v496, splat(1u32 as u32)), splat(0u32 as u32));
				v500 = bic_r(v459, v499);
				v503 = cne_r(and_r(v496, splat(2u32 as u32)), splat(0u32 as u32));
				v504 = bic_r(v500, v503);
				v506 = sub_r(v452, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v496.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v510 = bsl_r(v459, bsl_r(v500, bsl_r(v504, orr_r(splat(2147483648u32 as u32), v506), v506), v469), splat(4294967295u32 as u32));
				v512 = cne_r(and_r(v510, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v513 = v512;
				v514 = and_r(v459, v513);
				v516 = and_r(v510, splat(((!2147483648u32)) as u32));
				v521 = and_r(v512, clt_r(add_r(v152, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v516.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) })), splat(v236 as u32)));
				v522 = and_r(v459, v521);
				v523 = any(&v522);
				if v523 {
					'b19: {
						v526 = { let b = bits(&v522); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
						v528 = clt_r(v526, splat(256u32 as u32));
						v529 = and_r(v522, v528);
						v530 = bic_r(v522, v528);
						v531 = any(&v529);
						if v531 {
							v536 = add64(splat64(v32 as u64), mul64(cat_w(v526, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v526); stj_u32(v529, add_r(mul_r(v93, splat(32u32 as u32)), splat(v451 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v542 = any(&v530);
					if v542 {
						'b26: {
							v544 = (((v467 as u64)) as *const u64).read_unaligned();
							v546 = ceq_r(v516, splat(0u32 as u32));
							v547 = and_r(v530, v546);
							v548 = (4294967295u32 as u64);
							v549 = bic_r(v530, v547);
							v550 = any(&v549);
							if v550 {
								'b27: {
									v553 = sub_r(v516, splat(1u32 as u32));
									v554 = (l64(v235)[first(&v549) & 31] as u64);
									v556 = eq64(v235, splat64(v554 as u64));
									v557 = bic_r(v549, v556);
									v558 = (l64(v147)[first(&v549) & 31] as u64);
									v560 = eq64(v147, splat64(v558 as u64));
									v561 = bic_r(v549, v560);
									v562 = orr_r(v557, v561);
									v563 = any(&v562);
									if v563 {
										v566 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v549[0], v549[1], v549[2], v549[3], v549[4], v549[5], v549[6], v549[7], v235[0], v235[1], v235[2], v235[3], v235[4], v235[5], v235[6], v235[7], v235[8], v235[9], v235[10], v235[11], v235[12], v235[13], v235[14], v235[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v544, 0u32, v553[0], v553[1], v553[2], v553[3], v553[4], v553[5], v553[6], v553[7]);
										v570 = v566;
										break 'b27;
									} else {
										v568 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v549[0], v549[1], v549[2], v549[3], v549[4], v549[5], v549[6], v549[7], v554, v558, v544, 0u32, v553[0], v553[1], v553[2], v553[3], v553[4], v553[5], v553[6], v553[7]);
										v570 = v568;
										break 'b27;
									}
								}
								v573 = eq64(and_r(v570, splat64(1u64 as u64)), splat64(0u64 as u64));
								v574 = and_r(v549, v573);
								v576 = bsl_w(v574, cat_w(v553, R([vdupq_n_u32(0); 8])), splat64(v548 as u64));
								v577 = orr_r(v547, v574);
								v578 = bic_r(v549, v577);
								v579 = any(&v578);
								if v579 {
									v582 = lo::<8, 16>(shr64(v570, (2u64 as u32) % 64));
									v585 = cge_r(sub_r(v582, splat(1u32 as u32)), v516);
									v586 = and_r(v578, v585);
									v587 = bsl_w(v586, splat64(v548 as u64), v576);
									v588 = orr_r(v577, v586);
									v589 = bic_r(v578, v588);
									v590 = any(&v589);
									if v590 {
										v593 = sub_r(v516, v582);
										v596 = ne64(and_r(v570, splat64(2u64 as u64)), splat64(0u64 as u64));
										v597 = and_r(v589, v596);
										v598 = cat_w(v593, R([vdupq_n_u32(0); 8]));
										v599 = bsl_w(v597, v598, v587);
										v600 = orr_r(v588, v597);
										v601 = bic_r(v589, v600);
										v603 = ceq_r(v593, splat(0u32 as u32));
										v604 = and_r(v601, v603);
										v605 = bsl_w(v604, splat64(v548 as u64), v599);
										v606 = orr_r(v600, v604);
										v607 = bic_r(v601, v606);
										v610 = bsl_w(v607, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v598), v605);
										(v613, v614, v615, v616, v617) = (v530, v610, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b26;
									} else {
										(v613, v614, v615, v616, v617) = (v530, v587, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b26;
									}
								} else {
									(v613, v614, v615, v616, v617) = (v530, v576, splat(0u32 as u32), splat(v48 as u32), v30);
									break 'b26;
								}
							} else {
								(v613, v614, v615, v616, v617) = (v530, splat64(v548 as u64), splat(0u32 as u32), splat(v48 as u32), v30);
								break 'b26;
							}
						}
						'l26: loop {
							'b34: {
								v618 = any(&v613);
								if v618 {
									v625 = 1u64.wrapping_shl(32u64 as u32);
									v628 = ne64(and_r(v614, splat64(v625 as u64)), splat64(0u64 as u64));
									v629 = and_r(v613, v628);
									v630 = any(&v629);
									if v630 {
										'b39: {
											v633 = (words8(v615)[first(&v629) & 31] as u32);
											if ((v633 >= 8u32)) {
												v637 = bsl_r(v629, splat(4294967295u32 as u32), v616);
												v638 = orr_r(v617, v629);
												(v641, v642, v643, v644) = (v638, v614, v615, v637);
												break 'b39;
											} else {
												if v630 {
													'b46: {
														v648 = bsl_r(v629, add_r(v615, splat(1u32 as u32)), v615);
														v649 = lo::<8, 16>(v614);
														v651 = ceq_r(v649, splat(0u32 as u32));
														v652 = and_r(v629, v651);
														v653 = bic_r(v629, v652);
														v654 = any(&v653);
														if v654 {
															'b47: {
																v657 = sub_r(v649, splat(1u32 as u32));
																v658 = (l64(v235)[first(&v653) & 31] as u64);
																v660 = eq64(v235, splat64(v658 as u64));
																v661 = bic_r(v653, v660);
																v662 = (l64(v147)[first(&v653) & 31] as u64);
																v664 = eq64(v147, splat64(v662 as u64));
																v665 = bic_r(v653, v664);
																v666 = orr_r(v661, v665);
																v667 = any(&v666);
																if v667 {
																	v673 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v653[0], v653[1], v653[2], v653[3], v653[4], v653[5], v653[6], v653[7], v235[0], v235[1], v235[2], v235[3], v235[4], v235[5], v235[6], v235[7], v235[8], v235[9], v235[10], v235[11], v235[12], v235[13], v235[14], v235[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v544, 0u32, v657[0], v657[1], v657[2], v657[3], v657[4], v657[5], v657[6], v657[7]);
																	v677 = v673;
																	break 'b47;
																} else {
																	v675 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v653[0], v653[1], v653[2], v653[3], v653[4], v653[5], v653[6], v653[7], v658, v662, v544, 0u32, v657[0], v657[1], v657[2], v657[3], v657[4], v657[5], v657[6], v657[7]);
																	v677 = v675;
																	break 'b47;
																}
															}
															v680 = eq64(and_r(v677, splat64(1u64 as u64)), splat64(0u64 as u64));
															v681 = and_r(v653, v680);
															v683 = bsl_w(v681, cat_w(v657, R([vdupq_n_u32(0); 8])), splat64(v548 as u64));
															v684 = orr_r(v652, v681);
															v685 = bic_r(v653, v684);
															v686 = any(&v685);
															if v686 {
																v689 = lo::<8, 16>(shr64(v677, (2u64 as u32) % 64));
																v692 = cge_r(sub_r(v689, splat(1u32 as u32)), v649);
																v693 = and_r(v685, v692);
																v694 = bsl_w(v693, splat64(v548 as u64), v683);
																v695 = orr_r(v684, v693);
																v696 = bic_r(v685, v695);
																v697 = any(&v696);
																if v697 {
																	v700 = sub_r(v649, v689);
																	v703 = ne64(and_r(v677, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v704 = and_r(v696, v703);
																	v705 = cat_w(v700, R([vdupq_n_u32(0); 8]));
																	v706 = bsl_w(v704, v705, v694);
																	v707 = orr_r(v695, v704);
																	v708 = bic_r(v696, v707);
																	v710 = ceq_r(v700, splat(0u32 as u32));
																	v711 = and_r(v708, v710);
																	v712 = bsl_w(v711, splat64(v548 as u64), v706);
																	v713 = orr_r(v707, v711);
																	v714 = bic_r(v708, v713);
																	v716 = bsl_w(v714, orr_r(splat64(v625 as u64), v705), v712);
																	v670 = v716;
																	break 'b46;
																} else {
																	v670 = v694;
																	break 'b46;
																}
															} else {
																v670 = v683;
																break 'b46;
															}
														} else {
															v670 = splat64(v548 as u64);
															break 'b46;
														}
													}
													v671 = bsl_w(v629, v670, v614);
													(v641, v642, v643, v644) = (v617, v671, v648, v616);
													break 'b39;
												} else {
													(v641, v642, v643, v644) = (v617, v614, v615, v616);
													break 'b39;
												}
											}
										}
										v645 = bic_r(v629, v641);
										(v613, v614, v615, v616, v617) = (v645, v642, v643, v644, v641);
										continue 'l26;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v620 = bic_r(v530, v617);
							v623 = bsl_r(v530, bsl_r(v620, (lo::<8, 16>(v614)), v616), v510);
							v482 = v623;
							break 'b6;
						}
					} else {
						v482 = v510;
						break 'b6;
					}
				} else {
					v482 = v510;
					break 'b6;
				}
			} else {
				v482 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		'b14: {
			v483 = v451.wrapping_mul(64u32);
			stj_u32(v12, v482, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v483 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v489 = any(&v12);
			if v489 {
				v719 = v451.wrapping_add(1u32);
				if v489 {
					if ((v719 < 32u32)) {
						v451 = v719;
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
		(st.add(144) as *mut u32).write_unaligned(v58);
		(st.add(160) as *mut u64).write_unaligned(v94);
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(944) as *mut u64).write_unaligned(v176);
		(st.add(1216) as *mut u32).write_unaligned(v236);
		(st.add(1232) as *mut bool).write_unaligned(v489);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(462, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v176: u64;
	let mut v236: u32;
	let mut v489: bool;
	let mut v32: u64;
	let mut v93: R<8>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v51: u64;
	let mut v48: u32;
	let mut v464: u32;
	let mut v729: u32;
	let mut v731: R<8>;
	let mut v732: R<8>;
	let mut v733: bool;
	let mut v738: R<8>;
	let mut v739: R<8>;
	let mut v740: bool;
	let mut v746: R<8>;
	let mut v747: R<8>;
	let mut v748: R<8>;
	let mut v751: R<8>;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v1210: u32;
	let mut v754: bool;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v779: bool;
	let mut v783: R<8>;
	let mut v788: R<8>;
	let mut v789: R<8>;
	let mut v793: R<8>;
	let mut v794: R<8>;
	let mut v795: R<8>;
	let mut v796: R<8>;
	let mut v797: R<8>;
	let mut v758: R<16>;
	let mut v761: R<8>;
	let mut v764: R<16>;
	let mut v766: R<8>;
	let mut v767: u64;
	let mut v769: u32;
	let mut v771: R<8>;
	let mut v772: R<8>;
	let mut v773: bool;
	let mut v800: u64;
	let mut v801: u64;
	let mut v803: u32;
	let mut v805: u64;
	let mut v808: R<8>;
	let mut v809: u64;
	let mut v810: R<8>;
	let mut v813: R<16>;
	let mut v817: R<16>;
	let mut v815: bool;
	let mut v819: R<8>;
	let mut v820: R<8>;
	let mut v821: R<8>;
	let mut v822: R<8>;
	let mut v825: R<16>;
	let mut v827: u64;
	let mut v828: R<8>;
	let mut v830: R<8>;
	let mut v832: R<8>;
	let mut v833: R<8>;
	let mut v834: u64;
	let mut v835: R<8>;
	let mut v836: bool;
	let mut v838: u64;
	let mut v840: u32;
	let mut v842: R<8>;
	let mut v843: R<8>;
	let mut v844: bool;
	let mut v1041: R<8>;
	let mut v1042: u64;
	let mut v1044: R<8>;
	let mut v1045: R<8>;
	let mut v1046: u64;
	let mut v1048: R<8>;
	let mut v1049: R<8>;
	let mut v1050: R<8>;
	let mut v1051: bool;
	let mut v1101: R<8>;
	let mut v1102: R<16>;
	let mut v1103: R<8>;
	let mut v1104: R<8>;
	let mut v1105: R<8>;
	let mut v848: u64;
	let mut v849: u64;
	let mut v851: u32;
	let mut v854: R<16>;
	let mut v855: R<8>;
	let mut v858: R<8>;
	let mut v859: R<16>;
	let mut v1054: R<16>;
	let mut v1058: R<16>;
	let mut v1056: R<16>;
	let mut v1106: bool;
	let mut v860: R<8>;
	let mut v1061: R<8>;
	let mut v1062: R<8>;
	let mut v1064: R<16>;
	let mut v1065: R<8>;
	let mut v1066: R<8>;
	let mut v1067: bool;
	let mut v1113: u64;
	let mut v1116: R<8>;
	let mut v1117: R<8>;
	let mut v1118: bool;
	let mut v863: R<16>;
	let mut v865: bool;
	let mut v1070: R<8>;
	let mut v1073: R<8>;
	let mut v1074: R<8>;
	let mut v1075: R<16>;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1078: bool;
	let mut v1121: u32;
	let mut v1108: R<8>;
	let mut v867: u64;
	let mut v869: u32;
	let mut v871: R<8>;
	let mut v872: R<8>;
	let mut v873: bool;
	let mut v1081: R<8>;
	let mut v1084: R<8>;
	let mut v1085: R<8>;
	let mut v1086: R<16>;
	let mut v1087: R<16>;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v1091: R<8>;
	let mut v1092: R<8>;
	let mut v1093: R<16>;
	let mut v1094: R<8>;
	let mut v1095: R<8>;
	let mut v1098: R<16>;
	let mut v1125: R<8>;
	let mut v1126: R<8>;
	let mut v1129: R<8>;
	let mut v1130: R<16>;
	let mut v1131: R<8>;
	let mut v1132: R<8>;
	let mut v1207: R<8>;
	let mut v877: u64;
	let mut v878: u64;
	let mut v880: u32;
	let mut v883: R<16>;
	let mut v884: R<8>;
	let mut v887: R<8>;
	let mut v888: R<16>;
	let mut v1133: R<8>;
	let mut v1136: R<8>;
	let mut v1137: R<8>;
	let mut v1139: R<8>;
	let mut v1140: R<8>;
	let mut v1141: R<8>;
	let mut v1142: bool;
	let mut v889: R<8>;
	let mut v1145: R<8>;
	let mut v1146: u64;
	let mut v1148: R<8>;
	let mut v1149: R<8>;
	let mut v1150: u64;
	let mut v1152: R<8>;
	let mut v1153: R<8>;
	let mut v1154: R<8>;
	let mut v1155: bool;
	let mut v1158: R<16>;
	let mut v892: R<16>;
	let mut v894: bool;
	let mut v1161: R<16>;
	let mut v1165: R<16>;
	let mut v1163: R<16>;
	let mut v1159: R<16>;
	let mut v896: u64;
	let mut v898: u32;
	let mut v900: R<8>;
	let mut v901: R<8>;
	let mut v902: bool;
	let mut v1168: R<8>;
	let mut v1169: R<8>;
	let mut v1171: R<16>;
	let mut v1172: R<8>;
	let mut v1173: R<8>;
	let mut v1174: bool;
	let mut v906: u64;
	let mut v907: u64;
	let mut v909: u32;
	let mut v912: R<16>;
	let mut v913: R<8>;
	let mut v916: R<8>;
	let mut v917: R<16>;
	let mut v1177: R<8>;
	let mut v1180: R<8>;
	let mut v1181: R<8>;
	let mut v1182: R<16>;
	let mut v1183: R<8>;
	let mut v1184: R<8>;
	let mut v1185: bool;
	let mut v918: R<8>;
	let mut v1188: R<8>;
	let mut v1191: R<8>;
	let mut v1192: R<8>;
	let mut v1193: R<16>;
	let mut v1194: R<16>;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1198: R<8>;
	let mut v1199: R<8>;
	let mut v1200: R<16>;
	let mut v1201: R<8>;
	let mut v1202: R<8>;
	let mut v1204: R<16>;
	let mut v921: R<16>;
	let mut v923: bool;
	let mut v925: u64;
	let mut v927: u32;
	let mut v929: R<8>;
	let mut v930: R<8>;
	let mut v931: bool;
	let mut v935: u64;
	let mut v936: u64;
	let mut v938: u32;
	let mut v941: R<16>;
	let mut v942: R<8>;
	let mut v945: R<8>;
	let mut v946: R<16>;
	let mut v947: R<8>;
	let mut v950: R<16>;
	let mut v952: bool;
	let mut v954: u64;
	let mut v956: u32;
	let mut v958: R<8>;
	let mut v959: R<8>;
	let mut v960: bool;
	let mut v964: u64;
	let mut v965: u64;
	let mut v967: u32;
	let mut v970: R<16>;
	let mut v971: R<8>;
	let mut v974: R<8>;
	let mut v975: R<16>;
	let mut v976: R<8>;
	let mut v979: R<16>;
	let mut v981: bool;
	let mut v983: u64;
	let mut v985: u32;
	let mut v987: R<8>;
	let mut v988: R<8>;
	let mut v989: bool;
	let mut v993: u64;
	let mut v994: u64;
	let mut v996: u32;
	let mut v999: R<16>;
	let mut v1000: R<8>;
	let mut v1003: R<8>;
	let mut v1004: R<16>;
	let mut v1005: R<8>;
	let mut v1008: R<16>;
	let mut v1010: bool;
	let mut v1012: u64;
	let mut v1014: u32;
	let mut v1016: R<8>;
	let mut v1017: R<8>;
	let mut v1018: bool;
	let mut v1022: u64;
	let mut v1023: u64;
	let mut v1025: u32;
	let mut v1028: R<16>;
	let mut v1029: R<8>;
	let mut v1032: R<8>;
	let mut v1033: R<16>;
	let mut v1034: R<8>;
	let mut v1037: R<16>;
	let mut v1039: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v93 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v51 = 0u64;
	v48 = 0u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v58 = (st.add(144) as *const u32).read_unaligned();
	v94 = (st.add(160) as *const u64).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v176 = (st.add(944) as *const u64).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v489 = (st.add(1232) as *const bool).read_unaligned();
	'b3: {
		v464 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v464 < 256u32)) {
			v729 = v464;
			break 'b3;
		} else {
			v729 = 256u32;
			break 'b3;
		}
	}
	(v731, v732) = (v12, v93);
	'l4: loop {
		'b9: {
			v733 = any(&v731);
			if v733 {
				v738 = clt_r(v732, splat(v729 as u32));
				v739 = and_r(v731, v738);
				v740 = any(&v739);
				if v740 {
					v746 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v739, v732), 4);
					v747 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v746.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
					v748 = add_r(splat(v236 as u32), v747);
					(v751, v752, v753) = (v739, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v754 = any(&v751);
							if v754 {
								v777 = cgt_r(sub_r(v752, v753), splat(1u32 as u32));
								v778 = and_r(v751, v777);
								v779 = any(&v778);
								if v779 {
									v783 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v753, v752).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
									v788 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v778, v783), 140);
									v789 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v788.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
									v793 = cle_r(add_r(v789, mul_r(splat(2u32 as u32), v783)), v748);
									v794 = and_r(v778, v793);
									v795 = bic_r(v778, v793);
									v796 = bsl_r(v794, v783, v753);
									v797 = bsl_r(v795, v783, v752);
									(v751, v752, v753) = (v778, v797, v796);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v758 = add64(splat64(v13 as u64), mul64(cat_w(v753, R([vdupq_n_u32(0); 8])), splat64(140u64 as u64)));
							v761 = add_r(mul_r(and_r(v746, splat(31)), splat(64u32 as u32)), v747);
							v764 = add64(splat64(v31 as u64), mul64(cat_w(v761, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v766 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v739, v753), 140);
							v767 = (((v176 as u64)) as *const u64).read_unaligned();
							v769 = (((v767.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v771 = ceq_r(splat(v769 as u32), v766);
							v772 = and_r(v739, v771);
							v773 = any(&v772);
							if v773 {
								v800 = (((v94 as u64)) as *const u64).read_unaligned();
								v801 = (((v176 as u64)) as *const u64).read_unaligned();
								v803 = (((v801.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v805 = v800.wrapping_sub(((v803 as u64)));
								(v808, v809) = (v772, v805);
								break 'b18;
							} else {
								(v808, v809) = (v30, v51);
								break 'b18;
							}
						}
						'b21: {
							v810 = bic_r(v739, v808);
							if ((v769 == 0u32)) {
								v813 = bsl_w(v810, splat64(0u64 as u64), splat64(v809 as u64));
								v817 = v813;
								break 'b21;
							} else {
								v815 = any(&v810);
								if v815 {
									'b31: {
										v838 = (((v176 as u64)) as *const u64).read_unaligned();
										v840 = (((v838.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v842 = ceq_r(splat(v840 as u32), v766);
										v843 = and_r(v810, v842);
										v844 = any(&v843);
										if v844 {
											v848 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v849 = (((v176 as u64)) as *const u64).read_unaligned();
											v851 = (((v849.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v854 = bsl_w(v843, splat64(v848.wrapping_sub(((v851 as u64))) as u64), splat64(v809 as u64));
											v855 = orr_r(v808, v843);
											(v858, v859) = (v855, v854);
											break 'b31;
										} else {
											(v858, v859) = (v808, splat64(v809 as u64));
											break 'b31;
										}
									}
									v860 = bic_r(v810, v858);
									if ((v840 == 0u32)) {
										v863 = bsl_w(v860, splat64(0u64 as u64), v859);
										v817 = v863;
										break 'b21;
									} else {
										v865 = any(&v860);
										if v865 {
											'b55: {
												v867 = (((v176 as u64)) as *const u64).read_unaligned();
												v869 = (((v867.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v871 = ceq_r(splat(v869 as u32), v766);
												v872 = and_r(v860, v871);
												v873 = any(&v872);
												if v873 {
													v877 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v878 = (((v176 as u64)) as *const u64).read_unaligned();
													v880 = (((v878.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v883 = bsl_w(v872, splat64(v877.wrapping_sub(((v880 as u64))) as u64), v859);
													v884 = orr_r(v858, v872);
													(v887, v888) = (v884, v883);
													break 'b55;
												} else {
													(v887, v888) = (v858, v859);
													break 'b55;
												}
											}
											v889 = bic_r(v860, v887);
											if ((v869 == 0u32)) {
												v892 = bsl_w(v889, splat64(0u64 as u64), v888);
												v817 = v892;
												break 'b21;
											} else {
												v894 = any(&v889);
												if v894 {
													'b70: {
														v896 = (((v176 as u64)) as *const u64).read_unaligned();
														v898 = (((v896.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v900 = ceq_r(splat(v898 as u32), v766);
														v901 = and_r(v889, v900);
														v902 = any(&v901);
														if v902 {
															v906 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v907 = (((v176 as u64)) as *const u64).read_unaligned();
															v909 = (((v907.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v912 = bsl_w(v901, splat64(v906.wrapping_sub(((v909 as u64))) as u64), v888);
															v913 = orr_r(v887, v901);
															(v916, v917) = (v913, v912);
															break 'b70;
														} else {
															(v916, v917) = (v887, v888);
															break 'b70;
														}
													}
													v918 = bic_r(v889, v916);
													if ((v898 == 0u32)) {
														v921 = bsl_w(v918, splat64(0u64 as u64), v917);
														v817 = v921;
														break 'b21;
													} else {
														v923 = any(&v918);
														if v923 {
															'b79: {
																v925 = (((v176 as u64)) as *const u64).read_unaligned();
																v927 = (((v925.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v929 = ceq_r(splat(v927 as u32), v766);
																v930 = and_r(v918, v929);
																v931 = any(&v930);
																if v931 {
																	v935 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v936 = (((v176 as u64)) as *const u64).read_unaligned();
																	v938 = (((v936.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v941 = bsl_w(v930, splat64(v935.wrapping_sub(((v938 as u64))) as u64), v917);
																	v942 = orr_r(v916, v930);
																	(v945, v946) = (v942, v941);
																	break 'b79;
																} else {
																	(v945, v946) = (v916, v917);
																	break 'b79;
																}
															}
															v947 = bic_r(v918, v945);
															if ((v927 == 0u32)) {
																v950 = bsl_w(v947, splat64(0u64 as u64), v946);
																v817 = v950;
																break 'b21;
															} else {
																v952 = any(&v947);
																if v952 {
																	'b86: {
																		v954 = (((v176 as u64)) as *const u64).read_unaligned();
																		v956 = (((v954.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v958 = ceq_r(splat(v956 as u32), v766);
																		v959 = and_r(v947, v958);
																		v960 = any(&v959);
																		if v960 {
																			v964 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v965 = (((v176 as u64)) as *const u64).read_unaligned();
																			v967 = (((v965.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v970 = bsl_w(v959, splat64(v964.wrapping_sub(((v967 as u64))) as u64), v946);
																			v971 = orr_r(v945, v959);
																			(v974, v975) = (v971, v970);
																			break 'b86;
																		} else {
																			(v974, v975) = (v945, v946);
																			break 'b86;
																		}
																	}
																	v976 = bic_r(v947, v974);
																	if ((v956 == 0u32)) {
																		v979 = bsl_w(v976, splat64(0u64 as u64), v975);
																		v817 = v979;
																		break 'b21;
																	} else {
																		v981 = any(&v976);
																		if v981 {
																			'b93: {
																				v983 = (((v176 as u64)) as *const u64).read_unaligned();
																				v985 = (((v983.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v987 = ceq_r(splat(v985 as u32), v766);
																				v988 = and_r(v976, v987);
																				v989 = any(&v988);
																				if v989 {
																					v993 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v994 = (((v176 as u64)) as *const u64).read_unaligned();
																					v996 = (((v994.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v999 = bsl_w(v988, splat64(v993.wrapping_sub(((v996 as u64))) as u64), v975);
																					v1000 = orr_r(v974, v988);
																					(v1003, v1004) = (v1000, v999);
																					break 'b93;
																				} else {
																					(v1003, v1004) = (v974, v975);
																					break 'b93;
																				}
																			}
																			v1005 = bic_r(v976, v1003);
																			if ((v985 == 0u32)) {
																				v1008 = bsl_w(v1005, splat64(0u64 as u64), v1004);
																				v817 = v1008;
																				break 'b21;
																			} else {
																				v1010 = any(&v1005);
																				if v1010 {
																					'b100: {
																						v1012 = (((v176 as u64)) as *const u64).read_unaligned();
																						v1014 = (((v1012.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1016 = ceq_r(splat(v1014 as u32), v766);
																						v1017 = and_r(v1005, v1016);
																						v1018 = any(&v1017);
																						if v1018 {
																							v1022 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1023 = (((v176 as u64)) as *const u64).read_unaligned();
																							v1025 = (((v1023.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1028 = bsl_w(v1017, splat64(v1022.wrapping_sub(((v1025 as u64))) as u64), v1004);
																							v1029 = orr_r(v1003, v1017);
																							(v1032, v1033) = (v1029, v1028);
																							break 'b100;
																						} else {
																							(v1032, v1033) = (v1003, v1004);
																							break 'b100;
																						}
																					}
																					v1034 = bic_r(v1005, v1032);
																					if ((v1014 == 0u32)) {
																						v1037 = bsl_w(v1034, splat64(0u64 as u64), v1033);
																						v817 = v1037;
																						break 'b21;
																					} else {
																						v1039 = bsl_w(v1034, splat64(0u64 as u64), v1033);
																						v817 = v1039;
																						break 'b21;
																					}
																				} else {
																					v817 = v1004;
																					break 'b21;
																				}
																			}
																		} else {
																			v817 = v975;
																			break 'b21;
																		}
																	}
																} else {
																	v817 = v946;
																	break 'b21;
																}
															}
														} else {
															v817 = v917;
															break 'b21;
														}
													}
												} else {
													v817 = v888;
													break 'b21;
												}
											}
										} else {
											v817 = v859;
											break 'b21;
										}
									}
								} else {
									v817 = splat64(v809 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v819 = ne64(v817, splat64(0u64 as u64));
							v820 = and_r(v739, v819);
							v821 = bic_r(v739, v819);
							v822 = ld_u32(base_on(&v820, 0u64.wrapping_add((v13 as u64))), ix_on(v820, v753), 140);
							v825 = bsl_w(v821, v817, add64(v817, cat_w(v822, R([vdupq_n_u32(0); 8]))));
							v827 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v828 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v739, v761), 4);
							v830 = and_r(v828, splat(((!2147483648u32)) as u32));
							v832 = ceq_r(v830, splat(0u32 as u32));
							v833 = and_r(v739, v832);
							v834 = (4294967295u32 as u64);
							v835 = bic_r(v739, v833);
							v836 = any(&v835);
							if v836 {
								'b32: {
									v1041 = sub_r(v830, splat(1u32 as u32));
									v1042 = (l64(v825)[first(&v835) & 31] as u64);
									v1044 = eq64(v825, splat64(v1042 as u64));
									v1045 = bic_r(v835, v1044);
									v1046 = (l64(v758)[first(&v835) & 31] as u64);
									v1048 = eq64(v758, splat64(v1046 as u64));
									v1049 = bic_r(v835, v1048);
									v1050 = orr_r(v1045, v1049);
									v1051 = any(&v1050);
									if v1051 {
										v1054 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v835[0], v835[1], v835[2], v835[3], v835[4], v835[5], v835[6], v835[7], v825[0], v825[1], v825[2], v825[3], v825[4], v825[5], v825[6], v825[7], v825[8], v825[9], v825[10], v825[11], v825[12], v825[13], v825[14], v825[15], v758[0], v758[1], v758[2], v758[3], v758[4], v758[5], v758[6], v758[7], v758[8], v758[9], v758[10], v758[11], v758[12], v758[13], v758[14], v758[15], v827, 0u32, v1041[0], v1041[1], v1041[2], v1041[3], v1041[4], v1041[5], v1041[6], v1041[7]);
										v1058 = v1054;
										break 'b32;
									} else {
										v1056 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v835[0], v835[1], v835[2], v835[3], v835[4], v835[5], v835[6], v835[7], v1042, v1046, v827, 0u32, v1041[0], v1041[1], v1041[2], v1041[3], v1041[4], v1041[5], v1041[6], v1041[7]);
										v1058 = v1056;
										break 'b32;
									}
								}
								v1061 = eq64(and_r(v1058, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1062 = and_r(v835, v1061);
								v1064 = bsl_w(v1062, cat_w(v1041, R([vdupq_n_u32(0); 8])), splat64(v834 as u64));
								v1065 = orr_r(v833, v1062);
								v1066 = bic_r(v835, v1065);
								v1067 = any(&v1066);
								if v1067 {
									v1070 = lo::<8, 16>(shr64(v1058, (2u64 as u32) % 64));
									v1073 = cge_r(sub_r(v1070, splat(1u32 as u32)), v830);
									v1074 = and_r(v1066, v1073);
									v1075 = bsl_w(v1074, splat64(v834 as u64), v1064);
									v1076 = orr_r(v1065, v1074);
									v1077 = bic_r(v1066, v1076);
									v1078 = any(&v1077);
									if v1078 {
										v1081 = sub_r(v830, v1070);
										v1084 = ne64(and_r(v1058, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1085 = and_r(v1077, v1084);
										v1086 = cat_w(v1081, R([vdupq_n_u32(0); 8]));
										v1087 = bsl_w(v1085, v1086, v1075);
										v1088 = orr_r(v1076, v1085);
										v1089 = bic_r(v1077, v1088);
										v1091 = ceq_r(v1081, splat(0u32 as u32));
										v1092 = and_r(v1089, v1091);
										v1093 = bsl_w(v1092, splat64(v834 as u64), v1087);
										v1094 = orr_r(v1088, v1092);
										v1095 = bic_r(v1089, v1094);
										v1098 = bsl_w(v1095, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1086), v1093);
										(v1101, v1102, v1103, v1104, v1105) = (v739, v1098, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b30;
									} else {
										(v1101, v1102, v1103, v1104, v1105) = (v739, v1075, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b30;
									}
								} else {
									(v1101, v1102, v1103, v1104, v1105) = (v739, v1064, splat(0u32 as u32), splat(v48 as u32), v30);
									break 'b30;
								}
							} else {
								(v1101, v1102, v1103, v1104, v1105) = (v739, splat64(v834 as u64), splat(0u32 as u32), splat(v48 as u32), v30);
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1106 = any(&v1101);
								if v1106 {
									v1113 = 1u64.wrapping_shl(32u64 as u32);
									v1116 = ne64(and_r(v1102, splat64(v1113 as u64)), splat64(0u64 as u64));
									v1117 = and_r(v1101, v1116);
									v1118 = any(&v1117);
									if v1118 {
										'b52: {
											v1121 = (words8(v1103)[first(&v1117) & 31] as u32);
											if ((v1121 >= 8u32)) {
												v1125 = bsl_r(v1117, splat(4294967295u32 as u32), v1104);
												v1126 = orr_r(v1105, v1117);
												(v1129, v1130, v1131, v1132) = (v1126, v1102, v1103, v1125);
												break 'b52;
											} else {
												if v1118 {
													'b62: {
														v1136 = bsl_r(v1117, add_r(v1103, splat(1u32 as u32)), v1103);
														v1137 = lo::<8, 16>(v1102);
														v1139 = ceq_r(v1137, splat(0u32 as u32));
														v1140 = and_r(v1117, v1139);
														v1141 = bic_r(v1117, v1140);
														v1142 = any(&v1141);
														if v1142 {
															'b65: {
																v1145 = sub_r(v1137, splat(1u32 as u32));
																v1146 = (l64(v825)[first(&v1141) & 31] as u64);
																v1148 = eq64(v825, splat64(v1146 as u64));
																v1149 = bic_r(v1141, v1148);
																v1150 = (l64(v758)[first(&v1141) & 31] as u64);
																v1152 = eq64(v758, splat64(v1150 as u64));
																v1153 = bic_r(v1141, v1152);
																v1154 = orr_r(v1149, v1153);
																v1155 = any(&v1154);
																if v1155 {
																	v1161 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v1141[0], v1141[1], v1141[2], v1141[3], v1141[4], v1141[5], v1141[6], v1141[7], v825[0], v825[1], v825[2], v825[3], v825[4], v825[5], v825[6], v825[7], v825[8], v825[9], v825[10], v825[11], v825[12], v825[13], v825[14], v825[15], v758[0], v758[1], v758[2], v758[3], v758[4], v758[5], v758[6], v758[7], v758[8], v758[9], v758[10], v758[11], v758[12], v758[13], v758[14], v758[15], v827, 0u32, v1145[0], v1145[1], v1145[2], v1145[3], v1145[4], v1145[5], v1145[6], v1145[7]);
																	v1165 = v1161;
																	break 'b65;
																} else {
																	v1163 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v1141[0], v1141[1], v1141[2], v1141[3], v1141[4], v1141[5], v1141[6], v1141[7], v1146, v1150, v827, 0u32, v1145[0], v1145[1], v1145[2], v1145[3], v1145[4], v1145[5], v1145[6], v1145[7]);
																	v1165 = v1163;
																	break 'b65;
																}
															}
															v1168 = eq64(and_r(v1165, splat64(1u64 as u64)), splat64(0u64 as u64));
															v1169 = and_r(v1141, v1168);
															v1171 = bsl_w(v1169, cat_w(v1145, R([vdupq_n_u32(0); 8])), splat64(v834 as u64));
															v1172 = orr_r(v1140, v1169);
															v1173 = bic_r(v1141, v1172);
															v1174 = any(&v1173);
															if v1174 {
																v1177 = lo::<8, 16>(shr64(v1165, (2u64 as u32) % 64));
																v1180 = cge_r(sub_r(v1177, splat(1u32 as u32)), v1137);
																v1181 = and_r(v1173, v1180);
																v1182 = bsl_w(v1181, splat64(v834 as u64), v1171);
																v1183 = orr_r(v1172, v1181);
																v1184 = bic_r(v1173, v1183);
																v1185 = any(&v1184);
																if v1185 {
																	v1188 = sub_r(v1137, v1177);
																	v1191 = ne64(and_r(v1165, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v1192 = and_r(v1184, v1191);
																	v1193 = cat_w(v1188, R([vdupq_n_u32(0); 8]));
																	v1194 = bsl_w(v1192, v1193, v1182);
																	v1195 = orr_r(v1183, v1192);
																	v1196 = bic_r(v1184, v1195);
																	v1198 = ceq_r(v1188, splat(0u32 as u32));
																	v1199 = and_r(v1196, v1198);
																	v1200 = bsl_w(v1199, splat64(v834 as u64), v1194);
																	v1201 = orr_r(v1195, v1199);
																	v1202 = bic_r(v1196, v1201);
																	v1204 = bsl_w(v1202, orr_r(splat64(v1113 as u64), v1193), v1200);
																	v1158 = v1204;
																	break 'b62;
																} else {
																	v1158 = v1182;
																	break 'b62;
																}
															} else {
																v1158 = v1171;
																break 'b62;
															}
														} else {
															v1158 = splat64(v834 as u64);
															break 'b62;
														}
													}
													v1159 = bsl_w(v1117, v1158, v1102);
													(v1129, v1130, v1131, v1132) = (v1105, v1159, v1136, v1104);
													break 'b52;
												} else {
													(v1129, v1130, v1131, v1132) = (v1105, v1102, v1103, v1104);
													break 'b52;
												}
											}
										}
										v1133 = bic_r(v1117, v1129);
										(v1101, v1102, v1103, v1104, v1105) = (v1133, v1130, v1131, v1132, v1129);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							v1108 = bic_r(v739, v1105);
							{ let i = words8(v761); stj_u32(v739, bsl_r(v1108, (lo::<8, 16>(v1102)), v1104), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v740 {
								v1207 = add_r(v732, splat(64u32 as u32));
								(v731, v732) = (v739, v1207);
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
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(1216) as *mut u32).write_unaligned(v236);
		(st.add(1232) as *mut bool).write_unaligned(v489);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(735, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v236: u32;
	let mut v489: bool;
	let mut v1210: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v489 = (st.add(1232) as *const bool).read_unaligned();
	v1210 = 0u32;
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v152);
	(st.add(560) as *mut R<8>).write_unaligned(v157);
	(st.add(1216) as *mut u32).write_unaligned(v236);
	(st.add(1232) as *mut bool).write_unaligned(v489);
	(st.add(1248) as *mut u32).write_unaligned(v1210);
	return 4;
}

/// `label_parents`'s region 4 (Join(229)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v236: u32;
	let mut v489: bool;
	let mut v1210: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1217: u32;
	let mut v1218: u32;
	let mut v1219: R<8>;
	let mut v1222: R<16>;
	let mut v1223: R<8>;
	let mut v1224: R<8>;
	let mut v1228: R<8>;
	let mut v1229: R<8>;
	let mut v1230: R<8>;
	let mut v1231: bool;
	let mut v1238: R<8>;
	let mut v1240: R<8>;
	let mut v1241: R<8>;
	let mut v1245: R<8>;
	let mut v1246: R<8>;
	let mut v1247: bool;
	let mut v1251: R<8>;
	let mut v1253: R<8>;
	let mut v1257: R<8>;
	let mut v1261: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v489 = (st.add(1232) as *const bool).read_unaligned();
	v1210 = (st.add(1248) as *const u32).read_unaligned();
	'b4: {
		if v489 {
			v1217 = 0u32;
			'l3: loop {
				'b11: {
					v1218 = v1217.wrapping_mul(64u32);
					v1219 = add_r(splat(v1218 as u32), v93);
					v1222 = add64(splat64(v31 as u64), mul64(cat_w(v1219, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1223 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v12, v1219), 4);
					v1224 = ceq_r(v1223, splat(4294967295u32 as u32));
					v1228 = orr_r(v1224, ceq_r(and_r(v1223, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1229 = and_r(v12, v1228);
					v1230 = bic_r(v12, v1229);
					v1231 = any(&v1230);
					if v1231 {
						v1238 = and_r(v1223, splat(((!2147483648u32)) as u32));
						v1240 = add_r(v152, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1238.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) }));
						v1241 = cge_r(v1240, splat(v236 as u32));
						v1245 = and_r(v1241, clt_r(v1240, splat(v236.wrapping_add(64u32) as u32)));
						v1246 = and_r(v1230, v1245);
						v1247 = any(&v1246);
						if v1247 {
							v1251 = mul_r(and_r(v1238, splat(31)), splat(64u32 as u32));
							v1253 = add_r(v1251, sub_r(v1240, splat(v236 as u32)));
							v1257 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1246, v1253), 4);
							stj_u32(v1246, v1257, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v1218 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v489 {
					v1261 = v1217.wrapping_add(1u32);
					if v489 {
						if ((v1261 < 32u32)) {
							v1217 = v1261;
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
	if v489 {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(1216) as *mut u32).write_unaligned(v236);
		(st.add(1232) as *mut bool).write_unaligned(v489);
		(st.add(1248) as *mut u32).write_unaligned(v1210);
		return 6;
	} else {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(1216) as *mut u32).write_unaligned(v236);
		(st.add(1232) as *mut bool).write_unaligned(v489);
		(st.add(1248) as *mut u32).write_unaligned(v1210);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(231)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v236: u32;
	let mut v489: bool;
	let mut v1210: u32;
	let mut v91: R<8>;
	let mut v14: u64;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1272: u32;
	let mut v1212: R<8>;
	let mut v1213: R<8>;
	let mut v1214: bool;
	let mut v1282: u32;
	let mut v1287: R<16>;
	let mut v1288: u32;
	let mut v1289: R<8>;
	let mut v1293: R<8>;
	let mut v1298: u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v489 = (st.add(1232) as *const bool).read_unaligned();
	v1210 = (st.add(1248) as *const u32).read_unaligned();
	'b5: {
		if v489 {
			v1272 = v1210.wrapping_add(1u32);
			if v489 {
				if ((v1272 < 3u32)) {
					v1210 = v1272;
					(st.add(16) as *mut R<8>).write_unaligned(v12);
					(st.add(432) as *mut R<8>).write_unaligned(v152);
					(st.add(560) as *mut R<8>).write_unaligned(v157);
					(st.add(1216) as *mut u32).write_unaligned(v236);
					(st.add(1232) as *mut bool).write_unaligned(v489);
					(st.add(1248) as *mut u32).write_unaligned(v1210);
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
	v1212 = v157;
	v1213 = and_r(v12, v1212);
	v1214 = any(&v1213);
	if v1214 {
		if v1214 {
			v1282 = 0u32;
			'l12: loop {
				v1287 = add64(splat64(v14 as u64), mul64(cat_w(add_r(mul_r(v91, splat(32u32 as u32)), splat(v1282 as u32)), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				v1288 = v1282.wrapping_mul(64u32);
				v1289 = add_r(splat(v1288 as u32), v93);
				v1293 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1213, v1289), 4);
				stj_u32(v1213, v1293, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(32).wrapping_add((v1282 as u64))) as u32).wrapping_add(j as u32 * 32) as u64) * 4)) as *mut u8);
				if v1214 {
					v1298 = v1282.wrapping_add(1u32);
					if v1214 {
						if ((v1298 < 32u32)) {
							v1282 = v1298;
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

/// `label_parents`'s region 6 (Split(1269, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v236: u32;
	let mut v489: bool;
	let mut v1210: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v236 = (st.add(1216) as *const u32).read_unaligned();
	v489 = (st.add(1232) as *const bool).read_unaligned();
	v1210 = (st.add(1248) as *const u32).read_unaligned();
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v152);
	(st.add(560) as *mut R<8>).write_unaligned(v157);
	(st.add(1216) as *mut u32).write_unaligned(v236);
	(st.add(1232) as *mut bool).write_unaligned(v489);
	(st.add(1248) as *mut u32).write_unaligned(v1210);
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
	let mut v48: u32;
	let mut v51: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: R<8>;
	let mut v92: u32;
	let mut v93: R<8>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v134: R<8>;
	let mut v135: R<8>;
	let mut v136: R<8>;
	let mut v137: bool;
	let mut v180: R<8>;
	let mut v181: R<8>;
	let mut v182: bool;
	let mut v186: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: R<8>;
	let mut v200: R<8>;
	let mut v141: R<16>;
	let mut v143: R<8>;
	let mut v144: R<8>;
	let mut v146: R<8>;
	let mut v148: R<8>;
	let mut v149: R<8>;
	let mut v150: R<8>;
	let mut v151: R<8>;
	let mut v152: R<8>;
	let mut v153: R<8>;
	let mut v157: R<8>;
	let mut v158: R<8>;
	let mut v161: R<8>;
	let mut v162: R<8>;
	let mut v167: R<8>;
	let mut v169: R<8>;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<8>;
	let mut v176: bool;
	let mut v203: u64;
	let mut v204: u64;
	let mut v206: u32;
	let mut v208: u64;
	let mut v211: R<8>;
	let mut v212: u64;
	let mut v213: R<8>;
	let mut v216: R<16>;
	let mut v220: R<16>;
	let mut v218: bool;
	let mut v222: R<8>;
	let mut v223: R<8>;
	let mut v224: R<8>;
	let mut v227: R<16>;
	let mut v228: u32;
	let mut v230: R<8>;
	let mut v231: bool;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<8>;
	let mut v238: R<8>;
	let mut v239: bool;
	let mut v437: R<8>;
	let mut v243: u64;
	let mut v244: u64;
	let mut v246: u32;
	let mut v249: R<16>;
	let mut v250: R<8>;
	let mut v253: R<8>;
	let mut v254: R<16>;
	let mut v442: u32;
	let mut v255: R<8>;
	let mut v258: R<16>;
	let mut v260: bool;
	let mut v262: u64;
	let mut v264: u32;
	let mut v266: R<8>;
	let mut v267: R<8>;
	let mut v268: bool;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v278: R<16>;
	let mut v279: R<8>;
	let mut v282: R<8>;
	let mut v283: R<16>;
	let mut v284: R<8>;
	let mut v287: R<16>;
	let mut v289: bool;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<8>;
	let mut v296: R<8>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v307: R<16>;
	let mut v308: R<8>;
	let mut v311: R<8>;
	let mut v312: R<16>;
	let mut v313: R<8>;
	let mut v316: R<16>;
	let mut v318: bool;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<8>;
	let mut v325: R<8>;
	let mut v326: bool;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u32;
	let mut v336: R<16>;
	let mut v337: R<8>;
	let mut v340: R<8>;
	let mut v341: R<16>;
	let mut v342: R<8>;
	let mut v345: R<16>;
	let mut v347: bool;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: R<8>;
	let mut v354: R<8>;
	let mut v355: bool;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u32;
	let mut v365: R<16>;
	let mut v366: R<8>;
	let mut v369: R<8>;
	let mut v370: R<16>;
	let mut v371: R<8>;
	let mut v374: R<16>;
	let mut v376: bool;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<8>;
	let mut v383: R<8>;
	let mut v384: bool;
	let mut v388: u64;
	let mut v389: u64;
	let mut v391: u32;
	let mut v394: R<16>;
	let mut v395: R<8>;
	let mut v398: R<8>;
	let mut v399: R<16>;
	let mut v400: R<8>;
	let mut v403: R<16>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v409: u32;
	let mut v411: R<8>;
	let mut v412: R<8>;
	let mut v413: bool;
	let mut v417: u64;
	let mut v418: u64;
	let mut v420: u32;
	let mut v423: R<16>;
	let mut v424: R<8>;
	let mut v427: R<8>;
	let mut v428: R<16>;
	let mut v429: R<8>;
	let mut v432: R<16>;
	let mut v434: R<16>;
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
		v48 = 0u32;
		v51 = 0u64;
		v58 = (((v15.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v15.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return 4294967295;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return 4294967295;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (fp as u64).wrapping_add(12032);
	v95 = (fp as u64).wrapping_add(31744);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v114 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v118 = (((v58 as u64)).wrapping_mul(140u64)).wrapping_add(63u64);
	v122 = v13.wrapping_add(((((v118 & ((!63u64)))) as u64)));
	v123 = (fp as u64).wrapping_add(32768);
	v124 = v123.wrapping_add(0u64);
	v125 = v114.wrapping_add(0u64);
	core::ptr::copy((v125 as u64) as *const u8, (v124 as u64) as *mut u8, 72);
	(((v123.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v122);
	core::ptr::copy((v123 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v134, v135, v136) = (v12, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v137 = any(&v134);
				if v137 {
					v180 = cgt_r(sub_r(v135, v136), splat(1u32 as u32));
					v181 = and_r(v134, v180);
					v182 = any(&v181);
					if v182 {
						v186 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v136, v135).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v191 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v181, v186), 140);
						v192 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
						v196 = cle_r(add_r(v192, mul_r(splat(2u32 as u32), v186)), v91);
						v197 = and_r(v181, v196);
						v198 = bic_r(v181, v196);
						v199 = bsl_r(v197, v186, v136);
						v200 = bsl_r(v198, v186, v135);
						(v134, v135, v136) = (v181, v200, v199);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v141 = add64(splat64(v13 as u64), mul64(cat_w(v136, R([vdupq_n_u32(0); 8])), splat64(140u64 as u64)));
				v143 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, v136, 140);
				v144 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v146 = add_r(v144, mul_r(splat(2u32 as u32), v136));
				v148 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, v136, 140);
				v149 = sub_r(v91, v146);
				v150 = cge_r(v91, v146);
				v151 = clt_r(v91, splat(v60 as u32));
				v152 = and_r(v150, v151);
				v153 = mul_r(v149, splat(32u32 as u32));
				v157 = ceq_r(and_r(v152, clt_r(v153, v148)), R([vdupq_n_u32(0); 8]));
				v158 = bic_r(v12, v157);
				v161 = cle_r(add_r(v153, splat(32u32 as u32)), v148);
				v162 = bic_r(v158, v161);
				v167 = bsl_r(v158, bsl_r(v162, sub_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v148, v153).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v169 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, v136, 140);
				v170 = v94.wrapping_add(64u64);
				v171 = (((v170 as u64)) as *const u64).read_unaligned();
				v173 = (((v171.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v175 = ceq_r(splat(v173 as u32), v169);
				v176 = any(&v175);
				if v176 {
					v203 = (((v94 as u64)) as *const u64).read_unaligned();
					v204 = (((v170 as u64)) as *const u64).read_unaligned();
					v206 = (((v204.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v208 = v203.wrapping_sub(((v206 as u64)));
					(v211, v212) = (v175, v208);
					break 'b20;
				} else {
					(v211, v212) = (v30, v51);
					break 'b20;
				}
			}
			'b23: {
				v213 = bic_r(v12, v211);
				if ((v173 == 0u32)) {
					v216 = bsl_w(v213, splat64(0u64 as u64), splat64(v212 as u64));
					v220 = v216;
					break 'b23;
				} else {
					v218 = any(&v213);
					if v218 {
						'b31: {
							v233 = (((v170 as u64)) as *const u64).read_unaligned();
							v235 = (((v233.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v237 = ceq_r(splat(v235 as u32), v169);
							v238 = and_r(v213, v237);
							v239 = any(&v238);
							if v239 {
								v243 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v244 = (((v170 as u64)) as *const u64).read_unaligned();
								v246 = (((v244.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v249 = bsl_w(v238, splat64(v243.wrapping_sub(((v246 as u64))) as u64), splat64(v212 as u64));
								v250 = orr_r(v211, v238);
								(v253, v254) = (v250, v249);
								break 'b31;
							} else {
								(v253, v254) = (v211, splat64(v212 as u64));
								break 'b31;
							}
						}
						v255 = bic_r(v213, v253);
						if ((v235 == 0u32)) {
							v258 = bsl_w(v255, splat64(0u64 as u64), v254);
							v220 = v258;
							break 'b23;
						} else {
							v260 = any(&v255);
							if v260 {
								'b38: {
									v262 = (((v170 as u64)) as *const u64).read_unaligned();
									v264 = (((v262.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v266 = ceq_r(splat(v264 as u32), v169);
									v267 = and_r(v255, v266);
									v268 = any(&v267);
									if v268 {
										v272 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v273 = (((v170 as u64)) as *const u64).read_unaligned();
										v275 = (((v273.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v278 = bsl_w(v267, splat64(v272.wrapping_sub(((v275 as u64))) as u64), v254);
										v279 = orr_r(v253, v267);
										(v282, v283) = (v279, v278);
										break 'b38;
									} else {
										(v282, v283) = (v253, v254);
										break 'b38;
									}
								}
								v284 = bic_r(v255, v282);
								if ((v264 == 0u32)) {
									v287 = bsl_w(v284, splat64(0u64 as u64), v283);
									v220 = v287;
									break 'b23;
								} else {
									v289 = any(&v284);
									if v289 {
										'b45: {
											v291 = (((v170 as u64)) as *const u64).read_unaligned();
											v293 = (((v291.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v295 = ceq_r(splat(v293 as u32), v169);
											v296 = and_r(v284, v295);
											v297 = any(&v296);
											if v297 {
												v301 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v302 = (((v170 as u64)) as *const u64).read_unaligned();
												v304 = (((v302.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v307 = bsl_w(v296, splat64(v301.wrapping_sub(((v304 as u64))) as u64), v283);
												v308 = orr_r(v282, v296);
												(v311, v312) = (v308, v307);
												break 'b45;
											} else {
												(v311, v312) = (v282, v283);
												break 'b45;
											}
										}
										v313 = bic_r(v284, v311);
										if ((v293 == 0u32)) {
											v316 = bsl_w(v313, splat64(0u64 as u64), v312);
											v220 = v316;
											break 'b23;
										} else {
											v318 = any(&v313);
											if v318 {
												'b52: {
													v320 = (((v170 as u64)) as *const u64).read_unaligned();
													v322 = (((v320.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v324 = ceq_r(splat(v322 as u32), v169);
													v325 = and_r(v313, v324);
													v326 = any(&v325);
													if v326 {
														v330 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v331 = (((v170 as u64)) as *const u64).read_unaligned();
														v333 = (((v331.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v336 = bsl_w(v325, splat64(v330.wrapping_sub(((v333 as u64))) as u64), v312);
														v337 = orr_r(v311, v325);
														(v340, v341) = (v337, v336);
														break 'b52;
													} else {
														(v340, v341) = (v311, v312);
														break 'b52;
													}
												}
												v342 = bic_r(v313, v340);
												if ((v322 == 0u32)) {
													v345 = bsl_w(v342, splat64(0u64 as u64), v341);
													v220 = v345;
													break 'b23;
												} else {
													v347 = any(&v342);
													if v347 {
														'b59: {
															v349 = (((v170 as u64)) as *const u64).read_unaligned();
															v351 = (((v349.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v353 = ceq_r(splat(v351 as u32), v169);
															v354 = and_r(v342, v353);
															v355 = any(&v354);
															if v355 {
																v359 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v360 = (((v170 as u64)) as *const u64).read_unaligned();
																v362 = (((v360.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v365 = bsl_w(v354, splat64(v359.wrapping_sub(((v362 as u64))) as u64), v341);
																v366 = orr_r(v340, v354);
																(v369, v370) = (v366, v365);
																break 'b59;
															} else {
																(v369, v370) = (v340, v341);
																break 'b59;
															}
														}
														v371 = bic_r(v342, v369);
														if ((v351 == 0u32)) {
															v374 = bsl_w(v371, splat64(0u64 as u64), v370);
															v220 = v374;
															break 'b23;
														} else {
															v376 = any(&v371);
															if v376 {
																'b66: {
																	v378 = (((v170 as u64)) as *const u64).read_unaligned();
																	v380 = (((v378.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v382 = ceq_r(splat(v380 as u32), v169);
																	v383 = and_r(v371, v382);
																	v384 = any(&v383);
																	if v384 {
																		v388 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v389 = (((v170 as u64)) as *const u64).read_unaligned();
																		v391 = (((v389.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v394 = bsl_w(v383, splat64(v388.wrapping_sub(((v391 as u64))) as u64), v370);
																		v395 = orr_r(v369, v383);
																		(v398, v399) = (v395, v394);
																		break 'b66;
																	} else {
																		(v398, v399) = (v369, v370);
																		break 'b66;
																	}
																}
																v400 = bic_r(v371, v398);
																if ((v380 == 0u32)) {
																	v403 = bsl_w(v400, splat64(0u64 as u64), v399);
																	v220 = v403;
																	break 'b23;
																} else {
																	v405 = any(&v400);
																	if v405 {
																		'b73: {
																			v407 = (((v170 as u64)) as *const u64).read_unaligned();
																			v409 = (((v407.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v411 = ceq_r(splat(v409 as u32), v169);
																			v412 = and_r(v400, v411);
																			v413 = any(&v412);
																			if v413 {
																				v417 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v418 = (((v170 as u64)) as *const u64).read_unaligned();
																				v420 = (((v418.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v423 = bsl_w(v412, splat64(v417.wrapping_sub(((v420 as u64))) as u64), v399);
																				v424 = orr_r(v398, v412);
																				(v427, v428) = (v424, v423);
																				break 'b73;
																			} else {
																				(v427, v428) = (v398, v399);
																				break 'b73;
																			}
																		}
																		v429 = bic_r(v400, v427);
																		if ((v409 == 0u32)) {
																			v432 = bsl_w(v429, splat64(0u64 as u64), v428);
																			v220 = v432;
																			break 'b23;
																		} else {
																			v434 = bsl_w(v429, splat64(0u64 as u64), v428);
																			v220 = v434;
																			break 'b23;
																		}
																	} else {
																		v220 = v399;
																		break 'b23;
																	}
																}
															} else {
																v220 = v370;
																break 'b23;
															}
														}
													} else {
														v220 = v341;
														break 'b23;
													}
												}
											} else {
												v220 = v312;
												break 'b23;
											}
										}
									} else {
										v220 = v283;
										break 'b23;
									}
								}
							} else {
								v220 = v254;
								break 'b23;
							}
						}
					} else {
						v220 = splat64(v212 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v222 = ne64(v220, splat64(0u64 as u64));
				v223 = bic_r(v12, v222);
				v224 = ld_u32(base_on(&v222, 0u64.wrapping_add((v13 as u64))), ix_on(v222, v136), 140);
				v227 = bsl_w(v223, v220, add64(v220, cat_w(v224, R([vdupq_n_u32(0); 8]))));
				v228 = v92.wrapping_mul(64u32);
				v230 = ceq_r(v93, splat(0u32 as u32));
				v231 = any(&v230);
				if v231 {
					{ let mut b = bits(&v230); if b != 0 { let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(1264) as *mut u32).write_unaligned(v58);
			(st.add(1280) as *mut u64).write_unaligned(v94);
			(st.add(1296) as *mut R<16>).write_unaligned(v141);
			(st.add(1552) as *mut R<8>).write_unaligned(v146);
			(st.add(1680) as *mut R<8>).write_unaligned(v151);
			(st.add(1808) as *mut R<8>).write_unaligned(v153);
			(st.add(1936) as *mut R<8>).write_unaligned(v167);
			(st.add(2064) as *mut u64).write_unaligned(v170);
			(st.add(2080) as *mut R<16>).write_unaligned(v227);
			(st.add(2336) as *mut u32).write_unaligned(v228);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(440, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v58: u32;
	let mut v94: u64;
	let mut v141: R<16>;
	let mut v146: R<8>;
	let mut v151: R<8>;
	let mut v153: R<8>;
	let mut v167: R<8>;
	let mut v170: u64;
	let mut v227: R<16>;
	let mut v228: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v32: u64;
	let mut v48: u32;
	let mut v30: R<8>;
	let mut v442: u32;
	let mut v443: R<8>;
	let mut v446: R<8>;
	let mut v449: R<8>;
	let mut v450: bool;
	let mut v452: u64;
	let mut v453: u64;
	let mut v454: R<8>;
	let mut v455: u64;
	let mut v457: R<8>;
	let mut v458: R<8>;
	let mut v459: u64;
	let mut v461: R<8>;
	let mut v462: R<8>;
	let mut v463: R<8>;
	let mut v464: bool;
	let mut v467: R<8>;
	let mut v477: R<16>;
	let mut v481: R<16>;
	let mut v479: R<16>;
	let mut v468: u32;
	let mut v474: u32;
	let mut v482: R<8>;
	let mut v485: R<8>;
	let mut v486: R<8>;
	let mut v489: R<8>;
	let mut v490: R<8>;
	let mut v492: R<8>;
	let mut v496: R<8>;
	let mut v498: R<8>;
	let mut v499: R<8>;
	let mut v500: R<8>;
	let mut v502: R<8>;
	let mut v507: R<8>;
	let mut v508: R<8>;
	let mut v509: bool;
	let mut v708: u32;
	let mut v512: R<8>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v516: R<8>;
	let mut v517: bool;
	let mut v522: R<16>;
	let mut v528: bool;
	let mut v530: u64;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: u64;
	let mut v535: R<8>;
	let mut v536: bool;
	let mut v539: R<8>;
	let mut v540: u64;
	let mut v542: R<8>;
	let mut v543: R<8>;
	let mut v544: u64;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v549: bool;
	let mut v599: R<8>;
	let mut v600: R<16>;
	let mut v601: R<8>;
	let mut v602: R<8>;
	let mut v603: R<8>;
	let mut v552: R<16>;
	let mut v556: R<16>;
	let mut v554: R<16>;
	let mut v604: bool;
	let mut v559: R<8>;
	let mut v560: R<8>;
	let mut v562: R<16>;
	let mut v563: R<8>;
	let mut v564: R<8>;
	let mut v565: bool;
	let mut v611: u64;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v568: R<8>;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: R<16>;
	let mut v574: R<8>;
	let mut v575: R<8>;
	let mut v576: bool;
	let mut v619: u32;
	let mut v606: R<8>;
	let mut v609: R<8>;
	let mut v579: R<8>;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: R<16>;
	let mut v585: R<16>;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v589: R<8>;
	let mut v590: R<8>;
	let mut v591: R<16>;
	let mut v592: R<8>;
	let mut v593: R<8>;
	let mut v596: R<16>;
	let mut v623: R<8>;
	let mut v624: R<8>;
	let mut v627: R<8>;
	let mut v628: R<16>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<8>;
	let mut v634: R<8>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<8>;
	let mut v639: R<8>;
	let mut v640: bool;
	let mut v643: R<8>;
	let mut v644: u64;
	let mut v646: R<8>;
	let mut v647: R<8>;
	let mut v648: u64;
	let mut v650: R<8>;
	let mut v651: R<8>;
	let mut v652: R<8>;
	let mut v653: bool;
	let mut v656: R<16>;
	let mut v659: R<16>;
	let mut v663: R<16>;
	let mut v661: R<16>;
	let mut v657: R<16>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v669: R<16>;
	let mut v670: R<8>;
	let mut v671: R<8>;
	let mut v672: bool;
	let mut v675: R<8>;
	let mut v678: R<8>;
	let mut v679: R<8>;
	let mut v680: R<16>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: bool;
	let mut v686: R<8>;
	let mut v689: R<8>;
	let mut v690: R<8>;
	let mut v691: R<16>;
	let mut v692: R<16>;
	let mut v693: R<8>;
	let mut v694: R<8>;
	let mut v696: R<8>;
	let mut v697: R<8>;
	let mut v698: R<16>;
	let mut v699: R<8>;
	let mut v700: R<8>;
	let mut v702: R<16>;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v48 = 0u32;
	v30 = R([vdupq_n_u32(0); 8]);
	v58 = (st.add(1264) as *const u32).read_unaligned();
	v94 = (st.add(1280) as *const u64).read_unaligned();
	v141 = (st.add(1296) as *const R<16>).read_unaligned();
	v146 = (st.add(1552) as *const R<8>).read_unaligned();
	v151 = (st.add(1680) as *const R<8>).read_unaligned();
	v153 = (st.add(1808) as *const R<8>).read_unaligned();
	v167 = (st.add(1936) as *const R<8>).read_unaligned();
	v170 = (st.add(2064) as *const u64).read_unaligned();
	v227 = (st.add(2080) as *const R<16>).read_unaligned();
	v228 = (st.add(2336) as *const u32).read_unaligned();
	v442 = 0u32;
	'l1: loop {
		'b6: {
			v443 = add_r(v153, splat(v442 as u32));
			v446 = cne_r(and_r(({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v167.0[r], vdupq_n_s32(-(((v442 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
			v449 = and_r(v446, cgt_r(v443, splat(0u32 as u32)));
			v450 = any(&v449);
			if v450 {
				'b7: {
					v452 = v94.wrapping_add(72u64);
					v453 = (((v452 as u64)) as *const u64).read_unaligned();
					v454 = sub_r(v443, splat(1u32 as u32));
					v455 = (l64(v227)[first(&v449) & 31] as u64);
					v457 = eq64(v227, splat64(v455 as u64));
					v458 = bic_r(v449, v457);
					v459 = (l64(v141)[first(&v449) & 31] as u64);
					v461 = eq64(v141, splat64(v459 as u64));
					v462 = bic_r(v449, v461);
					v463 = orr_r(v458, v462);
					v464 = any(&v463);
					if v464 {
						v477 = b1_clif_f16_get(cx, fp.wrapping_add(44544), v449[0], v449[1], v449[2], v449[3], v449[4], v449[5], v449[6], v449[7], v227[0], v227[1], v227[2], v227[3], v227[4], v227[5], v227[6], v227[7], v227[8], v227[9], v227[10], v227[11], v227[12], v227[13], v227[14], v227[15], v141[0], v141[1], v141[2], v141[3], v141[4], v141[5], v141[6], v141[7], v141[8], v141[9], v141[10], v141[11], v141[12], v141[13], v141[14], v141[15], v453, 0u32, v454[0], v454[1], v454[2], v454[3], v454[4], v454[5], v454[6], v454[7]);
						v481 = v477;
						break 'b7;
					} else {
						v479 = b2_clif_f16_get(cx, fp.wrapping_add(44544), v449[0], v449[1], v449[2], v449[3], v449[4], v449[5], v449[6], v449[7], v455, v459, v453, 0u32, v454[0], v454[1], v454[2], v454[3], v454[4], v454[5], v454[6], v454[7]);
						v481 = v479;
						break 'b7;
					}
				}
				v482 = lo::<8, 16>(v481);
				v485 = ceq_r(and_r(v482, splat(1u32 as u32)), splat(0u32 as u32));
				v486 = bic_r(v449, v485);
				v489 = cne_r(and_r(v482, splat(2u32 as u32)), splat(0u32 as u32));
				v490 = bic_r(v486, v489);
				v492 = sub_r(v443, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v482.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v496 = bsl_r(v449, bsl_r(v486, bsl_r(v490, orr_r(splat(2147483648u32 as u32), v492), v492), v454), splat(4294967295u32 as u32));
				v498 = cne_r(and_r(v496, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v499 = v498;
				v500 = and_r(v449, v499);
				v502 = and_r(v496, splat(((!2147483648u32)) as u32));
				v507 = and_r(v498, clt_r(add_r(v146, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v502.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) })), splat(v228 as u32)));
				v508 = and_r(v449, v507);
				v509 = any(&v508);
				if v509 {
					'b14: {
						v512 = { let b = bits(&v508); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8({ let mut _o = [0u32; 32]; let mut j = 0usize; while j < 32 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
						v514 = clt_r(v512, splat(256u32 as u32));
						v515 = and_r(v508, v514);
						v516 = bic_r(v508, v514);
						v517 = any(&v515);
						if v517 {
							v522 = add64(splat64(v32 as u64), mul64(cat_w(v512, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v512); stj_u32(v515, add_r(mul_r(v93, splat(32u32 as u32)), splat(v442 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v528 = any(&v516);
					if v528 {
						'b21: {
							v530 = (((v452 as u64)) as *const u64).read_unaligned();
							v532 = ceq_r(v502, splat(0u32 as u32));
							v533 = and_r(v516, v532);
							v534 = (4294967295u32 as u64);
							v535 = bic_r(v516, v533);
							v536 = any(&v535);
							if v536 {
								'b22: {
									v539 = sub_r(v502, splat(1u32 as u32));
									v540 = (l64(v227)[first(&v535) & 31] as u64);
									v542 = eq64(v227, splat64(v540 as u64));
									v543 = bic_r(v535, v542);
									v544 = (l64(v141)[first(&v535) & 31] as u64);
									v546 = eq64(v141, splat64(v544 as u64));
									v547 = bic_r(v535, v546);
									v548 = orr_r(v543, v547);
									v549 = any(&v548);
									if v549 {
										v552 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v535[0], v535[1], v535[2], v535[3], v535[4], v535[5], v535[6], v535[7], v227[0], v227[1], v227[2], v227[3], v227[4], v227[5], v227[6], v227[7], v227[8], v227[9], v227[10], v227[11], v227[12], v227[13], v227[14], v227[15], v141[0], v141[1], v141[2], v141[3], v141[4], v141[5], v141[6], v141[7], v141[8], v141[9], v141[10], v141[11], v141[12], v141[13], v141[14], v141[15], v530, 0u32, v539[0], v539[1], v539[2], v539[3], v539[4], v539[5], v539[6], v539[7]);
										v556 = v552;
										break 'b22;
									} else {
										v554 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v535[0], v535[1], v535[2], v535[3], v535[4], v535[5], v535[6], v535[7], v540, v544, v530, 0u32, v539[0], v539[1], v539[2], v539[3], v539[4], v539[5], v539[6], v539[7]);
										v556 = v554;
										break 'b22;
									}
								}
								v559 = eq64(and_r(v556, splat64(1u64 as u64)), splat64(0u64 as u64));
								v560 = and_r(v535, v559);
								v562 = bsl_w(v560, cat_w(v539, R([vdupq_n_u32(0); 8])), splat64(v534 as u64));
								v563 = orr_r(v533, v560);
								v564 = bic_r(v535, v563);
								v565 = any(&v564);
								if v565 {
									v568 = lo::<8, 16>(shr64(v556, (2u64 as u32) % 64));
									v571 = cge_r(sub_r(v568, splat(1u32 as u32)), v502);
									v572 = and_r(v564, v571);
									v573 = bsl_w(v572, splat64(v534 as u64), v562);
									v574 = orr_r(v563, v572);
									v575 = bic_r(v564, v574);
									v576 = any(&v575);
									if v576 {
										v579 = sub_r(v502, v568);
										v582 = ne64(and_r(v556, splat64(2u64 as u64)), splat64(0u64 as u64));
										v583 = and_r(v575, v582);
										v584 = cat_w(v579, R([vdupq_n_u32(0); 8]));
										v585 = bsl_w(v583, v584, v573);
										v586 = orr_r(v574, v583);
										v587 = bic_r(v575, v586);
										v589 = ceq_r(v579, splat(0u32 as u32));
										v590 = and_r(v587, v589);
										v591 = bsl_w(v590, splat64(v534 as u64), v585);
										v592 = orr_r(v586, v590);
										v593 = bic_r(v587, v592);
										v596 = bsl_w(v593, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v584), v591);
										(v599, v600, v601, v602, v603) = (v516, v596, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b21;
									} else {
										(v599, v600, v601, v602, v603) = (v516, v573, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b21;
									}
								} else {
									(v599, v600, v601, v602, v603) = (v516, v562, splat(0u32 as u32), splat(v48 as u32), v30);
									break 'b21;
								}
							} else {
								(v599, v600, v601, v602, v603) = (v516, splat64(v534 as u64), splat(0u32 as u32), splat(v48 as u32), v30);
								break 'b21;
							}
						}
						'l21: loop {
							'b29: {
								v604 = any(&v599);
								if v604 {
									v611 = 1u64.wrapping_shl(32u64 as u32);
									v614 = ne64(and_r(v600, splat64(v611 as u64)), splat64(0u64 as u64));
									v615 = and_r(v599, v614);
									v616 = any(&v615);
									if v616 {
										'b34: {
											v619 = (words8(v601)[first(&v615) & 31] as u32);
											if ((v619 >= 8u32)) {
												v623 = bsl_r(v615, splat(4294967295u32 as u32), v602);
												v624 = orr_r(v603, v615);
												(v627, v628, v629, v630) = (v624, v600, v601, v623);
												break 'b34;
											} else {
												if v616 {
													'b41: {
														v634 = bsl_r(v615, add_r(v601, splat(1u32 as u32)), v601);
														v635 = lo::<8, 16>(v600);
														v637 = ceq_r(v635, splat(0u32 as u32));
														v638 = and_r(v615, v637);
														v639 = bic_r(v615, v638);
														v640 = any(&v639);
														if v640 {
															'b42: {
																v643 = sub_r(v635, splat(1u32 as u32));
																v644 = (l64(v227)[first(&v639) & 31] as u64);
																v646 = eq64(v227, splat64(v644 as u64));
																v647 = bic_r(v639, v646);
																v648 = (l64(v141)[first(&v639) & 31] as u64);
																v650 = eq64(v141, splat64(v648 as u64));
																v651 = bic_r(v639, v650);
																v652 = orr_r(v647, v651);
																v653 = any(&v652);
																if v653 {
																	v659 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v639[0], v639[1], v639[2], v639[3], v639[4], v639[5], v639[6], v639[7], v227[0], v227[1], v227[2], v227[3], v227[4], v227[5], v227[6], v227[7], v227[8], v227[9], v227[10], v227[11], v227[12], v227[13], v227[14], v227[15], v141[0], v141[1], v141[2], v141[3], v141[4], v141[5], v141[6], v141[7], v141[8], v141[9], v141[10], v141[11], v141[12], v141[13], v141[14], v141[15], v530, 0u32, v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7]);
																	v663 = v659;
																	break 'b42;
																} else {
																	v661 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v639[0], v639[1], v639[2], v639[3], v639[4], v639[5], v639[6], v639[7], v644, v648, v530, 0u32, v643[0], v643[1], v643[2], v643[3], v643[4], v643[5], v643[6], v643[7]);
																	v663 = v661;
																	break 'b42;
																}
															}
															v666 = eq64(and_r(v663, splat64(1u64 as u64)), splat64(0u64 as u64));
															v667 = and_r(v639, v666);
															v669 = bsl_w(v667, cat_w(v643, R([vdupq_n_u32(0); 8])), splat64(v534 as u64));
															v670 = orr_r(v638, v667);
															v671 = bic_r(v639, v670);
															v672 = any(&v671);
															if v672 {
																v675 = lo::<8, 16>(shr64(v663, (2u64 as u32) % 64));
																v678 = cge_r(sub_r(v675, splat(1u32 as u32)), v635);
																v679 = and_r(v671, v678);
																v680 = bsl_w(v679, splat64(v534 as u64), v669);
																v681 = orr_r(v670, v679);
																v682 = bic_r(v671, v681);
																v683 = any(&v682);
																if v683 {
																	v686 = sub_r(v635, v675);
																	v689 = ne64(and_r(v663, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v690 = and_r(v682, v689);
																	v691 = cat_w(v686, R([vdupq_n_u32(0); 8]));
																	v692 = bsl_w(v690, v691, v680);
																	v693 = orr_r(v681, v690);
																	v694 = bic_r(v682, v693);
																	v696 = ceq_r(v686, splat(0u32 as u32));
																	v697 = and_r(v694, v696);
																	v698 = bsl_w(v697, splat64(v534 as u64), v692);
																	v699 = orr_r(v693, v697);
																	v700 = bic_r(v694, v699);
																	v702 = bsl_w(v700, orr_r(splat64(v611 as u64), v691), v698);
																	v656 = v702;
																	break 'b41;
																} else {
																	v656 = v680;
																	break 'b41;
																}
															} else {
																v656 = v669;
																break 'b41;
															}
														} else {
															v656 = splat64(v534 as u64);
															break 'b41;
														}
													}
													v657 = bsl_w(v615, v656, v600);
													(v627, v628, v629, v630) = (v603, v657, v634, v602);
													break 'b34;
												} else {
													(v627, v628, v629, v630) = (v603, v600, v601, v602);
													break 'b34;
												}
											}
										}
										v631 = bic_r(v615, v627);
										(v599, v600, v601, v602, v603) = (v631, v628, v629, v630, v627);
										continue 'l21;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v606 = bic_r(v516, v603);
							v609 = bsl_r(v516, bsl_r(v606, (lo::<8, 16>(v600)), v602), v496);
							v467 = v609;
							break 'b6;
						}
					} else {
						v467 = v496;
						break 'b6;
					}
				} else {
					v467 = v496;
					break 'b6;
				}
			} else {
				v467 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		v468 = v442.wrapping_mul(64u32);
		{ let v: R<8> = v467; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v468 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
		v474 = v442.wrapping_add(1u32);
		if ((v474 < 32u32)) {
			v442 = v474;
			continue 'l1;
		} else {
			(st.add(1264) as *mut u32).write_unaligned(v58);
			(st.add(1280) as *mut u64).write_unaligned(v94);
			(st.add(1552) as *mut R<8>).write_unaligned(v146);
			(st.add(1680) as *mut R<8>).write_unaligned(v151);
			(st.add(2064) as *mut u64).write_unaligned(v170);
			(st.add(2336) as *mut u32).write_unaligned(v228);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(706, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v58: u32;
	let mut v94: u64;
	let mut v146: R<8>;
	let mut v151: R<8>;
	let mut v170: u64;
	let mut v228: u32;
	let mut v32: u64;
	let mut v12: R<8>;
	let mut v93: R<8>;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v51: u64;
	let mut v48: u32;
	let mut v708: u32;
	let mut v713: u32;
	let mut v715: R<8>;
	let mut v716: R<8>;
	let mut v717: bool;
	let mut v722: R<8>;
	let mut v723: R<8>;
	let mut v724: bool;
	let mut v730: R<8>;
	let mut v731: R<8>;
	let mut v732: R<8>;
	let mut v735: R<8>;
	let mut v736: R<8>;
	let mut v737: R<8>;
	let mut v1194: u32;
	let mut v738: bool;
	let mut v761: R<8>;
	let mut v762: R<8>;
	let mut v763: bool;
	let mut v767: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v779: R<8>;
	let mut v780: R<8>;
	let mut v781: R<8>;
	let mut v742: R<16>;
	let mut v745: R<8>;
	let mut v748: R<16>;
	let mut v750: R<8>;
	let mut v751: u64;
	let mut v753: u32;
	let mut v755: R<8>;
	let mut v756: R<8>;
	let mut v757: bool;
	let mut v784: u64;
	let mut v785: u64;
	let mut v787: u32;
	let mut v789: u64;
	let mut v792: R<8>;
	let mut v793: u64;
	let mut v794: R<8>;
	let mut v797: R<16>;
	let mut v801: R<16>;
	let mut v799: bool;
	let mut v803: R<8>;
	let mut v804: R<8>;
	let mut v805: R<8>;
	let mut v806: R<8>;
	let mut v809: R<16>;
	let mut v811: u64;
	let mut v812: R<8>;
	let mut v814: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: u64;
	let mut v819: R<8>;
	let mut v820: bool;
	let mut v822: u64;
	let mut v824: u32;
	let mut v826: R<8>;
	let mut v827: R<8>;
	let mut v828: bool;
	let mut v1025: R<8>;
	let mut v1026: u64;
	let mut v1028: R<8>;
	let mut v1029: R<8>;
	let mut v1030: u64;
	let mut v1032: R<8>;
	let mut v1033: R<8>;
	let mut v1034: R<8>;
	let mut v1035: bool;
	let mut v1085: R<8>;
	let mut v1086: R<16>;
	let mut v1087: R<8>;
	let mut v1088: R<8>;
	let mut v1089: R<8>;
	let mut v832: u64;
	let mut v833: u64;
	let mut v835: u32;
	let mut v838: R<16>;
	let mut v839: R<8>;
	let mut v842: R<8>;
	let mut v843: R<16>;
	let mut v1038: R<16>;
	let mut v1042: R<16>;
	let mut v1040: R<16>;
	let mut v1090: bool;
	let mut v844: R<8>;
	let mut v1045: R<8>;
	let mut v1046: R<8>;
	let mut v1048: R<16>;
	let mut v1049: R<8>;
	let mut v1050: R<8>;
	let mut v1051: bool;
	let mut v1097: u64;
	let mut v1100: R<8>;
	let mut v1101: R<8>;
	let mut v1102: bool;
	let mut v847: R<16>;
	let mut v849: bool;
	let mut v1054: R<8>;
	let mut v1057: R<8>;
	let mut v1058: R<8>;
	let mut v1059: R<16>;
	let mut v1060: R<8>;
	let mut v1061: R<8>;
	let mut v1062: bool;
	let mut v1105: u32;
	let mut v1092: R<8>;
	let mut v851: u64;
	let mut v853: u32;
	let mut v855: R<8>;
	let mut v856: R<8>;
	let mut v857: bool;
	let mut v1065: R<8>;
	let mut v1068: R<8>;
	let mut v1069: R<8>;
	let mut v1070: R<16>;
	let mut v1071: R<16>;
	let mut v1072: R<8>;
	let mut v1073: R<8>;
	let mut v1075: R<8>;
	let mut v1076: R<8>;
	let mut v1077: R<16>;
	let mut v1078: R<8>;
	let mut v1079: R<8>;
	let mut v1082: R<16>;
	let mut v1109: R<8>;
	let mut v1110: R<8>;
	let mut v1113: R<8>;
	let mut v1114: R<16>;
	let mut v1115: R<8>;
	let mut v1116: R<8>;
	let mut v1191: R<8>;
	let mut v861: u64;
	let mut v862: u64;
	let mut v864: u32;
	let mut v867: R<16>;
	let mut v868: R<8>;
	let mut v871: R<8>;
	let mut v872: R<16>;
	let mut v1117: R<8>;
	let mut v1120: R<8>;
	let mut v1121: R<8>;
	let mut v1123: R<8>;
	let mut v1124: R<8>;
	let mut v1125: R<8>;
	let mut v1126: bool;
	let mut v873: R<8>;
	let mut v1129: R<8>;
	let mut v1130: u64;
	let mut v1132: R<8>;
	let mut v1133: R<8>;
	let mut v1134: u64;
	let mut v1136: R<8>;
	let mut v1137: R<8>;
	let mut v1138: R<8>;
	let mut v1139: bool;
	let mut v1142: R<16>;
	let mut v876: R<16>;
	let mut v878: bool;
	let mut v1145: R<16>;
	let mut v1149: R<16>;
	let mut v1147: R<16>;
	let mut v1143: R<16>;
	let mut v880: u64;
	let mut v882: u32;
	let mut v884: R<8>;
	let mut v885: R<8>;
	let mut v886: bool;
	let mut v1152: R<8>;
	let mut v1153: R<8>;
	let mut v1155: R<16>;
	let mut v1156: R<8>;
	let mut v1157: R<8>;
	let mut v1158: bool;
	let mut v890: u64;
	let mut v891: u64;
	let mut v893: u32;
	let mut v896: R<16>;
	let mut v897: R<8>;
	let mut v900: R<8>;
	let mut v901: R<16>;
	let mut v1161: R<8>;
	let mut v1164: R<8>;
	let mut v1165: R<8>;
	let mut v1166: R<16>;
	let mut v1167: R<8>;
	let mut v1168: R<8>;
	let mut v1169: bool;
	let mut v902: R<8>;
	let mut v1172: R<8>;
	let mut v1175: R<8>;
	let mut v1176: R<8>;
	let mut v1177: R<16>;
	let mut v1178: R<16>;
	let mut v1179: R<8>;
	let mut v1180: R<8>;
	let mut v1182: R<8>;
	let mut v1183: R<8>;
	let mut v1184: R<16>;
	let mut v1185: R<8>;
	let mut v1186: R<8>;
	let mut v1188: R<16>;
	let mut v905: R<16>;
	let mut v907: bool;
	let mut v909: u64;
	let mut v911: u32;
	let mut v913: R<8>;
	let mut v914: R<8>;
	let mut v915: bool;
	let mut v919: u64;
	let mut v920: u64;
	let mut v922: u32;
	let mut v925: R<16>;
	let mut v926: R<8>;
	let mut v929: R<8>;
	let mut v930: R<16>;
	let mut v931: R<8>;
	let mut v934: R<16>;
	let mut v936: bool;
	let mut v938: u64;
	let mut v940: u32;
	let mut v942: R<8>;
	let mut v943: R<8>;
	let mut v944: bool;
	let mut v948: u64;
	let mut v949: u64;
	let mut v951: u32;
	let mut v954: R<16>;
	let mut v955: R<8>;
	let mut v958: R<8>;
	let mut v959: R<16>;
	let mut v960: R<8>;
	let mut v963: R<16>;
	let mut v965: bool;
	let mut v967: u64;
	let mut v969: u32;
	let mut v971: R<8>;
	let mut v972: R<8>;
	let mut v973: bool;
	let mut v977: u64;
	let mut v978: u64;
	let mut v980: u32;
	let mut v983: R<16>;
	let mut v984: R<8>;
	let mut v987: R<8>;
	let mut v988: R<16>;
	let mut v989: R<8>;
	let mut v992: R<16>;
	let mut v994: bool;
	let mut v996: u64;
	let mut v998: u32;
	let mut v1000: R<8>;
	let mut v1001: R<8>;
	let mut v1002: bool;
	let mut v1006: u64;
	let mut v1007: u64;
	let mut v1009: u32;
	let mut v1012: R<16>;
	let mut v1013: R<8>;
	let mut v1016: R<8>;
	let mut v1017: R<16>;
	let mut v1018: R<8>;
	let mut v1021: R<16>;
	let mut v1023: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v93 = iota(cx.lid0);
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v51 = 0u64;
	v48 = 0u32;
	v58 = (st.add(1264) as *const u32).read_unaligned();
	v94 = (st.add(1280) as *const u64).read_unaligned();
	v146 = (st.add(1552) as *const R<8>).read_unaligned();
	v151 = (st.add(1680) as *const R<8>).read_unaligned();
	v170 = (st.add(2064) as *const u64).read_unaligned();
	v228 = (st.add(2336) as *const u32).read_unaligned();
	'b3: {
		v708 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v708 < 256u32)) {
			v713 = v708;
			break 'b3;
		} else {
			v713 = 256u32;
			break 'b3;
		}
	}
	(v715, v716) = (v12, v93);
	'l4: loop {
		'b9: {
			v717 = any(&v715);
			if v717 {
				v722 = clt_r(v716, splat(v713 as u32));
				v723 = and_r(v715, v722);
				v724 = any(&v723);
				if v724 {
					v730 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v723, v716), 4);
					v731 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v730.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
					v732 = add_r(splat(v228 as u32), v731);
					(v735, v736, v737) = (v723, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v738 = any(&v735);
							if v738 {
								v761 = cgt_r(sub_r(v736, v737), splat(1u32 as u32));
								v762 = and_r(v735, v761);
								v763 = any(&v762);
								if v763 {
									v767 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(add_r(v737, v736).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
									v772 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v762, v767), 140);
									v773 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v772.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
									v777 = cle_r(add_r(v773, mul_r(splat(2u32 as u32), v767)), v732);
									v778 = and_r(v762, v777);
									v779 = bic_r(v762, v777);
									v780 = bsl_r(v778, v767, v737);
									v781 = bsl_r(v779, v767, v736);
									(v735, v736, v737) = (v762, v781, v780);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v742 = add64(splat64(v13 as u64), mul64(cat_w(v737, R([vdupq_n_u32(0); 8])), splat64(140u64 as u64)));
							v745 = add_r(mul_r(and_r(v730, splat(31)), splat(64u32 as u32)), v731);
							v748 = add64(splat64(v31 as u64), mul64(cat_w(v745, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v750 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v723, v737), 140);
							v751 = (((v170 as u64)) as *const u64).read_unaligned();
							v753 = (((v751.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v755 = ceq_r(splat(v753 as u32), v750);
							v756 = and_r(v723, v755);
							v757 = any(&v756);
							if v757 {
								v784 = (((v94 as u64)) as *const u64).read_unaligned();
								v785 = (((v170 as u64)) as *const u64).read_unaligned();
								v787 = (((v785.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v789 = v784.wrapping_sub(((v787 as u64)));
								(v792, v793) = (v756, v789);
								break 'b18;
							} else {
								(v792, v793) = (v30, v51);
								break 'b18;
							}
						}
						'b21: {
							v794 = bic_r(v723, v792);
							if ((v753 == 0u32)) {
								v797 = bsl_w(v794, splat64(0u64 as u64), splat64(v793 as u64));
								v801 = v797;
								break 'b21;
							} else {
								v799 = any(&v794);
								if v799 {
									'b31: {
										v822 = (((v170 as u64)) as *const u64).read_unaligned();
										v824 = (((v822.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v826 = ceq_r(splat(v824 as u32), v750);
										v827 = and_r(v794, v826);
										v828 = any(&v827);
										if v828 {
											v832 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v833 = (((v170 as u64)) as *const u64).read_unaligned();
											v835 = (((v833.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v838 = bsl_w(v827, splat64(v832.wrapping_sub(((v835 as u64))) as u64), splat64(v793 as u64));
											v839 = orr_r(v792, v827);
											(v842, v843) = (v839, v838);
											break 'b31;
										} else {
											(v842, v843) = (v792, splat64(v793 as u64));
											break 'b31;
										}
									}
									v844 = bic_r(v794, v842);
									if ((v824 == 0u32)) {
										v847 = bsl_w(v844, splat64(0u64 as u64), v843);
										v801 = v847;
										break 'b21;
									} else {
										v849 = any(&v844);
										if v849 {
											'b55: {
												v851 = (((v170 as u64)) as *const u64).read_unaligned();
												v853 = (((v851.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v855 = ceq_r(splat(v853 as u32), v750);
												v856 = and_r(v844, v855);
												v857 = any(&v856);
												if v857 {
													v861 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v862 = (((v170 as u64)) as *const u64).read_unaligned();
													v864 = (((v862.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v867 = bsl_w(v856, splat64(v861.wrapping_sub(((v864 as u64))) as u64), v843);
													v868 = orr_r(v842, v856);
													(v871, v872) = (v868, v867);
													break 'b55;
												} else {
													(v871, v872) = (v842, v843);
													break 'b55;
												}
											}
											v873 = bic_r(v844, v871);
											if ((v853 == 0u32)) {
												v876 = bsl_w(v873, splat64(0u64 as u64), v872);
												v801 = v876;
												break 'b21;
											} else {
												v878 = any(&v873);
												if v878 {
													'b70: {
														v880 = (((v170 as u64)) as *const u64).read_unaligned();
														v882 = (((v880.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v884 = ceq_r(splat(v882 as u32), v750);
														v885 = and_r(v873, v884);
														v886 = any(&v885);
														if v886 {
															v890 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v891 = (((v170 as u64)) as *const u64).read_unaligned();
															v893 = (((v891.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v896 = bsl_w(v885, splat64(v890.wrapping_sub(((v893 as u64))) as u64), v872);
															v897 = orr_r(v871, v885);
															(v900, v901) = (v897, v896);
															break 'b70;
														} else {
															(v900, v901) = (v871, v872);
															break 'b70;
														}
													}
													v902 = bic_r(v873, v900);
													if ((v882 == 0u32)) {
														v905 = bsl_w(v902, splat64(0u64 as u64), v901);
														v801 = v905;
														break 'b21;
													} else {
														v907 = any(&v902);
														if v907 {
															'b79: {
																v909 = (((v170 as u64)) as *const u64).read_unaligned();
																v911 = (((v909.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v913 = ceq_r(splat(v911 as u32), v750);
																v914 = and_r(v902, v913);
																v915 = any(&v914);
																if v915 {
																	v919 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v920 = (((v170 as u64)) as *const u64).read_unaligned();
																	v922 = (((v920.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v925 = bsl_w(v914, splat64(v919.wrapping_sub(((v922 as u64))) as u64), v901);
																	v926 = orr_r(v900, v914);
																	(v929, v930) = (v926, v925);
																	break 'b79;
																} else {
																	(v929, v930) = (v900, v901);
																	break 'b79;
																}
															}
															v931 = bic_r(v902, v929);
															if ((v911 == 0u32)) {
																v934 = bsl_w(v931, splat64(0u64 as u64), v930);
																v801 = v934;
																break 'b21;
															} else {
																v936 = any(&v931);
																if v936 {
																	'b86: {
																		v938 = (((v170 as u64)) as *const u64).read_unaligned();
																		v940 = (((v938.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v942 = ceq_r(splat(v940 as u32), v750);
																		v943 = and_r(v931, v942);
																		v944 = any(&v943);
																		if v944 {
																			v948 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v949 = (((v170 as u64)) as *const u64).read_unaligned();
																			v951 = (((v949.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v954 = bsl_w(v943, splat64(v948.wrapping_sub(((v951 as u64))) as u64), v930);
																			v955 = orr_r(v929, v943);
																			(v958, v959) = (v955, v954);
																			break 'b86;
																		} else {
																			(v958, v959) = (v929, v930);
																			break 'b86;
																		}
																	}
																	v960 = bic_r(v931, v958);
																	if ((v940 == 0u32)) {
																		v963 = bsl_w(v960, splat64(0u64 as u64), v959);
																		v801 = v963;
																		break 'b21;
																	} else {
																		v965 = any(&v960);
																		if v965 {
																			'b93: {
																				v967 = (((v170 as u64)) as *const u64).read_unaligned();
																				v969 = (((v967.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v971 = ceq_r(splat(v969 as u32), v750);
																				v972 = and_r(v960, v971);
																				v973 = any(&v972);
																				if v973 {
																					v977 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v978 = (((v170 as u64)) as *const u64).read_unaligned();
																					v980 = (((v978.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v983 = bsl_w(v972, splat64(v977.wrapping_sub(((v980 as u64))) as u64), v959);
																					v984 = orr_r(v958, v972);
																					(v987, v988) = (v984, v983);
																					break 'b93;
																				} else {
																					(v987, v988) = (v958, v959);
																					break 'b93;
																				}
																			}
																			v989 = bic_r(v960, v987);
																			if ((v969 == 0u32)) {
																				v992 = bsl_w(v989, splat64(0u64 as u64), v988);
																				v801 = v992;
																				break 'b21;
																			} else {
																				v994 = any(&v989);
																				if v994 {
																					'b100: {
																						v996 = (((v170 as u64)) as *const u64).read_unaligned();
																						v998 = (((v996.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1000 = ceq_r(splat(v998 as u32), v750);
																						v1001 = and_r(v989, v1000);
																						v1002 = any(&v1001);
																						if v1002 {
																							v1006 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1007 = (((v170 as u64)) as *const u64).read_unaligned();
																							v1009 = (((v1007.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1012 = bsl_w(v1001, splat64(v1006.wrapping_sub(((v1009 as u64))) as u64), v988);
																							v1013 = orr_r(v987, v1001);
																							(v1016, v1017) = (v1013, v1012);
																							break 'b100;
																						} else {
																							(v1016, v1017) = (v987, v988);
																							break 'b100;
																						}
																					}
																					v1018 = bic_r(v989, v1016);
																					if ((v998 == 0u32)) {
																						v1021 = bsl_w(v1018, splat64(0u64 as u64), v1017);
																						v801 = v1021;
																						break 'b21;
																					} else {
																						v1023 = bsl_w(v1018, splat64(0u64 as u64), v1017);
																						v801 = v1023;
																						break 'b21;
																					}
																				} else {
																					v801 = v988;
																					break 'b21;
																				}
																			}
																		} else {
																			v801 = v959;
																			break 'b21;
																		}
																	}
																} else {
																	v801 = v930;
																	break 'b21;
																}
															}
														} else {
															v801 = v901;
															break 'b21;
														}
													}
												} else {
													v801 = v872;
													break 'b21;
												}
											}
										} else {
											v801 = v843;
											break 'b21;
										}
									}
								} else {
									v801 = splat64(v793 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v803 = ne64(v801, splat64(0u64 as u64));
							v804 = and_r(v723, v803);
							v805 = bic_r(v723, v803);
							v806 = ld_u32(base_on(&v804, 0u64.wrapping_add((v13 as u64))), ix_on(v804, v737), 140);
							v809 = bsl_w(v805, v801, add64(v801, cat_w(v806, R([vdupq_n_u32(0); 8]))));
							v811 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v812 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v723, v745), 4);
							v814 = and_r(v812, splat(((!2147483648u32)) as u32));
							v816 = ceq_r(v814, splat(0u32 as u32));
							v817 = and_r(v723, v816);
							v818 = (4294967295u32 as u64);
							v819 = bic_r(v723, v817);
							v820 = any(&v819);
							if v820 {
								'b32: {
									v1025 = sub_r(v814, splat(1u32 as u32));
									v1026 = (l64(v809)[first(&v819) & 31] as u64);
									v1028 = eq64(v809, splat64(v1026 as u64));
									v1029 = bic_r(v819, v1028);
									v1030 = (l64(v742)[first(&v819) & 31] as u64);
									v1032 = eq64(v742, splat64(v1030 as u64));
									v1033 = bic_r(v819, v1032);
									v1034 = orr_r(v1029, v1033);
									v1035 = any(&v1034);
									if v1035 {
										v1038 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v819[0], v819[1], v819[2], v819[3], v819[4], v819[5], v819[6], v819[7], v809[0], v809[1], v809[2], v809[3], v809[4], v809[5], v809[6], v809[7], v809[8], v809[9], v809[10], v809[11], v809[12], v809[13], v809[14], v809[15], v742[0], v742[1], v742[2], v742[3], v742[4], v742[5], v742[6], v742[7], v742[8], v742[9], v742[10], v742[11], v742[12], v742[13], v742[14], v742[15], v811, 0u32, v1025[0], v1025[1], v1025[2], v1025[3], v1025[4], v1025[5], v1025[6], v1025[7]);
										v1042 = v1038;
										break 'b32;
									} else {
										v1040 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v819[0], v819[1], v819[2], v819[3], v819[4], v819[5], v819[6], v819[7], v1026, v1030, v811, 0u32, v1025[0], v1025[1], v1025[2], v1025[3], v1025[4], v1025[5], v1025[6], v1025[7]);
										v1042 = v1040;
										break 'b32;
									}
								}
								v1045 = eq64(and_r(v1042, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1046 = and_r(v819, v1045);
								v1048 = bsl_w(v1046, cat_w(v1025, R([vdupq_n_u32(0); 8])), splat64(v818 as u64));
								v1049 = orr_r(v817, v1046);
								v1050 = bic_r(v819, v1049);
								v1051 = any(&v1050);
								if v1051 {
									v1054 = lo::<8, 16>(shr64(v1042, (2u64 as u32) % 64));
									v1057 = cge_r(sub_r(v1054, splat(1u32 as u32)), v814);
									v1058 = and_r(v1050, v1057);
									v1059 = bsl_w(v1058, splat64(v818 as u64), v1048);
									v1060 = orr_r(v1049, v1058);
									v1061 = bic_r(v1050, v1060);
									v1062 = any(&v1061);
									if v1062 {
										v1065 = sub_r(v814, v1054);
										v1068 = ne64(and_r(v1042, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1069 = and_r(v1061, v1068);
										v1070 = cat_w(v1065, R([vdupq_n_u32(0); 8]));
										v1071 = bsl_w(v1069, v1070, v1059);
										v1072 = orr_r(v1060, v1069);
										v1073 = bic_r(v1061, v1072);
										v1075 = ceq_r(v1065, splat(0u32 as u32));
										v1076 = and_r(v1073, v1075);
										v1077 = bsl_w(v1076, splat64(v818 as u64), v1071);
										v1078 = orr_r(v1072, v1076);
										v1079 = bic_r(v1073, v1078);
										v1082 = bsl_w(v1079, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1070), v1077);
										(v1085, v1086, v1087, v1088, v1089) = (v723, v1082, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b30;
									} else {
										(v1085, v1086, v1087, v1088, v1089) = (v723, v1059, splat(0u32 as u32), splat(v48 as u32), v30);
										break 'b30;
									}
								} else {
									(v1085, v1086, v1087, v1088, v1089) = (v723, v1048, splat(0u32 as u32), splat(v48 as u32), v30);
									break 'b30;
								}
							} else {
								(v1085, v1086, v1087, v1088, v1089) = (v723, splat64(v818 as u64), splat(0u32 as u32), splat(v48 as u32), v30);
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1090 = any(&v1085);
								if v1090 {
									v1097 = 1u64.wrapping_shl(32u64 as u32);
									v1100 = ne64(and_r(v1086, splat64(v1097 as u64)), splat64(0u64 as u64));
									v1101 = and_r(v1085, v1100);
									v1102 = any(&v1101);
									if v1102 {
										'b52: {
											v1105 = (words8(v1087)[first(&v1101) & 31] as u32);
											if ((v1105 >= 8u32)) {
												v1109 = bsl_r(v1101, splat(4294967295u32 as u32), v1088);
												v1110 = orr_r(v1089, v1101);
												(v1113, v1114, v1115, v1116) = (v1110, v1086, v1087, v1109);
												break 'b52;
											} else {
												if v1102 {
													'b62: {
														v1120 = bsl_r(v1101, add_r(v1087, splat(1u32 as u32)), v1087);
														v1121 = lo::<8, 16>(v1086);
														v1123 = ceq_r(v1121, splat(0u32 as u32));
														v1124 = and_r(v1101, v1123);
														v1125 = bic_r(v1101, v1124);
														v1126 = any(&v1125);
														if v1126 {
															'b65: {
																v1129 = sub_r(v1121, splat(1u32 as u32));
																v1130 = (l64(v809)[first(&v1125) & 31] as u64);
																v1132 = eq64(v809, splat64(v1130 as u64));
																v1133 = bic_r(v1125, v1132);
																v1134 = (l64(v742)[first(&v1125) & 31] as u64);
																v1136 = eq64(v742, splat64(v1134 as u64));
																v1137 = bic_r(v1125, v1136);
																v1138 = orr_r(v1133, v1137);
																v1139 = any(&v1138);
																if v1139 {
																	v1145 = b1_clif_f16_get(cx, fp.wrapping_add(49152), v1125[0], v1125[1], v1125[2], v1125[3], v1125[4], v1125[5], v1125[6], v1125[7], v809[0], v809[1], v809[2], v809[3], v809[4], v809[5], v809[6], v809[7], v809[8], v809[9], v809[10], v809[11], v809[12], v809[13], v809[14], v809[15], v742[0], v742[1], v742[2], v742[3], v742[4], v742[5], v742[6], v742[7], v742[8], v742[9], v742[10], v742[11], v742[12], v742[13], v742[14], v742[15], v811, 0u32, v1129[0], v1129[1], v1129[2], v1129[3], v1129[4], v1129[5], v1129[6], v1129[7]);
																	v1149 = v1145;
																	break 'b65;
																} else {
																	v1147 = b2_clif_f16_get(cx, fp.wrapping_add(49152), v1125[0], v1125[1], v1125[2], v1125[3], v1125[4], v1125[5], v1125[6], v1125[7], v1130, v1134, v811, 0u32, v1129[0], v1129[1], v1129[2], v1129[3], v1129[4], v1129[5], v1129[6], v1129[7]);
																	v1149 = v1147;
																	break 'b65;
																}
															}
															v1152 = eq64(and_r(v1149, splat64(1u64 as u64)), splat64(0u64 as u64));
															v1153 = and_r(v1125, v1152);
															v1155 = bsl_w(v1153, cat_w(v1129, R([vdupq_n_u32(0); 8])), splat64(v818 as u64));
															v1156 = orr_r(v1124, v1153);
															v1157 = bic_r(v1125, v1156);
															v1158 = any(&v1157);
															if v1158 {
																v1161 = lo::<8, 16>(shr64(v1149, (2u64 as u32) % 64));
																v1164 = cge_r(sub_r(v1161, splat(1u32 as u32)), v1121);
																v1165 = and_r(v1157, v1164);
																v1166 = bsl_w(v1165, splat64(v818 as u64), v1155);
																v1167 = orr_r(v1156, v1165);
																v1168 = bic_r(v1157, v1167);
																v1169 = any(&v1168);
																if v1169 {
																	v1172 = sub_r(v1121, v1161);
																	v1175 = ne64(and_r(v1149, splat64(2u64 as u64)), splat64(0u64 as u64));
																	v1176 = and_r(v1168, v1175);
																	v1177 = cat_w(v1172, R([vdupq_n_u32(0); 8]));
																	v1178 = bsl_w(v1176, v1177, v1166);
																	v1179 = orr_r(v1167, v1176);
																	v1180 = bic_r(v1168, v1179);
																	v1182 = ceq_r(v1172, splat(0u32 as u32));
																	v1183 = and_r(v1180, v1182);
																	v1184 = bsl_w(v1183, splat64(v818 as u64), v1178);
																	v1185 = orr_r(v1179, v1183);
																	v1186 = bic_r(v1180, v1185);
																	v1188 = bsl_w(v1186, orr_r(splat64(v1097 as u64), v1177), v1184);
																	v1142 = v1188;
																	break 'b62;
																} else {
																	v1142 = v1166;
																	break 'b62;
																}
															} else {
																v1142 = v1155;
																break 'b62;
															}
														} else {
															v1142 = splat64(v818 as u64);
															break 'b62;
														}
													}
													v1143 = bsl_w(v1101, v1142, v1086);
													(v1113, v1114, v1115, v1116) = (v1089, v1143, v1120, v1088);
													break 'b52;
												} else {
													(v1113, v1114, v1115, v1116) = (v1089, v1086, v1087, v1088);
													break 'b52;
												}
											}
										}
										v1117 = bic_r(v1101, v1113);
										(v1085, v1086, v1087, v1088, v1089) = (v1117, v1114, v1115, v1116, v1113);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							v1092 = bic_r(v723, v1089);
							{ let i = words8(v745); stj_u32(v723, bsl_r(v1092, (lo::<8, 16>(v1086)), v1088), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v724 {
								v1191 = add_r(v716, splat(64u32 as u32));
								(v715, v716) = (v723, v1191);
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
		(st.add(1552) as *mut R<8>).write_unaligned(v146);
		(st.add(1680) as *mut R<8>).write_unaligned(v151);
		(st.add(2336) as *mut u32).write_unaligned(v228);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(719, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v146: R<8>;
	let mut v151: R<8>;
	let mut v228: u32;
	let mut v1194: u32;
	v146 = (st.add(1552) as *const R<8>).read_unaligned();
	v151 = (st.add(1680) as *const R<8>).read_unaligned();
	v228 = (st.add(2336) as *const u32).read_unaligned();
	v1194 = 0u32;
	(st.add(1552) as *mut R<8>).write_unaligned(v146);
	(st.add(1680) as *mut R<8>).write_unaligned(v151);
	(st.add(2336) as *mut u32).write_unaligned(v228);
	(st.add(2352) as *mut u32).write_unaligned(v1194);
	return 4;
}

/// `label_parents`'s region 4 (Join(224)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v146: R<8>;
	let mut v151: R<8>;
	let mut v228: u32;
	let mut v1194: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v1196: u32;
	let mut v1197: u32;
	let mut v1201: R<16>;
	let mut v1202: R<8>;
	let mut v1203: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: bool;
	let mut v1212: R<8>;
	let mut v1214: R<8>;
	let mut v1215: R<8>;
	let mut v1219: R<8>;
	let mut v1220: R<8>;
	let mut v1221: bool;
	let mut v1225: R<8>;
	let mut v1227: R<8>;
	let mut v1231: R<8>;
	let mut v1235: u32;
	let mut v1240: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v146 = (st.add(1552) as *const R<8>).read_unaligned();
	v151 = (st.add(1680) as *const R<8>).read_unaligned();
	v228 = (st.add(2336) as *const u32).read_unaligned();
	v1194 = (st.add(2352) as *const u32).read_unaligned();
	v1196 = 0u32;
	'l1: loop {
		'b6: {
			v1197 = v1196.wrapping_mul(64u32);
			v1201 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1197 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			v1202 = { let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vld1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1197 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v1203 = ceq_r(v1202, splat(4294967295u32 as u32));
			v1207 = orr_r(v1203, ceq_r(and_r(v1202, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1208 = bic_r(v12, v1207);
			v1209 = any(&v1208);
			if v1209 {
				v1212 = and_r(v1202, splat(((!2147483648u32)) as u32));
				v1214 = add_r(v146, ({ let mut _o = [Z; 8]; let mut r = 0usize; while r < 8 { _o[r] = vshlq_u32(v1212.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) }));
				v1215 = cge_r(v1214, splat(v228 as u32));
				v1219 = and_r(v1215, clt_r(v1214, splat(v228.wrapping_add(64u32) as u32)));
				v1220 = and_r(v1208, v1219);
				v1221 = any(&v1220);
				if v1221 {
					v1225 = mul_r(and_r(v1212, splat(31)), splat(64u32 as u32));
					v1227 = add_r(v1225, sub_r(v1214, splat(v228 as u32)));
					v1231 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1220, v1227), 4);
					{ let v: R<8> = bsl_r(v1220, v1231, v1202); for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1197 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1235 = v1196.wrapping_add(1u32);
		if ((v1235 < 32u32)) {
			v1196 = v1235;
			continue 'l1;
		} else {
			(st.add(1552) as *mut R<8>).write_unaligned(v146);
			(st.add(1680) as *mut R<8>).write_unaligned(v151);
			(st.add(2336) as *mut u32).write_unaligned(v228);
			(st.add(2352) as *mut u32).write_unaligned(v1194);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1239, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v146: R<8>;
	let mut v151: R<8>;
	let mut v228: u32;
	let mut v1194: u32;
	let mut v12: R<8>;
	let mut v91: R<8>;
	let mut v14: u64;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1240: u32;
	let mut v1244: R<8>;
	let mut v1245: bool;
	let mut v1249: u32;
	let mut v1254: R<16>;
	let mut v1255: u32;
	let mut v1256: R<8>;
	let mut v1260: R<8>;
	let mut v1265: u32;
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v146 = (st.add(1552) as *const R<8>).read_unaligned();
	v151 = (st.add(1680) as *const R<8>).read_unaligned();
	v228 = (st.add(2336) as *const u32).read_unaligned();
	v1194 = (st.add(2352) as *const u32).read_unaligned();
	v1240 = v1194.wrapping_add(1u32);
	if ((v1240 < 3u32)) {
		v1194 = v1240;
		(st.add(1552) as *mut R<8>).write_unaligned(v146);
		(st.add(1680) as *mut R<8>).write_unaligned(v151);
		(st.add(2336) as *mut u32).write_unaligned(v228);
		(st.add(2352) as *mut u32).write_unaligned(v1194);
		return 4;
	} else {
		v1244 = v151;
		v1245 = any(&v1244);
		if v1245 {
			if v1245 {
				v1249 = 0u32;
				'l7: loop {
					v1254 = add64(splat64(v14 as u64), mul64(cat_w(add_r(mul_r(v91, splat(32u32 as u32)), splat(v1249 as u32)), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1255 = v1249.wrapping_mul(64u32);
					v1256 = add_r(splat(v1255 as u32), v93);
					v1260 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1244, v1256), 4);
					stj_u32(v1244, v1260, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(32).wrapping_add((v1249 as u64))) as u32).wrapping_add(j as u32 * 32) as u64) * 4)) as *mut u8);
					if v1245 {
						v1265 = v1249.wrapping_add(1u32);
						if v1245 {
							if ((v1265 < 32u32)) {
								v1249 = v1265;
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
	let frames: *mut u8 = scratch(n.div_ceil(32) as usize * 68928 + 66560);
	let states = frames.add(n.div_ceil(32) as usize * 66560 + 66560);
	for c in 0..n.div_ceil(32) as usize {
		let fp = frames.add(c * 66560);
		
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
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 66560), tg, argv };
			let next = if lid0 + 32 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
