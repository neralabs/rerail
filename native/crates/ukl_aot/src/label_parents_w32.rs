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
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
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
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<16> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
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
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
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
		let a: R<8> = R(core::array::from_fn(|r| vld1q_u32(s.add(4 * r))));
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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
		let o: R<8> = R(core::array::from_fn(|r| vld1q_u32(d.add(4 * r))));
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
/// The kernel's arguments into its frame (`argv`'s each): `(argument, offset, bytes, each lane's)`, each lane's at
/// its place and the lane times its bytes, else once, in the first lane's.
#[inline(never)]
unsafe fn fill(fp: *mut u8, argv: *const *const u8, at: &[(usize, usize, usize, bool)]) {
	for &(j, off, n, each) in at {
		let s = argv.wrapping_add(j).read_unaligned();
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
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: R<8>;
	let mut v39: u32;
	let mut v41: R<8>;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: R<8>;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v76: R<8>;
	let mut v77: R<8>;
	let mut v78: u64;
	let mut v83: R<16>;
	let mut v85: R<8>;
	let mut v86: R<16>;
	let mut v93: R<16>;
	let mut v96: R<16>;
	let mut v98: R<8>;
	let mut v99: R<8>;
	let mut v100: R<8>;
	let mut v101: bool;
	let mut v110: R<8>;
	let mut v108: R<8>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<16>;
	let mut v112: R<8>;
	let mut v132: R<8>;
	let mut v130: R<8>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: R<8>;
	let mut v143: R<8>;
	let mut v146: R<8>;
	let mut v147: R<16>;
	let mut v149: R<16>;
	let mut v162: R<8>;
	let mut v163: R<16>;
	let mut v151: R<16>;
	let mut v153: u64;
	let mut v155: R<8>;
	let mut v158: R<16>;
	let mut v174: R<8>;
	let mut v175: R<16>;
	let mut v166: R<16>;
	let mut v168: R<8>;
	let mut v170: bool;
	let mut v185: R<8>;
	let mut v183: R<8>;
	let mut v188: R<8>;
	let mut v190: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v194: R<8>;
	let mut v196: R<8>;
	let mut v197: R<8>;
	let mut v198: bool;
	let mut v202: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<16>;
	let mut v209: R<16>;
	let mut v212: R<8>;
	let mut v223: R<16>;
	let mut v214: R<8>;
	let mut v216: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<16>;
	let mut v221: R<16>;
	let mut v232: R<8>;
	let mut v233: R<16>;
	let mut v226: R<8>;
	let mut v236: R<16>;
	let mut v251: R<8>;
	let mut v252: R<16>;
	let mut v238: R<8>;
	let mut v240: R<8>;
	let mut v241: R<8>;
	let mut v242: u64;
	let mut v245: R<16>;
	let mut v255: R<8>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<16>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<8>;
	let mut v264: R<8>;
	let mut v265: bool;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v267: R<8>;
	let mut v275: R<8>;
	let mut v277: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v281: R<8>;
	let mut v282: R<8>;
	let mut v287: R<16>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: u64;
	let mut v292: R<16>;
	let mut v293: R<16>;
	let mut v296: R<16>;
	let mut v298: R<16>;
	let mut v300: R<16>;
	let mut v304: R<16>;
	let mut v305: R<8>;
	let mut v307: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<16>;
	let mut v316: R<16>;
	let mut v318: R<16>;
	let mut v319: R<16>;
	let mut v321: R<8>;
	let mut v323: R<8>;
	let mut v326: R<8>;
	let mut v336: R<8>;
	let mut v334: R<8>;
	let mut v338: u32;
	let mut v340: R<8>;
	let mut v343: R<8>;
	let mut v345: R<8>;
	let mut v346: R<8>;
	let mut v349: R<16>;
	let mut v351: R<16>;
	let mut v380: R<8>;
	let mut v381: R<16>;
	let mut v354: R<8>;
	let mut v356: R<8>;
	let mut v358: R<8>;
	let mut v359: R<8>;
	let mut v365: R<16>;
	let mut v367: R<8>;
	let mut v368: R<8>;
	let mut v374: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v39 = 4u32.wrapping_mul(a3);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((v39 as u32) % 32) as i32))))), splat(15u32 as u32));
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v49 = mul_r(v43, v48);
		v54 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v55 = add_r(v49, v54);
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
				v65 = sub_r(v63, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v110 = splat(16u32 as u32);
					break 'b8;
				} else {
					v108 = lda_u32(add64(a1, splat64((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, v110));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = cge_r(v41, splat(8u32 as u32));
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = bsl_w(v77, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v41, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64));
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v93 = lda_u64(add64(a0, add64(v86, cat_w(v85, R([vdupq_n_u32(0); 8])))), v10);
		v96 = and_r(v93, v83);
		v98 = eq64(v96, v83);
		v99 = and_r(v10, v98);
		v100 = bic_r(v10, v98);
		v101 = any(&v99);
		if v101 {
			'b12: {
				v115 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v116 = 44u32.wrapping_add(v115);
				v117 = (v116 == 12u32);
				v119 = v117;
				if v119 {
					v132 = splat(16u32 as u32);
					break 'b12;
				} else {
					v130 = lda_u32(add64(a1, splat64((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = splat(16u32 as u32);
					break 'b15;
				} else {
					v143 = lda_u32(add64(a1, splat64((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = cat_w(v145, R([vdupq_n_u32(0); 8]));
				v149 = add64(v147, cat_w(v146, R([vdupq_n_u32(0); 8])));
				if v101 {
					v162 = lda_u32(add64(a0, v149), v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 8]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<8, 16>(and_r(v151, splat64(v153 as u64)));
				v158 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 8])));
				if v101 {
					v174 = lda_u32(add64(a0, v158), v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 8]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<8, 16>(and_r(v166, splat64(v153 as u64)));
				v170 = false;
				if v170 {
					v185 = splat(16u32 as u32);
					break 'b24;
				} else {
					v183 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v185, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v168);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v168, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 8]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 8])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 8]));
								v223 = v233;
								break 'b32;
							} else {
								v223 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v223 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v226 = bsl_r(v197, (lo::<8, 16>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v226;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v155, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v168);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v168, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 8]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 8])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 8]));
						v236 = v252;
						break 'b37;
					} else {
						v236 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v236 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v238 = lo::<8, 16>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v270 = clt_r(v256, v238);
						v271 = and_r(v255, v270);
						v272 = any(&v271);
						if v272 {
							v275 = add_r(v240, v256);
							v277 = clt_r(v275, v168);
							v278 = and_r(v271, v277);
							v279 = bic_r(v271, v277);
							v281 = bsl_r(v279, v168, bsl_r(v278, v275, v257));
							v282 = bsl_r(v271, v281, v258);
							v287 = lda_u64(add64(a0, add64(v219, cat_w(v282, R([vdupq_n_u32(0); 8])))), v271);
							v288 = bsl_w(v271, v287, v259);
							v289 = bsl_w(v271, v288, v260);
							v290 = bsl_w(v271, v289, v261);
							v291 = (v242 as u64);
							v292 = orr_r(v290, splat64(v291 as u64));
							v293 = v245;
							v296 = sub64(v292, and_r(v293, splat64(((!v291)) as u64)));
							v298 = and_r(mvn_r(v290), v293);
							v300 = mvn_r(eor_r(v290, v293));
							v304 = and_r(splat64(v291 as u64), orr_r(v298, and_r(v300, mvn_r(v296))));
							v305 = sub_r(v238, v256);
							v307 = cge_r(v305, splat(8u32 as u32));
							v308 = and_r(v271, v307);
							v309 = bic_r(v271, v307);
							v310 = bsl_w(v308, v304, v262);
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<8, 16>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v326 = add_r(v256, splat(8u32 as u32));
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v326, v281, v282, v288, v289, v290, v316, v321, v323);
								continue 'l38;
							} else {
								v267 = v323;
								break 'b43;
							}
						} else {
							v267 = v264;
							break 'b43;
						}
					} else {
						v267 = v264;
						break 'b43;
					}
				}
				'b48: {
					if v170 {
						v336 = splat(16u32 as u32);
						break 'b48;
					} else {
						v334 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v336 = v334;
						break 'b48;
					}
				}
				'b53: {
					v338 = (v115.wrapping_add(16u32) & 31u32);
					v340 = and_r(R(core::array::from_fn(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((v338 as u32) % 32) as i32))))), splat(15u32 as u32));
					v343 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v345 = clt_r(v343, v168);
					v346 = bic_r(v99, v345);
					v349 = add64(v219, cat_w(bsl_r(v346, v168, v343), R([vdupq_n_u32(0); 8])));
					if v101 {
						if v101 {
							v380 = lda_u16(add64(a0, v349), v99);
							v381 = cat_w(v380, R([vdupq_n_u32(0); 8]));
							v351 = v381;
							break 'b53;
						} else {
							v351 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v351 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v354 = add_r(v240, (lo::<8, 16>(and_r(v351, splat64(65535u64 as u64)))));
				v356 = add_r(v354, mul_r(v267, v340));
				v358 = clt_r(v356, v168);
				v359 = bic_r(v99, v358);
				v365 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v359, v168, v356), R([vdupq_n_u32(0); 8])))), v99);
				v367 = cge_r(v340, splat(8u32 as u32));
				v368 = bic_r(v99, v367);
				v374 = and_r(v365, bsl_w(v368, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(v340, splat(8u32 as u32)), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v374;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
}

/// `clif_f16_get`, called.
#[inline(never)]
unsafe extern "C" fn b2_clif_f16_get(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, k_4: uint32x4_t, k_5: uint32x4_t, k_6: uint32x4_t, k_7: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a4_4: uint32x4_t, a4_5: uint32x4_t, a4_6: uint32x4_t, a4_7: uint32x4_t) -> R<16> {
	let k = R([k_0, k_1, k_2, k_3, k_4, k_5, k_6, k_7]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3, a4_4, a4_5, a4_6, a4_7]);
	let mut v10: R<8>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<8>;
	let mut v48: u32;
	let mut v49: R<8>;
	let mut v54: u32;
	let mut v55: R<8>;
	let mut v74: R<8>;
	let mut v63: u32;
	let mut v65: R<8>;
	let mut v67: R<8>;
	let mut v68: R<8>;
	let mut v69: R<8>;
	let mut v71: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v88: u64;
	let mut v95: u64;
	let mut v93: u64;
	let mut v86: R<8>;
	let mut v97: R<8>;
	let mut v98: R<16>;
	let mut v105: R<16>;
	let mut v108: R<16>;
	let mut v110: R<8>;
	let mut v111: R<8>;
	let mut v112: R<8>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: bool;
	let mut v120: bool;
	let mut v123: R<16>;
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
	let mut v163: R<8>;
	let mut v164: R<16>;
	let mut v152: R<16>;
	let mut v154: u64;
	let mut v156: R<8>;
	let mut v157: R<8>;
	let mut v159: R<16>;
	let mut v175: R<8>;
	let mut v176: R<16>;
	let mut v167: R<16>;
	let mut v169: R<8>;
	let mut v171: bool;
	let mut v186: u32;
	let mut v184: u32;
	let mut v189: R<8>;
	let mut v191: R<8>;
	let mut v192: R<8>;
	let mut v193: R<8>;
	let mut v195: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v199: bool;
	let mut v203: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
	let mut v207: R<8>;
	let mut v208: u64;
	let mut v210: R<16>;
	let mut v213: R<8>;
	let mut v224: R<16>;
	let mut v215: R<8>;
	let mut v217: R<8>;
	let mut v218: R<8>;
	let mut v219: R<8>;
	let mut v220: u64;
	let mut v222: R<16>;
	let mut v233: R<8>;
	let mut v234: R<16>;
	let mut v227: R<8>;
	let mut v237: R<16>;
	let mut v252: R<8>;
	let mut v253: R<16>;
	let mut v239: R<8>;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: u64;
	let mut v246: R<16>;
	let mut v256: R<8>;
	let mut v257: R<8>;
	let mut v258: R<8>;
	let mut v259: R<8>;
	let mut v260: R<16>;
	let mut v261: R<16>;
	let mut v262: R<16>;
	let mut v263: R<16>;
	let mut v264: R<8>;
	let mut v265: R<8>;
	let mut v266: bool;
	let mut v271: R<8>;
	let mut v272: R<8>;
	let mut v273: bool;
	let mut v268: R<8>;
	let mut v276: R<8>;
	let mut v278: R<8>;
	let mut v279: R<8>;
	let mut v280: R<8>;
	let mut v282: R<8>;
	let mut v283: R<8>;
	let mut v288: R<16>;
	let mut v289: R<16>;
	let mut v290: R<16>;
	let mut v291: R<16>;
	let mut v292: u64;
	let mut v293: R<16>;
	let mut v294: R<16>;
	let mut v297: R<16>;
	let mut v299: R<16>;
	let mut v301: R<16>;
	let mut v305: R<16>;
	let mut v306: R<8>;
	let mut v308: R<8>;
	let mut v309: R<8>;
	let mut v310: R<8>;
	let mut v311: R<16>;
	let mut v317: R<16>;
	let mut v319: R<16>;
	let mut v320: R<16>;
	let mut v322: R<8>;
	let mut v324: R<8>;
	let mut v327: R<8>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<8>;
	let mut v346: R<8>;
	let mut v347: R<8>;
	let mut v348: R<8>;
	let mut v350: R<16>;
	let mut v352: R<16>;
	let mut v373: R<8>;
	let mut v374: R<16>;
	let mut v355: R<8>;
	let mut v357: R<8>;
	let mut v359: R<8>;
	let mut v360: R<8>;
	let mut v361: R<8>;
	let mut v366: R<16>;
	let mut v377: u64;
	let mut v384: u64;
	let mut v382: u64;
	let mut v385: R<16>;
	'b3: {
		v10 = k;
		v18 = 0u32;
		v27 = 0u64;
		v38 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v41 = (v38.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v42 = 1u32.wrapping_add(a3);
		v43 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
		v48 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v49 = mul_r(v43, splat(v48 as u32));
		v54 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v55 = add_r(v49, splat(v54 as u32));
		if ((v42 == 0u32)) {
			v74 = v55;
			break 'b3;
		} else {
			'b8: {
				v63 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v65 = sub_r(splat(v63 as u32), R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v67 = clt_r(v65, splat(1024u32 as u32));
				v68 = bic_r(v10, v67);
				v69 = bsl_r(v68, splat(1024u32 as u32), v65);
				v71 = 20u32.wrapping_add(4u32.wrapping_mul(v42));
				if ((v71 == 12u32)) {
					v84 = 16u32;
					break 'b8;
				} else {
					v82 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v84 = v82;
					break 'b8;
				}
			}
			v86 = add_r(v55, mul_r(v69, splat(v84 as u32)));
			v74 = v86;
			break 'b3;
		}
	}
	'b9: {
		if ((v41 >= 8u32)) {
			v88 = (!0u64);
			v95 = v88;
			break 'b9;
		} else {
			v93 = 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v95 = v93;
			break 'b9;
		}
	}
	'b14: {
		v97 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v98 = cat_w(v74, R([vdupq_n_u32(0); 8]));
		v105 = lda_u64(add64(splat64(a0 as u64), add64(v98, cat_w(v97, R([vdupq_n_u32(0); 8])))), v10);
		v108 = and_r(v105, splat64(v95 as u64));
		v110 = eq64(v108, splat64(v95 as u64));
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v110);
		v113 = any(&v111);
		if v113 {
			'b15: {
				v116 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v117 = 44u32.wrapping_add(v116);
				v118 = (v117 == 12u32);
				v120 = v118;
				if v120 {
					v133 = 16u32;
					break 'b15;
				} else {
					v131 = (((a1.wrapping_add((((v117.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = v131;
					break 'b15;
				}
			}
			'b18: {
				v134 = 60u32.wrapping_add(v116);
				v135 = (v134 == 12u32);
				v137 = v135;
				if v137 {
					v146 = 16u32;
					break 'b18;
				} else {
					v144 = (((a1.wrapping_add((((v134.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v146 = v144;
					break 'b18;
				}
			}
			'b21: {
				v147 = mul_r(v43, splat(4u32 as u32));
				v148 = (v146 as u64);
				v150 = add64(splat64(v148 as u64), cat_w(v147, R([vdupq_n_u32(0); 8])));
				if v113 {
					v163 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v147), 1);
					v164 = cat_w(v163, R([vdupq_n_u32(0); 8]));
					v152 = v164;
					break 'b21;
				} else {
					v152 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v154 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v156 = lo::<8, 16>(and_r(v152, splat64(v154 as u64)));
				v157 = add_r(v147, splat(4u32 as u32));
				v159 = add64(splat64(v148 as u64), cat_w(v157, R([vdupq_n_u32(0); 8])));
				if v113 {
					v175 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v157), 1);
					v176 = cat_w(v175, R([vdupq_n_u32(0); 8]));
					v167 = v176;
					break 'b24;
				} else {
					v167 = splat64(v27 as u64);
					break 'b24;
				}
			}
			'b27: {
				v169 = lo::<8, 16>(and_r(v167, splat64(v154 as u64)));
				v171 = false;
				if v171 {
					v186 = 16u32;
					break 'b27;
				} else {
					v184 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v186 = v184;
					break 'b27;
				}
			}
			'b32: {
				v189 = sub_r(splat(v186.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v147);
				v191 = clt_r(splat(4u32 as u32), v189);
				v192 = bic_r(v111, v191);
				v193 = bsl_r(v192, v189, splat(4u32 as u32));
				v195 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v197 = ceq_r(v195, splat(0u32 as u32));
				v198 = bic_r(v111, v197);
				v199 = any(&v198);
				if v199 {
					'b35: {
						v203 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v195, splat(1u32 as u32))));
						v205 = clt_r(v203, v169);
						v206 = bic_r(v198, v205);
						v207 = bsl_r(v206, v169, v203);
						v208 = (v133 as u64);
						v210 = add64(splat64(v208 as u64), cat_w(v207, R([vdupq_n_u32(0); 8])));
						if v199 {
							if v199 {
								v233 = ld_u16((0u64.wrapping_add((v208 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v198, v207), 1);
								v234 = cat_w(v233, R([vdupq_n_u32(0); 8]));
								v224 = v234;
								break 'b35;
							} else {
								v224 = splat64(v27 as u64);
								break 'b35;
							}
						} else {
							v224 = splat64(v27 as u64);
							break 'b35;
						}
					}
					v227 = bsl_r(v198, (lo::<8, 16>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v213 = v227;
					break 'b32;
				} else {
					v213 = splat(0u32 as u32);
					break 'b32;
				}
			}
			'b40: {
				v215 = add_r(v156, mul_r(splat(2u32 as u32), v195));
				v217 = clt_r(v215, v169);
				v218 = bic_r(v111, v217);
				v219 = bsl_r(v218, v169, v215);
				v220 = (v133 as u64);
				v222 = add64(splat64(v220 as u64), cat_w(v219, R([vdupq_n_u32(0); 8])));
				if v113 {
					if v113 {
						v252 = ld_u16((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v219), 1);
						v253 = cat_w(v252, R([vdupq_n_u32(0); 8]));
						v237 = v253;
						break 'b40;
					} else {
						v237 = splat64(v27 as u64);
						break 'b40;
					}
				} else {
					v237 = splat64(v27 as u64);
					break 'b40;
				}
			}
			v239 = lo::<8, 16>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v156, mul_r(splat(2u32 as u32), v193));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 8])), splat64(72340172838076673u64 as u64));
			(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v111, v213, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v213);
			'l41: loop {
				'b46: {
					v266 = any(&v256);
					if v266 {
						v271 = clt_r(v257, v239);
						v272 = and_r(v256, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v241, v257);
							v278 = clt_r(v276, v169);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v169, bsl_r(v279, v276, v258));
							v283 = bsl_r(v272, v282, v259);
							v288 = ld_u64((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v272, v283), 1);
							v289 = bsl_w(v272, v288, v260);
							v290 = bsl_w(v272, v289, v261);
							v291 = bsl_w(v272, v290, v262);
							v292 = (v243 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v246;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v239, v257);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v263);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<8, 16>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 8]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<8, 16>(v320)), v264);
							v324 = bsl_r(v272, add_r(v265, v322), v265);
							if v273 {
								v327 = add_r(v257, splat(8u32 as u32));
								(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v272, v327, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l41;
							} else {
								v268 = v324;
								break 'b46;
							}
						} else {
							v268 = v265;
							break 'b46;
						}
					} else {
						v268 = v265;
						break 'b46;
					}
				}
				'b51: {
					if v171 {
						v337 = 16u32;
						break 'b51;
					} else {
						v335 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v337 = v335;
						break 'b51;
					}
				}
				'b56: {
					v341 = (v337.wrapping_shr(((v116.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v344 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
					v346 = clt_r(v344, v169);
					v347 = bic_r(v111, v346);
					v348 = bsl_r(v347, v169, v344);
					v350 = add64(splat64(v220 as u64), cat_w(v348, R([vdupq_n_u32(0); 8])));
					if v113 {
						if v113 {
							v373 = ld_u16((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v348), 1);
							v374 = cat_w(v373, R([vdupq_n_u32(0); 8]));
							v352 = v374;
							break 'b56;
						} else {
							v352 = splat64(v27 as u64);
							break 'b56;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b56;
					}
				}
				'b59: {
					v355 = add_r(v241, (lo::<8, 16>(and_r(v352, splat64(65535u64 as u64)))));
					v357 = add_r(v355, mul_r(v268, splat(v341 as u32)));
					v359 = clt_r(v357, v169);
					v360 = bic_r(v111, v359);
					v361 = bsl_r(v360, v169, v357);
					v366 = ld_u64((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v361), 1);
					if ((v341 >= 8u32)) {
						v377 = (!0u64);
						v384 = v377;
						break 'b59;
					} else {
						v382 = 1u64.wrapping_shl(((v341.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v384 = v382;
						break 'b59;
					}
				}
				v385 = and_r(v366, splat64(v384 as u64));
				v123 = v385;
				break 'b14;
			}
		} else {
			v123 = splat64(v27 as u64);
			break 'b14;
		}
	}
	return bsl_w(v112, v108, v123);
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
	let mut v33: u64;
	let mut v45: u64;
	let mut v48: u32;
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
	let mut v228: R<8>;
	let mut v230: R<16>;
	let mut v231: u32;
	let mut v233: R<8>;
	let mut v234: R<8>;
	let mut v235: bool;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: R<8>;
	let mut v242: R<8>;
	let mut v243: bool;
	let mut v441: R<8>;
	let mut v247: u64;
	let mut v248: u64;
	let mut v250: u32;
	let mut v253: R<16>;
	let mut v254: R<8>;
	let mut v257: R<8>;
	let mut v258: R<16>;
	let mut v446: u32;
	let mut v447: R<16>;
	let mut v448: R<16>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v452: R<16>;
	let mut v453: R<16>;
	let mut v454: R<16>;
	let mut v455: R<16>;
	let mut v456: R<16>;
	let mut v457: R<16>;
	let mut v259: R<8>;
	let mut v262: R<16>;
	let mut v264: bool;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: R<8>;
	let mut v271: R<8>;
	let mut v272: bool;
	let mut v276: u64;
	let mut v277: u64;
	let mut v279: u32;
	let mut v282: R<16>;
	let mut v283: R<8>;
	let mut v286: R<8>;
	let mut v287: R<16>;
	let mut v288: R<8>;
	let mut v291: R<16>;
	let mut v293: bool;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<8>;
	let mut v300: R<8>;
	let mut v301: bool;
	let mut v305: u64;
	let mut v306: u64;
	let mut v308: u32;
	let mut v311: R<16>;
	let mut v312: R<8>;
	let mut v315: R<8>;
	let mut v316: R<16>;
	let mut v317: R<8>;
	let mut v320: R<16>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v326: u32;
	let mut v328: R<8>;
	let mut v329: R<8>;
	let mut v330: bool;
	let mut v334: u64;
	let mut v335: u64;
	let mut v337: u32;
	let mut v340: R<16>;
	let mut v341: R<8>;
	let mut v344: R<8>;
	let mut v345: R<16>;
	let mut v346: R<8>;
	let mut v349: R<16>;
	let mut v351: bool;
	let mut v353: u64;
	let mut v355: u32;
	let mut v357: R<8>;
	let mut v358: R<8>;
	let mut v359: bool;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u32;
	let mut v369: R<16>;
	let mut v370: R<8>;
	let mut v373: R<8>;
	let mut v374: R<16>;
	let mut v375: R<8>;
	let mut v378: R<16>;
	let mut v380: bool;
	let mut v382: u64;
	let mut v384: u32;
	let mut v386: R<8>;
	let mut v387: R<8>;
	let mut v388: bool;
	let mut v392: u64;
	let mut v393: u64;
	let mut v395: u32;
	let mut v398: R<16>;
	let mut v399: R<8>;
	let mut v402: R<8>;
	let mut v403: R<16>;
	let mut v404: R<8>;
	let mut v407: R<16>;
	let mut v409: bool;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<8>;
	let mut v416: R<8>;
	let mut v417: bool;
	let mut v421: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v427: R<16>;
	let mut v428: R<8>;
	let mut v431: R<8>;
	let mut v432: R<16>;
	let mut v433: R<8>;
	let mut v436: R<16>;
	let mut v438: R<16>;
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
		v33 = 0u64;
		v45 = 0u64;
		v48 = 0u32;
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
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (fp as u64).wrapping_add(27136);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v126 = v13.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(32768);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14592);
	core::ptr::copy((v127 as u64) as *const u8, (v133 as u64) as *mut u8, 80);
	core::ptr::copy((v133 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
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
						v193 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v198 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v188, v193), 136);
						v199 = R(core::array::from_fn(|r| vshlq_u32(v198.0[r], vdupq_n_s32(-5))));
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
				v147 = add64(splat64(v13 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v149 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v12, v142), 136);
				v150 = R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-5))));
				v152 = add_r(v150, mul_r(splat(2u32 as u32), v142));
				v154 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v12, v142), 136);
				v155 = sub_r(v91, v152);
				v156 = cge_r(v91, v152);
				v157 = clt_r(v91, splat(v60 as u32));
				v158 = and_r(v156, v157);
				v159 = mul_r(v155, splat(32u32 as u32));
				v163 = ceq_r(and_r(v158, clt_r(v159, v154)), R([vdupq_n_u32(0); 8]));
				v164 = bic_r(v12, v163);
				v167 = cle_r(add_r(v159, splat(32u32 as u32)), v154);
				v168 = bic_r(v164, v167);
				v173 = bsl_r(v164, bsl_r(v168, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v154, v159).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v175 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v12, v142), 136);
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
					(v218, v219) = (v30, v33);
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
							v237 = (((v176 as u64)) as *const u64).read_unaligned();
							v239 = (((v237.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v241 = ceq_r(splat(v239 as u32), v175);
							v242 = and_r(v220, v241);
							v243 = any(&v242);
							if v243 {
								v247 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v248 = (((v176 as u64)) as *const u64).read_unaligned();
								v250 = (((v248.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v253 = bsl_w(v242, splat64(v247.wrapping_sub(((v250 as u64))) as u64), splat64(v219 as u64));
								v254 = orr_r(v218, v242);
								(v257, v258) = (v254, v253);
								break 'b31;
							} else {
								(v257, v258) = (v218, splat64(v219 as u64));
								break 'b31;
							}
						}
						v259 = bic_r(v220, v257);
						if ((v239 == 0u32)) {
							v262 = bsl_w(v259, splat64(0u64 as u64), v258);
							v227 = v262;
							break 'b23;
						} else {
							v264 = any(&v259);
							if v264 {
								'b38: {
									v266 = (((v176 as u64)) as *const u64).read_unaligned();
									v268 = (((v266.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v270 = ceq_r(splat(v268 as u32), v175);
									v271 = and_r(v259, v270);
									v272 = any(&v271);
									if v272 {
										v276 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v277 = (((v176 as u64)) as *const u64).read_unaligned();
										v279 = (((v277.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v282 = bsl_w(v271, splat64(v276.wrapping_sub(((v279 as u64))) as u64), v258);
										v283 = orr_r(v257, v271);
										(v286, v287) = (v283, v282);
										break 'b38;
									} else {
										(v286, v287) = (v257, v258);
										break 'b38;
									}
								}
								v288 = bic_r(v259, v286);
								if ((v268 == 0u32)) {
									v291 = bsl_w(v288, splat64(0u64 as u64), v287);
									v227 = v291;
									break 'b23;
								} else {
									v293 = any(&v288);
									if v293 {
										'b45: {
											v295 = (((v176 as u64)) as *const u64).read_unaligned();
											v297 = (((v295.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v299 = ceq_r(splat(v297 as u32), v175);
											v300 = and_r(v288, v299);
											v301 = any(&v300);
											if v301 {
												v305 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v306 = (((v176 as u64)) as *const u64).read_unaligned();
												v308 = (((v306.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v311 = bsl_w(v300, splat64(v305.wrapping_sub(((v308 as u64))) as u64), v287);
												v312 = orr_r(v286, v300);
												(v315, v316) = (v312, v311);
												break 'b45;
											} else {
												(v315, v316) = (v286, v287);
												break 'b45;
											}
										}
										v317 = bic_r(v288, v315);
										if ((v297 == 0u32)) {
											v320 = bsl_w(v317, splat64(0u64 as u64), v316);
											v227 = v320;
											break 'b23;
										} else {
											v322 = any(&v317);
											if v322 {
												'b52: {
													v324 = (((v176 as u64)) as *const u64).read_unaligned();
													v326 = (((v324.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v328 = ceq_r(splat(v326 as u32), v175);
													v329 = and_r(v317, v328);
													v330 = any(&v329);
													if v330 {
														v334 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v335 = (((v176 as u64)) as *const u64).read_unaligned();
														v337 = (((v335.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v340 = bsl_w(v329, splat64(v334.wrapping_sub(((v337 as u64))) as u64), v316);
														v341 = orr_r(v315, v329);
														(v344, v345) = (v341, v340);
														break 'b52;
													} else {
														(v344, v345) = (v315, v316);
														break 'b52;
													}
												}
												v346 = bic_r(v317, v344);
												if ((v326 == 0u32)) {
													v349 = bsl_w(v346, splat64(0u64 as u64), v345);
													v227 = v349;
													break 'b23;
												} else {
													v351 = any(&v346);
													if v351 {
														'b59: {
															v353 = (((v176 as u64)) as *const u64).read_unaligned();
															v355 = (((v353.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v357 = ceq_r(splat(v355 as u32), v175);
															v358 = and_r(v346, v357);
															v359 = any(&v358);
															if v359 {
																v363 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v364 = (((v176 as u64)) as *const u64).read_unaligned();
																v366 = (((v364.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v369 = bsl_w(v358, splat64(v363.wrapping_sub(((v366 as u64))) as u64), v345);
																v370 = orr_r(v344, v358);
																(v373, v374) = (v370, v369);
																break 'b59;
															} else {
																(v373, v374) = (v344, v345);
																break 'b59;
															}
														}
														v375 = bic_r(v346, v373);
														if ((v355 == 0u32)) {
															v378 = bsl_w(v375, splat64(0u64 as u64), v374);
															v227 = v378;
															break 'b23;
														} else {
															v380 = any(&v375);
															if v380 {
																'b66: {
																	v382 = (((v176 as u64)) as *const u64).read_unaligned();
																	v384 = (((v382.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v386 = ceq_r(splat(v384 as u32), v175);
																	v387 = and_r(v375, v386);
																	v388 = any(&v387);
																	if v388 {
																		v392 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v393 = (((v176 as u64)) as *const u64).read_unaligned();
																		v395 = (((v393.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v398 = bsl_w(v387, splat64(v392.wrapping_sub(((v395 as u64))) as u64), v374);
																		v399 = orr_r(v373, v387);
																		(v402, v403) = (v399, v398);
																		break 'b66;
																	} else {
																		(v402, v403) = (v373, v374);
																		break 'b66;
																	}
																}
																v404 = bic_r(v375, v402);
																if ((v384 == 0u32)) {
																	v407 = bsl_w(v404, splat64(0u64 as u64), v403);
																	v227 = v407;
																	break 'b23;
																} else {
																	v409 = any(&v404);
																	if v409 {
																		'b73: {
																			v411 = (((v176 as u64)) as *const u64).read_unaligned();
																			v413 = (((v411.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v415 = ceq_r(splat(v413 as u32), v175);
																			v416 = and_r(v404, v415);
																			v417 = any(&v416);
																			if v417 {
																				v421 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v422 = (((v176 as u64)) as *const u64).read_unaligned();
																				v424 = (((v422.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v427 = bsl_w(v416, splat64(v421.wrapping_sub(((v424 as u64))) as u64), v403);
																				v428 = orr_r(v402, v416);
																				(v431, v432) = (v428, v427);
																				break 'b73;
																			} else {
																				(v431, v432) = (v402, v403);
																				break 'b73;
																			}
																		}
																		v433 = bic_r(v404, v431);
																		if ((v413 == 0u32)) {
																			v436 = bsl_w(v433, splat64(0u64 as u64), v432);
																			v227 = v436;
																			break 'b23;
																		} else {
																			v438 = bsl_w(v433, splat64(0u64 as u64), v432);
																			v227 = v438;
																			break 'b23;
																		}
																	} else {
																		v227 = v403;
																		break 'b23;
																	}
																}
															} else {
																v227 = v374;
																break 'b23;
															}
														}
													} else {
														v227 = v345;
														break 'b23;
													}
												}
											} else {
												v227 = v316;
												break 'b23;
											}
										}
									} else {
										v227 = v287;
										break 'b23;
									}
								}
							} else {
								v227 = v258;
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
				v228 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v12, v142), 136);
				v230 = add64(v227, cat_w(v228, R([vdupq_n_u32(0); 8])));
				v231 = v92.wrapping_mul(64u32);
				v233 = ceq_r(v93, splat(0u32 as u32));
				v234 = and_r(v12, v233);
				v235 = any(&v234);
				if v235 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32)); let ys = [0; 32]; let b = bits(&v234); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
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
			(st.add(960) as *mut R<16>).write_unaligned(v230);
			(st.add(1216) as *mut u32).write_unaligned(v231);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(444, 0)) of a chunk of some lanes: the region it runs next.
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
	let mut v230: R<16>;
	let mut v231: u32;
	let mut v45: u64;
	let mut v48: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v446: u32;
	let mut v447: R<16>;
	let mut v448: R<16>;
	let mut v449: R<8>;
	let mut v450: R<8>;
	let mut v451: R<8>;
	let mut v452: R<16>;
	let mut v453: R<16>;
	let mut v454: R<16>;
	let mut v455: R<16>;
	let mut v456: R<16>;
	let mut v457: R<16>;
	let mut v458: R<8>;
	let mut v461: R<8>;
	let mut v464: R<8>;
	let mut v465: R<8>;
	let mut v466: bool;
	let mut v473: u64;
	let mut v474: u64;
	let mut v475: R<8>;
	let mut v476: u64;
	let mut v478: R<8>;
	let mut v479: R<8>;
	let mut v480: u64;
	let mut v482: R<8>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: bool;
	let mut v488: R<8>;
	let mut v489: R<16>;
	let mut v490: R<16>;
	let mut v491: R<8>;
	let mut v492: R<8>;
	let mut v493: R<8>;
	let mut v494: R<16>;
	let mut v495: R<16>;
	let mut v496: R<16>;
	let mut v497: R<16>;
	let mut v498: R<16>;
	let mut v499: R<16>;
	let mut v508: R<16>;
	let mut v509: R<16>;
	let mut v514: R<16>;
	let mut v511: R<16>;
	let mut v512: R<16>;
	let mut v500: u32;
	let mut v506: bool;
	let mut v515: R<16>;
	let mut v516: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v521: R<8>;
	let mut v522: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v532: R<8>;
	let mut v533: R<8>;
	let mut v534: R<8>;
	let mut v536: R<8>;
	let mut v537: R<8>;
	let mut v538: R<8>;
	let mut v540: R<8>;
	let mut v545: R<8>;
	let mut v546: R<8>;
	let mut v547: bool;
	let mut v740: u32;
	let mut v550: R<8>;
	let mut v551: R<8>;
	let mut v553: R<8>;
	let mut v554: R<8>;
	let mut v555: R<8>;
	let mut v556: bool;
	let mut v470: u32;
	let mut v561: R<16>;
	let mut v567: bool;
	let mut v569: u64;
	let mut v571: R<8>;
	let mut v572: R<8>;
	let mut v573: u64;
	let mut v574: R<16>;
	let mut v575: R<8>;
	let mut v576: bool;
	let mut v579: R<8>;
	let mut v580: u64;
	let mut v582: R<8>;
	let mut v583: R<8>;
	let mut v584: u64;
	let mut v586: R<8>;
	let mut v587: R<8>;
	let mut v588: R<8>;
	let mut v589: bool;
	let mut v592: R<16>;
	let mut v593: R<16>;
	let mut v594: R<16>;
	let mut v596: R<16>;
	let mut v597: R<16>;
	let mut v602: R<16>;
	let mut v599: R<16>;
	let mut v600: R<16>;
	let mut v646: R<8>;
	let mut v647: R<16>;
	let mut v648: R<16>;
	let mut v649: R<16>;
	let mut v650: R<16>;
	let mut v603: R<16>;
	let mut v606: R<8>;
	let mut v607: R<8>;
	let mut v609: R<16>;
	let mut v610: R<8>;
	let mut v611: R<8>;
	let mut v612: bool;
	let mut v651: bool;
	let mut v615: R<8>;
	let mut v618: R<8>;
	let mut v619: R<8>;
	let mut v620: R<16>;
	let mut v621: R<8>;
	let mut v622: R<8>;
	let mut v623: bool;
	let mut v656: u64;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: bool;
	let mut v626: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<16>;
	let mut v632: R<16>;
	let mut v633: R<8>;
	let mut v634: R<8>;
	let mut v636: R<8>;
	let mut v637: R<8>;
	let mut v638: R<16>;
	let mut v639: R<8>;
	let mut v640: R<8>;
	let mut v643: R<16>;
	let mut v664: R<8>;
	let mut v666: R<8>;
	let mut v667: R<8>;
	let mut v668: R<16>;
	let mut v669: R<8>;
	let mut v670: bool;
	let mut v654: R<8>;
	let mut v673: R<8>;
	let mut v674: u64;
	let mut v676: R<8>;
	let mut v677: R<8>;
	let mut v678: u64;
	let mut v680: R<8>;
	let mut v681: R<8>;
	let mut v682: R<8>;
	let mut v683: bool;
	let mut v686: R<16>;
	let mut v687: R<16>;
	let mut v688: R<16>;
	let mut v691: R<16>;
	let mut v692: R<16>;
	let mut v697: R<16>;
	let mut v694: R<16>;
	let mut v695: R<16>;
	let mut v689: R<16>;
	let mut v698: R<16>;
	let mut v701: R<8>;
	let mut v702: R<8>;
	let mut v704: R<16>;
	let mut v705: R<8>;
	let mut v706: R<8>;
	let mut v707: bool;
	let mut v710: R<8>;
	let mut v713: R<8>;
	let mut v714: R<8>;
	let mut v715: R<16>;
	let mut v716: R<8>;
	let mut v717: R<8>;
	let mut v718: bool;
	let mut v721: R<8>;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v726: R<16>;
	let mut v727: R<16>;
	let mut v728: R<8>;
	let mut v729: R<8>;
	let mut v731: R<8>;
	let mut v732: R<8>;
	let mut v733: R<16>;
	let mut v734: R<8>;
	let mut v735: R<8>;
	let mut v737: R<16>;
	v45 = 0u64;
	v48 = 0u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v58 = (st.add(144) as *const u32).read_unaligned();
	v94 = (st.add(160) as *const u64).read_unaligned();
	v147 = (st.add(176) as *const R<16>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v159 = (st.add(688) as *const R<8>).read_unaligned();
	v173 = (st.add(816) as *const R<8>).read_unaligned();
	v176 = (st.add(944) as *const u64).read_unaligned();
	v230 = (st.add(960) as *const R<16>).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	(v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v457) = (0u32, splat64(v45 as u64), splat64(v45 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64));
	'l1: loop {
		'b6: {
			v458 = add_r(v159, splat(v446 as u32));
			v461 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((v446 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v464 = and_r(v461, cgt_r(v458, splat(0u32 as u32)));
			v465 = and_r(v12, v464);
			v466 = any(&v465);
			if v466 {
				'b7: {
					v473 = v94.wrapping_add(72u64);
					v474 = (((v473 as u64)) as *const u64).read_unaligned();
					v475 = sub_r(v458, splat(1u32 as u32));
					v476 = (l64(v230)[first(&v465) & 31] as u64);
					v478 = eq64(v230, splat64(v476 as u64));
					v479 = bic_r(v465, v478);
					v480 = (l64(v147)[first(&v465) & 31] as u64);
					v482 = eq64(v147, splat64(v480 as u64));
					v483 = bic_r(v465, v482);
					v484 = orr_r(v479, v483);
					v485 = any(&v484);
					if v485 {
						v508 = b1_clif_f16_get(cx, fp.wrapping_add(44032), v465[0], v465[1], v465[2], v465[3], v465[4], v465[5], v465[6], v465[7], v230[0], v230[1], v230[2], v230[3], v230[4], v230[5], v230[6], v230[7], v230[8], v230[9], v230[10], v230[11], v230[12], v230[13], v230[14], v230[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v474, 0u32, v475[0], v475[1], v475[2], v475[3], v475[4], v475[5], v475[6], v475[7]);
						v509 = bsl_w(v465, v508, v447);
						v514 = v509;
						break 'b7;
					} else {
						v511 = b2_clif_f16_get(cx, fp.wrapping_add(44032), v465[0], v465[1], v465[2], v465[3], v465[4], v465[5], v465[6], v465[7], v476, v480, v474, 0u32, v475[0], v475[1], v475[2], v475[3], v475[4], v475[5], v475[6], v475[7]);
						v512 = bsl_w(v465, v511, v447);
						v514 = v512;
						break 'b7;
					}
				}
				v515 = bsl_w(v465, v514, v448);
				v516 = lo::<8, 16>(v515);
				v519 = ceq_r(and_r(v516, splat(1u32 as u32)), splat(0u32 as u32));
				v520 = and_r(v465, v519);
				v521 = bic_r(v465, v519);
				v522 = bsl_r(v520, v475, v449);
				v525 = cne_r(and_r(v516, splat(2u32 as u32)), splat(0u32 as u32));
				v526 = and_r(v521, v525);
				v527 = bic_r(v521, v525);
				v529 = sub_r(v458, R(core::array::from_fn(|r| vshlq_u32(v516.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v530 = bsl_r(v526, v529, v450);
				v532 = bsl_r(v527, orr_r(splat(2147483648u32 as u32), v529), v530);
				v533 = bsl_r(v521, v532, v522);
				v534 = bsl_r(v465, v533, splat(4294967295u32 as u32));
				v536 = cne_r(and_r(v534, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v537 = v536;
				v538 = and_r(v465, v537);
				v540 = and_r(v534, splat(((!2147483648u32)) as u32));
				v545 = and_r(v536, clt_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v540.0[r], vdupq_n_s32(-5))))), splat(v231 as u32)));
				v546 = and_r(v465, v545);
				v547 = any(&v546);
				if v547 {
					'b19: {
						v550 = { let b = bits(&v546); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v551 = bsl_r(v546, v550, v451);
						v553 = clt_r(v551, splat(256u32 as u32));
						v554 = and_r(v546, v553);
						v555 = bic_r(v546, v553);
						v556 = any(&v554);
						if v556 {
							v561 = add64(splat64(v32 as u64), mul64(cat_w(v551, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v551); stj_u32(v554, add_r(mul_r(v93, splat(32u32 as u32)), splat(v446 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v567 = any(&v555);
					if v567 {
						'b26: {
							v569 = (((v473 as u64)) as *const u64).read_unaligned();
							v571 = ceq_r(v540, splat(0u32 as u32));
							v572 = and_r(v555, v571);
							v573 = (4294967295u32 as u64);
							v574 = bsl_w(v572, splat64(v573 as u64), v452);
							v575 = bic_r(v555, v572);
							v576 = any(&v575);
							if v576 {
								'b27: {
									v579 = sub_r(v540, splat(1u32 as u32));
									v580 = (l64(v230)[first(&v575) & 31] as u64);
									v582 = eq64(v230, splat64(v580 as u64));
									v583 = bic_r(v575, v582);
									v584 = (l64(v147)[first(&v575) & 31] as u64);
									v586 = eq64(v147, splat64(v584 as u64));
									v587 = bic_r(v575, v586);
									v588 = orr_r(v583, v587);
									v589 = any(&v588);
									if v589 {
										v596 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7], v230[0], v230[1], v230[2], v230[3], v230[4], v230[5], v230[6], v230[7], v230[8], v230[9], v230[10], v230[11], v230[12], v230[13], v230[14], v230[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v569, 0u32, v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
										v597 = bsl_w(v575, v596, v453);
										v602 = v597;
										break 'b27;
									} else {
										v599 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v575[0], v575[1], v575[2], v575[3], v575[4], v575[5], v575[6], v575[7], v580, v584, v569, 0u32, v579[0], v579[1], v579[2], v579[3], v579[4], v579[5], v579[6], v579[7]);
										v600 = bsl_w(v575, v599, v453);
										v602 = v600;
										break 'b27;
									}
								}
								v603 = bsl_w(v575, v602, v454);
								v606 = eq64(and_r(v603, splat64(1u64 as u64)), splat64(0u64 as u64));
								v607 = and_r(v575, v606);
								v609 = bsl_w(v607, cat_w(v579, R([vdupq_n_u32(0); 8])), v574);
								v610 = orr_r(v572, v607);
								v611 = bic_r(v575, v610);
								v612 = any(&v611);
								if v612 {
									v615 = lo::<8, 16>(shr64(v603, (2u64 as u32) % 64));
									v618 = cge_r(sub_r(v615, splat(1u32 as u32)), v540);
									v619 = and_r(v611, v618);
									v620 = bsl_w(v619, splat64(v573 as u64), v609);
									v621 = orr_r(v610, v619);
									v622 = bic_r(v611, v621);
									v623 = any(&v622);
									if v623 {
										v626 = sub_r(v540, v615);
										v629 = ne64(and_r(v603, splat64(2u64 as u64)), splat64(0u64 as u64));
										v630 = and_r(v622, v629);
										v631 = cat_w(v626, R([vdupq_n_u32(0); 8]));
										v632 = bsl_w(v630, v631, v620);
										v633 = orr_r(v621, v630);
										v634 = bic_r(v622, v633);
										v636 = ceq_r(v626, splat(0u32 as u32));
										v637 = and_r(v634, v636);
										v638 = bsl_w(v637, splat64(v573 as u64), v632);
										v639 = orr_r(v633, v637);
										v640 = bic_r(v634, v639);
										v643 = bsl_w(v640, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v631), v638);
										(v592, v593, v594) = (v643, v602, v603);
										break 'b26;
									} else {
										(v592, v593, v594) = (v620, v602, v603);
										break 'b26;
									}
								} else {
									(v592, v593, v594) = (v609, v602, v603);
									break 'b26;
								}
							} else {
								(v592, v593, v594) = (v574, v453, v454);
								break 'b26;
							}
						}
						(v646, v647, v648, v649, v650) = (v555, v592, v455, v456, v457);
						'l28: loop {
							'b37: {
								v651 = any(&v646);
								if v651 {
									v656 = 1u64.wrapping_shl(32u64 as u32);
									v659 = ne64(and_r(v647, splat64(v656 as u64)), splat64(0u64 as u64));
									v660 = and_r(v646, v659);
									v661 = any(&v660);
									if v661 {
										'b42: {
											v664 = lo::<8, 16>(v647);
											v666 = ceq_r(v664, splat(0u32 as u32));
											v667 = and_r(v660, v666);
											v668 = bsl_w(v667, splat64(v573 as u64), v648);
											v669 = bic_r(v660, v667);
											v670 = any(&v669);
											if v670 {
												'b43: {
													v673 = sub_r(v664, splat(1u32 as u32));
													v674 = (l64(v230)[first(&v669) & 31] as u64);
													v676 = eq64(v230, splat64(v674 as u64));
													v677 = bic_r(v669, v676);
													v678 = (l64(v147)[first(&v669) & 31] as u64);
													v680 = eq64(v147, splat64(v678 as u64));
													v681 = bic_r(v669, v680);
													v682 = orr_r(v677, v681);
													v683 = any(&v682);
													if v683 {
														v691 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v669[0], v669[1], v669[2], v669[3], v669[4], v669[5], v669[6], v669[7], v230[0], v230[1], v230[2], v230[3], v230[4], v230[5], v230[6], v230[7], v230[8], v230[9], v230[10], v230[11], v230[12], v230[13], v230[14], v230[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v569, 0u32, v673[0], v673[1], v673[2], v673[3], v673[4], v673[5], v673[6], v673[7]);
														v692 = bsl_w(v669, v691, v649);
														v697 = v692;
														break 'b43;
													} else {
														v694 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v669[0], v669[1], v669[2], v669[3], v669[4], v669[5], v669[6], v669[7], v674, v678, v569, 0u32, v673[0], v673[1], v673[2], v673[3], v673[4], v673[5], v673[6], v673[7]);
														v695 = bsl_w(v669, v694, v649);
														v697 = v695;
														break 'b43;
													}
												}
												v698 = bsl_w(v669, v697, v650);
												v701 = eq64(and_r(v698, splat64(1u64 as u64)), splat64(0u64 as u64));
												v702 = and_r(v669, v701);
												v704 = bsl_w(v702, cat_w(v673, R([vdupq_n_u32(0); 8])), v668);
												v705 = orr_r(v667, v702);
												v706 = bic_r(v669, v705);
												v707 = any(&v706);
												if v707 {
													v710 = lo::<8, 16>(shr64(v698, (2u64 as u32) % 64));
													v713 = cge_r(sub_r(v710, splat(1u32 as u32)), v664);
													v714 = and_r(v706, v713);
													v715 = bsl_w(v714, splat64(v573 as u64), v704);
													v716 = orr_r(v705, v714);
													v717 = bic_r(v706, v716);
													v718 = any(&v717);
													if v718 {
														v721 = sub_r(v664, v710);
														v724 = ne64(and_r(v698, splat64(2u64 as u64)), splat64(0u64 as u64));
														v725 = and_r(v717, v724);
														v726 = cat_w(v721, R([vdupq_n_u32(0); 8]));
														v727 = bsl_w(v725, v726, v715);
														v728 = orr_r(v716, v725);
														v729 = bic_r(v717, v728);
														v731 = ceq_r(v721, splat(0u32 as u32));
														v732 = and_r(v729, v731);
														v733 = bsl_w(v732, splat64(v573 as u64), v727);
														v734 = orr_r(v728, v732);
														v735 = bic_r(v729, v734);
														v737 = bsl_w(v735, orr_r(splat64(v656 as u64), v726), v733);
														(v686, v687, v688) = (v737, v697, v698);
														break 'b42;
													} else {
														(v686, v687, v688) = (v715, v697, v698);
														break 'b42;
													}
												} else {
													(v686, v687, v688) = (v704, v697, v698);
													break 'b42;
												}
											} else {
												(v686, v687, v688) = (v668, v649, v650);
												break 'b42;
											}
										}
										v689 = bsl_w(v660, v686, v647);
										(v646, v647, v648, v649, v650) = (v660, v689, v686, v687, v688);
										continue 'l28;
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v654 = bsl_r(v555, (lo::<8, 16>(v647)), v534);
							(v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499) = (v654, v514, v515, v533, v532, v551, v592, v593, v594, v648, v649, v650);
							break 'b6;
						}
					} else {
						(v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499) = (v534, v514, v515, v533, v532, v551, v452, v453, v454, v455, v456, v457);
						break 'b6;
					}
				} else {
					(v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499) = (v534, v514, v515, v533, v532, v451, v452, v453, v454, v455, v456, v457);
					break 'b6;
				}
			} else {
				(v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499) = (splat(4294967295u32 as u32), v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v457);
				break 'b6;
			}
		}
		'b14: {
			v500 = v446.wrapping_mul(64u32);
			stj_u32(v12, v488, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v500 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v506 = any(&v12);
			if v506 {
				v740 = v446.wrapping_add(1u32);
				if v506 {
					if ((v740 < 32u32)) {
						(v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v457) = (v740, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499);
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
		(st.add(1216) as *mut u32).write_unaligned(v231);
		(st.add(1232) as *mut bool).write_unaligned(v506);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(468, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v176: u64;
	let mut v231: u32;
	let mut v506: bool;
	let mut v32: u64;
	let mut v93: R<8>;
	let mut v33: u64;
	let mut v45: u64;
	let mut v48: u32;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v470: u32;
	let mut v750: u32;
	let mut v752: R<8>;
	let mut v753: R<8>;
	let mut v754: R<16>;
	let mut v755: R<16>;
	let mut v756: R<16>;
	let mut v757: R<16>;
	let mut v758: R<16>;
	let mut v759: R<16>;
	let mut v760: R<16>;
	let mut v761: R<16>;
	let mut v762: R<8>;
	let mut v763: bool;
	let mut v768: R<8>;
	let mut v769: R<8>;
	let mut v770: bool;
	let mut v776: R<8>;
	let mut v777: R<8>;
	let mut v778: R<8>;
	let mut v781: R<8>;
	let mut v782: R<8>;
	let mut v783: R<8>;
	let mut v1234: u32;
	let mut v784: bool;
	let mut v807: R<8>;
	let mut v808: R<8>;
	let mut v809: bool;
	let mut v813: R<8>;
	let mut v818: R<8>;
	let mut v819: R<8>;
	let mut v823: R<8>;
	let mut v824: R<8>;
	let mut v825: R<8>;
	let mut v826: R<8>;
	let mut v827: R<8>;
	let mut v788: R<16>;
	let mut v791: R<8>;
	let mut v794: R<16>;
	let mut v796: R<8>;
	let mut v797: u64;
	let mut v799: u32;
	let mut v801: R<8>;
	let mut v802: R<8>;
	let mut v803: bool;
	let mut v830: u64;
	let mut v831: u64;
	let mut v833: u32;
	let mut v836: R<16>;
	let mut v839: R<8>;
	let mut v840: R<16>;
	let mut v841: R<8>;
	let mut v844: R<16>;
	let mut v848: R<16>;
	let mut v846: bool;
	let mut v849: R<8>;
	let mut v852: R<16>;
	let mut v854: u64;
	let mut v855: R<8>;
	let mut v857: R<8>;
	let mut v859: R<8>;
	let mut v860: R<8>;
	let mut v861: u64;
	let mut v862: R<16>;
	let mut v863: R<8>;
	let mut v864: bool;
	let mut v866: u64;
	let mut v868: u32;
	let mut v870: R<8>;
	let mut v871: R<8>;
	let mut v872: bool;
	let mut v1069: R<8>;
	let mut v1070: u64;
	let mut v1072: R<8>;
	let mut v1073: R<8>;
	let mut v1074: u64;
	let mut v1076: R<8>;
	let mut v1077: R<8>;
	let mut v1078: R<8>;
	let mut v1079: bool;
	let mut v1082: R<16>;
	let mut v1083: R<16>;
	let mut v1084: R<16>;
	let mut v876: u64;
	let mut v877: u64;
	let mut v879: u32;
	let mut v882: R<16>;
	let mut v883: R<8>;
	let mut v886: R<8>;
	let mut v887: R<16>;
	let mut v1086: R<16>;
	let mut v1087: R<16>;
	let mut v1092: R<16>;
	let mut v1089: R<16>;
	let mut v1090: R<16>;
	let mut v1136: R<8>;
	let mut v1137: R<16>;
	let mut v1138: R<16>;
	let mut v1139: R<16>;
	let mut v1140: R<16>;
	let mut v888: R<8>;
	let mut v1093: R<16>;
	let mut v1096: R<8>;
	let mut v1097: R<8>;
	let mut v1099: R<16>;
	let mut v1100: R<8>;
	let mut v1101: R<8>;
	let mut v1102: bool;
	let mut v1141: bool;
	let mut v891: R<16>;
	let mut v893: bool;
	let mut v1105: R<8>;
	let mut v1108: R<8>;
	let mut v1109: R<8>;
	let mut v1110: R<16>;
	let mut v1111: R<8>;
	let mut v1112: R<8>;
	let mut v1113: bool;
	let mut v1147: u64;
	let mut v1150: R<8>;
	let mut v1151: R<8>;
	let mut v1152: bool;
	let mut v895: u64;
	let mut v897: u32;
	let mut v899: R<8>;
	let mut v900: R<8>;
	let mut v901: bool;
	let mut v1116: R<8>;
	let mut v1119: R<8>;
	let mut v1120: R<8>;
	let mut v1121: R<16>;
	let mut v1122: R<16>;
	let mut v1123: R<8>;
	let mut v1124: R<8>;
	let mut v1126: R<8>;
	let mut v1127: R<8>;
	let mut v1128: R<16>;
	let mut v1129: R<8>;
	let mut v1130: R<8>;
	let mut v1133: R<16>;
	let mut v1155: R<8>;
	let mut v1157: R<8>;
	let mut v1158: R<8>;
	let mut v1159: R<16>;
	let mut v1160: R<8>;
	let mut v1161: bool;
	let mut v1144: R<8>;
	let mut v905: u64;
	let mut v906: u64;
	let mut v908: u32;
	let mut v911: R<16>;
	let mut v912: R<8>;
	let mut v915: R<8>;
	let mut v916: R<16>;
	let mut v1164: R<8>;
	let mut v1165: u64;
	let mut v1167: R<8>;
	let mut v1168: R<8>;
	let mut v1169: u64;
	let mut v1171: R<8>;
	let mut v1172: R<8>;
	let mut v1173: R<8>;
	let mut v1174: bool;
	let mut v1177: R<16>;
	let mut v1178: R<16>;
	let mut v1179: R<16>;
	let mut v1231: R<8>;
	let mut v917: R<8>;
	let mut v1182: R<16>;
	let mut v1183: R<16>;
	let mut v1188: R<16>;
	let mut v1185: R<16>;
	let mut v1186: R<16>;
	let mut v1180: R<16>;
	let mut v920: R<16>;
	let mut v922: bool;
	let mut v1189: R<16>;
	let mut v1192: R<8>;
	let mut v1193: R<8>;
	let mut v1195: R<16>;
	let mut v1196: R<8>;
	let mut v1197: R<8>;
	let mut v1198: bool;
	let mut v924: u64;
	let mut v926: u32;
	let mut v928: R<8>;
	let mut v929: R<8>;
	let mut v930: bool;
	let mut v1201: R<8>;
	let mut v1204: R<8>;
	let mut v1205: R<8>;
	let mut v1206: R<16>;
	let mut v1207: R<8>;
	let mut v1208: R<8>;
	let mut v1209: bool;
	let mut v934: u64;
	let mut v935: u64;
	let mut v937: u32;
	let mut v940: R<16>;
	let mut v941: R<8>;
	let mut v944: R<8>;
	let mut v945: R<16>;
	let mut v1212: R<8>;
	let mut v1215: R<8>;
	let mut v1216: R<8>;
	let mut v1217: R<16>;
	let mut v1218: R<16>;
	let mut v1219: R<8>;
	let mut v1220: R<8>;
	let mut v1222: R<8>;
	let mut v1223: R<8>;
	let mut v1224: R<16>;
	let mut v1225: R<8>;
	let mut v1226: R<8>;
	let mut v1228: R<16>;
	let mut v946: R<8>;
	let mut v949: R<16>;
	let mut v951: bool;
	let mut v953: u64;
	let mut v955: u32;
	let mut v957: R<8>;
	let mut v958: R<8>;
	let mut v959: bool;
	let mut v963: u64;
	let mut v964: u64;
	let mut v966: u32;
	let mut v969: R<16>;
	let mut v970: R<8>;
	let mut v973: R<8>;
	let mut v974: R<16>;
	let mut v975: R<8>;
	let mut v978: R<16>;
	let mut v980: bool;
	let mut v982: u64;
	let mut v984: u32;
	let mut v986: R<8>;
	let mut v987: R<8>;
	let mut v988: bool;
	let mut v992: u64;
	let mut v993: u64;
	let mut v995: u32;
	let mut v998: R<16>;
	let mut v999: R<8>;
	let mut v1002: R<8>;
	let mut v1003: R<16>;
	let mut v1004: R<8>;
	let mut v1007: R<16>;
	let mut v1009: bool;
	let mut v1011: u64;
	let mut v1013: u32;
	let mut v1015: R<8>;
	let mut v1016: R<8>;
	let mut v1017: bool;
	let mut v1021: u64;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1027: R<16>;
	let mut v1028: R<8>;
	let mut v1031: R<8>;
	let mut v1032: R<16>;
	let mut v1033: R<8>;
	let mut v1036: R<16>;
	let mut v1038: bool;
	let mut v1040: u64;
	let mut v1042: u32;
	let mut v1044: R<8>;
	let mut v1045: R<8>;
	let mut v1046: bool;
	let mut v1050: u64;
	let mut v1051: u64;
	let mut v1053: u32;
	let mut v1056: R<16>;
	let mut v1057: R<8>;
	let mut v1060: R<8>;
	let mut v1061: R<16>;
	let mut v1062: R<8>;
	let mut v1065: R<16>;
	let mut v1067: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v93 = iota(cx.lid0);
	v33 = 0u64;
	v45 = 0u64;
	v48 = 0u32;
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v58 = (st.add(144) as *const u32).read_unaligned();
	v94 = (st.add(160) as *const u64).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v176 = (st.add(944) as *const u64).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	v506 = (st.add(1232) as *const bool).read_unaligned();
	'b3: {
		v470 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v470 < 256u32)) {
			v750 = v470;
			break 'b3;
		} else {
			v750 = 256u32;
			break 'b3;
		}
	}
	(v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762) = (v12, v93, splat64(v33 as u64), splat64(v33 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat(v48 as u32));
	'l4: loop {
		'b9: {
			v763 = any(&v752);
			if v763 {
				v768 = clt_r(v753, splat(v750 as u32));
				v769 = and_r(v752, v768);
				v770 = any(&v769);
				if v770 {
					v776 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v769, v753), 4);
					v777 = R(core::array::from_fn(|r| vshlq_u32(v776.0[r], vdupq_n_s32(-5))));
					v778 = add_r(splat(v231 as u32), v777);
					(v781, v782, v783) = (v769, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v784 = any(&v781);
							if v784 {
								v807 = cgt_r(sub_r(v782, v783), splat(1u32 as u32));
								v808 = and_r(v781, v807);
								v809 = any(&v808);
								if v809 {
									v813 = R(core::array::from_fn(|r| vshlq_u32(add_r(v783, v782).0[r], vdupq_n_s32(-1))));
									v818 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v808, v813), 136);
									v819 = R(core::array::from_fn(|r| vshlq_u32(v818.0[r], vdupq_n_s32(-5))));
									v823 = cle_r(add_r(v819, mul_r(splat(2u32 as u32), v813)), v778);
									v824 = and_r(v808, v823);
									v825 = bic_r(v808, v823);
									v826 = bsl_r(v824, v813, v783);
									v827 = bsl_r(v825, v813, v782);
									(v781, v782, v783) = (v808, v827, v826);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v788 = add64(splat64(v13 as u64), mul64(cat_w(v783, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
							v791 = add_r(mul_r(and_r(v776, splat(31)), splat(64u32 as u32)), v777);
							v794 = add64(splat64(v31 as u64), mul64(cat_w(v791, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v796 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v769, v783), 136);
							v797 = (((v176 as u64)) as *const u64).read_unaligned();
							v799 = (((v797.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v801 = ceq_r(splat(v799 as u32), v796);
							v802 = and_r(v769, v801);
							v803 = any(&v802);
							if v803 {
								v830 = (((v94 as u64)) as *const u64).read_unaligned();
								v831 = (((v176 as u64)) as *const u64).read_unaligned();
								v833 = (((v831.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v836 = bsl_w(v802, splat64(v830.wrapping_sub(((v833 as u64))) as u64), v754);
								(v839, v840) = (v802, v836);
								break 'b18;
							} else {
								(v839, v840) = (v30, v754);
								break 'b18;
							}
						}
						'b21: {
							v841 = bic_r(v769, v839);
							if ((v799 == 0u32)) {
								v844 = bsl_w(v841, splat64(0u64 as u64), v840);
								v848 = v844;
								break 'b21;
							} else {
								v846 = any(&v841);
								if v846 {
									'b31: {
										v866 = (((v176 as u64)) as *const u64).read_unaligned();
										v868 = (((v866.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v870 = ceq_r(splat(v868 as u32), v796);
										v871 = and_r(v841, v870);
										v872 = any(&v871);
										if v872 {
											v876 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v877 = (((v176 as u64)) as *const u64).read_unaligned();
											v879 = (((v877.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v882 = bsl_w(v871, splat64(v876.wrapping_sub(((v879 as u64))) as u64), v840);
											v883 = orr_r(v839, v871);
											(v886, v887) = (v883, v882);
											break 'b31;
										} else {
											(v886, v887) = (v839, v840);
											break 'b31;
										}
									}
									v888 = bic_r(v841, v886);
									if ((v868 == 0u32)) {
										v891 = bsl_w(v888, splat64(0u64 as u64), v887);
										v848 = v891;
										break 'b21;
									} else {
										v893 = any(&v888);
										if v893 {
											'b53: {
												v895 = (((v176 as u64)) as *const u64).read_unaligned();
												v897 = (((v895.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v899 = ceq_r(splat(v897 as u32), v796);
												v900 = and_r(v888, v899);
												v901 = any(&v900);
												if v901 {
													v905 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v906 = (((v176 as u64)) as *const u64).read_unaligned();
													v908 = (((v906.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v911 = bsl_w(v900, splat64(v905.wrapping_sub(((v908 as u64))) as u64), v887);
													v912 = orr_r(v886, v900);
													(v915, v916) = (v912, v911);
													break 'b53;
												} else {
													(v915, v916) = (v886, v887);
													break 'b53;
												}
											}
											v917 = bic_r(v888, v915);
											if ((v897 == 0u32)) {
												v920 = bsl_w(v917, splat64(0u64 as u64), v916);
												v848 = v920;
												break 'b21;
											} else {
												v922 = any(&v917);
												if v922 {
													'b68: {
														v924 = (((v176 as u64)) as *const u64).read_unaligned();
														v926 = (((v924.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v928 = ceq_r(splat(v926 as u32), v796);
														v929 = and_r(v917, v928);
														v930 = any(&v929);
														if v930 {
															v934 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v935 = (((v176 as u64)) as *const u64).read_unaligned();
															v937 = (((v935.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v940 = bsl_w(v929, splat64(v934.wrapping_sub(((v937 as u64))) as u64), v916);
															v941 = orr_r(v915, v929);
															(v944, v945) = (v941, v940);
															break 'b68;
														} else {
															(v944, v945) = (v915, v916);
															break 'b68;
														}
													}
													v946 = bic_r(v917, v944);
													if ((v926 == 0u32)) {
														v949 = bsl_w(v946, splat64(0u64 as u64), v945);
														v848 = v949;
														break 'b21;
													} else {
														v951 = any(&v946);
														if v951 {
															'b75: {
																v953 = (((v176 as u64)) as *const u64).read_unaligned();
																v955 = (((v953.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v957 = ceq_r(splat(v955 as u32), v796);
																v958 = and_r(v946, v957);
																v959 = any(&v958);
																if v959 {
																	v963 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v964 = (((v176 as u64)) as *const u64).read_unaligned();
																	v966 = (((v964.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v969 = bsl_w(v958, splat64(v963.wrapping_sub(((v966 as u64))) as u64), v945);
																	v970 = orr_r(v944, v958);
																	(v973, v974) = (v970, v969);
																	break 'b75;
																} else {
																	(v973, v974) = (v944, v945);
																	break 'b75;
																}
															}
															v975 = bic_r(v946, v973);
															if ((v955 == 0u32)) {
																v978 = bsl_w(v975, splat64(0u64 as u64), v974);
																v848 = v978;
																break 'b21;
															} else {
																v980 = any(&v975);
																if v980 {
																	'b82: {
																		v982 = (((v176 as u64)) as *const u64).read_unaligned();
																		v984 = (((v982.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v986 = ceq_r(splat(v984 as u32), v796);
																		v987 = and_r(v975, v986);
																		v988 = any(&v987);
																		if v988 {
																			v992 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v993 = (((v176 as u64)) as *const u64).read_unaligned();
																			v995 = (((v993.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v998 = bsl_w(v987, splat64(v992.wrapping_sub(((v995 as u64))) as u64), v974);
																			v999 = orr_r(v973, v987);
																			(v1002, v1003) = (v999, v998);
																			break 'b82;
																		} else {
																			(v1002, v1003) = (v973, v974);
																			break 'b82;
																		}
																	}
																	v1004 = bic_r(v975, v1002);
																	if ((v984 == 0u32)) {
																		v1007 = bsl_w(v1004, splat64(0u64 as u64), v1003);
																		v848 = v1007;
																		break 'b21;
																	} else {
																		v1009 = any(&v1004);
																		if v1009 {
																			'b89: {
																				v1011 = (((v176 as u64)) as *const u64).read_unaligned();
																				v1013 = (((v1011.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1015 = ceq_r(splat(v1013 as u32), v796);
																				v1016 = and_r(v1004, v1015);
																				v1017 = any(&v1016);
																				if v1017 {
																					v1021 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1022 = (((v176 as u64)) as *const u64).read_unaligned();
																					v1024 = (((v1022.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1027 = bsl_w(v1016, splat64(v1021.wrapping_sub(((v1024 as u64))) as u64), v1003);
																					v1028 = orr_r(v1002, v1016);
																					(v1031, v1032) = (v1028, v1027);
																					break 'b89;
																				} else {
																					(v1031, v1032) = (v1002, v1003);
																					break 'b89;
																				}
																			}
																			v1033 = bic_r(v1004, v1031);
																			if ((v1013 == 0u32)) {
																				v1036 = bsl_w(v1033, splat64(0u64 as u64), v1032);
																				v848 = v1036;
																				break 'b21;
																			} else {
																				v1038 = any(&v1033);
																				if v1038 {
																					'b96: {
																						v1040 = (((v176 as u64)) as *const u64).read_unaligned();
																						v1042 = (((v1040.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1044 = ceq_r(splat(v1042 as u32), v796);
																						v1045 = and_r(v1033, v1044);
																						v1046 = any(&v1045);
																						if v1046 {
																							v1050 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1051 = (((v176 as u64)) as *const u64).read_unaligned();
																							v1053 = (((v1051.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1056 = bsl_w(v1045, splat64(v1050.wrapping_sub(((v1053 as u64))) as u64), v1032);
																							v1057 = orr_r(v1031, v1045);
																							(v1060, v1061) = (v1057, v1056);
																							break 'b96;
																						} else {
																							(v1060, v1061) = (v1031, v1032);
																							break 'b96;
																						}
																					}
																					v1062 = bic_r(v1033, v1060);
																					if ((v1042 == 0u32)) {
																						v1065 = bsl_w(v1062, splat64(0u64 as u64), v1061);
																						v848 = v1065;
																						break 'b21;
																					} else {
																						v1067 = bsl_w(v1062, splat64(0u64 as u64), v1061);
																						v848 = v1067;
																						break 'b21;
																					}
																				} else {
																					v848 = v1032;
																					break 'b21;
																				}
																			}
																		} else {
																			v848 = v1003;
																			break 'b21;
																		}
																	}
																} else {
																	v848 = v974;
																	break 'b21;
																}
															}
														} else {
															v848 = v945;
															break 'b21;
														}
													}
												} else {
													v848 = v916;
													break 'b21;
												}
											}
										} else {
											v848 = v887;
											break 'b21;
										}
									}
								} else {
									v848 = v840;
									break 'b21;
								}
							}
						}
						'b30: {
							v849 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v769, v783), 136);
							v852 = bsl_w(v769, add64(v848, cat_w(v849, R([vdupq_n_u32(0); 8]))), v755);
							v854 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v855 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v769, v791), 4);
							v857 = and_r(v855, splat(((!2147483648u32)) as u32));
							v859 = ceq_r(v857, splat(0u32 as u32));
							v860 = and_r(v769, v859);
							v861 = (4294967295u32 as u64);
							v862 = bsl_w(v860, splat64(v861 as u64), v756);
							v863 = bic_r(v769, v860);
							v864 = any(&v863);
							if v864 {
								'b32: {
									v1069 = sub_r(v857, splat(1u32 as u32));
									v1070 = (l64(v852)[first(&v863) & 31] as u64);
									v1072 = eq64(v852, splat64(v1070 as u64));
									v1073 = bic_r(v863, v1072);
									v1074 = (l64(v788)[first(&v863) & 31] as u64);
									v1076 = eq64(v788, splat64(v1074 as u64));
									v1077 = bic_r(v863, v1076);
									v1078 = orr_r(v1073, v1077);
									v1079 = any(&v1078);
									if v1079 {
										v1086 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v863[0], v863[1], v863[2], v863[3], v863[4], v863[5], v863[6], v863[7], v852[0], v852[1], v852[2], v852[3], v852[4], v852[5], v852[6], v852[7], v852[8], v852[9], v852[10], v852[11], v852[12], v852[13], v852[14], v852[15], v788[0], v788[1], v788[2], v788[3], v788[4], v788[5], v788[6], v788[7], v788[8], v788[9], v788[10], v788[11], v788[12], v788[13], v788[14], v788[15], v854, 0u32, v1069[0], v1069[1], v1069[2], v1069[3], v1069[4], v1069[5], v1069[6], v1069[7]);
										v1087 = bsl_w(v863, v1086, v757);
										v1092 = v1087;
										break 'b32;
									} else {
										v1089 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v863[0], v863[1], v863[2], v863[3], v863[4], v863[5], v863[6], v863[7], v1070, v1074, v854, 0u32, v1069[0], v1069[1], v1069[2], v1069[3], v1069[4], v1069[5], v1069[6], v1069[7]);
										v1090 = bsl_w(v863, v1089, v757);
										v1092 = v1090;
										break 'b32;
									}
								}
								v1093 = bsl_w(v863, v1092, v758);
								v1096 = eq64(and_r(v1093, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1097 = and_r(v863, v1096);
								v1099 = bsl_w(v1097, cat_w(v1069, R([vdupq_n_u32(0); 8])), v862);
								v1100 = orr_r(v860, v1097);
								v1101 = bic_r(v863, v1100);
								v1102 = any(&v1101);
								if v1102 {
									v1105 = lo::<8, 16>(shr64(v1093, (2u64 as u32) % 64));
									v1108 = cge_r(sub_r(v1105, splat(1u32 as u32)), v857);
									v1109 = and_r(v1101, v1108);
									v1110 = bsl_w(v1109, splat64(v861 as u64), v1099);
									v1111 = orr_r(v1100, v1109);
									v1112 = bic_r(v1101, v1111);
									v1113 = any(&v1112);
									if v1113 {
										v1116 = sub_r(v857, v1105);
										v1119 = ne64(and_r(v1093, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1120 = and_r(v1112, v1119);
										v1121 = cat_w(v1116, R([vdupq_n_u32(0); 8]));
										v1122 = bsl_w(v1120, v1121, v1110);
										v1123 = orr_r(v1111, v1120);
										v1124 = bic_r(v1112, v1123);
										v1126 = ceq_r(v1116, splat(0u32 as u32));
										v1127 = and_r(v1124, v1126);
										v1128 = bsl_w(v1127, splat64(v861 as u64), v1122);
										v1129 = orr_r(v1123, v1127);
										v1130 = bic_r(v1124, v1129);
										v1133 = bsl_w(v1130, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1121), v1128);
										(v1082, v1083, v1084) = (v1133, v1092, v1093);
										break 'b30;
									} else {
										(v1082, v1083, v1084) = (v1110, v1092, v1093);
										break 'b30;
									}
								} else {
									(v1082, v1083, v1084) = (v1099, v1092, v1093);
									break 'b30;
								}
							} else {
								(v1082, v1083, v1084) = (v862, v757, v758);
								break 'b30;
							}
						}
						(v1136, v1137, v1138, v1139, v1140) = (v769, v1082, v759, v760, v761);
						'l33: loop {
							'b46: {
								v1141 = any(&v1136);
								if v1141 {
									v1147 = 1u64.wrapping_shl(32u64 as u32);
									v1150 = ne64(and_r(v1137, splat64(v1147 as u64)), splat64(0u64 as u64));
									v1151 = and_r(v1136, v1150);
									v1152 = any(&v1151);
									if v1152 {
										'b56: {
											v1155 = lo::<8, 16>(v1137);
											v1157 = ceq_r(v1155, splat(0u32 as u32));
											v1158 = and_r(v1151, v1157);
											v1159 = bsl_w(v1158, splat64(v861 as u64), v1138);
											v1160 = bic_r(v1151, v1158);
											v1161 = any(&v1160);
											if v1161 {
												'b59: {
													v1164 = sub_r(v1155, splat(1u32 as u32));
													v1165 = (l64(v852)[first(&v1160) & 31] as u64);
													v1167 = eq64(v852, splat64(v1165 as u64));
													v1168 = bic_r(v1160, v1167);
													v1169 = (l64(v788)[first(&v1160) & 31] as u64);
													v1171 = eq64(v788, splat64(v1169 as u64));
													v1172 = bic_r(v1160, v1171);
													v1173 = orr_r(v1168, v1172);
													v1174 = any(&v1173);
													if v1174 {
														v1182 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v1160[0], v1160[1], v1160[2], v1160[3], v1160[4], v1160[5], v1160[6], v1160[7], v852[0], v852[1], v852[2], v852[3], v852[4], v852[5], v852[6], v852[7], v852[8], v852[9], v852[10], v852[11], v852[12], v852[13], v852[14], v852[15], v788[0], v788[1], v788[2], v788[3], v788[4], v788[5], v788[6], v788[7], v788[8], v788[9], v788[10], v788[11], v788[12], v788[13], v788[14], v788[15], v854, 0u32, v1164[0], v1164[1], v1164[2], v1164[3], v1164[4], v1164[5], v1164[6], v1164[7]);
														v1183 = bsl_w(v1160, v1182, v1139);
														v1188 = v1183;
														break 'b59;
													} else {
														v1185 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v1160[0], v1160[1], v1160[2], v1160[3], v1160[4], v1160[5], v1160[6], v1160[7], v1165, v1169, v854, 0u32, v1164[0], v1164[1], v1164[2], v1164[3], v1164[4], v1164[5], v1164[6], v1164[7]);
														v1186 = bsl_w(v1160, v1185, v1139);
														v1188 = v1186;
														break 'b59;
													}
												}
												v1189 = bsl_w(v1160, v1188, v1140);
												v1192 = eq64(and_r(v1189, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1193 = and_r(v1160, v1192);
												v1195 = bsl_w(v1193, cat_w(v1164, R([vdupq_n_u32(0); 8])), v1159);
												v1196 = orr_r(v1158, v1193);
												v1197 = bic_r(v1160, v1196);
												v1198 = any(&v1197);
												if v1198 {
													v1201 = lo::<8, 16>(shr64(v1189, (2u64 as u32) % 64));
													v1204 = cge_r(sub_r(v1201, splat(1u32 as u32)), v1155);
													v1205 = and_r(v1197, v1204);
													v1206 = bsl_w(v1205, splat64(v861 as u64), v1195);
													v1207 = orr_r(v1196, v1205);
													v1208 = bic_r(v1197, v1207);
													v1209 = any(&v1208);
													if v1209 {
														v1212 = sub_r(v1155, v1201);
														v1215 = ne64(and_r(v1189, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1216 = and_r(v1208, v1215);
														v1217 = cat_w(v1212, R([vdupq_n_u32(0); 8]));
														v1218 = bsl_w(v1216, v1217, v1206);
														v1219 = orr_r(v1207, v1216);
														v1220 = bic_r(v1208, v1219);
														v1222 = ceq_r(v1212, splat(0u32 as u32));
														v1223 = and_r(v1220, v1222);
														v1224 = bsl_w(v1223, splat64(v861 as u64), v1218);
														v1225 = orr_r(v1219, v1223);
														v1226 = bic_r(v1220, v1225);
														v1228 = bsl_w(v1226, orr_r(splat64(v1147 as u64), v1217), v1224);
														(v1177, v1178, v1179) = (v1228, v1188, v1189);
														break 'b56;
													} else {
														(v1177, v1178, v1179) = (v1206, v1188, v1189);
														break 'b56;
													}
												} else {
													(v1177, v1178, v1179) = (v1195, v1188, v1189);
													break 'b56;
												}
											} else {
												(v1177, v1178, v1179) = (v1159, v1139, v1140);
												break 'b56;
											}
										}
										v1180 = bsl_w(v1151, v1177, v1137);
										(v1136, v1137, v1138, v1139, v1140) = (v1151, v1180, v1177, v1178, v1179);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1144 = bsl_r(v769, (lo::<8, 16>(v1137)), v762);
							{ let i = words8(v791); stj_u32(v769, v1144, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v770 {
								v1231 = add_r(v753, splat(64u32 as u32));
								(v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762) = (v769, v1231, v848, v852, v1082, v1083, v1084, v1138, v1139, v1140, v1144);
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
		(st.add(1216) as *mut u32).write_unaligned(v231);
		(st.add(1232) as *mut bool).write_unaligned(v506);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(765, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1234: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	v506 = (st.add(1232) as *const bool).read_unaligned();
	v1234 = 0u32;
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v152);
	(st.add(560) as *mut R<8>).write_unaligned(v157);
	(st.add(1216) as *mut u32).write_unaligned(v231);
	(st.add(1232) as *mut bool).write_unaligned(v506);
	(st.add(1248) as *mut u32).write_unaligned(v1234);
	return 4;
}

/// `label_parents`'s region 4 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1234: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1241: u32;
	let mut v1242: u32;
	let mut v1243: R<8>;
	let mut v1246: R<16>;
	let mut v1247: R<8>;
	let mut v1248: R<8>;
	let mut v1252: R<8>;
	let mut v1253: R<8>;
	let mut v1254: R<8>;
	let mut v1255: bool;
	let mut v1262: R<8>;
	let mut v1264: R<8>;
	let mut v1265: R<8>;
	let mut v1269: R<8>;
	let mut v1270: R<8>;
	let mut v1271: bool;
	let mut v1275: R<8>;
	let mut v1277: R<8>;
	let mut v1281: R<8>;
	let mut v1285: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	v506 = (st.add(1232) as *const bool).read_unaligned();
	v1234 = (st.add(1248) as *const u32).read_unaligned();
	'b4: {
		if v506 {
			v1241 = 0u32;
			'l3: loop {
				'b11: {
					v1242 = v1241.wrapping_mul(64u32);
					v1243 = add_r(splat(v1242 as u32), v93);
					v1246 = add64(splat64(v31 as u64), mul64(cat_w(v1243, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1247 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v12, v1243), 4);
					v1248 = ceq_r(v1247, splat(4294967295u32 as u32));
					v1252 = orr_r(v1248, ceq_r(and_r(v1247, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1253 = and_r(v12, v1252);
					v1254 = bic_r(v12, v1253);
					v1255 = any(&v1254);
					if v1255 {
						v1262 = and_r(v1247, splat(((!2147483648u32)) as u32));
						v1264 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v1262.0[r], vdupq_n_s32(-5)))));
						v1265 = cge_r(v1264, splat(v231 as u32));
						v1269 = and_r(v1265, clt_r(v1264, splat(v231.wrapping_add(64u32) as u32)));
						v1270 = and_r(v1254, v1269);
						v1271 = any(&v1270);
						if v1271 {
							v1275 = mul_r(and_r(v1262, splat(31)), splat(64u32 as u32));
							v1277 = add_r(v1275, sub_r(v1264, splat(v231 as u32)));
							v1281 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1270, v1277), 4);
							stj_u32(v1270, v1281, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v1242 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v506 {
					v1285 = v1241.wrapping_add(1u32);
					if v506 {
						if ((v1285 < 32u32)) {
							v1241 = v1285;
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
	if v506 {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(1216) as *mut u32).write_unaligned(v231);
		(st.add(1232) as *mut bool).write_unaligned(v506);
		(st.add(1248) as *mut u32).write_unaligned(v1234);
		return 6;
	} else {
		(st.add(16) as *mut R<8>).write_unaligned(v12);
		(st.add(432) as *mut R<8>).write_unaligned(v152);
		(st.add(560) as *mut R<8>).write_unaligned(v157);
		(st.add(1216) as *mut u32).write_unaligned(v231);
		(st.add(1232) as *mut bool).write_unaligned(v506);
		(st.add(1248) as *mut u32).write_unaligned(v1234);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(223)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1234: u32;
	let mut v91: R<8>;
	let mut v14: u64;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1296: u32;
	let mut v1236: R<8>;
	let mut v1237: R<8>;
	let mut v1238: bool;
	let mut v1306: u32;
	let mut v1308: R<8>;
	let mut v1311: R<16>;
	let mut v1312: u32;
	let mut v1313: R<8>;
	let mut v1317: R<8>;
	let mut v1322: u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	v506 = (st.add(1232) as *const bool).read_unaligned();
	v1234 = (st.add(1248) as *const u32).read_unaligned();
	'b5: {
		if v506 {
			v1296 = v1234.wrapping_add(1u32);
			if v506 {
				if ((v1296 < 3u32)) {
					v1234 = v1296;
					(st.add(16) as *mut R<8>).write_unaligned(v12);
					(st.add(432) as *mut R<8>).write_unaligned(v152);
					(st.add(560) as *mut R<8>).write_unaligned(v157);
					(st.add(1216) as *mut u32).write_unaligned(v231);
					(st.add(1232) as *mut bool).write_unaligned(v506);
					(st.add(1248) as *mut u32).write_unaligned(v1234);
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
	v1236 = v157;
	v1237 = and_r(v12, v1236);
	v1238 = any(&v1237);
	if v1238 {
		if v1238 {
			v1306 = 0u32;
			'l12: loop {
				v1308 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1306 as u32));
				v1311 = add64(splat64(v14 as u64), mul64(cat_w(v1308, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
				v1312 = v1306.wrapping_mul(64u32);
				v1313 = add_r(splat(v1312 as u32), v93);
				v1317 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1237, v1313), 4);
				{ let i = words8(v1308); stj_u32(v1237, v1317, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1238 {
					v1322 = v1306.wrapping_add(1u32);
					if v1238 {
						if ((v1322 < 32u32)) {
							v1306 = v1322;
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

/// `label_parents`'s region 6 (Split(1293, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<8>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v12: R<8>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1234: u32;
	v12 = (st.add(16) as *const R<8>).read_unaligned();
	v152 = (st.add(432) as *const R<8>).read_unaligned();
	v157 = (st.add(560) as *const R<8>).read_unaligned();
	v231 = (st.add(1216) as *const u32).read_unaligned();
	v506 = (st.add(1232) as *const bool).read_unaligned();
	v1234 = (st.add(1248) as *const u32).read_unaligned();
	(st.add(16) as *mut R<8>).write_unaligned(v12);
	(st.add(432) as *mut R<8>).write_unaligned(v152);
	(st.add(560) as *mut R<8>).write_unaligned(v157);
	(st.add(1216) as *mut u32).write_unaligned(v231);
	(st.add(1232) as *mut bool).write_unaligned(v506);
	(st.add(1248) as *mut u32).write_unaligned(v1234);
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
	let mut v33: u64;
	let mut v45: u64;
	let mut v48: u32;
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
	let mut v186: R<8>;
	let mut v187: R<8>;
	let mut v188: bool;
	let mut v192: R<8>;
	let mut v197: R<8>;
	let mut v198: R<8>;
	let mut v202: R<8>;
	let mut v203: R<8>;
	let mut v204: R<8>;
	let mut v205: R<8>;
	let mut v206: R<8>;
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
	let mut v182: bool;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v217: R<8>;
	let mut v218: u64;
	let mut v219: R<8>;
	let mut v222: R<16>;
	let mut v226: R<16>;
	let mut v224: bool;
	let mut v227: R<8>;
	let mut v229: R<16>;
	let mut v230: u32;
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
	let mut v445: R<16>;
	let mut v446: R<16>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v451: R<16>;
	let mut v452: R<16>;
	let mut v453: R<16>;
	let mut v454: R<16>;
	let mut v455: R<16>;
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
		v33 = 0u64;
		v45 = 0u64;
		v48 = 0u32;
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
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (fp as u64).wrapping_add(27136);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (fp as u64).wrapping_add(29952);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v122 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	v126 = v13.wrapping_add(((((v122 & ((!63u64)))) as u64)));
	v127 = (fp as u64).wrapping_add(32768);
	v128 = v127.wrapping_add(0u64);
	v129 = v118.wrapping_add(0u64);
	core::ptr::copy((v129 as u64) as *const u8, (v128 as u64) as *mut u8, 72);
	(((v127.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v126);
	v133 = (fp as u64).wrapping_add(14592);
	core::ptr::copy((v127 as u64) as *const u8, (v133 as u64) as *mut u8, 80);
	core::ptr::copy((v133 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v140, v141, v142) = (v12, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v143 = any(&v140);
				if v143 {
					v186 = cgt_r(sub_r(v141, v142), splat(1u32 as u32));
					v187 = and_r(v140, v186);
					v188 = any(&v187);
					if v188 {
						v192 = R(core::array::from_fn(|r| vshlq_u32(add_r(v142, v141).0[r], vdupq_n_s32(-1))));
						v197 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v187, v192), 136);
						v198 = R(core::array::from_fn(|r| vshlq_u32(v197.0[r], vdupq_n_s32(-5))));
						v202 = cle_r(add_r(v198, mul_r(splat(2u32 as u32), v192)), v91);
						v203 = and_r(v187, v202);
						v204 = bic_r(v187, v202);
						v205 = bsl_r(v203, v192, v142);
						v206 = bsl_r(v204, v192, v141);
						(v140, v141, v142) = (v187, v206, v205);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v147 = add64(splat64(v13 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
				v149 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, v142, 136);
				v150 = R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-5))));
				v152 = add_r(v150, mul_r(splat(2u32 as u32), v142));
				v154 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, v142, 136);
				v155 = sub_r(v91, v152);
				v156 = cge_r(v91, v152);
				v157 = clt_r(v91, splat(v60 as u32));
				v158 = and_r(v156, v157);
				v159 = mul_r(v155, splat(32u32 as u32));
				v163 = ceq_r(and_r(v158, clt_r(v159, v154)), R([vdupq_n_u32(0); 8]));
				v164 = bic_r(v12, v163);
				v167 = cle_r(add_r(v159, splat(32u32 as u32)), v154);
				v168 = bic_r(v164, v167);
				v173 = bsl_r(v164, bsl_r(v168, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v154, v159).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v175 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, v142, 136);
				v176 = v94.wrapping_add(64u64);
				v177 = (((v176 as u64)) as *const u64).read_unaligned();
				v179 = (((v177.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ceq_r(splat(v179 as u32), v175);
				v182 = any(&v181);
				if v182 {
					v209 = (((v94 as u64)) as *const u64).read_unaligned();
					v210 = (((v176 as u64)) as *const u64).read_unaligned();
					v212 = (((v210.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v214 = v209.wrapping_sub(((v212 as u64)));
					(v217, v218) = (v181, v214);
					break 'b20;
				} else {
					(v217, v218) = (v30, v33);
					break 'b20;
				}
			}
			'b23: {
				v219 = bic_r(v12, v217);
				if ((v179 == 0u32)) {
					v222 = bsl_w(v219, splat64(0u64 as u64), splat64(v218 as u64));
					v226 = v222;
					break 'b23;
				} else {
					v224 = any(&v219);
					if v224 {
						'b31: {
							v235 = (((v176 as u64)) as *const u64).read_unaligned();
							v237 = (((v235.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v239 = ceq_r(splat(v237 as u32), v175);
							v240 = and_r(v219, v239);
							v241 = any(&v240);
							if v241 {
								v245 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v246 = (((v176 as u64)) as *const u64).read_unaligned();
								v248 = (((v246.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v251 = bsl_w(v240, splat64(v245.wrapping_sub(((v248 as u64))) as u64), splat64(v218 as u64));
								v252 = orr_r(v217, v240);
								(v255, v256) = (v252, v251);
								break 'b31;
							} else {
								(v255, v256) = (v217, splat64(v218 as u64));
								break 'b31;
							}
						}
						v257 = bic_r(v219, v255);
						if ((v237 == 0u32)) {
							v260 = bsl_w(v257, splat64(0u64 as u64), v256);
							v226 = v260;
							break 'b23;
						} else {
							v262 = any(&v257);
							if v262 {
								'b38: {
									v264 = (((v176 as u64)) as *const u64).read_unaligned();
									v266 = (((v264.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v268 = ceq_r(splat(v266 as u32), v175);
									v269 = and_r(v257, v268);
									v270 = any(&v269);
									if v270 {
										v274 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v275 = (((v176 as u64)) as *const u64).read_unaligned();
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
									v226 = v289;
									break 'b23;
								} else {
									v291 = any(&v286);
									if v291 {
										'b45: {
											v293 = (((v176 as u64)) as *const u64).read_unaligned();
											v295 = (((v293.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v297 = ceq_r(splat(v295 as u32), v175);
											v298 = and_r(v286, v297);
											v299 = any(&v298);
											if v299 {
												v303 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v304 = (((v176 as u64)) as *const u64).read_unaligned();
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
											v226 = v318;
											break 'b23;
										} else {
											v320 = any(&v315);
											if v320 {
												'b52: {
													v322 = (((v176 as u64)) as *const u64).read_unaligned();
													v324 = (((v322.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v326 = ceq_r(splat(v324 as u32), v175);
													v327 = and_r(v315, v326);
													v328 = any(&v327);
													if v328 {
														v332 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v333 = (((v176 as u64)) as *const u64).read_unaligned();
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
													v226 = v347;
													break 'b23;
												} else {
													v349 = any(&v344);
													if v349 {
														'b59: {
															v351 = (((v176 as u64)) as *const u64).read_unaligned();
															v353 = (((v351.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v355 = ceq_r(splat(v353 as u32), v175);
															v356 = and_r(v344, v355);
															v357 = any(&v356);
															if v357 {
																v361 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v362 = (((v176 as u64)) as *const u64).read_unaligned();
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
															v226 = v376;
															break 'b23;
														} else {
															v378 = any(&v373);
															if v378 {
																'b66: {
																	v380 = (((v176 as u64)) as *const u64).read_unaligned();
																	v382 = (((v380.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v384 = ceq_r(splat(v382 as u32), v175);
																	v385 = and_r(v373, v384);
																	v386 = any(&v385);
																	if v386 {
																		v390 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v391 = (((v176 as u64)) as *const u64).read_unaligned();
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
																	v226 = v405;
																	break 'b23;
																} else {
																	v407 = any(&v402);
																	if v407 {
																		'b73: {
																			v409 = (((v176 as u64)) as *const u64).read_unaligned();
																			v411 = (((v409.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v413 = ceq_r(splat(v411 as u32), v175);
																			v414 = and_r(v402, v413);
																			v415 = any(&v414);
																			if v415 {
																				v419 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v420 = (((v176 as u64)) as *const u64).read_unaligned();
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
																			v226 = v434;
																			break 'b23;
																		} else {
																			v436 = bsl_w(v431, splat64(0u64 as u64), v430);
																			v226 = v436;
																			break 'b23;
																		}
																	} else {
																		v226 = v401;
																		break 'b23;
																	}
																}
															} else {
																v226 = v372;
																break 'b23;
															}
														}
													} else {
														v226 = v343;
														break 'b23;
													}
												}
											} else {
												v226 = v314;
												break 'b23;
											}
										}
									} else {
										v226 = v285;
										break 'b23;
									}
								}
							} else {
								v226 = v256;
								break 'b23;
							}
						}
					} else {
						v226 = splat64(v218 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v227 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, v142, 136);
				v229 = add64(v226, cat_w(v227, R([vdupq_n_u32(0); 8])));
				v230 = v92.wrapping_mul(64u32);
				v232 = ceq_r(v93, splat(0u32 as u32));
				v233 = any(&v232);
				if v233 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 32]; let xs = words8(splat(0u32 as u32)); let ys = [0; 32]; let b = bits(&v232); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(1264) as *mut u32).write_unaligned(v58);
			(st.add(1280) as *mut u64).write_unaligned(v94);
			(st.add(1296) as *mut R<16>).write_unaligned(v147);
			(st.add(1552) as *mut R<8>).write_unaligned(v152);
			(st.add(1680) as *mut R<8>).write_unaligned(v157);
			(st.add(1808) as *mut R<8>).write_unaligned(v159);
			(st.add(1936) as *mut R<8>).write_unaligned(v173);
			(st.add(2064) as *mut u64).write_unaligned(v176);
			(st.add(2080) as *mut R<16>).write_unaligned(v229);
			(st.add(2336) as *mut u32).write_unaligned(v230);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(442, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v58: u32;
	let mut v94: u64;
	let mut v147: R<16>;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v159: R<8>;
	let mut v173: R<8>;
	let mut v176: u64;
	let mut v229: R<16>;
	let mut v230: u32;
	let mut v45: u64;
	let mut v48: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v32: u64;
	let mut v444: u32;
	let mut v445: R<16>;
	let mut v446: R<16>;
	let mut v447: R<8>;
	let mut v448: R<8>;
	let mut v449: R<8>;
	let mut v450: R<16>;
	let mut v451: R<16>;
	let mut v452: R<16>;
	let mut v453: R<16>;
	let mut v454: R<16>;
	let mut v455: R<16>;
	let mut v456: R<8>;
	let mut v459: R<8>;
	let mut v462: R<8>;
	let mut v463: bool;
	let mut v465: u64;
	let mut v466: u64;
	let mut v467: R<8>;
	let mut v468: u64;
	let mut v470: R<8>;
	let mut v471: R<8>;
	let mut v472: u64;
	let mut v474: R<8>;
	let mut v475: R<8>;
	let mut v476: R<8>;
	let mut v477: bool;
	let mut v480: R<8>;
	let mut v481: R<16>;
	let mut v482: R<16>;
	let mut v483: R<8>;
	let mut v484: R<8>;
	let mut v485: R<8>;
	let mut v486: R<16>;
	let mut v487: R<16>;
	let mut v488: R<16>;
	let mut v489: R<16>;
	let mut v490: R<16>;
	let mut v491: R<16>;
	let mut v501: R<16>;
	let mut v502: R<16>;
	let mut v507: R<16>;
	let mut v504: R<16>;
	let mut v505: R<16>;
	let mut v492: u32;
	let mut v498: u32;
	let mut v508: R<16>;
	let mut v509: R<8>;
	let mut v512: R<8>;
	let mut v513: R<8>;
	let mut v514: R<8>;
	let mut v515: R<8>;
	let mut v518: R<8>;
	let mut v519: R<8>;
	let mut v520: R<8>;
	let mut v522: R<8>;
	let mut v523: R<8>;
	let mut v525: R<8>;
	let mut v526: R<8>;
	let mut v527: R<8>;
	let mut v529: R<8>;
	let mut v530: R<8>;
	let mut v531: R<8>;
	let mut v533: R<8>;
	let mut v538: R<8>;
	let mut v539: R<8>;
	let mut v540: bool;
	let mut v736: u32;
	let mut v543: R<8>;
	let mut v544: R<8>;
	let mut v546: R<8>;
	let mut v547: R<8>;
	let mut v548: R<8>;
	let mut v549: bool;
	let mut v554: R<16>;
	let mut v560: bool;
	let mut v562: u64;
	let mut v564: R<8>;
	let mut v565: R<8>;
	let mut v566: u64;
	let mut v567: R<16>;
	let mut v568: R<8>;
	let mut v569: bool;
	let mut v572: R<8>;
	let mut v573: u64;
	let mut v575: R<8>;
	let mut v576: R<8>;
	let mut v577: u64;
	let mut v579: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: bool;
	let mut v585: R<16>;
	let mut v586: R<16>;
	let mut v587: R<16>;
	let mut v589: R<16>;
	let mut v590: R<16>;
	let mut v595: R<16>;
	let mut v592: R<16>;
	let mut v593: R<16>;
	let mut v639: R<8>;
	let mut v640: R<16>;
	let mut v641: R<16>;
	let mut v642: R<16>;
	let mut v643: R<16>;
	let mut v596: R<16>;
	let mut v599: R<8>;
	let mut v600: R<8>;
	let mut v602: R<16>;
	let mut v603: R<8>;
	let mut v604: R<8>;
	let mut v605: bool;
	let mut v644: bool;
	let mut v608: R<8>;
	let mut v611: R<8>;
	let mut v612: R<8>;
	let mut v613: R<16>;
	let mut v614: R<8>;
	let mut v615: R<8>;
	let mut v616: bool;
	let mut v649: u64;
	let mut v652: R<8>;
	let mut v653: R<8>;
	let mut v654: bool;
	let mut v619: R<8>;
	let mut v622: R<8>;
	let mut v623: R<8>;
	let mut v624: R<16>;
	let mut v625: R<16>;
	let mut v626: R<8>;
	let mut v627: R<8>;
	let mut v629: R<8>;
	let mut v630: R<8>;
	let mut v631: R<16>;
	let mut v632: R<8>;
	let mut v633: R<8>;
	let mut v636: R<16>;
	let mut v657: R<8>;
	let mut v659: R<8>;
	let mut v660: R<8>;
	let mut v661: R<16>;
	let mut v662: R<8>;
	let mut v663: bool;
	let mut v647: R<8>;
	let mut v666: R<8>;
	let mut v667: u64;
	let mut v669: R<8>;
	let mut v670: R<8>;
	let mut v671: u64;
	let mut v673: R<8>;
	let mut v674: R<8>;
	let mut v675: R<8>;
	let mut v676: bool;
	let mut v679: R<16>;
	let mut v680: R<16>;
	let mut v681: R<16>;
	let mut v684: R<16>;
	let mut v685: R<16>;
	let mut v690: R<16>;
	let mut v687: R<16>;
	let mut v688: R<16>;
	let mut v682: R<16>;
	let mut v691: R<16>;
	let mut v694: R<8>;
	let mut v695: R<8>;
	let mut v697: R<16>;
	let mut v698: R<8>;
	let mut v699: R<8>;
	let mut v700: bool;
	let mut v703: R<8>;
	let mut v706: R<8>;
	let mut v707: R<8>;
	let mut v708: R<16>;
	let mut v709: R<8>;
	let mut v710: R<8>;
	let mut v711: bool;
	let mut v714: R<8>;
	let mut v717: R<8>;
	let mut v718: R<8>;
	let mut v719: R<16>;
	let mut v720: R<16>;
	let mut v721: R<8>;
	let mut v722: R<8>;
	let mut v724: R<8>;
	let mut v725: R<8>;
	let mut v726: R<16>;
	let mut v727: R<8>;
	let mut v728: R<8>;
	let mut v730: R<16>;
	v45 = 0u64;
	v48 = 0u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v58 = (st.add(1264) as *const u32).read_unaligned();
	v94 = (st.add(1280) as *const u64).read_unaligned();
	v147 = (st.add(1296) as *const R<16>).read_unaligned();
	v152 = (st.add(1552) as *const R<8>).read_unaligned();
	v157 = (st.add(1680) as *const R<8>).read_unaligned();
	v159 = (st.add(1808) as *const R<8>).read_unaligned();
	v173 = (st.add(1936) as *const R<8>).read_unaligned();
	v176 = (st.add(2064) as *const u64).read_unaligned();
	v229 = (st.add(2080) as *const R<16>).read_unaligned();
	v230 = (st.add(2336) as *const u32).read_unaligned();
	(v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (0u32, splat64(v45 as u64), splat64(v45 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64));
	'l1: loop {
		'b6: {
			v456 = add_r(v159, splat(v444 as u32));
			v459 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((v444 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v462 = and_r(v459, cgt_r(v456, splat(0u32 as u32)));
			v463 = any(&v462);
			if v463 {
				'b7: {
					v465 = v94.wrapping_add(72u64);
					v466 = (((v465 as u64)) as *const u64).read_unaligned();
					v467 = sub_r(v456, splat(1u32 as u32));
					v468 = (l64(v229)[first(&v462) & 31] as u64);
					v470 = eq64(v229, splat64(v468 as u64));
					v471 = bic_r(v462, v470);
					v472 = (l64(v147)[first(&v462) & 31] as u64);
					v474 = eq64(v147, splat64(v472 as u64));
					v475 = bic_r(v462, v474);
					v476 = orr_r(v471, v475);
					v477 = any(&v476);
					if v477 {
						v501 = b1_clif_f16_get(cx, fp.wrapping_add(44032), v462[0], v462[1], v462[2], v462[3], v462[4], v462[5], v462[6], v462[7], v229[0], v229[1], v229[2], v229[3], v229[4], v229[5], v229[6], v229[7], v229[8], v229[9], v229[10], v229[11], v229[12], v229[13], v229[14], v229[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v466, 0u32, v467[0], v467[1], v467[2], v467[3], v467[4], v467[5], v467[6], v467[7]);
						v502 = bsl_w(v462, v501, v445);
						v507 = v502;
						break 'b7;
					} else {
						v504 = b2_clif_f16_get(cx, fp.wrapping_add(44032), v462[0], v462[1], v462[2], v462[3], v462[4], v462[5], v462[6], v462[7], v468, v472, v466, 0u32, v467[0], v467[1], v467[2], v467[3], v467[4], v467[5], v467[6], v467[7]);
						v505 = bsl_w(v462, v504, v445);
						v507 = v505;
						break 'b7;
					}
				}
				v508 = bsl_w(v462, v507, v446);
				v509 = lo::<8, 16>(v508);
				v512 = ceq_r(and_r(v509, splat(1u32 as u32)), splat(0u32 as u32));
				v513 = and_r(v462, v512);
				v514 = bic_r(v462, v512);
				v515 = bsl_r(v513, v467, v447);
				v518 = cne_r(and_r(v509, splat(2u32 as u32)), splat(0u32 as u32));
				v519 = and_r(v514, v518);
				v520 = bic_r(v514, v518);
				v522 = sub_r(v456, R(core::array::from_fn(|r| vshlq_u32(v509.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v523 = bsl_r(v519, v522, v448);
				v525 = bsl_r(v520, orr_r(splat(2147483648u32 as u32), v522), v523);
				v526 = bsl_r(v514, v525, v515);
				v527 = bsl_r(v462, v526, splat(4294967295u32 as u32));
				v529 = cne_r(and_r(v527, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v530 = v529;
				v531 = and_r(v462, v530);
				v533 = and_r(v527, splat(((!2147483648u32)) as u32));
				v538 = and_r(v529, clt_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-5))))), splat(v230 as u32)));
				v539 = and_r(v462, v538);
				v540 = any(&v539);
				if v540 {
					'b14: {
						v543 = { let b = bits(&v539); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs8(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v544 = bsl_r(v539, v543, v449);
						v546 = clt_r(v544, splat(256u32 as u32));
						v547 = and_r(v539, v546);
						v548 = bic_r(v539, v546);
						v549 = any(&v547);
						if v549 {
							v554 = add64(splat64(v32 as u64), mul64(cat_w(v544, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							{ let i = words8(v544); stj_u32(v547, add_r(mul_r(v93, splat(32u32 as u32)), splat(v444 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v560 = any(&v548);
					if v560 {
						'b21: {
							v562 = (((v465 as u64)) as *const u64).read_unaligned();
							v564 = ceq_r(v533, splat(0u32 as u32));
							v565 = and_r(v548, v564);
							v566 = (4294967295u32 as u64);
							v567 = bsl_w(v565, splat64(v566 as u64), v450);
							v568 = bic_r(v548, v565);
							v569 = any(&v568);
							if v569 {
								'b22: {
									v572 = sub_r(v533, splat(1u32 as u32));
									v573 = (l64(v229)[first(&v568) & 31] as u64);
									v575 = eq64(v229, splat64(v573 as u64));
									v576 = bic_r(v568, v575);
									v577 = (l64(v147)[first(&v568) & 31] as u64);
									v579 = eq64(v147, splat64(v577 as u64));
									v580 = bic_r(v568, v579);
									v581 = orr_r(v576, v580);
									v582 = any(&v581);
									if v582 {
										v589 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v568[0], v568[1], v568[2], v568[3], v568[4], v568[5], v568[6], v568[7], v229[0], v229[1], v229[2], v229[3], v229[4], v229[5], v229[6], v229[7], v229[8], v229[9], v229[10], v229[11], v229[12], v229[13], v229[14], v229[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v562, 0u32, v572[0], v572[1], v572[2], v572[3], v572[4], v572[5], v572[6], v572[7]);
										v590 = bsl_w(v568, v589, v451);
										v595 = v590;
										break 'b22;
									} else {
										v592 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v568[0], v568[1], v568[2], v568[3], v568[4], v568[5], v568[6], v568[7], v573, v577, v562, 0u32, v572[0], v572[1], v572[2], v572[3], v572[4], v572[5], v572[6], v572[7]);
										v593 = bsl_w(v568, v592, v451);
										v595 = v593;
										break 'b22;
									}
								}
								v596 = bsl_w(v568, v595, v452);
								v599 = eq64(and_r(v596, splat64(1u64 as u64)), splat64(0u64 as u64));
								v600 = and_r(v568, v599);
								v602 = bsl_w(v600, cat_w(v572, R([vdupq_n_u32(0); 8])), v567);
								v603 = orr_r(v565, v600);
								v604 = bic_r(v568, v603);
								v605 = any(&v604);
								if v605 {
									v608 = lo::<8, 16>(shr64(v596, (2u64 as u32) % 64));
									v611 = cge_r(sub_r(v608, splat(1u32 as u32)), v533);
									v612 = and_r(v604, v611);
									v613 = bsl_w(v612, splat64(v566 as u64), v602);
									v614 = orr_r(v603, v612);
									v615 = bic_r(v604, v614);
									v616 = any(&v615);
									if v616 {
										v619 = sub_r(v533, v608);
										v622 = ne64(and_r(v596, splat64(2u64 as u64)), splat64(0u64 as u64));
										v623 = and_r(v615, v622);
										v624 = cat_w(v619, R([vdupq_n_u32(0); 8]));
										v625 = bsl_w(v623, v624, v613);
										v626 = orr_r(v614, v623);
										v627 = bic_r(v615, v626);
										v629 = ceq_r(v619, splat(0u32 as u32));
										v630 = and_r(v627, v629);
										v631 = bsl_w(v630, splat64(v566 as u64), v625);
										v632 = orr_r(v626, v630);
										v633 = bic_r(v627, v632);
										v636 = bsl_w(v633, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v624), v631);
										(v585, v586, v587) = (v636, v595, v596);
										break 'b21;
									} else {
										(v585, v586, v587) = (v613, v595, v596);
										break 'b21;
									}
								} else {
									(v585, v586, v587) = (v602, v595, v596);
									break 'b21;
								}
							} else {
								(v585, v586, v587) = (v567, v451, v452);
								break 'b21;
							}
						}
						(v639, v640, v641, v642, v643) = (v548, v585, v453, v454, v455);
						'l23: loop {
							'b32: {
								v644 = any(&v639);
								if v644 {
									v649 = 1u64.wrapping_shl(32u64 as u32);
									v652 = ne64(and_r(v640, splat64(v649 as u64)), splat64(0u64 as u64));
									v653 = and_r(v639, v652);
									v654 = any(&v653);
									if v654 {
										'b37: {
											v657 = lo::<8, 16>(v640);
											v659 = ceq_r(v657, splat(0u32 as u32));
											v660 = and_r(v653, v659);
											v661 = bsl_w(v660, splat64(v566 as u64), v641);
											v662 = bic_r(v653, v660);
											v663 = any(&v662);
											if v663 {
												'b38: {
													v666 = sub_r(v657, splat(1u32 as u32));
													v667 = (l64(v229)[first(&v662) & 31] as u64);
													v669 = eq64(v229, splat64(v667 as u64));
													v670 = bic_r(v662, v669);
													v671 = (l64(v147)[first(&v662) & 31] as u64);
													v673 = eq64(v147, splat64(v671 as u64));
													v674 = bic_r(v662, v673);
													v675 = orr_r(v670, v674);
													v676 = any(&v675);
													if v676 {
														v684 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v662[0], v662[1], v662[2], v662[3], v662[4], v662[5], v662[6], v662[7], v229[0], v229[1], v229[2], v229[3], v229[4], v229[5], v229[6], v229[7], v229[8], v229[9], v229[10], v229[11], v229[12], v229[13], v229[14], v229[15], v147[0], v147[1], v147[2], v147[3], v147[4], v147[5], v147[6], v147[7], v147[8], v147[9], v147[10], v147[11], v147[12], v147[13], v147[14], v147[15], v562, 0u32, v666[0], v666[1], v666[2], v666[3], v666[4], v666[5], v666[6], v666[7]);
														v685 = bsl_w(v662, v684, v642);
														v690 = v685;
														break 'b38;
													} else {
														v687 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v662[0], v662[1], v662[2], v662[3], v662[4], v662[5], v662[6], v662[7], v667, v671, v562, 0u32, v666[0], v666[1], v666[2], v666[3], v666[4], v666[5], v666[6], v666[7]);
														v688 = bsl_w(v662, v687, v642);
														v690 = v688;
														break 'b38;
													}
												}
												v691 = bsl_w(v662, v690, v643);
												v694 = eq64(and_r(v691, splat64(1u64 as u64)), splat64(0u64 as u64));
												v695 = and_r(v662, v694);
												v697 = bsl_w(v695, cat_w(v666, R([vdupq_n_u32(0); 8])), v661);
												v698 = orr_r(v660, v695);
												v699 = bic_r(v662, v698);
												v700 = any(&v699);
												if v700 {
													v703 = lo::<8, 16>(shr64(v691, (2u64 as u32) % 64));
													v706 = cge_r(sub_r(v703, splat(1u32 as u32)), v657);
													v707 = and_r(v699, v706);
													v708 = bsl_w(v707, splat64(v566 as u64), v697);
													v709 = orr_r(v698, v707);
													v710 = bic_r(v699, v709);
													v711 = any(&v710);
													if v711 {
														v714 = sub_r(v657, v703);
														v717 = ne64(and_r(v691, splat64(2u64 as u64)), splat64(0u64 as u64));
														v718 = and_r(v710, v717);
														v719 = cat_w(v714, R([vdupq_n_u32(0); 8]));
														v720 = bsl_w(v718, v719, v708);
														v721 = orr_r(v709, v718);
														v722 = bic_r(v710, v721);
														v724 = ceq_r(v714, splat(0u32 as u32));
														v725 = and_r(v722, v724);
														v726 = bsl_w(v725, splat64(v566 as u64), v720);
														v727 = orr_r(v721, v725);
														v728 = bic_r(v722, v727);
														v730 = bsl_w(v728, orr_r(splat64(v649 as u64), v719), v726);
														(v679, v680, v681) = (v730, v690, v691);
														break 'b37;
													} else {
														(v679, v680, v681) = (v708, v690, v691);
														break 'b37;
													}
												} else {
													(v679, v680, v681) = (v697, v690, v691);
													break 'b37;
												}
											} else {
												(v679, v680, v681) = (v661, v642, v643);
												break 'b37;
											}
										}
										v682 = bsl_w(v653, v679, v640);
										(v639, v640, v641, v642, v643) = (v653, v682, v679, v680, v681);
										continue 'l23;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v647 = bsl_r(v548, (lo::<8, 16>(v640)), v527);
							(v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v647, v507, v508, v526, v525, v544, v585, v586, v587, v641, v642, v643);
							break 'b6;
						}
					} else {
						(v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v527, v507, v508, v526, v525, v544, v450, v451, v452, v453, v454, v455);
						break 'b6;
					}
				} else {
					(v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v527, v507, v508, v526, v525, v449, v450, v451, v452, v453, v454, v455);
					break 'b6;
				}
			} else {
				(v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491) = (splat(4294967295u32 as u32), v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455);
				break 'b6;
			}
		}
		v492 = v444.wrapping_mul(64u32);
		{ let v: R<8> = v480; for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v492 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
		v498 = v444.wrapping_add(1u32);
		if ((v498 < 32u32)) {
			(v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v498, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491);
			continue 'l1;
		} else {
			(st.add(1264) as *mut u32).write_unaligned(v58);
			(st.add(1280) as *mut u64).write_unaligned(v94);
			(st.add(1552) as *mut R<8>).write_unaligned(v152);
			(st.add(1680) as *mut R<8>).write_unaligned(v157);
			(st.add(2064) as *mut u64).write_unaligned(v176);
			(st.add(2336) as *mut u32).write_unaligned(v230);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(734, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v58: u32;
	let mut v94: u64;
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v176: u64;
	let mut v230: u32;
	let mut v32: u64;
	let mut v12: R<8>;
	let mut v93: R<8>;
	let mut v33: u64;
	let mut v45: u64;
	let mut v48: u32;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<8>;
	let mut v736: u32;
	let mut v741: u32;
	let mut v743: R<8>;
	let mut v744: R<8>;
	let mut v745: R<16>;
	let mut v746: R<16>;
	let mut v747: R<16>;
	let mut v748: R<16>;
	let mut v749: R<16>;
	let mut v750: R<16>;
	let mut v751: R<16>;
	let mut v752: R<16>;
	let mut v753: R<8>;
	let mut v754: bool;
	let mut v759: R<8>;
	let mut v760: R<8>;
	let mut v761: bool;
	let mut v767: R<8>;
	let mut v768: R<8>;
	let mut v769: R<8>;
	let mut v772: R<8>;
	let mut v773: R<8>;
	let mut v774: R<8>;
	let mut v1225: u32;
	let mut v775: bool;
	let mut v798: R<8>;
	let mut v799: R<8>;
	let mut v800: bool;
	let mut v804: R<8>;
	let mut v809: R<8>;
	let mut v810: R<8>;
	let mut v814: R<8>;
	let mut v815: R<8>;
	let mut v816: R<8>;
	let mut v817: R<8>;
	let mut v818: R<8>;
	let mut v779: R<16>;
	let mut v782: R<8>;
	let mut v785: R<16>;
	let mut v787: R<8>;
	let mut v788: u64;
	let mut v790: u32;
	let mut v792: R<8>;
	let mut v793: R<8>;
	let mut v794: bool;
	let mut v821: u64;
	let mut v822: u64;
	let mut v824: u32;
	let mut v827: R<16>;
	let mut v830: R<8>;
	let mut v831: R<16>;
	let mut v832: R<8>;
	let mut v835: R<16>;
	let mut v839: R<16>;
	let mut v837: bool;
	let mut v840: R<8>;
	let mut v843: R<16>;
	let mut v845: u64;
	let mut v846: R<8>;
	let mut v848: R<8>;
	let mut v850: R<8>;
	let mut v851: R<8>;
	let mut v852: u64;
	let mut v853: R<16>;
	let mut v854: R<8>;
	let mut v855: bool;
	let mut v857: u64;
	let mut v859: u32;
	let mut v861: R<8>;
	let mut v862: R<8>;
	let mut v863: bool;
	let mut v1060: R<8>;
	let mut v1061: u64;
	let mut v1063: R<8>;
	let mut v1064: R<8>;
	let mut v1065: u64;
	let mut v1067: R<8>;
	let mut v1068: R<8>;
	let mut v1069: R<8>;
	let mut v1070: bool;
	let mut v1073: R<16>;
	let mut v1074: R<16>;
	let mut v1075: R<16>;
	let mut v867: u64;
	let mut v868: u64;
	let mut v870: u32;
	let mut v873: R<16>;
	let mut v874: R<8>;
	let mut v877: R<8>;
	let mut v878: R<16>;
	let mut v1077: R<16>;
	let mut v1078: R<16>;
	let mut v1083: R<16>;
	let mut v1080: R<16>;
	let mut v1081: R<16>;
	let mut v1127: R<8>;
	let mut v1128: R<16>;
	let mut v1129: R<16>;
	let mut v1130: R<16>;
	let mut v1131: R<16>;
	let mut v879: R<8>;
	let mut v1084: R<16>;
	let mut v1087: R<8>;
	let mut v1088: R<8>;
	let mut v1090: R<16>;
	let mut v1091: R<8>;
	let mut v1092: R<8>;
	let mut v1093: bool;
	let mut v1132: bool;
	let mut v882: R<16>;
	let mut v884: bool;
	let mut v1096: R<8>;
	let mut v1099: R<8>;
	let mut v1100: R<8>;
	let mut v1101: R<16>;
	let mut v1102: R<8>;
	let mut v1103: R<8>;
	let mut v1104: bool;
	let mut v1138: u64;
	let mut v1141: R<8>;
	let mut v1142: R<8>;
	let mut v1143: bool;
	let mut v886: u64;
	let mut v888: u32;
	let mut v890: R<8>;
	let mut v891: R<8>;
	let mut v892: bool;
	let mut v1107: R<8>;
	let mut v1110: R<8>;
	let mut v1111: R<8>;
	let mut v1112: R<16>;
	let mut v1113: R<16>;
	let mut v1114: R<8>;
	let mut v1115: R<8>;
	let mut v1117: R<8>;
	let mut v1118: R<8>;
	let mut v1119: R<16>;
	let mut v1120: R<8>;
	let mut v1121: R<8>;
	let mut v1124: R<16>;
	let mut v1146: R<8>;
	let mut v1148: R<8>;
	let mut v1149: R<8>;
	let mut v1150: R<16>;
	let mut v1151: R<8>;
	let mut v1152: bool;
	let mut v1135: R<8>;
	let mut v896: u64;
	let mut v897: u64;
	let mut v899: u32;
	let mut v902: R<16>;
	let mut v903: R<8>;
	let mut v906: R<8>;
	let mut v907: R<16>;
	let mut v1155: R<8>;
	let mut v1156: u64;
	let mut v1158: R<8>;
	let mut v1159: R<8>;
	let mut v1160: u64;
	let mut v1162: R<8>;
	let mut v1163: R<8>;
	let mut v1164: R<8>;
	let mut v1165: bool;
	let mut v1168: R<16>;
	let mut v1169: R<16>;
	let mut v1170: R<16>;
	let mut v1222: R<8>;
	let mut v908: R<8>;
	let mut v1173: R<16>;
	let mut v1174: R<16>;
	let mut v1179: R<16>;
	let mut v1176: R<16>;
	let mut v1177: R<16>;
	let mut v1171: R<16>;
	let mut v911: R<16>;
	let mut v913: bool;
	let mut v1180: R<16>;
	let mut v1183: R<8>;
	let mut v1184: R<8>;
	let mut v1186: R<16>;
	let mut v1187: R<8>;
	let mut v1188: R<8>;
	let mut v1189: bool;
	let mut v915: u64;
	let mut v917: u32;
	let mut v919: R<8>;
	let mut v920: R<8>;
	let mut v921: bool;
	let mut v1192: R<8>;
	let mut v1195: R<8>;
	let mut v1196: R<8>;
	let mut v1197: R<16>;
	let mut v1198: R<8>;
	let mut v1199: R<8>;
	let mut v1200: bool;
	let mut v925: u64;
	let mut v926: u64;
	let mut v928: u32;
	let mut v931: R<16>;
	let mut v932: R<8>;
	let mut v935: R<8>;
	let mut v936: R<16>;
	let mut v1203: R<8>;
	let mut v1206: R<8>;
	let mut v1207: R<8>;
	let mut v1208: R<16>;
	let mut v1209: R<16>;
	let mut v1210: R<8>;
	let mut v1211: R<8>;
	let mut v1213: R<8>;
	let mut v1214: R<8>;
	let mut v1215: R<16>;
	let mut v1216: R<8>;
	let mut v1217: R<8>;
	let mut v1219: R<16>;
	let mut v937: R<8>;
	let mut v940: R<16>;
	let mut v942: bool;
	let mut v944: u64;
	let mut v946: u32;
	let mut v948: R<8>;
	let mut v949: R<8>;
	let mut v950: bool;
	let mut v954: u64;
	let mut v955: u64;
	let mut v957: u32;
	let mut v960: R<16>;
	let mut v961: R<8>;
	let mut v964: R<8>;
	let mut v965: R<16>;
	let mut v966: R<8>;
	let mut v969: R<16>;
	let mut v971: bool;
	let mut v973: u64;
	let mut v975: u32;
	let mut v977: R<8>;
	let mut v978: R<8>;
	let mut v979: bool;
	let mut v983: u64;
	let mut v984: u64;
	let mut v986: u32;
	let mut v989: R<16>;
	let mut v990: R<8>;
	let mut v993: R<8>;
	let mut v994: R<16>;
	let mut v995: R<8>;
	let mut v998: R<16>;
	let mut v1000: bool;
	let mut v1002: u64;
	let mut v1004: u32;
	let mut v1006: R<8>;
	let mut v1007: R<8>;
	let mut v1008: bool;
	let mut v1012: u64;
	let mut v1013: u64;
	let mut v1015: u32;
	let mut v1018: R<16>;
	let mut v1019: R<8>;
	let mut v1022: R<8>;
	let mut v1023: R<16>;
	let mut v1024: R<8>;
	let mut v1027: R<16>;
	let mut v1029: bool;
	let mut v1031: u64;
	let mut v1033: u32;
	let mut v1035: R<8>;
	let mut v1036: R<8>;
	let mut v1037: bool;
	let mut v1041: u64;
	let mut v1042: u64;
	let mut v1044: u32;
	let mut v1047: R<16>;
	let mut v1048: R<8>;
	let mut v1051: R<8>;
	let mut v1052: R<16>;
	let mut v1053: R<8>;
	let mut v1056: R<16>;
	let mut v1058: R<16>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v93 = iota(cx.lid0);
	v33 = 0u64;
	v45 = 0u64;
	v48 = 0u32;
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 8]);
	v58 = (st.add(1264) as *const u32).read_unaligned();
	v94 = (st.add(1280) as *const u64).read_unaligned();
	v152 = (st.add(1552) as *const R<8>).read_unaligned();
	v157 = (st.add(1680) as *const R<8>).read_unaligned();
	v176 = (st.add(2064) as *const u64).read_unaligned();
	v230 = (st.add(2336) as *const u32).read_unaligned();
	'b3: {
		v736 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v736 < 256u32)) {
			v741 = v736;
			break 'b3;
		} else {
			v741 = 256u32;
			break 'b3;
		}
	}
	(v743, v744, v745, v746, v747, v748, v749, v750, v751, v752, v753) = (v12, v93, splat64(v33 as u64), splat64(v33 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat(v48 as u32));
	'l4: loop {
		'b9: {
			v754 = any(&v743);
			if v754 {
				v759 = clt_r(v744, splat(v741 as u32));
				v760 = and_r(v743, v759);
				v761 = any(&v760);
				if v761 {
					v767 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v760, v744), 4);
					v768 = R(core::array::from_fn(|r| vshlq_u32(v767.0[r], vdupq_n_s32(-5))));
					v769 = add_r(splat(v230 as u32), v768);
					(v772, v773, v774) = (v760, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v775 = any(&v772);
							if v775 {
								v798 = cgt_r(sub_r(v773, v774), splat(1u32 as u32));
								v799 = and_r(v772, v798);
								v800 = any(&v799);
								if v800 {
									v804 = R(core::array::from_fn(|r| vshlq_u32(add_r(v774, v773).0[r], vdupq_n_s32(-1))));
									v809 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v799, v804), 136);
									v810 = R(core::array::from_fn(|r| vshlq_u32(v809.0[r], vdupq_n_s32(-5))));
									v814 = cle_r(add_r(v810, mul_r(splat(2u32 as u32), v804)), v769);
									v815 = and_r(v799, v814);
									v816 = bic_r(v799, v814);
									v817 = bsl_r(v815, v804, v774);
									v818 = bsl_r(v816, v804, v773);
									(v772, v773, v774) = (v799, v818, v817);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v779 = add64(splat64(v13 as u64), mul64(cat_w(v774, R([vdupq_n_u32(0); 8])), splat64(136u64 as u64)));
							v782 = add_r(mul_r(and_r(v767, splat(31)), splat(64u32 as u32)), v768);
							v785 = add64(splat64(v31 as u64), mul64(cat_w(v782, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
							v787 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v760, v774), 136);
							v788 = (((v176 as u64)) as *const u64).read_unaligned();
							v790 = (((v788.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v792 = ceq_r(splat(v790 as u32), v787);
							v793 = and_r(v760, v792);
							v794 = any(&v793);
							if v794 {
								v821 = (((v94 as u64)) as *const u64).read_unaligned();
								v822 = (((v176 as u64)) as *const u64).read_unaligned();
								v824 = (((v822.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v827 = bsl_w(v793, splat64(v821.wrapping_sub(((v824 as u64))) as u64), v745);
								(v830, v831) = (v793, v827);
								break 'b18;
							} else {
								(v830, v831) = (v30, v745);
								break 'b18;
							}
						}
						'b21: {
							v832 = bic_r(v760, v830);
							if ((v790 == 0u32)) {
								v835 = bsl_w(v832, splat64(0u64 as u64), v831);
								v839 = v835;
								break 'b21;
							} else {
								v837 = any(&v832);
								if v837 {
									'b31: {
										v857 = (((v176 as u64)) as *const u64).read_unaligned();
										v859 = (((v857.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v861 = ceq_r(splat(v859 as u32), v787);
										v862 = and_r(v832, v861);
										v863 = any(&v862);
										if v863 {
											v867 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v868 = (((v176 as u64)) as *const u64).read_unaligned();
											v870 = (((v868.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v873 = bsl_w(v862, splat64(v867.wrapping_sub(((v870 as u64))) as u64), v831);
											v874 = orr_r(v830, v862);
											(v877, v878) = (v874, v873);
											break 'b31;
										} else {
											(v877, v878) = (v830, v831);
											break 'b31;
										}
									}
									v879 = bic_r(v832, v877);
									if ((v859 == 0u32)) {
										v882 = bsl_w(v879, splat64(0u64 as u64), v878);
										v839 = v882;
										break 'b21;
									} else {
										v884 = any(&v879);
										if v884 {
											'b53: {
												v886 = (((v176 as u64)) as *const u64).read_unaligned();
												v888 = (((v886.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v890 = ceq_r(splat(v888 as u32), v787);
												v891 = and_r(v879, v890);
												v892 = any(&v891);
												if v892 {
													v896 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v897 = (((v176 as u64)) as *const u64).read_unaligned();
													v899 = (((v897.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v902 = bsl_w(v891, splat64(v896.wrapping_sub(((v899 as u64))) as u64), v878);
													v903 = orr_r(v877, v891);
													(v906, v907) = (v903, v902);
													break 'b53;
												} else {
													(v906, v907) = (v877, v878);
													break 'b53;
												}
											}
											v908 = bic_r(v879, v906);
											if ((v888 == 0u32)) {
												v911 = bsl_w(v908, splat64(0u64 as u64), v907);
												v839 = v911;
												break 'b21;
											} else {
												v913 = any(&v908);
												if v913 {
													'b68: {
														v915 = (((v176 as u64)) as *const u64).read_unaligned();
														v917 = (((v915.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v919 = ceq_r(splat(v917 as u32), v787);
														v920 = and_r(v908, v919);
														v921 = any(&v920);
														if v921 {
															v925 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v926 = (((v176 as u64)) as *const u64).read_unaligned();
															v928 = (((v926.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v931 = bsl_w(v920, splat64(v925.wrapping_sub(((v928 as u64))) as u64), v907);
															v932 = orr_r(v906, v920);
															(v935, v936) = (v932, v931);
															break 'b68;
														} else {
															(v935, v936) = (v906, v907);
															break 'b68;
														}
													}
													v937 = bic_r(v908, v935);
													if ((v917 == 0u32)) {
														v940 = bsl_w(v937, splat64(0u64 as u64), v936);
														v839 = v940;
														break 'b21;
													} else {
														v942 = any(&v937);
														if v942 {
															'b75: {
																v944 = (((v176 as u64)) as *const u64).read_unaligned();
																v946 = (((v944.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v948 = ceq_r(splat(v946 as u32), v787);
																v949 = and_r(v937, v948);
																v950 = any(&v949);
																if v950 {
																	v954 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v955 = (((v176 as u64)) as *const u64).read_unaligned();
																	v957 = (((v955.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v960 = bsl_w(v949, splat64(v954.wrapping_sub(((v957 as u64))) as u64), v936);
																	v961 = orr_r(v935, v949);
																	(v964, v965) = (v961, v960);
																	break 'b75;
																} else {
																	(v964, v965) = (v935, v936);
																	break 'b75;
																}
															}
															v966 = bic_r(v937, v964);
															if ((v946 == 0u32)) {
																v969 = bsl_w(v966, splat64(0u64 as u64), v965);
																v839 = v969;
																break 'b21;
															} else {
																v971 = any(&v966);
																if v971 {
																	'b82: {
																		v973 = (((v176 as u64)) as *const u64).read_unaligned();
																		v975 = (((v973.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v977 = ceq_r(splat(v975 as u32), v787);
																		v978 = and_r(v966, v977);
																		v979 = any(&v978);
																		if v979 {
																			v983 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v984 = (((v176 as u64)) as *const u64).read_unaligned();
																			v986 = (((v984.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v989 = bsl_w(v978, splat64(v983.wrapping_sub(((v986 as u64))) as u64), v965);
																			v990 = orr_r(v964, v978);
																			(v993, v994) = (v990, v989);
																			break 'b82;
																		} else {
																			(v993, v994) = (v964, v965);
																			break 'b82;
																		}
																	}
																	v995 = bic_r(v966, v993);
																	if ((v975 == 0u32)) {
																		v998 = bsl_w(v995, splat64(0u64 as u64), v994);
																		v839 = v998;
																		break 'b21;
																	} else {
																		v1000 = any(&v995);
																		if v1000 {
																			'b89: {
																				v1002 = (((v176 as u64)) as *const u64).read_unaligned();
																				v1004 = (((v1002.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1006 = ceq_r(splat(v1004 as u32), v787);
																				v1007 = and_r(v995, v1006);
																				v1008 = any(&v1007);
																				if v1008 {
																					v1012 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1013 = (((v176 as u64)) as *const u64).read_unaligned();
																					v1015 = (((v1013.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1018 = bsl_w(v1007, splat64(v1012.wrapping_sub(((v1015 as u64))) as u64), v994);
																					v1019 = orr_r(v993, v1007);
																					(v1022, v1023) = (v1019, v1018);
																					break 'b89;
																				} else {
																					(v1022, v1023) = (v993, v994);
																					break 'b89;
																				}
																			}
																			v1024 = bic_r(v995, v1022);
																			if ((v1004 == 0u32)) {
																				v1027 = bsl_w(v1024, splat64(0u64 as u64), v1023);
																				v839 = v1027;
																				break 'b21;
																			} else {
																				v1029 = any(&v1024);
																				if v1029 {
																					'b96: {
																						v1031 = (((v176 as u64)) as *const u64).read_unaligned();
																						v1033 = (((v1031.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1035 = ceq_r(splat(v1033 as u32), v787);
																						v1036 = and_r(v1024, v1035);
																						v1037 = any(&v1036);
																						if v1037 {
																							v1041 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1042 = (((v176 as u64)) as *const u64).read_unaligned();
																							v1044 = (((v1042.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1047 = bsl_w(v1036, splat64(v1041.wrapping_sub(((v1044 as u64))) as u64), v1023);
																							v1048 = orr_r(v1022, v1036);
																							(v1051, v1052) = (v1048, v1047);
																							break 'b96;
																						} else {
																							(v1051, v1052) = (v1022, v1023);
																							break 'b96;
																						}
																					}
																					v1053 = bic_r(v1024, v1051);
																					if ((v1033 == 0u32)) {
																						v1056 = bsl_w(v1053, splat64(0u64 as u64), v1052);
																						v839 = v1056;
																						break 'b21;
																					} else {
																						v1058 = bsl_w(v1053, splat64(0u64 as u64), v1052);
																						v839 = v1058;
																						break 'b21;
																					}
																				} else {
																					v839 = v1023;
																					break 'b21;
																				}
																			}
																		} else {
																			v839 = v994;
																			break 'b21;
																		}
																	}
																} else {
																	v839 = v965;
																	break 'b21;
																}
															}
														} else {
															v839 = v936;
															break 'b21;
														}
													}
												} else {
													v839 = v907;
													break 'b21;
												}
											}
										} else {
											v839 = v878;
											break 'b21;
										}
									}
								} else {
									v839 = v831;
									break 'b21;
								}
							}
						}
						'b30: {
							v840 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v760, v774), 136);
							v843 = bsl_w(v760, add64(v839, cat_w(v840, R([vdupq_n_u32(0); 8]))), v746);
							v845 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v846 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v760, v782), 4);
							v848 = and_r(v846, splat(((!2147483648u32)) as u32));
							v850 = ceq_r(v848, splat(0u32 as u32));
							v851 = and_r(v760, v850);
							v852 = (4294967295u32 as u64);
							v853 = bsl_w(v851, splat64(v852 as u64), v747);
							v854 = bic_r(v760, v851);
							v855 = any(&v854);
							if v855 {
								'b32: {
									v1060 = sub_r(v848, splat(1u32 as u32));
									v1061 = (l64(v843)[first(&v854) & 31] as u64);
									v1063 = eq64(v843, splat64(v1061 as u64));
									v1064 = bic_r(v854, v1063);
									v1065 = (l64(v779)[first(&v854) & 31] as u64);
									v1067 = eq64(v779, splat64(v1065 as u64));
									v1068 = bic_r(v854, v1067);
									v1069 = orr_r(v1064, v1068);
									v1070 = any(&v1069);
									if v1070 {
										v1077 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v854[0], v854[1], v854[2], v854[3], v854[4], v854[5], v854[6], v854[7], v843[0], v843[1], v843[2], v843[3], v843[4], v843[5], v843[6], v843[7], v843[8], v843[9], v843[10], v843[11], v843[12], v843[13], v843[14], v843[15], v779[0], v779[1], v779[2], v779[3], v779[4], v779[5], v779[6], v779[7], v779[8], v779[9], v779[10], v779[11], v779[12], v779[13], v779[14], v779[15], v845, 0u32, v1060[0], v1060[1], v1060[2], v1060[3], v1060[4], v1060[5], v1060[6], v1060[7]);
										v1078 = bsl_w(v854, v1077, v748);
										v1083 = v1078;
										break 'b32;
									} else {
										v1080 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v854[0], v854[1], v854[2], v854[3], v854[4], v854[5], v854[6], v854[7], v1061, v1065, v845, 0u32, v1060[0], v1060[1], v1060[2], v1060[3], v1060[4], v1060[5], v1060[6], v1060[7]);
										v1081 = bsl_w(v854, v1080, v748);
										v1083 = v1081;
										break 'b32;
									}
								}
								v1084 = bsl_w(v854, v1083, v749);
								v1087 = eq64(and_r(v1084, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1088 = and_r(v854, v1087);
								v1090 = bsl_w(v1088, cat_w(v1060, R([vdupq_n_u32(0); 8])), v853);
								v1091 = orr_r(v851, v1088);
								v1092 = bic_r(v854, v1091);
								v1093 = any(&v1092);
								if v1093 {
									v1096 = lo::<8, 16>(shr64(v1084, (2u64 as u32) % 64));
									v1099 = cge_r(sub_r(v1096, splat(1u32 as u32)), v848);
									v1100 = and_r(v1092, v1099);
									v1101 = bsl_w(v1100, splat64(v852 as u64), v1090);
									v1102 = orr_r(v1091, v1100);
									v1103 = bic_r(v1092, v1102);
									v1104 = any(&v1103);
									if v1104 {
										v1107 = sub_r(v848, v1096);
										v1110 = ne64(and_r(v1084, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1111 = and_r(v1103, v1110);
										v1112 = cat_w(v1107, R([vdupq_n_u32(0); 8]));
										v1113 = bsl_w(v1111, v1112, v1101);
										v1114 = orr_r(v1102, v1111);
										v1115 = bic_r(v1103, v1114);
										v1117 = ceq_r(v1107, splat(0u32 as u32));
										v1118 = and_r(v1115, v1117);
										v1119 = bsl_w(v1118, splat64(v852 as u64), v1113);
										v1120 = orr_r(v1114, v1118);
										v1121 = bic_r(v1115, v1120);
										v1124 = bsl_w(v1121, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1112), v1119);
										(v1073, v1074, v1075) = (v1124, v1083, v1084);
										break 'b30;
									} else {
										(v1073, v1074, v1075) = (v1101, v1083, v1084);
										break 'b30;
									}
								} else {
									(v1073, v1074, v1075) = (v1090, v1083, v1084);
									break 'b30;
								}
							} else {
								(v1073, v1074, v1075) = (v853, v748, v749);
								break 'b30;
							}
						}
						(v1127, v1128, v1129, v1130, v1131) = (v760, v1073, v750, v751, v752);
						'l33: loop {
							'b46: {
								v1132 = any(&v1127);
								if v1132 {
									v1138 = 1u64.wrapping_shl(32u64 as u32);
									v1141 = ne64(and_r(v1128, splat64(v1138 as u64)), splat64(0u64 as u64));
									v1142 = and_r(v1127, v1141);
									v1143 = any(&v1142);
									if v1143 {
										'b56: {
											v1146 = lo::<8, 16>(v1128);
											v1148 = ceq_r(v1146, splat(0u32 as u32));
											v1149 = and_r(v1142, v1148);
											v1150 = bsl_w(v1149, splat64(v852 as u64), v1129);
											v1151 = bic_r(v1142, v1149);
											v1152 = any(&v1151);
											if v1152 {
												'b59: {
													v1155 = sub_r(v1146, splat(1u32 as u32));
													v1156 = (l64(v843)[first(&v1151) & 31] as u64);
													v1158 = eq64(v843, splat64(v1156 as u64));
													v1159 = bic_r(v1151, v1158);
													v1160 = (l64(v779)[first(&v1151) & 31] as u64);
													v1162 = eq64(v779, splat64(v1160 as u64));
													v1163 = bic_r(v1151, v1162);
													v1164 = orr_r(v1159, v1163);
													v1165 = any(&v1164);
													if v1165 {
														v1173 = b1_clif_f16_get(cx, fp.wrapping_add(48640), v1151[0], v1151[1], v1151[2], v1151[3], v1151[4], v1151[5], v1151[6], v1151[7], v843[0], v843[1], v843[2], v843[3], v843[4], v843[5], v843[6], v843[7], v843[8], v843[9], v843[10], v843[11], v843[12], v843[13], v843[14], v843[15], v779[0], v779[1], v779[2], v779[3], v779[4], v779[5], v779[6], v779[7], v779[8], v779[9], v779[10], v779[11], v779[12], v779[13], v779[14], v779[15], v845, 0u32, v1155[0], v1155[1], v1155[2], v1155[3], v1155[4], v1155[5], v1155[6], v1155[7]);
														v1174 = bsl_w(v1151, v1173, v1130);
														v1179 = v1174;
														break 'b59;
													} else {
														v1176 = b2_clif_f16_get(cx, fp.wrapping_add(48640), v1151[0], v1151[1], v1151[2], v1151[3], v1151[4], v1151[5], v1151[6], v1151[7], v1156, v1160, v845, 0u32, v1155[0], v1155[1], v1155[2], v1155[3], v1155[4], v1155[5], v1155[6], v1155[7]);
														v1177 = bsl_w(v1151, v1176, v1130);
														v1179 = v1177;
														break 'b59;
													}
												}
												v1180 = bsl_w(v1151, v1179, v1131);
												v1183 = eq64(and_r(v1180, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1184 = and_r(v1151, v1183);
												v1186 = bsl_w(v1184, cat_w(v1155, R([vdupq_n_u32(0); 8])), v1150);
												v1187 = orr_r(v1149, v1184);
												v1188 = bic_r(v1151, v1187);
												v1189 = any(&v1188);
												if v1189 {
													v1192 = lo::<8, 16>(shr64(v1180, (2u64 as u32) % 64));
													v1195 = cge_r(sub_r(v1192, splat(1u32 as u32)), v1146);
													v1196 = and_r(v1188, v1195);
													v1197 = bsl_w(v1196, splat64(v852 as u64), v1186);
													v1198 = orr_r(v1187, v1196);
													v1199 = bic_r(v1188, v1198);
													v1200 = any(&v1199);
													if v1200 {
														v1203 = sub_r(v1146, v1192);
														v1206 = ne64(and_r(v1180, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1207 = and_r(v1199, v1206);
														v1208 = cat_w(v1203, R([vdupq_n_u32(0); 8]));
														v1209 = bsl_w(v1207, v1208, v1197);
														v1210 = orr_r(v1198, v1207);
														v1211 = bic_r(v1199, v1210);
														v1213 = ceq_r(v1203, splat(0u32 as u32));
														v1214 = and_r(v1211, v1213);
														v1215 = bsl_w(v1214, splat64(v852 as u64), v1209);
														v1216 = orr_r(v1210, v1214);
														v1217 = bic_r(v1211, v1216);
														v1219 = bsl_w(v1217, orr_r(splat64(v1138 as u64), v1208), v1215);
														(v1168, v1169, v1170) = (v1219, v1179, v1180);
														break 'b56;
													} else {
														(v1168, v1169, v1170) = (v1197, v1179, v1180);
														break 'b56;
													}
												} else {
													(v1168, v1169, v1170) = (v1186, v1179, v1180);
													break 'b56;
												}
											} else {
												(v1168, v1169, v1170) = (v1150, v1130, v1131);
												break 'b56;
											}
										}
										v1171 = bsl_w(v1142, v1168, v1128);
										(v1127, v1128, v1129, v1130, v1131) = (v1142, v1171, v1168, v1169, v1170);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1135 = bsl_r(v760, (lo::<8, 16>(v1128)), v753);
							{ let i = words8(v782); stj_u32(v760, v1135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v761 {
								v1222 = add_r(v744, splat(64u32 as u32));
								(v743, v744, v745, v746, v747, v748, v749, v750, v751, v752, v753) = (v760, v1222, v839, v843, v1073, v1074, v1075, v1129, v1130, v1131, v1135);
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
		(st.add(1552) as *mut R<8>).write_unaligned(v152);
		(st.add(1680) as *mut R<8>).write_unaligned(v157);
		(st.add(2336) as *mut u32).write_unaligned(v230);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(756, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v230: u32;
	let mut v1225: u32;
	v152 = (st.add(1552) as *const R<8>).read_unaligned();
	v157 = (st.add(1680) as *const R<8>).read_unaligned();
	v230 = (st.add(2336) as *const u32).read_unaligned();
	v1225 = 0u32;
	(st.add(1552) as *mut R<8>).write_unaligned(v152);
	(st.add(1680) as *mut R<8>).write_unaligned(v157);
	(st.add(2336) as *mut u32).write_unaligned(v230);
	(st.add(2352) as *mut u32).write_unaligned(v1225);
	return 4;
}

/// `label_parents`'s region 4 (Join(216)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v230: u32;
	let mut v1225: u32;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v12: R<8>;
	let mut v1227: u32;
	let mut v1228: u32;
	let mut v1232: R<16>;
	let mut v1233: R<8>;
	let mut v1234: R<8>;
	let mut v1238: R<8>;
	let mut v1239: R<8>;
	let mut v1240: bool;
	let mut v1243: R<8>;
	let mut v1245: R<8>;
	let mut v1246: R<8>;
	let mut v1250: R<8>;
	let mut v1251: R<8>;
	let mut v1252: bool;
	let mut v1256: R<8>;
	let mut v1258: R<8>;
	let mut v1262: R<8>;
	let mut v1266: u32;
	let mut v1271: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v152 = (st.add(1552) as *const R<8>).read_unaligned();
	v157 = (st.add(1680) as *const R<8>).read_unaligned();
	v230 = (st.add(2336) as *const u32).read_unaligned();
	v1225 = (st.add(2352) as *const u32).read_unaligned();
	v1227 = 0u32;
	'l1: loop {
		'b6: {
			v1228 = v1227.wrapping_mul(64u32);
			v1232 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1228 as u32), v93), R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
			v1233 = R(core::array::from_fn::<_, 8, _>(|r| vld1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1228 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(4 * r))));
			v1234 = ceq_r(v1233, splat(4294967295u32 as u32));
			v1238 = orr_r(v1234, ceq_r(and_r(v1233, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1239 = bic_r(v12, v1238);
			v1240 = any(&v1239);
			if v1240 {
				v1243 = and_r(v1233, splat(((!2147483648u32)) as u32));
				v1245 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v1243.0[r], vdupq_n_s32(-5)))));
				v1246 = cge_r(v1245, splat(v230 as u32));
				v1250 = and_r(v1246, clt_r(v1245, splat(v230.wrapping_add(64u32) as u32)));
				v1251 = and_r(v1239, v1250);
				v1252 = any(&v1251);
				if v1252 {
					v1256 = mul_r(and_r(v1243, splat(31)), splat(64u32 as u32));
					v1258 = add_r(v1256, sub_r(v1245, splat(v230 as u32)));
					v1262 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1251, v1258), 4);
					{ let v: R<8> = bsl_r(v1251, v1262, v1233); for r in 0..8 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1228 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1266 = v1227.wrapping_add(1u32);
		if ((v1266 < 32u32)) {
			v1227 = v1266;
			continue 'l1;
		} else {
			(st.add(1552) as *mut R<8>).write_unaligned(v152);
			(st.add(1680) as *mut R<8>).write_unaligned(v157);
			(st.add(2336) as *mut u32).write_unaligned(v230);
			(st.add(2352) as *mut u32).write_unaligned(v1225);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1270, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v152: R<8>;
	let mut v157: R<8>;
	let mut v230: u32;
	let mut v1225: u32;
	let mut v12: R<8>;
	let mut v91: R<8>;
	let mut v14: u64;
	let mut v93: R<8>;
	let mut v31: u64;
	let mut v1271: u32;
	let mut v1275: R<8>;
	let mut v1276: bool;
	let mut v1280: u32;
	let mut v1282: R<8>;
	let mut v1285: R<16>;
	let mut v1286: u32;
	let mut v1287: R<8>;
	let mut v1291: R<8>;
	let mut v1296: u32;
	v12 = R([vdupq_n_u32(u32::MAX); 8]);
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v152 = (st.add(1552) as *const R<8>).read_unaligned();
	v157 = (st.add(1680) as *const R<8>).read_unaligned();
	v230 = (st.add(2336) as *const u32).read_unaligned();
	v1225 = (st.add(2352) as *const u32).read_unaligned();
	v1271 = v1225.wrapping_add(1u32);
	if ((v1271 < 3u32)) {
		v1225 = v1271;
		(st.add(1552) as *mut R<8>).write_unaligned(v152);
		(st.add(1680) as *mut R<8>).write_unaligned(v157);
		(st.add(2336) as *mut u32).write_unaligned(v230);
		(st.add(2352) as *mut u32).write_unaligned(v1225);
		return 4;
	} else {
		v1275 = v157;
		v1276 = any(&v1275);
		if v1276 {
			if v1276 {
				v1280 = 0u32;
				'l7: loop {
					v1282 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1280 as u32));
					v1285 = add64(splat64(v14 as u64), mul64(cat_w(v1282, R([vdupq_n_u32(0); 8])), splat64(4u64 as u64)));
					v1286 = v1280.wrapping_mul(64u32);
					v1287 = add_r(splat(v1286 as u32), v93);
					v1291 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1275, v1287), 4);
					{ let i = words8(v1282); stj_u32(v1275, v1291, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1276 {
						v1296 = v1280.wrapping_add(1u32);
						if v1276 {
							if ((v1296 < 32u32)) {
								v1280 = v1296;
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
