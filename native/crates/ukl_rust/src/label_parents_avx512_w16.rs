//! `label_parents` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<2>) -> [u64; 16] {
	let x = words2(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 16] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 16]) -> R<2> {
	regs2(core::array::from_fn(|j| if j < 16 { a[j] as u32 } else { (a[j - 16] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<1>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<1>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}
/// Each lane's address: base `b` and its index of `i` times `s`.
#[inline(always)]
unsafe fn at(b: u64, i: R<1>, s: u64) -> [u64; 16] {
	let i = words1(i);
	core::array::from_fn(|j| b.wrapping_add((i[j] as u64).wrapping_mul(s)))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<2> {
	r64(core::array::from_fn(|j| (b.wrapping_add(8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<2>) {
	let a = l64(v);
	for j in 0..16 {
		(b.wrapping_add(8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<2> {
	r64(core::array::from_fn(|j| b.wrapping_add((j as u64).wrapping_mul(s))))
}
/// Each running lane of `k`'s `n` bytes copied from `f[j]` to `t[j]`, in lane order.
#[inline(always)]
unsafe fn cpy(t: [u64; 16], f: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::copy(f[j] as *const u8, t[j] as *mut u8, n);
		}
	}
}
/// Each running lane of `k`'s `n` bytes at `t[j]` zeroed.
#[inline(always)]
unsafe fn zro(t: [u64; 16], k: &R<1>, n: usize) {
	let b = bits(k);
	for j in 0..16 {
		if b >> j & 1 != 0 {
			core::ptr::write_bytes(t[j] as *mut u8, 0, n);
		}
	}
}
/// Lanes' places a block: lane `j`'s `n` bytes at `t + j n`, from `f + j n`. Every lane of `k` running, one copy of the
/// block; else each running lane's.
#[inline(always)]
unsafe fn cpyb(t: u64, f: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::copy(f as *const u8, t as *mut u8, 16 * n);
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
unsafe fn zrob(t: u64, k: &R<1>, n: usize) {
	if all(k) {
		core::ptr::write_bytes(t as *mut u8, 0, 16 * n);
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b1_clif_f16_get(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v74: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v108: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v112: R<1>;
	let mut v132: R<1>;
	let mut v130: R<1>;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v151: R<2>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: bool;
	let mut v185: R<1>;
	let mut v183: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v223: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v226: R<1>;
	let mut v236: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u64;
	let mut v245: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v267: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v327: R<1>;
	let mut v337: R<1>;
	let mut v335: R<1>;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v375: R<2>;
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
		v83 = bsl_w(v77, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v41, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64));
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), v41);
		v86 = cat_w(v74, R([vdupq_n_u32(0); 1]));
		v93 = lda_u64(add64(a0, add64(v86, cat_w(v85, R([vdupq_n_u32(0); 1])))), v10);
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
				v147 = cat_w(v145, R([vdupq_n_u32(0); 1]));
				v149 = add64(v147, cat_w(v146, R([vdupq_n_u32(0); 1])));
				if v101 {
					v162 = lda_u32(add64(a0, v149), v99);
					v163 = cat_w(v162, R([vdupq_n_u32(0); 1]));
					v151 = v163;
					break 'b18;
				} else {
					v151 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v153 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v155 = lo::<1, 2>(and_r(v151, splat64(v153 as u64)));
				v158 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v101 {
					v174 = lda_u32(add64(a0, v158), v99);
					v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
					v166 = v175;
					break 'b21;
				} else {
					v166 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v168 = lo::<1, 2>(and_r(v166, splat64(v153 as u64)));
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
						v207 = cat_w(v132, R([vdupq_n_u32(0); 1]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 1])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 1]));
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
					v226 = bsl_r(v197, (lo::<1, 2>(and_r(v223, splat64(65535u64 as u64)))), splat(0u32 as u32));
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
				v219 = cat_w(v132, R([vdupq_n_u32(0); 1]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 1])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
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
			v238 = lo::<1, 2>(and_r(v236, splat64(65535u64 as u64)));
			v240 = add_r(v155, mul_r(splat(2u32 as u32), v192));
			v241 = and_r(a4, splat(255u32 as u32));
			v242 = (9259542123273814144u64 as u64);
			v245 = mul64(cat_w(v241, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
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
							v287 = lda_u64(add64(a0, add64(v219, cat_w(v282, R([vdupq_n_u32(0); 1])))), v271);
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
							v316 = bsl_w(v309, and_r(v304, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v305), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v310);
							v318 = v316;
							v319 = { let w0 = l64(v318); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v321 = bsl_r(v271, (lo::<1, 2>(v319)), v263);
							v323 = bsl_r(v271, add_r(v264, v321), v264);
							if v272 {
								v327 = bsl_r(v271, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v271, v327, v281, v282, v288, v289, v290, v316, v321, v323);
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
						v337 = splat(16u32 as u32);
						break 'b48;
					} else {
						v335 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v337 = v335;
						break 'b48;
					}
				}
				'b53: {
					v339 = (v115.wrapping_add(16u32) & 31u32);
					v341 = and_r(R(core::array::from_fn(|r| vshlq_u32(v337.0[r], vdupq_n_s32(-(((v339 as u32) % 32) as i32))))), splat(15u32 as u32));
					v344 = add_r(v155, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v346 = clt_r(v344, v168);
					v347 = bic_r(v99, v346);
					v350 = add64(v219, cat_w(bsl_r(v347, v168, v344), R([vdupq_n_u32(0); 1])));
					if v101 {
						if v101 {
							v381 = lda_u16(add64(a0, v350), v99);
							v382 = cat_w(v381, R([vdupq_n_u32(0); 1]));
							v352 = v382;
							break 'b53;
						} else {
							v352 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v352 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v355 = add_r(v240, (lo::<1, 2>(and_r(v352, splat64(65535u64 as u64)))));
				v357 = add_r(v355, mul_r(v267, v341));
				v359 = clt_r(v357, v168);
				v360 = bic_r(v99, v359);
				v366 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v360, v168, v357), R([vdupq_n_u32(0); 1])))), v99);
				v368 = cge_r(v341, splat(8u32 as u32));
				v369 = bic_r(v99, v368);
				v375 = and_r(v366, bsl_w(v369, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v341, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v375;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v27: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v74: R<1>;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v88: u64;
	let mut v95: u64;
	let mut v93: u64;
	let mut v86: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: bool;
	let mut v120: bool;
	let mut v123: R<2>;
	let mut v133: u32;
	let mut v131: u32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v137: bool;
	let mut v146: u32;
	let mut v144: u32;
	let mut v147: R<1>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v152: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v171: bool;
	let mut v186: u32;
	let mut v184: u32;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v224: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v268: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v328: R<1>;
	let mut v338: u32;
	let mut v336: u32;
	let mut v342: u32;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v367: R<2>;
	let mut v378: u64;
	let mut v385: u64;
	let mut v383: u64;
	let mut v386: R<2>;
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
		v98 = cat_w(v74, R([vdupq_n_u32(0); 1]));
		v105 = lda_u64(add64(splat64(a0 as u64), add64(v98, cat_w(v97, R([vdupq_n_u32(0); 1])))), v10);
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
				v150 = add64(splat64(v148 as u64), cat_w(v147, R([vdupq_n_u32(0); 1])));
				if v113 {
					v163 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v147), 1);
					v164 = cat_w(v163, R([vdupq_n_u32(0); 1]));
					v152 = v164;
					break 'b21;
				} else {
					v152 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v154 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v156 = lo::<1, 2>(and_r(v152, splat64(v154 as u64)));
				v157 = add_r(v147, splat(4u32 as u32));
				v159 = add64(splat64(v148 as u64), cat_w(v157, R([vdupq_n_u32(0); 1])));
				if v113 {
					v175 = ld_u32((0u64.wrapping_add((v148 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v157), 1);
					v176 = cat_w(v175, R([vdupq_n_u32(0); 1]));
					v167 = v176;
					break 'b24;
				} else {
					v167 = splat64(v27 as u64);
					break 'b24;
				}
			}
			'b27: {
				v169 = lo::<1, 2>(and_r(v167, splat64(v154 as u64)));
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
						v210 = add64(splat64(v208 as u64), cat_w(v207, R([vdupq_n_u32(0); 1])));
						if v199 {
							if v199 {
								v233 = ld_u16((0u64.wrapping_add((v208 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v198, v207), 1);
								v234 = cat_w(v233, R([vdupq_n_u32(0); 1]));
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
					v227 = bsl_r(v198, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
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
				v222 = add64(splat64(v220 as u64), cat_w(v219, R([vdupq_n_u32(0); 1])));
				if v113 {
					if v113 {
						v252 = ld_u16((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v219), 1);
						v253 = cat_w(v252, R([vdupq_n_u32(0); 1]));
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
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v156, mul_r(splat(2u32 as u32), v193));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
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
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<1, 2>(v320)), v264);
							v324 = bsl_r(v272, add_r(v265, v322), v265);
							if v273 {
								v328 = bsl_r(v272, add_r(v257, splat(8u32 as u32)), v257);
								(v256, v257, v258, v259, v260, v261, v262, v263, v264, v265) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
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
						v338 = 16u32;
						break 'b51;
					} else {
						v336 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v338 = v336;
						break 'b51;
					}
				}
				'b56: {
					v342 = (v338.wrapping_shr(((v116.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v345 = add_r(v156, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
					v347 = clt_r(v345, v169);
					v348 = bic_r(v111, v347);
					v349 = bsl_r(v348, v169, v345);
					v351 = add64(splat64(v220 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
					if v113 {
						if v113 {
							v374 = ld_u16((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v349), 1);
							v375 = cat_w(v374, R([vdupq_n_u32(0); 1]));
							v353 = v375;
							break 'b56;
						} else {
							v353 = splat64(v27 as u64);
							break 'b56;
						}
					} else {
						v353 = splat64(v27 as u64);
						break 'b56;
					}
				}
				'b59: {
					v356 = add_r(v241, (lo::<1, 2>(and_r(v353, splat64(65535u64 as u64)))));
					v358 = add_r(v356, mul_r(v268, splat(v342 as u32)));
					v360 = clt_r(v358, v169);
					v361 = bic_r(v111, v360);
					v362 = bsl_r(v361, v169, v358);
					v367 = ld_u64((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v362), 1);
					if ((v342 >= 8u32)) {
						v378 = (!0u64);
						v385 = v378;
						break 'b59;
					} else {
						v383 = 1u64.wrapping_shl(((v342.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
						v385 = v383;
						break 'b59;
					}
				}
				v386 = and_r(v367, splat64(v385 as u64));
				v123 = v386;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v47: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v224: bool;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v440: R<1>;
	let mut v246: u64;
	let mut v247: u64;
	let mut v249: u32;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v263: bool;
	let mut v265: u64;
	let mut v267: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v275: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<2>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v319: R<2>;
	let mut v321: bool;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v333: u64;
	let mut v334: u64;
	let mut v336: u32;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v348: R<2>;
	let mut v350: bool;
	let mut v352: u64;
	let mut v354: u32;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v362: u64;
	let mut v363: u64;
	let mut v365: u32;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v377: R<2>;
	let mut v379: bool;
	let mut v381: u64;
	let mut v383: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v391: u64;
	let mut v392: u64;
	let mut v394: u32;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v406: R<2>;
	let mut v408: bool;
	let mut v410: u64;
	let mut v412: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v420: u64;
	let mut v421: u64;
	let mut v423: u32;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v432: R<1>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	'b5: {
		v13 = k;
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64).wrapping_add(0);
		v33 = (cx.tg as u64).wrapping_add(8192);
		v37 = 0u64;
		v39 = 0u32;
		v47 = 0u64;
		v58 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return 4294967295;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return 4294967295;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v94 = (cx.fp as u64).wrapping_add(12032);
	v95 = (cx.fp as u64).wrapping_add(29440);
	(((v95 as u64)) as *mut u64).write_unaligned(v17);
	v97 = (cx.fp as u64).wrapping_add(29448);
	(((v97 as u64)) as *mut u64).write_unaligned(v18);
	v99 = (cx.fp as u64).wrapping_add(29456);
	(((v99 as u64)) as *mut u64).write_unaligned(v19);
	v101 = (cx.fp as u64).wrapping_add(29464);
	(((v101 as u64)) as *mut u64).write_unaligned(v20);
	v103 = (cx.fp as u64).wrapping_add(29472);
	(((v103 as u64)) as *mut u64).write_unaligned(v21);
	v105 = (cx.fp as u64).wrapping_add(29480);
	(((v105 as u64)) as *mut u64).write_unaligned(v22);
	v107 = (cx.fp as u64).wrapping_add(29488);
	(((v107 as u64)) as *mut u64).write_unaligned(v23);
	v109 = (cx.fp as u64).wrapping_add(29496);
	(((v109 as u64)) as *mut u64).write_unaligned(v24);
	v111 = (cx.fp as u64).wrapping_add(29504);
	(((v111 as u64)) as *mut u64).write_unaligned(v25);
	v113 = (cx.fp as u64).wrapping_add(31744);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(30024);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v14.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v139, v140, v141) = (v13, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v186 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v187 = and_r(v139, v186);
					v188 = any(&v187);
					if v188 {
						v192 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v197 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v187, v192), 136);
						v198 = R(core::array::from_fn(|r| vshlq_u32(v197.0[r], vdupq_n_s32(-5))));
						v202 = cle_r(add_r(v198, mul_r(splat(2u32 as u32), v192)), v91);
						v203 = and_r(v187, v202);
						v204 = bic_r(v187, v202);
						v205 = bsl_r(v203, v192, v141);
						v206 = bsl_r(v204, v192, v140);
						(v139, v140, v141) = (v187, v206, v205);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v146 = add64(splat64(v14 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v148 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v13, v141), 136);
				v149 = R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-5))));
				v151 = add_r(v149, mul_r(splat(2u32 as u32), v141));
				v153 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v13, v141), 136);
				v154 = sub_r(v91, v151);
				v155 = cge_r(v91, v151);
				v156 = clt_r(v91, splat(v60 as u32));
				v157 = and_r(v155, v156);
				v158 = mul_r(v154, splat(32u32 as u32));
				v162 = ceq_r(and_r(v157, clt_r(v158, v153)), R([vdupq_n_u32(0); 1]));
				v163 = bic_r(v13, v162);
				v166 = cle_r(add_r(v158, splat(32u32 as u32)), v153);
				v167 = bic_r(v163, v166);
				v172 = bsl_r(v163, bsl_r(v167, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v153, v158).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v174 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v13, v141), 136);
				v175 = v94.wrapping_add(64u64);
				v176 = (((v175 as u64)) as *const u64).read_unaligned();
				v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = ceq_r(splat(v178 as u32), v174);
				v181 = and_r(v13, v180);
				v182 = any(&v181);
				if v182 {
					v209 = (((v94 as u64)) as *const u64).read_unaligned();
					v210 = (((v175 as u64)) as *const u64).read_unaligned();
					v212 = (((v210.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v214 = v209.wrapping_sub(((v212 as u64)));
					(v217, v218) = (v181, v214);
					break 'b20;
				} else {
					(v217, v218) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v219 = bic_r(v13, v217);
				if ((v178 == 0u32)) {
					v222 = bsl_w(v219, splat64(0u64 as u64), splat64(v218 as u64));
					v226 = v222;
					break 'b23;
				} else {
					v224 = any(&v219);
					if v224 {
						'b31: {
							v236 = (((v175 as u64)) as *const u64).read_unaligned();
							v238 = (((v236.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v240 = ceq_r(splat(v238 as u32), v174);
							v241 = and_r(v219, v240);
							v242 = any(&v241);
							if v242 {
								v246 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v247 = (((v175 as u64)) as *const u64).read_unaligned();
								v249 = (((v247.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v252 = bsl_w(v241, splat64(v246.wrapping_sub(((v249 as u64))) as u64), splat64(v218 as u64));
								v253 = orr_r(v217, v241);
								(v256, v257) = (v253, v252);
								break 'b31;
							} else {
								(v256, v257) = (v217, splat64(v218 as u64));
								break 'b31;
							}
						}
						v258 = bic_r(v219, v256);
						if ((v238 == 0u32)) {
							v261 = bsl_w(v258, splat64(0u64 as u64), v257);
							v226 = v261;
							break 'b23;
						} else {
							v263 = any(&v258);
							if v263 {
								'b38: {
									v265 = (((v175 as u64)) as *const u64).read_unaligned();
									v267 = (((v265.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v269 = ceq_r(splat(v267 as u32), v174);
									v270 = and_r(v258, v269);
									v271 = any(&v270);
									if v271 {
										v275 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v276 = (((v175 as u64)) as *const u64).read_unaligned();
										v278 = (((v276.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v281 = bsl_w(v270, splat64(v275.wrapping_sub(((v278 as u64))) as u64), v257);
										v282 = orr_r(v256, v270);
										(v285, v286) = (v282, v281);
										break 'b38;
									} else {
										(v285, v286) = (v256, v257);
										break 'b38;
									}
								}
								v287 = bic_r(v258, v285);
								if ((v267 == 0u32)) {
									v290 = bsl_w(v287, splat64(0u64 as u64), v286);
									v226 = v290;
									break 'b23;
								} else {
									v292 = any(&v287);
									if v292 {
										'b45: {
											v294 = (((v175 as u64)) as *const u64).read_unaligned();
											v296 = (((v294.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v298 = ceq_r(splat(v296 as u32), v174);
											v299 = and_r(v287, v298);
											v300 = any(&v299);
											if v300 {
												v304 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v305 = (((v175 as u64)) as *const u64).read_unaligned();
												v307 = (((v305.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v310 = bsl_w(v299, splat64(v304.wrapping_sub(((v307 as u64))) as u64), v286);
												v311 = orr_r(v285, v299);
												(v314, v315) = (v311, v310);
												break 'b45;
											} else {
												(v314, v315) = (v285, v286);
												break 'b45;
											}
										}
										v316 = bic_r(v287, v314);
										if ((v296 == 0u32)) {
											v319 = bsl_w(v316, splat64(0u64 as u64), v315);
											v226 = v319;
											break 'b23;
										} else {
											v321 = any(&v316);
											if v321 {
												'b52: {
													v323 = (((v175 as u64)) as *const u64).read_unaligned();
													v325 = (((v323.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v327 = ceq_r(splat(v325 as u32), v174);
													v328 = and_r(v316, v327);
													v329 = any(&v328);
													if v329 {
														v333 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v334 = (((v175 as u64)) as *const u64).read_unaligned();
														v336 = (((v334.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v339 = bsl_w(v328, splat64(v333.wrapping_sub(((v336 as u64))) as u64), v315);
														v340 = orr_r(v314, v328);
														(v343, v344) = (v340, v339);
														break 'b52;
													} else {
														(v343, v344) = (v314, v315);
														break 'b52;
													}
												}
												v345 = bic_r(v316, v343);
												if ((v325 == 0u32)) {
													v348 = bsl_w(v345, splat64(0u64 as u64), v344);
													v226 = v348;
													break 'b23;
												} else {
													v350 = any(&v345);
													if v350 {
														'b59: {
															v352 = (((v175 as u64)) as *const u64).read_unaligned();
															v354 = (((v352.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v356 = ceq_r(splat(v354 as u32), v174);
															v357 = and_r(v345, v356);
															v358 = any(&v357);
															if v358 {
																v362 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v363 = (((v175 as u64)) as *const u64).read_unaligned();
																v365 = (((v363.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v368 = bsl_w(v357, splat64(v362.wrapping_sub(((v365 as u64))) as u64), v344);
																v369 = orr_r(v343, v357);
																(v372, v373) = (v369, v368);
																break 'b59;
															} else {
																(v372, v373) = (v343, v344);
																break 'b59;
															}
														}
														v374 = bic_r(v345, v372);
														if ((v354 == 0u32)) {
															v377 = bsl_w(v374, splat64(0u64 as u64), v373);
															v226 = v377;
															break 'b23;
														} else {
															v379 = any(&v374);
															if v379 {
																'b66: {
																	v381 = (((v175 as u64)) as *const u64).read_unaligned();
																	v383 = (((v381.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v385 = ceq_r(splat(v383 as u32), v174);
																	v386 = and_r(v374, v385);
																	v387 = any(&v386);
																	if v387 {
																		v391 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v392 = (((v175 as u64)) as *const u64).read_unaligned();
																		v394 = (((v392.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v397 = bsl_w(v386, splat64(v391.wrapping_sub(((v394 as u64))) as u64), v373);
																		v398 = orr_r(v372, v386);
																		(v401, v402) = (v398, v397);
																		break 'b66;
																	} else {
																		(v401, v402) = (v372, v373);
																		break 'b66;
																	}
																}
																v403 = bic_r(v374, v401);
																if ((v383 == 0u32)) {
																	v406 = bsl_w(v403, splat64(0u64 as u64), v402);
																	v226 = v406;
																	break 'b23;
																} else {
																	v408 = any(&v403);
																	if v408 {
																		'b73: {
																			v410 = (((v175 as u64)) as *const u64).read_unaligned();
																			v412 = (((v410.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v414 = ceq_r(splat(v412 as u32), v174);
																			v415 = and_r(v403, v414);
																			v416 = any(&v415);
																			if v416 {
																				v420 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v421 = (((v175 as u64)) as *const u64).read_unaligned();
																				v423 = (((v421.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v426 = bsl_w(v415, splat64(v420.wrapping_sub(((v423 as u64))) as u64), v402);
																				v427 = orr_r(v401, v415);
																				(v430, v431) = (v427, v426);
																				break 'b73;
																			} else {
																				(v430, v431) = (v401, v402);
																				break 'b73;
																			}
																		}
																		v432 = bic_r(v403, v430);
																		if ((v412 == 0u32)) {
																			v435 = bsl_w(v432, splat64(0u64 as u64), v431);
																			v226 = v435;
																			break 'b23;
																		} else {
																			v437 = bsl_w(v432, splat64(0u64 as u64), v431);
																			v226 = v437;
																			break 'b23;
																		}
																	} else {
																		v226 = v402;
																		break 'b23;
																	}
																}
															} else {
																v226 = v373;
																break 'b23;
															}
														}
													} else {
														v226 = v344;
														break 'b23;
													}
												}
											} else {
												v226 = v315;
												break 'b23;
											}
										}
									} else {
										v226 = v286;
										break 'b23;
									}
								}
							} else {
								v226 = v257;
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
				v227 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v13, v141), 136);
				v229 = add64(v226, cat_w(v227, R([vdupq_n_u32(0); 1])));
				v230 = v92.wrapping_mul(64u32);
				v232 = ceq_r(v93, splat(0u32 as u32));
				v233 = and_r(v13, v232);
				v234 = any(&v233);
				if v234 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v233); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v13);
			(st.add(80) as *mut u32).write_unaligned(v58);
			(st.add(96) as *mut u64).write_unaligned(v94);
			(st.add(112) as *mut R<2>).write_unaligned(v146);
			(st.add(240) as *mut R<1>).write_unaligned(v151);
			(st.add(304) as *mut R<1>).write_unaligned(v156);
			(st.add(368) as *mut R<1>).write_unaligned(v158);
			(st.add(432) as *mut R<1>).write_unaligned(v172);
			(st.add(496) as *mut u64).write_unaligned(v175);
			(st.add(512) as *mut R<2>).write_unaligned(v229);
			(st.add(640) as *mut u32).write_unaligned(v230);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(443, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: u64;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v472: u64;
	let mut v473: u64;
	let mut v474: R<1>;
	let mut v475: u64;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: u64;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v513: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v499: u32;
	let mut v505: bool;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v739: u32;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v469: u32;
	let mut v560: R<2>;
	let mut v566: bool;
	let mut v568: u64;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: u64;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v578: R<1>;
	let mut v579: u64;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: u64;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v601: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v645: R<1>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v602: R<2>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v650: bool;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v655: u64;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v653: R<1>;
	let mut v672: R<1>;
	let mut v673: u64;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: u64;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v696: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v688: R<2>;
	let mut v697: R<2>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v703: R<2>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v709: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v736: R<2>;
	v37 = 0u64;
	v39 = 0u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v33 = (cx.tg as u64).wrapping_add(8192);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const u64).read_unaligned();
	v146 = (st.add(112) as *const R<2>).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v158 = (st.add(368) as *const R<1>).read_unaligned();
	v172 = (st.add(432) as *const R<1>).read_unaligned();
	v175 = (st.add(496) as *const u64).read_unaligned();
	v229 = (st.add(512) as *const R<2>).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	(v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (0u32, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v457 = add_r(v158, splat(v445 as u32));
			v460 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v445 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v463 = and_r(v460, cgt_r(v457, splat(0u32 as u32)));
			v464 = and_r(v13, v463);
			v465 = any(&v464);
			if v465 {
				'b7: {
					v472 = v94.wrapping_add(72u64);
					v473 = (((v472 as u64)) as *const u64).read_unaligned();
					v474 = sub_r(v457, splat(1u32 as u32));
					v475 = (l64(v229)[first(&v464) & 15] as u64);
					v477 = eq64(v229, splat64(v475 as u64));
					v478 = bic_r(v464, v477);
					v479 = (l64(v146)[first(&v464) & 15] as u64);
					v481 = eq64(v146, splat64(v479 as u64));
					v482 = bic_r(v464, v481);
					v483 = orr_r(v478, v482);
					v484 = any(&v483);
					if v484 {
						v507 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v464, v229, v146, v473, 0u32, v474);
						v508 = bsl_w(v464, v507, v446);
						v513 = v508;
						break 'b7;
					} else {
						v510 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v464, v475, v479, v473, 0u32, v474);
						v511 = bsl_w(v464, v510, v446);
						v513 = v511;
						break 'b7;
					}
				}
				v514 = bsl_w(v464, v513, v447);
				v515 = lo::<1, 2>(v514);
				v518 = ceq_r(and_r(v515, splat(1u32 as u32)), splat(0u32 as u32));
				v519 = and_r(v464, v518);
				v520 = bic_r(v464, v518);
				v521 = bsl_r(v519, v474, v448);
				v524 = cne_r(and_r(v515, splat(2u32 as u32)), splat(0u32 as u32));
				v525 = and_r(v520, v524);
				v526 = bic_r(v520, v524);
				v528 = sub_r(v457, R(core::array::from_fn(|r| vshlq_u32(v515.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v529 = bsl_r(v525, v528, v449);
				v531 = bsl_r(v526, orr_r(splat(2147483648u32 as u32), v528), v529);
				v532 = bsl_r(v520, v531, v521);
				v533 = bsl_r(v464, v532, splat(4294967295u32 as u32));
				v535 = cne_r(and_r(v533, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v536 = v535;
				v537 = and_r(v464, v536);
				v539 = and_r(v533, splat(((!2147483648u32)) as u32));
				v544 = and_r(v535, clt_r(add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v539.0[r], vdupq_n_s32(-5))))), splat(v230 as u32)));
				v545 = and_r(v464, v544);
				v546 = any(&v545);
				if v546 {
					'b19: {
						v549 = { let b = bits(&v545); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v550 = bsl_r(v545, v549, v450);
						v552 = clt_r(v550, splat(256u32 as u32));
						v553 = and_r(v545, v552);
						v554 = bic_r(v545, v552);
						v555 = any(&v553);
						if v555 {
							v560 = add64(splat64(v33 as u64), mul64(cat_w(v550, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v550); stj_u32(v553, add_r(mul_r(v93, splat(32u32 as u32)), splat(v445 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v566 = any(&v554);
					if v566 {
						'b26: {
							v568 = (((v472 as u64)) as *const u64).read_unaligned();
							v570 = ceq_r(v539, splat(0u32 as u32));
							v571 = and_r(v554, v570);
							v572 = (4294967295u32 as u64);
							v573 = bsl_w(v571, splat64(v572 as u64), v451);
							v574 = bic_r(v554, v571);
							v575 = any(&v574);
							if v575 {
								'b27: {
									v578 = sub_r(v539, splat(1u32 as u32));
									v579 = (l64(v229)[first(&v574) & 15] as u64);
									v581 = eq64(v229, splat64(v579 as u64));
									v582 = bic_r(v574, v581);
									v583 = (l64(v146)[first(&v574) & 15] as u64);
									v585 = eq64(v146, splat64(v583 as u64));
									v586 = bic_r(v574, v585);
									v587 = orr_r(v582, v586);
									v588 = any(&v587);
									if v588 {
										v595 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v574, v229, v146, v568, 0u32, v578);
										v596 = bsl_w(v574, v595, v452);
										v601 = v596;
										break 'b27;
									} else {
										v598 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v574, v579, v583, v568, 0u32, v578);
										v599 = bsl_w(v574, v598, v452);
										v601 = v599;
										break 'b27;
									}
								}
								v602 = bsl_w(v574, v601, v453);
								v605 = eq64(and_r(v602, splat64(1u64 as u64)), splat64(0u64 as u64));
								v606 = and_r(v574, v605);
								v608 = bsl_w(v606, cat_w(v578, R([vdupq_n_u32(0); 1])), v573);
								v609 = orr_r(v571, v606);
								v610 = bic_r(v574, v609);
								v611 = any(&v610);
								if v611 {
									v614 = lo::<1, 2>(shr64(v602, (2u64 as u32) % 64));
									v617 = cge_r(sub_r(v614, splat(1u32 as u32)), v539);
									v618 = and_r(v610, v617);
									v619 = bsl_w(v618, splat64(v572 as u64), v608);
									v620 = orr_r(v609, v618);
									v621 = bic_r(v610, v620);
									v622 = any(&v621);
									if v622 {
										v625 = sub_r(v539, v614);
										v628 = ne64(and_r(v602, splat64(2u64 as u64)), splat64(0u64 as u64));
										v629 = and_r(v621, v628);
										v630 = cat_w(v625, R([vdupq_n_u32(0); 1]));
										v631 = bsl_w(v629, v630, v619);
										v632 = orr_r(v620, v629);
										v633 = bic_r(v621, v632);
										v635 = ceq_r(v625, splat(0u32 as u32));
										v636 = and_r(v633, v635);
										v637 = bsl_w(v636, splat64(v572 as u64), v631);
										v638 = orr_r(v632, v636);
										v639 = bic_r(v633, v638);
										v642 = bsl_w(v639, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v630), v637);
										(v591, v592, v593) = (v642, v601, v602);
										break 'b26;
									} else {
										(v591, v592, v593) = (v619, v601, v602);
										break 'b26;
									}
								} else {
									(v591, v592, v593) = (v608, v601, v602);
									break 'b26;
								}
							} else {
								(v591, v592, v593) = (v573, v452, v453);
								break 'b26;
							}
						}
						(v645, v646, v647, v648, v649) = (v554, v591, v454, v455, v456);
						'l28: loop {
							'b37: {
								v650 = any(&v645);
								if v650 {
									v655 = 1u64.wrapping_shl(32u64 as u32);
									v658 = ne64(and_r(v646, splat64(v655 as u64)), splat64(0u64 as u64));
									v659 = and_r(v645, v658);
									v660 = any(&v659);
									if v660 {
										'b42: {
											v663 = lo::<1, 2>(v646);
											v665 = ceq_r(v663, splat(0u32 as u32));
											v666 = and_r(v659, v665);
											v667 = bsl_w(v666, splat64(v572 as u64), v647);
											v668 = bic_r(v659, v666);
											v669 = any(&v668);
											if v669 {
												'b43: {
													v672 = sub_r(v663, splat(1u32 as u32));
													v673 = (l64(v229)[first(&v668) & 15] as u64);
													v675 = eq64(v229, splat64(v673 as u64));
													v676 = bic_r(v668, v675);
													v677 = (l64(v146)[first(&v668) & 15] as u64);
													v679 = eq64(v146, splat64(v677 as u64));
													v680 = bic_r(v668, v679);
													v681 = orr_r(v676, v680);
													v682 = any(&v681);
													if v682 {
														v690 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v668, v229, v146, v568, 0u32, v672);
														v691 = bsl_w(v668, v690, v648);
														v696 = v691;
														break 'b43;
													} else {
														v693 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v668, v673, v677, v568, 0u32, v672);
														v694 = bsl_w(v668, v693, v648);
														v696 = v694;
														break 'b43;
													}
												}
												v697 = bsl_w(v668, v696, v649);
												v700 = eq64(and_r(v697, splat64(1u64 as u64)), splat64(0u64 as u64));
												v701 = and_r(v668, v700);
												v703 = bsl_w(v701, cat_w(v672, R([vdupq_n_u32(0); 1])), v667);
												v704 = orr_r(v666, v701);
												v705 = bic_r(v668, v704);
												v706 = any(&v705);
												if v706 {
													v709 = lo::<1, 2>(shr64(v697, (2u64 as u32) % 64));
													v712 = cge_r(sub_r(v709, splat(1u32 as u32)), v663);
													v713 = and_r(v705, v712);
													v714 = bsl_w(v713, splat64(v572 as u64), v703);
													v715 = orr_r(v704, v713);
													v716 = bic_r(v705, v715);
													v717 = any(&v716);
													if v717 {
														v720 = sub_r(v663, v709);
														v723 = ne64(and_r(v697, splat64(2u64 as u64)), splat64(0u64 as u64));
														v724 = and_r(v716, v723);
														v725 = cat_w(v720, R([vdupq_n_u32(0); 1]));
														v726 = bsl_w(v724, v725, v714);
														v727 = orr_r(v715, v724);
														v728 = bic_r(v716, v727);
														v730 = ceq_r(v720, splat(0u32 as u32));
														v731 = and_r(v728, v730);
														v732 = bsl_w(v731, splat64(v572 as u64), v726);
														v733 = orr_r(v727, v731);
														v734 = bic_r(v728, v733);
														v736 = bsl_w(v734, orr_r(splat64(v655 as u64), v725), v732);
														(v685, v686, v687) = (v736, v696, v697);
														break 'b42;
													} else {
														(v685, v686, v687) = (v714, v696, v697);
														break 'b42;
													}
												} else {
													(v685, v686, v687) = (v703, v696, v697);
													break 'b42;
												}
											} else {
												(v685, v686, v687) = (v667, v648, v649);
												break 'b42;
											}
										}
										v688 = bsl_w(v659, v685, v646);
										(v645, v646, v647, v648, v649) = (v659, v688, v685, v686, v687);
										continue 'l28;
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v653 = bsl_r(v554, (lo::<1, 2>(v646)), v533);
							(v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498) = (v653, v513, v514, v532, v531, v550, v591, v592, v593, v647, v648, v649);
							break 'b6;
						}
					} else {
						(v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498) = (v533, v513, v514, v532, v531, v550, v451, v452, v453, v454, v455, v456);
						break 'b6;
					}
				} else {
					(v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498) = (v533, v513, v514, v532, v531, v450, v451, v452, v453, v454, v455, v456);
					break 'b6;
				}
			} else {
				(v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498) = (splat(4294967295u32 as u32), v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456);
				break 'b6;
			}
		}
		'b14: {
			v499 = v445.wrapping_mul(64u32);
			stj_u32(v13, v487, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v499 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v505 = any(&v13);
			if v505 {
				v739 = v445.wrapping_add(1u32);
				if v505 {
					if ((v739 < 32u32)) {
						(v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (v739, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498);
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
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(80) as *mut u32).write_unaligned(v58);
		(st.add(96) as *mut u64).write_unaligned(v94);
		(st.add(240) as *mut R<1>).write_unaligned(v151);
		(st.add(304) as *mut R<1>).write_unaligned(v156);
		(st.add(496) as *mut u64).write_unaligned(v175);
		(st.add(640) as *mut u32).write_unaligned(v230);
		(st.add(656) as *mut bool).write_unaligned(v505);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(467, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: u64;
	let mut v230: u32;
	let mut v505: bool;
	let mut v33: u64;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v469: u32;
	let mut v749: u32;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v1234: u32;
	let mut v783: bool;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v812: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v787: R<2>;
	let mut v790: R<1>;
	let mut v793: R<2>;
	let mut v795: R<1>;
	let mut v796: u64;
	let mut v798: u32;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v829: u64;
	let mut v830: u64;
	let mut v832: u32;
	let mut v835: R<2>;
	let mut v838: R<1>;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v843: R<2>;
	let mut v847: R<2>;
	let mut v845: bool;
	let mut v848: R<1>;
	let mut v851: R<2>;
	let mut v853: u64;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: u64;
	let mut v861: R<2>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v865: u64;
	let mut v867: u32;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v1068: R<1>;
	let mut v1069: u64;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: u64;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v875: u64;
	let mut v876: u64;
	let mut v878: u32;
	let mut v881: R<2>;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v886: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1091: R<2>;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v887: R<1>;
	let mut v1092: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v1140: bool;
	let mut v890: R<2>;
	let mut v892: bool;
	let mut v1104: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<2>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: bool;
	let mut v1146: u64;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: bool;
	let mut v894: u64;
	let mut v896: u32;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v1115: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<2>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1132: R<2>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: bool;
	let mut v1143: R<1>;
	let mut v904: u64;
	let mut v905: u64;
	let mut v907: u32;
	let mut v910: R<2>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v915: R<2>;
	let mut v1163: R<1>;
	let mut v1164: u64;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: u64;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: bool;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1231: R<1>;
	let mut v916: R<1>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1187: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1179: R<2>;
	let mut v919: R<2>;
	let mut v921: bool;
	let mut v1188: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1194: R<2>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: bool;
	let mut v923: u64;
	let mut v925: u32;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v1200: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<2>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: bool;
	let mut v933: u64;
	let mut v934: u64;
	let mut v936: u32;
	let mut v939: R<2>;
	let mut v940: R<1>;
	let mut v943: R<1>;
	let mut v944: R<2>;
	let mut v1211: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<2>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1227: R<2>;
	let mut v945: R<1>;
	let mut v948: R<2>;
	let mut v950: bool;
	let mut v952: u64;
	let mut v954: u32;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v962: u64;
	let mut v963: u64;
	let mut v965: u32;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v973: R<2>;
	let mut v974: R<1>;
	let mut v977: R<2>;
	let mut v979: bool;
	let mut v981: u64;
	let mut v983: u32;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v991: u64;
	let mut v992: u64;
	let mut v994: u32;
	let mut v997: R<2>;
	let mut v998: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<2>;
	let mut v1003: R<1>;
	let mut v1006: R<2>;
	let mut v1008: bool;
	let mut v1010: u64;
	let mut v1012: u32;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1020: u64;
	let mut v1021: u64;
	let mut v1023: u32;
	let mut v1026: R<2>;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<2>;
	let mut v1032: R<1>;
	let mut v1035: R<2>;
	let mut v1037: bool;
	let mut v1039: u64;
	let mut v1041: u32;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: bool;
	let mut v1049: u64;
	let mut v1050: u64;
	let mut v1052: u32;
	let mut v1055: R<2>;
	let mut v1056: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<2>;
	let mut v1061: R<1>;
	let mut v1064: R<2>;
	let mut v1066: R<2>;
	v33 = (cx.tg as u64).wrapping_add(8192);
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64).wrapping_add(0);
	v31 = R([vdupq_n_u32(0); 1]);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const u64).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v175 = (st.add(496) as *const u64).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	v505 = (st.add(656) as *const bool).read_unaligned();
	'b3: {
		v469 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v469 < 256u32)) {
			v749 = v469;
			break 'b3;
		} else {
			v749 = 256u32;
			break 'b3;
		}
	}
	(v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v762 = any(&v751);
			if v762 {
				v767 = clt_r(v752, splat(v749 as u32));
				v768 = and_r(v751, v767);
				v769 = any(&v768);
				if v769 {
					v775 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v768, v752), 4);
					v776 = R(core::array::from_fn(|r| vshlq_u32(v775.0[r], vdupq_n_s32(-5))));
					v777 = add_r(splat(v230 as u32), v776);
					(v780, v781, v782) = (v768, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v783 = any(&v780);
							if v783 {
								v806 = cgt_r(sub_r(v781, v782), splat(1u32 as u32));
								v807 = and_r(v780, v806);
								v808 = any(&v807);
								if v808 {
									v812 = R(core::array::from_fn(|r| vshlq_u32(add_r(v782, v781).0[r], vdupq_n_s32(-1))));
									v817 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v807, v812), 136);
									v818 = R(core::array::from_fn(|r| vshlq_u32(v817.0[r], vdupq_n_s32(-5))));
									v822 = cle_r(add_r(v818, mul_r(splat(2u32 as u32), v812)), v777);
									v823 = and_r(v807, v822);
									v824 = bic_r(v807, v822);
									v825 = bsl_r(v823, v812, v782);
									v826 = bsl_r(v824, v812, v781);
									(v780, v781, v782) = (v807, v826, v825);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v787 = add64(splat64(v14 as u64), mul64(cat_w(v782, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v790 = add_r(mul_r(and_r(v775, splat(31)), splat(64u32 as u32)), v776);
							v793 = add64(splat64(v32 as u64), mul64(cat_w(v790, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v795 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v768, v782), 136);
							v796 = (((v175 as u64)) as *const u64).read_unaligned();
							v798 = (((v796.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v800 = ceq_r(splat(v798 as u32), v795);
							v801 = and_r(v768, v800);
							v802 = any(&v801);
							if v802 {
								v829 = (((v94 as u64)) as *const u64).read_unaligned();
								v830 = (((v175 as u64)) as *const u64).read_unaligned();
								v832 = (((v830.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v835 = bsl_w(v801, splat64(v829.wrapping_sub(((v832 as u64))) as u64), v753);
								(v838, v839) = (v801, v835);
								break 'b18;
							} else {
								(v838, v839) = (v31, v753);
								break 'b18;
							}
						}
						'b21: {
							v840 = bic_r(v768, v838);
							if ((v798 == 0u32)) {
								v843 = bsl_w(v840, splat64(0u64 as u64), v839);
								v847 = v843;
								break 'b21;
							} else {
								v845 = any(&v840);
								if v845 {
									'b31: {
										v865 = (((v175 as u64)) as *const u64).read_unaligned();
										v867 = (((v865.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v869 = ceq_r(splat(v867 as u32), v795);
										v870 = and_r(v840, v869);
										v871 = any(&v870);
										if v871 {
											v875 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v876 = (((v175 as u64)) as *const u64).read_unaligned();
											v878 = (((v876.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v881 = bsl_w(v870, splat64(v875.wrapping_sub(((v878 as u64))) as u64), v839);
											v882 = orr_r(v838, v870);
											(v885, v886) = (v882, v881);
											break 'b31;
										} else {
											(v885, v886) = (v838, v839);
											break 'b31;
										}
									}
									v887 = bic_r(v840, v885);
									if ((v867 == 0u32)) {
										v890 = bsl_w(v887, splat64(0u64 as u64), v886);
										v847 = v890;
										break 'b21;
									} else {
										v892 = any(&v887);
										if v892 {
											'b53: {
												v894 = (((v175 as u64)) as *const u64).read_unaligned();
												v896 = (((v894.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v898 = ceq_r(splat(v896 as u32), v795);
												v899 = and_r(v887, v898);
												v900 = any(&v899);
												if v900 {
													v904 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v905 = (((v175 as u64)) as *const u64).read_unaligned();
													v907 = (((v905.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v910 = bsl_w(v899, splat64(v904.wrapping_sub(((v907 as u64))) as u64), v886);
													v911 = orr_r(v885, v899);
													(v914, v915) = (v911, v910);
													break 'b53;
												} else {
													(v914, v915) = (v885, v886);
													break 'b53;
												}
											}
											v916 = bic_r(v887, v914);
											if ((v896 == 0u32)) {
												v919 = bsl_w(v916, splat64(0u64 as u64), v915);
												v847 = v919;
												break 'b21;
											} else {
												v921 = any(&v916);
												if v921 {
													'b68: {
														v923 = (((v175 as u64)) as *const u64).read_unaligned();
														v925 = (((v923.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v927 = ceq_r(splat(v925 as u32), v795);
														v928 = and_r(v916, v927);
														v929 = any(&v928);
														if v929 {
															v933 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v934 = (((v175 as u64)) as *const u64).read_unaligned();
															v936 = (((v934.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v939 = bsl_w(v928, splat64(v933.wrapping_sub(((v936 as u64))) as u64), v915);
															v940 = orr_r(v914, v928);
															(v943, v944) = (v940, v939);
															break 'b68;
														} else {
															(v943, v944) = (v914, v915);
															break 'b68;
														}
													}
													v945 = bic_r(v916, v943);
													if ((v925 == 0u32)) {
														v948 = bsl_w(v945, splat64(0u64 as u64), v944);
														v847 = v948;
														break 'b21;
													} else {
														v950 = any(&v945);
														if v950 {
															'b75: {
																v952 = (((v175 as u64)) as *const u64).read_unaligned();
																v954 = (((v952.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v956 = ceq_r(splat(v954 as u32), v795);
																v957 = and_r(v945, v956);
																v958 = any(&v957);
																if v958 {
																	v962 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v963 = (((v175 as u64)) as *const u64).read_unaligned();
																	v965 = (((v963.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v968 = bsl_w(v957, splat64(v962.wrapping_sub(((v965 as u64))) as u64), v944);
																	v969 = orr_r(v943, v957);
																	(v972, v973) = (v969, v968);
																	break 'b75;
																} else {
																	(v972, v973) = (v943, v944);
																	break 'b75;
																}
															}
															v974 = bic_r(v945, v972);
															if ((v954 == 0u32)) {
																v977 = bsl_w(v974, splat64(0u64 as u64), v973);
																v847 = v977;
																break 'b21;
															} else {
																v979 = any(&v974);
																if v979 {
																	'b82: {
																		v981 = (((v175 as u64)) as *const u64).read_unaligned();
																		v983 = (((v981.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v985 = ceq_r(splat(v983 as u32), v795);
																		v986 = and_r(v974, v985);
																		v987 = any(&v986);
																		if v987 {
																			v991 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v992 = (((v175 as u64)) as *const u64).read_unaligned();
																			v994 = (((v992.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v997 = bsl_w(v986, splat64(v991.wrapping_sub(((v994 as u64))) as u64), v973);
																			v998 = orr_r(v972, v986);
																			(v1001, v1002) = (v998, v997);
																			break 'b82;
																		} else {
																			(v1001, v1002) = (v972, v973);
																			break 'b82;
																		}
																	}
																	v1003 = bic_r(v974, v1001);
																	if ((v983 == 0u32)) {
																		v1006 = bsl_w(v1003, splat64(0u64 as u64), v1002);
																		v847 = v1006;
																		break 'b21;
																	} else {
																		v1008 = any(&v1003);
																		if v1008 {
																			'b89: {
																				v1010 = (((v175 as u64)) as *const u64).read_unaligned();
																				v1012 = (((v1010.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1014 = ceq_r(splat(v1012 as u32), v795);
																				v1015 = and_r(v1003, v1014);
																				v1016 = any(&v1015);
																				if v1016 {
																					v1020 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1021 = (((v175 as u64)) as *const u64).read_unaligned();
																					v1023 = (((v1021.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1026 = bsl_w(v1015, splat64(v1020.wrapping_sub(((v1023 as u64))) as u64), v1002);
																					v1027 = orr_r(v1001, v1015);
																					(v1030, v1031) = (v1027, v1026);
																					break 'b89;
																				} else {
																					(v1030, v1031) = (v1001, v1002);
																					break 'b89;
																				}
																			}
																			v1032 = bic_r(v1003, v1030);
																			if ((v1012 == 0u32)) {
																				v1035 = bsl_w(v1032, splat64(0u64 as u64), v1031);
																				v847 = v1035;
																				break 'b21;
																			} else {
																				v1037 = any(&v1032);
																				if v1037 {
																					'b96: {
																						v1039 = (((v175 as u64)) as *const u64).read_unaligned();
																						v1041 = (((v1039.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1043 = ceq_r(splat(v1041 as u32), v795);
																						v1044 = and_r(v1032, v1043);
																						v1045 = any(&v1044);
																						if v1045 {
																							v1049 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1050 = (((v175 as u64)) as *const u64).read_unaligned();
																							v1052 = (((v1050.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1055 = bsl_w(v1044, splat64(v1049.wrapping_sub(((v1052 as u64))) as u64), v1031);
																							v1056 = orr_r(v1030, v1044);
																							(v1059, v1060) = (v1056, v1055);
																							break 'b96;
																						} else {
																							(v1059, v1060) = (v1030, v1031);
																							break 'b96;
																						}
																					}
																					v1061 = bic_r(v1032, v1059);
																					if ((v1041 == 0u32)) {
																						v1064 = bsl_w(v1061, splat64(0u64 as u64), v1060);
																						v847 = v1064;
																						break 'b21;
																					} else {
																						v1066 = bsl_w(v1061, splat64(0u64 as u64), v1060);
																						v847 = v1066;
																						break 'b21;
																					}
																				} else {
																					v847 = v1031;
																					break 'b21;
																				}
																			}
																		} else {
																			v847 = v1002;
																			break 'b21;
																		}
																	}
																} else {
																	v847 = v973;
																	break 'b21;
																}
															}
														} else {
															v847 = v944;
															break 'b21;
														}
													}
												} else {
													v847 = v915;
													break 'b21;
												}
											}
										} else {
											v847 = v886;
											break 'b21;
										}
									}
								} else {
									v847 = v839;
									break 'b21;
								}
							}
						}
						'b30: {
							v848 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v768, v782), 136);
							v851 = bsl_w(v768, add64(v847, cat_w(v848, R([vdupq_n_u32(0); 1]))), v754);
							v853 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v854 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v768, v790), 4);
							v856 = and_r(v854, splat(((!2147483648u32)) as u32));
							v858 = ceq_r(v856, splat(0u32 as u32));
							v859 = and_r(v768, v858);
							v860 = (4294967295u32 as u64);
							v861 = bsl_w(v859, splat64(v860 as u64), v755);
							v862 = bic_r(v768, v859);
							v863 = any(&v862);
							if v863 {
								'b32: {
									v1068 = sub_r(v856, splat(1u32 as u32));
									v1069 = (l64(v851)[first(&v862) & 15] as u64);
									v1071 = eq64(v851, splat64(v1069 as u64));
									v1072 = bic_r(v862, v1071);
									v1073 = (l64(v787)[first(&v862) & 15] as u64);
									v1075 = eq64(v787, splat64(v1073 as u64));
									v1076 = bic_r(v862, v1075);
									v1077 = orr_r(v1072, v1076);
									v1078 = any(&v1077);
									if v1078 {
										v1085 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v862, v851, v787, v853, 0u32, v1068);
										v1086 = bsl_w(v862, v1085, v756);
										v1091 = v1086;
										break 'b32;
									} else {
										v1088 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v862, v1069, v1073, v853, 0u32, v1068);
										v1089 = bsl_w(v862, v1088, v756);
										v1091 = v1089;
										break 'b32;
									}
								}
								v1092 = bsl_w(v862, v1091, v757);
								v1095 = eq64(and_r(v1092, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1096 = and_r(v862, v1095);
								v1098 = bsl_w(v1096, cat_w(v1068, R([vdupq_n_u32(0); 1])), v861);
								v1099 = orr_r(v859, v1096);
								v1100 = bic_r(v862, v1099);
								v1101 = any(&v1100);
								if v1101 {
									v1104 = lo::<1, 2>(shr64(v1092, (2u64 as u32) % 64));
									v1107 = cge_r(sub_r(v1104, splat(1u32 as u32)), v856);
									v1108 = and_r(v1100, v1107);
									v1109 = bsl_w(v1108, splat64(v860 as u64), v1098);
									v1110 = orr_r(v1099, v1108);
									v1111 = bic_r(v1100, v1110);
									v1112 = any(&v1111);
									if v1112 {
										v1115 = sub_r(v856, v1104);
										v1118 = ne64(and_r(v1092, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1119 = and_r(v1111, v1118);
										v1120 = cat_w(v1115, R([vdupq_n_u32(0); 1]));
										v1121 = bsl_w(v1119, v1120, v1109);
										v1122 = orr_r(v1110, v1119);
										v1123 = bic_r(v1111, v1122);
										v1125 = ceq_r(v1115, splat(0u32 as u32));
										v1126 = and_r(v1123, v1125);
										v1127 = bsl_w(v1126, splat64(v860 as u64), v1121);
										v1128 = orr_r(v1122, v1126);
										v1129 = bic_r(v1123, v1128);
										v1132 = bsl_w(v1129, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1120), v1127);
										(v1081, v1082, v1083) = (v1132, v1091, v1092);
										break 'b30;
									} else {
										(v1081, v1082, v1083) = (v1109, v1091, v1092);
										break 'b30;
									}
								} else {
									(v1081, v1082, v1083) = (v1098, v1091, v1092);
									break 'b30;
								}
							} else {
								(v1081, v1082, v1083) = (v861, v756, v757);
								break 'b30;
							}
						}
						(v1135, v1136, v1137, v1138, v1139) = (v768, v1081, v758, v759, v760);
						'l33: loop {
							'b46: {
								v1140 = any(&v1135);
								if v1140 {
									v1146 = 1u64.wrapping_shl(32u64 as u32);
									v1149 = ne64(and_r(v1136, splat64(v1146 as u64)), splat64(0u64 as u64));
									v1150 = and_r(v1135, v1149);
									v1151 = any(&v1150);
									if v1151 {
										'b56: {
											v1154 = lo::<1, 2>(v1136);
											v1156 = ceq_r(v1154, splat(0u32 as u32));
											v1157 = and_r(v1150, v1156);
											v1158 = bsl_w(v1157, splat64(v860 as u64), v1137);
											v1159 = bic_r(v1150, v1157);
											v1160 = any(&v1159);
											if v1160 {
												'b59: {
													v1163 = sub_r(v1154, splat(1u32 as u32));
													v1164 = (l64(v851)[first(&v1159) & 15] as u64);
													v1166 = eq64(v851, splat64(v1164 as u64));
													v1167 = bic_r(v1159, v1166);
													v1168 = (l64(v787)[first(&v1159) & 15] as u64);
													v1170 = eq64(v787, splat64(v1168 as u64));
													v1171 = bic_r(v1159, v1170);
													v1172 = orr_r(v1167, v1171);
													v1173 = any(&v1172);
													if v1173 {
														v1181 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1159, v851, v787, v853, 0u32, v1163);
														v1182 = bsl_w(v1159, v1181, v1138);
														v1187 = v1182;
														break 'b59;
													} else {
														v1184 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1159, v1164, v1168, v853, 0u32, v1163);
														v1185 = bsl_w(v1159, v1184, v1138);
														v1187 = v1185;
														break 'b59;
													}
												}
												v1188 = bsl_w(v1159, v1187, v1139);
												v1191 = eq64(and_r(v1188, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1192 = and_r(v1159, v1191);
												v1194 = bsl_w(v1192, cat_w(v1163, R([vdupq_n_u32(0); 1])), v1158);
												v1195 = orr_r(v1157, v1192);
												v1196 = bic_r(v1159, v1195);
												v1197 = any(&v1196);
												if v1197 {
													v1200 = lo::<1, 2>(shr64(v1188, (2u64 as u32) % 64));
													v1203 = cge_r(sub_r(v1200, splat(1u32 as u32)), v1154);
													v1204 = and_r(v1196, v1203);
													v1205 = bsl_w(v1204, splat64(v860 as u64), v1194);
													v1206 = orr_r(v1195, v1204);
													v1207 = bic_r(v1196, v1206);
													v1208 = any(&v1207);
													if v1208 {
														v1211 = sub_r(v1154, v1200);
														v1214 = ne64(and_r(v1188, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1215 = and_r(v1207, v1214);
														v1216 = cat_w(v1211, R([vdupq_n_u32(0); 1]));
														v1217 = bsl_w(v1215, v1216, v1205);
														v1218 = orr_r(v1206, v1215);
														v1219 = bic_r(v1207, v1218);
														v1221 = ceq_r(v1211, splat(0u32 as u32));
														v1222 = and_r(v1219, v1221);
														v1223 = bsl_w(v1222, splat64(v860 as u64), v1217);
														v1224 = orr_r(v1218, v1222);
														v1225 = bic_r(v1219, v1224);
														v1227 = bsl_w(v1225, orr_r(splat64(v1146 as u64), v1216), v1223);
														(v1176, v1177, v1178) = (v1227, v1187, v1188);
														break 'b56;
													} else {
														(v1176, v1177, v1178) = (v1205, v1187, v1188);
														break 'b56;
													}
												} else {
													(v1176, v1177, v1178) = (v1194, v1187, v1188);
													break 'b56;
												}
											} else {
												(v1176, v1177, v1178) = (v1158, v1138, v1139);
												break 'b56;
											}
										}
										v1179 = bsl_w(v1150, v1176, v1136);
										(v1135, v1136, v1137, v1138, v1139) = (v1150, v1179, v1176, v1177, v1178);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1143 = bsl_r(v768, (lo::<1, 2>(v1136)), v761);
							{ let i = words1(v790); stj_u32(v768, v1143, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v769 {
								v1231 = bsl_r(v768, add_r(v752, splat(64u32 as u32)), v752);
								(v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761) = (v768, v1231, v847, v851, v1081, v1082, v1083, v1137, v1138, v1139, v1143);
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
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v151);
		(st.add(304) as *mut R<1>).write_unaligned(v156);
		(st.add(640) as *mut u32).write_unaligned(v230);
		(st.add(656) as *mut bool).write_unaligned(v505);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(764, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v230: u32;
	let mut v505: bool;
	let mut v1234: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	v505 = (st.add(656) as *const bool).read_unaligned();
	v1234 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(240) as *mut R<1>).write_unaligned(v151);
	(st.add(304) as *mut R<1>).write_unaligned(v156);
	(st.add(640) as *mut u32).write_unaligned(v230);
	(st.add(656) as *mut bool).write_unaligned(v505);
	(st.add(672) as *mut u32).write_unaligned(v1234);
	return 4;
}

/// `label_parents`'s region 4 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v230: u32;
	let mut v505: bool;
	let mut v1234: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1241: u32;
	let mut v1242: u32;
	let mut v1243: R<1>;
	let mut v1246: R<2>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1252: R<1>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1255: bool;
	let mut v1262: R<1>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1271: bool;
	let mut v1275: R<1>;
	let mut v1277: R<1>;
	let mut v1281: R<1>;
	let mut v1285: u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	v505 = (st.add(656) as *const bool).read_unaligned();
	v1234 = (st.add(672) as *const u32).read_unaligned();
	'b4: {
		if v505 {
			v1241 = 0u32;
			'l3: loop {
				'b11: {
					v1242 = v1241.wrapping_mul(64u32);
					v1243 = add_r(splat(v1242 as u32), v93);
					v1246 = add64(splat64(v32 as u64), mul64(cat_w(v1243, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1247 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v13, v1243), 4);
					v1248 = ceq_r(v1247, splat(4294967295u32 as u32));
					v1252 = orr_r(v1248, ceq_r(and_r(v1247, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1253 = and_r(v13, v1252);
					v1254 = bic_r(v13, v1253);
					v1255 = any(&v1254);
					if v1255 {
						v1262 = and_r(v1247, splat(((!2147483648u32)) as u32));
						v1264 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v1262.0[r], vdupq_n_s32(-5)))));
						v1265 = cge_r(v1264, splat(v230 as u32));
						v1269 = and_r(v1265, clt_r(v1264, splat(v230.wrapping_add(64u32) as u32)));
						v1270 = and_r(v1254, v1269);
						v1271 = any(&v1270);
						if v1271 {
							v1275 = mul_r(and_r(v1262, splat(31)), splat(64u32 as u32));
							v1277 = add_r(v1275, sub_r(v1264, splat(v230 as u32)));
							v1281 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1270, v1277), 4);
							stj_u32(v1270, v1281, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v1242 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v505 {
					v1285 = v1241.wrapping_add(1u32);
					if v505 {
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
	if v505 {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v151);
		(st.add(304) as *mut R<1>).write_unaligned(v156);
		(st.add(640) as *mut u32).write_unaligned(v230);
		(st.add(656) as *mut bool).write_unaligned(v505);
		(st.add(672) as *mut u32).write_unaligned(v1234);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(240) as *mut R<1>).write_unaligned(v151);
		(st.add(304) as *mut R<1>).write_unaligned(v156);
		(st.add(640) as *mut u32).write_unaligned(v230);
		(st.add(656) as *mut bool).write_unaligned(v505);
		(st.add(672) as *mut u32).write_unaligned(v1234);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(223)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v230: u32;
	let mut v505: bool;
	let mut v1234: u32;
	let mut v91: R<1>;
	let mut v15: u64;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1296: u32;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v1306: u32;
	let mut v1308: R<1>;
	let mut v1311: R<2>;
	let mut v1312: u32;
	let mut v1313: R<1>;
	let mut v1317: R<1>;
	let mut v1322: u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	v505 = (st.add(656) as *const bool).read_unaligned();
	v1234 = (st.add(672) as *const u32).read_unaligned();
	'b5: {
		if v505 {
			v1296 = v1234.wrapping_add(1u32);
			if v505 {
				if ((v1296 < 3u32)) {
					v1234 = v1296;
					(st.add(16) as *mut R<1>).write_unaligned(v13);
					(st.add(240) as *mut R<1>).write_unaligned(v151);
					(st.add(304) as *mut R<1>).write_unaligned(v156);
					(st.add(640) as *mut u32).write_unaligned(v230);
					(st.add(656) as *mut bool).write_unaligned(v505);
					(st.add(672) as *mut u32).write_unaligned(v1234);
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
	v1236 = v156;
	v1237 = and_r(v13, v1236);
	v1238 = any(&v1237);
	if v1238 {
		if v1238 {
			v1306 = 0u32;
			'l12: loop {
				v1308 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1306 as u32));
				v1311 = add64(splat64(v15 as u64), mul64(cat_w(v1308, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1312 = v1306.wrapping_mul(64u32);
				v1313 = add_r(splat(v1312 as u32), v93);
				v1317 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1237, v1313), 4);
				{ let i = words1(v1308); stj_u32(v1237, v1317, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v230: u32;
	let mut v505: bool;
	let mut v1234: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(240) as *const R<1>).read_unaligned();
	v156 = (st.add(304) as *const R<1>).read_unaligned();
	v230 = (st.add(640) as *const u32).read_unaligned();
	v505 = (st.add(656) as *const bool).read_unaligned();
	v1234 = (st.add(672) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(240) as *mut R<1>).write_unaligned(v151);
	(st.add(304) as *mut R<1>).write_unaligned(v156);
	(st.add(640) as *mut u32).write_unaligned(v230);
	(st.add(656) as *mut bool).write_unaligned(v505);
	(st.add(672) as *mut u32).write_unaligned(v1234);
	return 5;
}

/// `label_parents`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f0(cx: Cx, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v47: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v191: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u64;
	let mut v216: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v223: bool;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v438: R<1>;
	let mut v244: u64;
	let mut v245: u64;
	let mut v247: u32;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v256: R<1>;
	let mut v259: R<2>;
	let mut v261: bool;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v273: u64;
	let mut v274: u64;
	let mut v276: u32;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v290: bool;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v302: u64;
	let mut v303: u64;
	let mut v305: u32;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<2>;
	let mut v319: bool;
	let mut v321: u64;
	let mut v323: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v332: u64;
	let mut v334: u32;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v346: R<2>;
	let mut v348: bool;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u32;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v377: bool;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v389: u64;
	let mut v390: u64;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v406: bool;
	let mut v408: u64;
	let mut v410: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v418: u64;
	let mut v419: u64;
	let mut v421: u32;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as u64);
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v31 = R([vdupq_n_u32(0); 1]);
		v32 = (cx.tg as u64).wrapping_add(0);
		v33 = (cx.tg as u64).wrapping_add(8192);
		v37 = 0u64;
		v39 = 0u32;
		v47 = 0u64;
		v58 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return 4294967295;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return 4294967295;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v94 = (cx.fp as u64).wrapping_add(12032);
	v95 = (cx.fp as u64).wrapping_add(29440);
	(((v95 as u64)) as *mut u64).write_unaligned(v17);
	v97 = (cx.fp as u64).wrapping_add(29448);
	(((v97 as u64)) as *mut u64).write_unaligned(v18);
	v99 = (cx.fp as u64).wrapping_add(29456);
	(((v99 as u64)) as *mut u64).write_unaligned(v19);
	v101 = (cx.fp as u64).wrapping_add(29464);
	(((v101 as u64)) as *mut u64).write_unaligned(v20);
	v103 = (cx.fp as u64).wrapping_add(29472);
	(((v103 as u64)) as *mut u64).write_unaligned(v21);
	v105 = (cx.fp as u64).wrapping_add(29480);
	(((v105 as u64)) as *mut u64).write_unaligned(v22);
	v107 = (cx.fp as u64).wrapping_add(29488);
	(((v107 as u64)) as *mut u64).write_unaligned(v23);
	v109 = (cx.fp as u64).wrapping_add(29496);
	(((v109 as u64)) as *mut u64).write_unaligned(v24);
	v111 = (cx.fp as u64).wrapping_add(29504);
	(((v111 as u64)) as *mut u64).write_unaligned(v25);
	v113 = (cx.fp as u64).wrapping_add(31744);
	core::ptr::copy((v95 as u64) as *const u8, (v113 as u64) as *mut u8, 72);
	v115 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v113 as u64) as *const u8, (v115 as u64) as *mut u8, 72);
	v117 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 72);
	v119 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v117 as u64) as *const u8, (v119 as u64) as *mut u8, 72);
	v121 = (cx.fp as u64).wrapping_add(30024);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v121 as u64)) as *mut u64).write_unaligned(v14.wrapping_add(((((v124 & ((!63u64)))) as u64))));
	v130 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v119 as u64) as *const u8, (v130 as u64) as *mut u8, 80);
	v132 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v130 as u64) as *const u8, (v132 as u64) as *mut u8, 80);
	core::ptr::copy((v132 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v139, v140, v141) = (v13, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v185 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v186 = and_r(v139, v185);
					v187 = any(&v186);
					if v187 {
						v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v196 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v186, v191), 136);
						v197 = R(core::array::from_fn(|r| vshlq_u32(v196.0[r], vdupq_n_s32(-5))));
						v201 = cle_r(add_r(v197, mul_r(splat(2u32 as u32), v191)), v91);
						v202 = and_r(v186, v201);
						v203 = bic_r(v186, v201);
						v204 = bsl_r(v202, v191, v141);
						v205 = bsl_r(v203, v191, v140);
						(v139, v140, v141) = (v186, v205, v204);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v146 = add64(splat64(v14 as u64), mul64(cat_w(v141, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v148 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, v141, 136);
				v149 = R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-5))));
				v151 = add_r(v149, mul_r(splat(2u32 as u32), v141));
				v153 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, v141, 136);
				v154 = sub_r(v91, v151);
				v155 = cge_r(v91, v151);
				v156 = clt_r(v91, splat(v60 as u32));
				v157 = and_r(v155, v156);
				v158 = mul_r(v154, splat(32u32 as u32));
				v162 = ceq_r(and_r(v157, clt_r(v158, v153)), R([vdupq_n_u32(0); 1]));
				v163 = bic_r(v13, v162);
				v166 = cle_r(add_r(v158, splat(32u32 as u32)), v153);
				v167 = bic_r(v163, v166);
				v172 = bsl_r(v163, bsl_r(v167, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v153, v158).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v174 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, v141, 136);
				v175 = v94.wrapping_add(64u64);
				v176 = (((v175 as u64)) as *const u64).read_unaligned();
				v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = ceq_r(splat(v178 as u32), v174);
				v181 = any(&v180);
				if v181 {
					v208 = (((v94 as u64)) as *const u64).read_unaligned();
					v209 = (((v175 as u64)) as *const u64).read_unaligned();
					v211 = (((v209.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v213 = v208.wrapping_sub(((v211 as u64)));
					(v216, v217) = (v180, v213);
					break 'b20;
				} else {
					(v216, v217) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v218 = bic_r(v13, v216);
				if ((v178 == 0u32)) {
					v221 = bsl_w(v218, splat64(0u64 as u64), splat64(v217 as u64));
					v225 = v221;
					break 'b23;
				} else {
					v223 = any(&v218);
					if v223 {
						'b31: {
							v234 = (((v175 as u64)) as *const u64).read_unaligned();
							v236 = (((v234.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v238 = ceq_r(splat(v236 as u32), v174);
							v239 = and_r(v218, v238);
							v240 = any(&v239);
							if v240 {
								v244 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v245 = (((v175 as u64)) as *const u64).read_unaligned();
								v247 = (((v245.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v250 = bsl_w(v239, splat64(v244.wrapping_sub(((v247 as u64))) as u64), splat64(v217 as u64));
								v251 = orr_r(v216, v239);
								(v254, v255) = (v251, v250);
								break 'b31;
							} else {
								(v254, v255) = (v216, splat64(v217 as u64));
								break 'b31;
							}
						}
						v256 = bic_r(v218, v254);
						if ((v236 == 0u32)) {
							v259 = bsl_w(v256, splat64(0u64 as u64), v255);
							v225 = v259;
							break 'b23;
						} else {
							v261 = any(&v256);
							if v261 {
								'b38: {
									v263 = (((v175 as u64)) as *const u64).read_unaligned();
									v265 = (((v263.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v267 = ceq_r(splat(v265 as u32), v174);
									v268 = and_r(v256, v267);
									v269 = any(&v268);
									if v269 {
										v273 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v274 = (((v175 as u64)) as *const u64).read_unaligned();
										v276 = (((v274.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v279 = bsl_w(v268, splat64(v273.wrapping_sub(((v276 as u64))) as u64), v255);
										v280 = orr_r(v254, v268);
										(v283, v284) = (v280, v279);
										break 'b38;
									} else {
										(v283, v284) = (v254, v255);
										break 'b38;
									}
								}
								v285 = bic_r(v256, v283);
								if ((v265 == 0u32)) {
									v288 = bsl_w(v285, splat64(0u64 as u64), v284);
									v225 = v288;
									break 'b23;
								} else {
									v290 = any(&v285);
									if v290 {
										'b45: {
											v292 = (((v175 as u64)) as *const u64).read_unaligned();
											v294 = (((v292.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v296 = ceq_r(splat(v294 as u32), v174);
											v297 = and_r(v285, v296);
											v298 = any(&v297);
											if v298 {
												v302 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v303 = (((v175 as u64)) as *const u64).read_unaligned();
												v305 = (((v303.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v308 = bsl_w(v297, splat64(v302.wrapping_sub(((v305 as u64))) as u64), v284);
												v309 = orr_r(v283, v297);
												(v312, v313) = (v309, v308);
												break 'b45;
											} else {
												(v312, v313) = (v283, v284);
												break 'b45;
											}
										}
										v314 = bic_r(v285, v312);
										if ((v294 == 0u32)) {
											v317 = bsl_w(v314, splat64(0u64 as u64), v313);
											v225 = v317;
											break 'b23;
										} else {
											v319 = any(&v314);
											if v319 {
												'b52: {
													v321 = (((v175 as u64)) as *const u64).read_unaligned();
													v323 = (((v321.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v325 = ceq_r(splat(v323 as u32), v174);
													v326 = and_r(v314, v325);
													v327 = any(&v326);
													if v327 {
														v331 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v332 = (((v175 as u64)) as *const u64).read_unaligned();
														v334 = (((v332.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v337 = bsl_w(v326, splat64(v331.wrapping_sub(((v334 as u64))) as u64), v313);
														v338 = orr_r(v312, v326);
														(v341, v342) = (v338, v337);
														break 'b52;
													} else {
														(v341, v342) = (v312, v313);
														break 'b52;
													}
												}
												v343 = bic_r(v314, v341);
												if ((v323 == 0u32)) {
													v346 = bsl_w(v343, splat64(0u64 as u64), v342);
													v225 = v346;
													break 'b23;
												} else {
													v348 = any(&v343);
													if v348 {
														'b59: {
															v350 = (((v175 as u64)) as *const u64).read_unaligned();
															v352 = (((v350.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v354 = ceq_r(splat(v352 as u32), v174);
															v355 = and_r(v343, v354);
															v356 = any(&v355);
															if v356 {
																v360 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v361 = (((v175 as u64)) as *const u64).read_unaligned();
																v363 = (((v361.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v366 = bsl_w(v355, splat64(v360.wrapping_sub(((v363 as u64))) as u64), v342);
																v367 = orr_r(v341, v355);
																(v370, v371) = (v367, v366);
																break 'b59;
															} else {
																(v370, v371) = (v341, v342);
																break 'b59;
															}
														}
														v372 = bic_r(v343, v370);
														if ((v352 == 0u32)) {
															v375 = bsl_w(v372, splat64(0u64 as u64), v371);
															v225 = v375;
															break 'b23;
														} else {
															v377 = any(&v372);
															if v377 {
																'b66: {
																	v379 = (((v175 as u64)) as *const u64).read_unaligned();
																	v381 = (((v379.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v383 = ceq_r(splat(v381 as u32), v174);
																	v384 = and_r(v372, v383);
																	v385 = any(&v384);
																	if v385 {
																		v389 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v390 = (((v175 as u64)) as *const u64).read_unaligned();
																		v392 = (((v390.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v395 = bsl_w(v384, splat64(v389.wrapping_sub(((v392 as u64))) as u64), v371);
																		v396 = orr_r(v370, v384);
																		(v399, v400) = (v396, v395);
																		break 'b66;
																	} else {
																		(v399, v400) = (v370, v371);
																		break 'b66;
																	}
																}
																v401 = bic_r(v372, v399);
																if ((v381 == 0u32)) {
																	v404 = bsl_w(v401, splat64(0u64 as u64), v400);
																	v225 = v404;
																	break 'b23;
																} else {
																	v406 = any(&v401);
																	if v406 {
																		'b73: {
																			v408 = (((v175 as u64)) as *const u64).read_unaligned();
																			v410 = (((v408.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v412 = ceq_r(splat(v410 as u32), v174);
																			v413 = and_r(v401, v412);
																			v414 = any(&v413);
																			if v414 {
																				v418 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v419 = (((v175 as u64)) as *const u64).read_unaligned();
																				v421 = (((v419.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v424 = bsl_w(v413, splat64(v418.wrapping_sub(((v421 as u64))) as u64), v400);
																				v425 = orr_r(v399, v413);
																				(v428, v429) = (v425, v424);
																				break 'b73;
																			} else {
																				(v428, v429) = (v399, v400);
																				break 'b73;
																			}
																		}
																		v430 = bic_r(v401, v428);
																		if ((v410 == 0u32)) {
																			v433 = bsl_w(v430, splat64(0u64 as u64), v429);
																			v225 = v433;
																			break 'b23;
																		} else {
																			v435 = bsl_w(v430, splat64(0u64 as u64), v429);
																			v225 = v435;
																			break 'b23;
																		}
																	} else {
																		v225 = v400;
																		break 'b23;
																	}
																}
															} else {
																v225 = v371;
																break 'b23;
															}
														}
													} else {
														v225 = v342;
														break 'b23;
													}
												}
											} else {
												v225 = v313;
												break 'b23;
											}
										}
									} else {
										v225 = v284;
										break 'b23;
									}
								}
							} else {
								v225 = v255;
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
				v226 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, v141, 136);
				v228 = add64(v225, cat_w(v226, R([vdupq_n_u32(0); 1])));
				v229 = v92.wrapping_mul(64u32);
				v231 = ceq_r(v93, splat(0u32 as u32));
				v232 = any(&v231);
				if v232 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v231); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(688) as *mut u32).write_unaligned(v58);
			(st.add(704) as *mut u64).write_unaligned(v94);
			(st.add(720) as *mut R<2>).write_unaligned(v146);
			(st.add(848) as *mut R<1>).write_unaligned(v151);
			(st.add(912) as *mut R<1>).write_unaligned(v156);
			(st.add(976) as *mut R<1>).write_unaligned(v158);
			(st.add(1040) as *mut R<1>).write_unaligned(v172);
			(st.add(1104) as *mut u64).write_unaligned(v175);
			(st.add(1120) as *mut R<2>).write_unaligned(v228);
			(st.add(1248) as *mut u32).write_unaligned(v229);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(441, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: u64;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: u64;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: u64;
	let mut v465: u64;
	let mut v466: R<1>;
	let mut v467: u64;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: u64;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v506: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v491: u32;
	let mut v497: u32;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v735: u32;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v553: R<2>;
	let mut v559: bool;
	let mut v561: u64;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v566: R<2>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v571: R<1>;
	let mut v572: u64;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: u64;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v594: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v638: R<1>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v595: R<2>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v643: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v648: u64;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v635: R<2>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<2>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v646: R<1>;
	let mut v665: R<1>;
	let mut v666: u64;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: u64;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v689: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v681: R<2>;
	let mut v690: R<2>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v702: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<2>;
	v37 = 0u64;
	v39 = 0u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v33 = (cx.tg as u64).wrapping_add(8192);
	v58 = (st.add(688) as *const u32).read_unaligned();
	v94 = (st.add(704) as *const u64).read_unaligned();
	v146 = (st.add(720) as *const R<2>).read_unaligned();
	v151 = (st.add(848) as *const R<1>).read_unaligned();
	v156 = (st.add(912) as *const R<1>).read_unaligned();
	v158 = (st.add(976) as *const R<1>).read_unaligned();
	v172 = (st.add(1040) as *const R<1>).read_unaligned();
	v175 = (st.add(1104) as *const u64).read_unaligned();
	v228 = (st.add(1120) as *const R<2>).read_unaligned();
	v229 = (st.add(1248) as *const u32).read_unaligned();
	(v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454) = (0u32, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v455 = add_r(v158, splat(v443 as u32));
			v458 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v443 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v461 = and_r(v458, cgt_r(v455, splat(0u32 as u32)));
			v462 = any(&v461);
			if v462 {
				'b7: {
					v464 = v94.wrapping_add(72u64);
					v465 = (((v464 as u64)) as *const u64).read_unaligned();
					v466 = sub_r(v455, splat(1u32 as u32));
					v467 = (l64(v228)[first(&v461) & 15] as u64);
					v469 = eq64(v228, splat64(v467 as u64));
					v470 = bic_r(v461, v469);
					v471 = (l64(v146)[first(&v461) & 15] as u64);
					v473 = eq64(v146, splat64(v471 as u64));
					v474 = bic_r(v461, v473);
					v475 = orr_r(v470, v474);
					v476 = any(&v475);
					if v476 {
						v500 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v461, v228, v146, v465, 0u32, v466);
						v501 = bsl_w(v461, v500, v444);
						v506 = v501;
						break 'b7;
					} else {
						v503 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v461, v467, v471, v465, 0u32, v466);
						v504 = bsl_w(v461, v503, v444);
						v506 = v504;
						break 'b7;
					}
				}
				v507 = bsl_w(v461, v506, v445);
				v508 = lo::<1, 2>(v507);
				v511 = ceq_r(and_r(v508, splat(1u32 as u32)), splat(0u32 as u32));
				v512 = and_r(v461, v511);
				v513 = bic_r(v461, v511);
				v514 = bsl_r(v512, v466, v446);
				v517 = cne_r(and_r(v508, splat(2u32 as u32)), splat(0u32 as u32));
				v518 = and_r(v513, v517);
				v519 = bic_r(v513, v517);
				v521 = sub_r(v455, R(core::array::from_fn(|r| vshlq_u32(v508.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v522 = bsl_r(v518, v521, v447);
				v524 = bsl_r(v519, orr_r(splat(2147483648u32 as u32), v521), v522);
				v525 = bsl_r(v513, v524, v514);
				v526 = bsl_r(v461, v525, splat(4294967295u32 as u32));
				v528 = cne_r(and_r(v526, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v529 = v528;
				v530 = and_r(v461, v529);
				v532 = and_r(v526, splat(((!2147483648u32)) as u32));
				v537 = and_r(v528, clt_r(add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v532.0[r], vdupq_n_s32(-5))))), splat(v229 as u32)));
				v538 = and_r(v461, v537);
				v539 = any(&v538);
				if v539 {
					'b14: {
						v542 = { let b = bits(&v538); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v543 = bsl_r(v538, v542, v448);
						v545 = clt_r(v543, splat(256u32 as u32));
						v546 = and_r(v538, v545);
						v547 = bic_r(v538, v545);
						v548 = any(&v546);
						if v548 {
							v553 = add64(splat64(v33 as u64), mul64(cat_w(v543, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v543); stj_u32(v546, add_r(mul_r(v93, splat(32u32 as u32)), splat(v443 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v559 = any(&v547);
					if v559 {
						'b21: {
							v561 = (((v464 as u64)) as *const u64).read_unaligned();
							v563 = ceq_r(v532, splat(0u32 as u32));
							v564 = and_r(v547, v563);
							v565 = (4294967295u32 as u64);
							v566 = bsl_w(v564, splat64(v565 as u64), v449);
							v567 = bic_r(v547, v564);
							v568 = any(&v567);
							if v568 {
								'b22: {
									v571 = sub_r(v532, splat(1u32 as u32));
									v572 = (l64(v228)[first(&v567) & 15] as u64);
									v574 = eq64(v228, splat64(v572 as u64));
									v575 = bic_r(v567, v574);
									v576 = (l64(v146)[first(&v567) & 15] as u64);
									v578 = eq64(v146, splat64(v576 as u64));
									v579 = bic_r(v567, v578);
									v580 = orr_r(v575, v579);
									v581 = any(&v580);
									if v581 {
										v588 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v567, v228, v146, v561, 0u32, v571);
										v589 = bsl_w(v567, v588, v450);
										v594 = v589;
										break 'b22;
									} else {
										v591 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v567, v572, v576, v561, 0u32, v571);
										v592 = bsl_w(v567, v591, v450);
										v594 = v592;
										break 'b22;
									}
								}
								v595 = bsl_w(v567, v594, v451);
								v598 = eq64(and_r(v595, splat64(1u64 as u64)), splat64(0u64 as u64));
								v599 = and_r(v567, v598);
								v601 = bsl_w(v599, cat_w(v571, R([vdupq_n_u32(0); 1])), v566);
								v602 = orr_r(v564, v599);
								v603 = bic_r(v567, v602);
								v604 = any(&v603);
								if v604 {
									v607 = lo::<1, 2>(shr64(v595, (2u64 as u32) % 64));
									v610 = cge_r(sub_r(v607, splat(1u32 as u32)), v532);
									v611 = and_r(v603, v610);
									v612 = bsl_w(v611, splat64(v565 as u64), v601);
									v613 = orr_r(v602, v611);
									v614 = bic_r(v603, v613);
									v615 = any(&v614);
									if v615 {
										v618 = sub_r(v532, v607);
										v621 = ne64(and_r(v595, splat64(2u64 as u64)), splat64(0u64 as u64));
										v622 = and_r(v614, v621);
										v623 = cat_w(v618, R([vdupq_n_u32(0); 1]));
										v624 = bsl_w(v622, v623, v612);
										v625 = orr_r(v613, v622);
										v626 = bic_r(v614, v625);
										v628 = ceq_r(v618, splat(0u32 as u32));
										v629 = and_r(v626, v628);
										v630 = bsl_w(v629, splat64(v565 as u64), v624);
										v631 = orr_r(v625, v629);
										v632 = bic_r(v626, v631);
										v635 = bsl_w(v632, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v623), v630);
										(v584, v585, v586) = (v635, v594, v595);
										break 'b21;
									} else {
										(v584, v585, v586) = (v612, v594, v595);
										break 'b21;
									}
								} else {
									(v584, v585, v586) = (v601, v594, v595);
									break 'b21;
								}
							} else {
								(v584, v585, v586) = (v566, v450, v451);
								break 'b21;
							}
						}
						(v638, v639, v640, v641, v642) = (v547, v584, v452, v453, v454);
						'l23: loop {
							'b32: {
								v643 = any(&v638);
								if v643 {
									v648 = 1u64.wrapping_shl(32u64 as u32);
									v651 = ne64(and_r(v639, splat64(v648 as u64)), splat64(0u64 as u64));
									v652 = and_r(v638, v651);
									v653 = any(&v652);
									if v653 {
										'b37: {
											v656 = lo::<1, 2>(v639);
											v658 = ceq_r(v656, splat(0u32 as u32));
											v659 = and_r(v652, v658);
											v660 = bsl_w(v659, splat64(v565 as u64), v640);
											v661 = bic_r(v652, v659);
											v662 = any(&v661);
											if v662 {
												'b38: {
													v665 = sub_r(v656, splat(1u32 as u32));
													v666 = (l64(v228)[first(&v661) & 15] as u64);
													v668 = eq64(v228, splat64(v666 as u64));
													v669 = bic_r(v661, v668);
													v670 = (l64(v146)[first(&v661) & 15] as u64);
													v672 = eq64(v146, splat64(v670 as u64));
													v673 = bic_r(v661, v672);
													v674 = orr_r(v669, v673);
													v675 = any(&v674);
													if v675 {
														v683 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v661, v228, v146, v561, 0u32, v665);
														v684 = bsl_w(v661, v683, v641);
														v689 = v684;
														break 'b38;
													} else {
														v686 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v661, v666, v670, v561, 0u32, v665);
														v687 = bsl_w(v661, v686, v641);
														v689 = v687;
														break 'b38;
													}
												}
												v690 = bsl_w(v661, v689, v642);
												v693 = eq64(and_r(v690, splat64(1u64 as u64)), splat64(0u64 as u64));
												v694 = and_r(v661, v693);
												v696 = bsl_w(v694, cat_w(v665, R([vdupq_n_u32(0); 1])), v660);
												v697 = orr_r(v659, v694);
												v698 = bic_r(v661, v697);
												v699 = any(&v698);
												if v699 {
													v702 = lo::<1, 2>(shr64(v690, (2u64 as u32) % 64));
													v705 = cge_r(sub_r(v702, splat(1u32 as u32)), v656);
													v706 = and_r(v698, v705);
													v707 = bsl_w(v706, splat64(v565 as u64), v696);
													v708 = orr_r(v697, v706);
													v709 = bic_r(v698, v708);
													v710 = any(&v709);
													if v710 {
														v713 = sub_r(v656, v702);
														v716 = ne64(and_r(v690, splat64(2u64 as u64)), splat64(0u64 as u64));
														v717 = and_r(v709, v716);
														v718 = cat_w(v713, R([vdupq_n_u32(0); 1]));
														v719 = bsl_w(v717, v718, v707);
														v720 = orr_r(v708, v717);
														v721 = bic_r(v709, v720);
														v723 = ceq_r(v713, splat(0u32 as u32));
														v724 = and_r(v721, v723);
														v725 = bsl_w(v724, splat64(v565 as u64), v719);
														v726 = orr_r(v720, v724);
														v727 = bic_r(v721, v726);
														v729 = bsl_w(v727, orr_r(splat64(v648 as u64), v718), v725);
														(v678, v679, v680) = (v729, v689, v690);
														break 'b37;
													} else {
														(v678, v679, v680) = (v707, v689, v690);
														break 'b37;
													}
												} else {
													(v678, v679, v680) = (v696, v689, v690);
													break 'b37;
												}
											} else {
												(v678, v679, v680) = (v660, v641, v642);
												break 'b37;
											}
										}
										v681 = bsl_w(v652, v678, v639);
										(v638, v639, v640, v641, v642) = (v652, v681, v678, v679, v680);
										continue 'l23;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v646 = bsl_r(v547, (lo::<1, 2>(v639)), v526);
							(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v646, v506, v507, v525, v524, v543, v584, v585, v586, v640, v641, v642);
							break 'b6;
						}
					} else {
						(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v526, v506, v507, v525, v524, v543, v449, v450, v451, v452, v453, v454);
						break 'b6;
					}
				} else {
					(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v526, v506, v507, v525, v524, v448, v449, v450, v451, v452, v453, v454);
					break 'b6;
				}
			} else {
				(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (splat(4294967295u32 as u32), v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454);
				break 'b6;
			}
		}
		v491 = v443.wrapping_mul(64u32);
		{ let v: R<1> = v479; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v491 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v497 = v443.wrapping_add(1u32);
		if ((v497 < 32u32)) {
			(v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454) = (v497, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
			continue 'l1;
		} else {
			(st.add(688) as *mut u32).write_unaligned(v58);
			(st.add(704) as *mut u64).write_unaligned(v94);
			(st.add(848) as *mut R<1>).write_unaligned(v151);
			(st.add(912) as *mut R<1>).write_unaligned(v156);
			(st.add(1104) as *mut u64).write_unaligned(v175);
			(st.add(1248) as *mut u32).write_unaligned(v229);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(733, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: u64;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: u64;
	let mut v229: u32;
	let mut v33: u64;
	let mut v13: R<1>;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v735: u32;
	let mut v740: u32;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v1225: u32;
	let mut v774: bool;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v803: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v778: R<2>;
	let mut v781: R<1>;
	let mut v784: R<2>;
	let mut v786: R<1>;
	let mut v787: u64;
	let mut v789: u32;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v820: u64;
	let mut v821: u64;
	let mut v823: u32;
	let mut v826: R<2>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v838: R<2>;
	let mut v836: bool;
	let mut v839: R<1>;
	let mut v842: R<2>;
	let mut v844: u64;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: u64;
	let mut v852: R<2>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v856: u64;
	let mut v858: u32;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v1059: R<1>;
	let mut v1060: u64;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: u64;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v866: u64;
	let mut v867: u64;
	let mut v869: u32;
	let mut v872: R<2>;
	let mut v873: R<1>;
	let mut v876: R<1>;
	let mut v877: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1082: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1126: R<1>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v878: R<1>;
	let mut v1083: R<2>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<2>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v1131: bool;
	let mut v881: R<2>;
	let mut v883: bool;
	let mut v1095: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<2>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1137: u64;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: bool;
	let mut v885: u64;
	let mut v887: u32;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1123: R<2>;
	let mut v1145: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<2>;
	let mut v1150: R<1>;
	let mut v1151: bool;
	let mut v1134: R<1>;
	let mut v895: u64;
	let mut v896: u64;
	let mut v898: u32;
	let mut v901: R<2>;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v906: R<2>;
	let mut v1154: R<1>;
	let mut v1155: u64;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: u64;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: bool;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1222: R<1>;
	let mut v907: R<1>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1178: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1170: R<2>;
	let mut v910: R<2>;
	let mut v912: bool;
	let mut v1179: R<2>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1185: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: bool;
	let mut v914: u64;
	let mut v916: u32;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v1191: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<2>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: bool;
	let mut v924: u64;
	let mut v925: u64;
	let mut v927: u32;
	let mut v930: R<2>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v935: R<2>;
	let mut v1202: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<2>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1218: R<2>;
	let mut v936: R<1>;
	let mut v939: R<2>;
	let mut v941: bool;
	let mut v943: u64;
	let mut v945: u32;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v953: u64;
	let mut v954: u64;
	let mut v956: u32;
	let mut v959: R<2>;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v964: R<2>;
	let mut v965: R<1>;
	let mut v968: R<2>;
	let mut v970: bool;
	let mut v972: u64;
	let mut v974: u32;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: bool;
	let mut v982: u64;
	let mut v983: u64;
	let mut v985: u32;
	let mut v988: R<2>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<2>;
	let mut v994: R<1>;
	let mut v997: R<2>;
	let mut v999: bool;
	let mut v1001: u64;
	let mut v1003: u32;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1011: u64;
	let mut v1012: u64;
	let mut v1014: u32;
	let mut v1017: R<2>;
	let mut v1018: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<2>;
	let mut v1023: R<1>;
	let mut v1026: R<2>;
	let mut v1028: bool;
	let mut v1030: u64;
	let mut v1032: u32;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v1040: u64;
	let mut v1041: u64;
	let mut v1043: u32;
	let mut v1046: R<2>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<2>;
	let mut v1052: R<1>;
	let mut v1055: R<2>;
	let mut v1057: R<2>;
	v33 = (cx.tg as u64).wrapping_add(8192);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64).wrapping_add(0);
	v31 = R([vdupq_n_u32(0); 1]);
	v58 = (st.add(688) as *const u32).read_unaligned();
	v94 = (st.add(704) as *const u64).read_unaligned();
	v151 = (st.add(848) as *const R<1>).read_unaligned();
	v156 = (st.add(912) as *const R<1>).read_unaligned();
	v175 = (st.add(1104) as *const u64).read_unaligned();
	v229 = (st.add(1248) as *const u32).read_unaligned();
	'b3: {
		v735 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v735 < 256u32)) {
			v740 = v735;
			break 'b3;
		} else {
			v740 = 256u32;
			break 'b3;
		}
	}
	(v742, v743, v744, v745, v746, v747, v748, v749, v750, v751, v752) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v753 = any(&v742);
			if v753 {
				v758 = clt_r(v743, splat(v740 as u32));
				v759 = and_r(v742, v758);
				v760 = any(&v759);
				if v760 {
					v766 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v759, v743), 4);
					v767 = R(core::array::from_fn(|r| vshlq_u32(v766.0[r], vdupq_n_s32(-5))));
					v768 = add_r(splat(v229 as u32), v767);
					(v771, v772, v773) = (v759, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v774 = any(&v771);
							if v774 {
								v797 = cgt_r(sub_r(v772, v773), splat(1u32 as u32));
								v798 = and_r(v771, v797);
								v799 = any(&v798);
								if v799 {
									v803 = R(core::array::from_fn(|r| vshlq_u32(add_r(v773, v772).0[r], vdupq_n_s32(-1))));
									v808 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v798, v803), 136);
									v809 = R(core::array::from_fn(|r| vshlq_u32(v808.0[r], vdupq_n_s32(-5))));
									v813 = cle_r(add_r(v809, mul_r(splat(2u32 as u32), v803)), v768);
									v814 = and_r(v798, v813);
									v815 = bic_r(v798, v813);
									v816 = bsl_r(v814, v803, v773);
									v817 = bsl_r(v815, v803, v772);
									(v771, v772, v773) = (v798, v817, v816);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v778 = add64(splat64(v14 as u64), mul64(cat_w(v773, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v781 = add_r(mul_r(and_r(v766, splat(31)), splat(64u32 as u32)), v767);
							v784 = add64(splat64(v32 as u64), mul64(cat_w(v781, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v786 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v759, v773), 136);
							v787 = (((v175 as u64)) as *const u64).read_unaligned();
							v789 = (((v787.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v791 = ceq_r(splat(v789 as u32), v786);
							v792 = and_r(v759, v791);
							v793 = any(&v792);
							if v793 {
								v820 = (((v94 as u64)) as *const u64).read_unaligned();
								v821 = (((v175 as u64)) as *const u64).read_unaligned();
								v823 = (((v821.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v826 = bsl_w(v792, splat64(v820.wrapping_sub(((v823 as u64))) as u64), v744);
								(v829, v830) = (v792, v826);
								break 'b18;
							} else {
								(v829, v830) = (v31, v744);
								break 'b18;
							}
						}
						'b21: {
							v831 = bic_r(v759, v829);
							if ((v789 == 0u32)) {
								v834 = bsl_w(v831, splat64(0u64 as u64), v830);
								v838 = v834;
								break 'b21;
							} else {
								v836 = any(&v831);
								if v836 {
									'b31: {
										v856 = (((v175 as u64)) as *const u64).read_unaligned();
										v858 = (((v856.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v860 = ceq_r(splat(v858 as u32), v786);
										v861 = and_r(v831, v860);
										v862 = any(&v861);
										if v862 {
											v866 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v867 = (((v175 as u64)) as *const u64).read_unaligned();
											v869 = (((v867.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v872 = bsl_w(v861, splat64(v866.wrapping_sub(((v869 as u64))) as u64), v830);
											v873 = orr_r(v829, v861);
											(v876, v877) = (v873, v872);
											break 'b31;
										} else {
											(v876, v877) = (v829, v830);
											break 'b31;
										}
									}
									v878 = bic_r(v831, v876);
									if ((v858 == 0u32)) {
										v881 = bsl_w(v878, splat64(0u64 as u64), v877);
										v838 = v881;
										break 'b21;
									} else {
										v883 = any(&v878);
										if v883 {
											'b53: {
												v885 = (((v175 as u64)) as *const u64).read_unaligned();
												v887 = (((v885.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v889 = ceq_r(splat(v887 as u32), v786);
												v890 = and_r(v878, v889);
												v891 = any(&v890);
												if v891 {
													v895 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v896 = (((v175 as u64)) as *const u64).read_unaligned();
													v898 = (((v896.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v901 = bsl_w(v890, splat64(v895.wrapping_sub(((v898 as u64))) as u64), v877);
													v902 = orr_r(v876, v890);
													(v905, v906) = (v902, v901);
													break 'b53;
												} else {
													(v905, v906) = (v876, v877);
													break 'b53;
												}
											}
											v907 = bic_r(v878, v905);
											if ((v887 == 0u32)) {
												v910 = bsl_w(v907, splat64(0u64 as u64), v906);
												v838 = v910;
												break 'b21;
											} else {
												v912 = any(&v907);
												if v912 {
													'b68: {
														v914 = (((v175 as u64)) as *const u64).read_unaligned();
														v916 = (((v914.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v918 = ceq_r(splat(v916 as u32), v786);
														v919 = and_r(v907, v918);
														v920 = any(&v919);
														if v920 {
															v924 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v925 = (((v175 as u64)) as *const u64).read_unaligned();
															v927 = (((v925.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v930 = bsl_w(v919, splat64(v924.wrapping_sub(((v927 as u64))) as u64), v906);
															v931 = orr_r(v905, v919);
															(v934, v935) = (v931, v930);
															break 'b68;
														} else {
															(v934, v935) = (v905, v906);
															break 'b68;
														}
													}
													v936 = bic_r(v907, v934);
													if ((v916 == 0u32)) {
														v939 = bsl_w(v936, splat64(0u64 as u64), v935);
														v838 = v939;
														break 'b21;
													} else {
														v941 = any(&v936);
														if v941 {
															'b75: {
																v943 = (((v175 as u64)) as *const u64).read_unaligned();
																v945 = (((v943.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v947 = ceq_r(splat(v945 as u32), v786);
																v948 = and_r(v936, v947);
																v949 = any(&v948);
																if v949 {
																	v953 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v954 = (((v175 as u64)) as *const u64).read_unaligned();
																	v956 = (((v954.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v959 = bsl_w(v948, splat64(v953.wrapping_sub(((v956 as u64))) as u64), v935);
																	v960 = orr_r(v934, v948);
																	(v963, v964) = (v960, v959);
																	break 'b75;
																} else {
																	(v963, v964) = (v934, v935);
																	break 'b75;
																}
															}
															v965 = bic_r(v936, v963);
															if ((v945 == 0u32)) {
																v968 = bsl_w(v965, splat64(0u64 as u64), v964);
																v838 = v968;
																break 'b21;
															} else {
																v970 = any(&v965);
																if v970 {
																	'b82: {
																		v972 = (((v175 as u64)) as *const u64).read_unaligned();
																		v974 = (((v972.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v976 = ceq_r(splat(v974 as u32), v786);
																		v977 = and_r(v965, v976);
																		v978 = any(&v977);
																		if v978 {
																			v982 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v983 = (((v175 as u64)) as *const u64).read_unaligned();
																			v985 = (((v983.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v988 = bsl_w(v977, splat64(v982.wrapping_sub(((v985 as u64))) as u64), v964);
																			v989 = orr_r(v963, v977);
																			(v992, v993) = (v989, v988);
																			break 'b82;
																		} else {
																			(v992, v993) = (v963, v964);
																			break 'b82;
																		}
																	}
																	v994 = bic_r(v965, v992);
																	if ((v974 == 0u32)) {
																		v997 = bsl_w(v994, splat64(0u64 as u64), v993);
																		v838 = v997;
																		break 'b21;
																	} else {
																		v999 = any(&v994);
																		if v999 {
																			'b89: {
																				v1001 = (((v175 as u64)) as *const u64).read_unaligned();
																				v1003 = (((v1001.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1005 = ceq_r(splat(v1003 as u32), v786);
																				v1006 = and_r(v994, v1005);
																				v1007 = any(&v1006);
																				if v1007 {
																					v1011 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1012 = (((v175 as u64)) as *const u64).read_unaligned();
																					v1014 = (((v1012.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1017 = bsl_w(v1006, splat64(v1011.wrapping_sub(((v1014 as u64))) as u64), v993);
																					v1018 = orr_r(v992, v1006);
																					(v1021, v1022) = (v1018, v1017);
																					break 'b89;
																				} else {
																					(v1021, v1022) = (v992, v993);
																					break 'b89;
																				}
																			}
																			v1023 = bic_r(v994, v1021);
																			if ((v1003 == 0u32)) {
																				v1026 = bsl_w(v1023, splat64(0u64 as u64), v1022);
																				v838 = v1026;
																				break 'b21;
																			} else {
																				v1028 = any(&v1023);
																				if v1028 {
																					'b96: {
																						v1030 = (((v175 as u64)) as *const u64).read_unaligned();
																						v1032 = (((v1030.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1034 = ceq_r(splat(v1032 as u32), v786);
																						v1035 = and_r(v1023, v1034);
																						v1036 = any(&v1035);
																						if v1036 {
																							v1040 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1041 = (((v175 as u64)) as *const u64).read_unaligned();
																							v1043 = (((v1041.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1046 = bsl_w(v1035, splat64(v1040.wrapping_sub(((v1043 as u64))) as u64), v1022);
																							v1047 = orr_r(v1021, v1035);
																							(v1050, v1051) = (v1047, v1046);
																							break 'b96;
																						} else {
																							(v1050, v1051) = (v1021, v1022);
																							break 'b96;
																						}
																					}
																					v1052 = bic_r(v1023, v1050);
																					if ((v1032 == 0u32)) {
																						v1055 = bsl_w(v1052, splat64(0u64 as u64), v1051);
																						v838 = v1055;
																						break 'b21;
																					} else {
																						v1057 = bsl_w(v1052, splat64(0u64 as u64), v1051);
																						v838 = v1057;
																						break 'b21;
																					}
																				} else {
																					v838 = v1022;
																					break 'b21;
																				}
																			}
																		} else {
																			v838 = v993;
																			break 'b21;
																		}
																	}
																} else {
																	v838 = v964;
																	break 'b21;
																}
															}
														} else {
															v838 = v935;
															break 'b21;
														}
													}
												} else {
													v838 = v906;
													break 'b21;
												}
											}
										} else {
											v838 = v877;
											break 'b21;
										}
									}
								} else {
									v838 = v830;
									break 'b21;
								}
							}
						}
						'b30: {
							v839 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v759, v773), 136);
							v842 = bsl_w(v759, add64(v838, cat_w(v839, R([vdupq_n_u32(0); 1]))), v745);
							v844 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v845 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v759, v781), 4);
							v847 = and_r(v845, splat(((!2147483648u32)) as u32));
							v849 = ceq_r(v847, splat(0u32 as u32));
							v850 = and_r(v759, v849);
							v851 = (4294967295u32 as u64);
							v852 = bsl_w(v850, splat64(v851 as u64), v746);
							v853 = bic_r(v759, v850);
							v854 = any(&v853);
							if v854 {
								'b32: {
									v1059 = sub_r(v847, splat(1u32 as u32));
									v1060 = (l64(v842)[first(&v853) & 15] as u64);
									v1062 = eq64(v842, splat64(v1060 as u64));
									v1063 = bic_r(v853, v1062);
									v1064 = (l64(v778)[first(&v853) & 15] as u64);
									v1066 = eq64(v778, splat64(v1064 as u64));
									v1067 = bic_r(v853, v1066);
									v1068 = orr_r(v1063, v1067);
									v1069 = any(&v1068);
									if v1069 {
										v1076 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v853, v842, v778, v844, 0u32, v1059);
										v1077 = bsl_w(v853, v1076, v747);
										v1082 = v1077;
										break 'b32;
									} else {
										v1079 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v853, v1060, v1064, v844, 0u32, v1059);
										v1080 = bsl_w(v853, v1079, v747);
										v1082 = v1080;
										break 'b32;
									}
								}
								v1083 = bsl_w(v853, v1082, v748);
								v1086 = eq64(and_r(v1083, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1087 = and_r(v853, v1086);
								v1089 = bsl_w(v1087, cat_w(v1059, R([vdupq_n_u32(0); 1])), v852);
								v1090 = orr_r(v850, v1087);
								v1091 = bic_r(v853, v1090);
								v1092 = any(&v1091);
								if v1092 {
									v1095 = lo::<1, 2>(shr64(v1083, (2u64 as u32) % 64));
									v1098 = cge_r(sub_r(v1095, splat(1u32 as u32)), v847);
									v1099 = and_r(v1091, v1098);
									v1100 = bsl_w(v1099, splat64(v851 as u64), v1089);
									v1101 = orr_r(v1090, v1099);
									v1102 = bic_r(v1091, v1101);
									v1103 = any(&v1102);
									if v1103 {
										v1106 = sub_r(v847, v1095);
										v1109 = ne64(and_r(v1083, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1110 = and_r(v1102, v1109);
										v1111 = cat_w(v1106, R([vdupq_n_u32(0); 1]));
										v1112 = bsl_w(v1110, v1111, v1100);
										v1113 = orr_r(v1101, v1110);
										v1114 = bic_r(v1102, v1113);
										v1116 = ceq_r(v1106, splat(0u32 as u32));
										v1117 = and_r(v1114, v1116);
										v1118 = bsl_w(v1117, splat64(v851 as u64), v1112);
										v1119 = orr_r(v1113, v1117);
										v1120 = bic_r(v1114, v1119);
										v1123 = bsl_w(v1120, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1111), v1118);
										(v1072, v1073, v1074) = (v1123, v1082, v1083);
										break 'b30;
									} else {
										(v1072, v1073, v1074) = (v1100, v1082, v1083);
										break 'b30;
									}
								} else {
									(v1072, v1073, v1074) = (v1089, v1082, v1083);
									break 'b30;
								}
							} else {
								(v1072, v1073, v1074) = (v852, v747, v748);
								break 'b30;
							}
						}
						(v1126, v1127, v1128, v1129, v1130) = (v759, v1072, v749, v750, v751);
						'l33: loop {
							'b46: {
								v1131 = any(&v1126);
								if v1131 {
									v1137 = 1u64.wrapping_shl(32u64 as u32);
									v1140 = ne64(and_r(v1127, splat64(v1137 as u64)), splat64(0u64 as u64));
									v1141 = and_r(v1126, v1140);
									v1142 = any(&v1141);
									if v1142 {
										'b56: {
											v1145 = lo::<1, 2>(v1127);
											v1147 = ceq_r(v1145, splat(0u32 as u32));
											v1148 = and_r(v1141, v1147);
											v1149 = bsl_w(v1148, splat64(v851 as u64), v1128);
											v1150 = bic_r(v1141, v1148);
											v1151 = any(&v1150);
											if v1151 {
												'b59: {
													v1154 = sub_r(v1145, splat(1u32 as u32));
													v1155 = (l64(v842)[first(&v1150) & 15] as u64);
													v1157 = eq64(v842, splat64(v1155 as u64));
													v1158 = bic_r(v1150, v1157);
													v1159 = (l64(v778)[first(&v1150) & 15] as u64);
													v1161 = eq64(v778, splat64(v1159 as u64));
													v1162 = bic_r(v1150, v1161);
													v1163 = orr_r(v1158, v1162);
													v1164 = any(&v1163);
													if v1164 {
														v1172 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1150, v842, v778, v844, 0u32, v1154);
														v1173 = bsl_w(v1150, v1172, v1129);
														v1178 = v1173;
														break 'b59;
													} else {
														v1175 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1150, v1155, v1159, v844, 0u32, v1154);
														v1176 = bsl_w(v1150, v1175, v1129);
														v1178 = v1176;
														break 'b59;
													}
												}
												v1179 = bsl_w(v1150, v1178, v1130);
												v1182 = eq64(and_r(v1179, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1183 = and_r(v1150, v1182);
												v1185 = bsl_w(v1183, cat_w(v1154, R([vdupq_n_u32(0); 1])), v1149);
												v1186 = orr_r(v1148, v1183);
												v1187 = bic_r(v1150, v1186);
												v1188 = any(&v1187);
												if v1188 {
													v1191 = lo::<1, 2>(shr64(v1179, (2u64 as u32) % 64));
													v1194 = cge_r(sub_r(v1191, splat(1u32 as u32)), v1145);
													v1195 = and_r(v1187, v1194);
													v1196 = bsl_w(v1195, splat64(v851 as u64), v1185);
													v1197 = orr_r(v1186, v1195);
													v1198 = bic_r(v1187, v1197);
													v1199 = any(&v1198);
													if v1199 {
														v1202 = sub_r(v1145, v1191);
														v1205 = ne64(and_r(v1179, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1206 = and_r(v1198, v1205);
														v1207 = cat_w(v1202, R([vdupq_n_u32(0); 1]));
														v1208 = bsl_w(v1206, v1207, v1196);
														v1209 = orr_r(v1197, v1206);
														v1210 = bic_r(v1198, v1209);
														v1212 = ceq_r(v1202, splat(0u32 as u32));
														v1213 = and_r(v1210, v1212);
														v1214 = bsl_w(v1213, splat64(v851 as u64), v1208);
														v1215 = orr_r(v1209, v1213);
														v1216 = bic_r(v1210, v1215);
														v1218 = bsl_w(v1216, orr_r(splat64(v1137 as u64), v1207), v1214);
														(v1167, v1168, v1169) = (v1218, v1178, v1179);
														break 'b56;
													} else {
														(v1167, v1168, v1169) = (v1196, v1178, v1179);
														break 'b56;
													}
												} else {
													(v1167, v1168, v1169) = (v1185, v1178, v1179);
													break 'b56;
												}
											} else {
												(v1167, v1168, v1169) = (v1149, v1129, v1130);
												break 'b56;
											}
										}
										v1170 = bsl_w(v1141, v1167, v1127);
										(v1126, v1127, v1128, v1129, v1130) = (v1141, v1170, v1167, v1168, v1169);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1134 = bsl_r(v759, (lo::<1, 2>(v1127)), v752);
							{ let i = words1(v781); stj_u32(v759, v1134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v760 {
								v1222 = bsl_r(v759, add_r(v743, splat(64u32 as u32)), v743);
								(v742, v743, v744, v745, v746, v747, v748, v749, v750, v751, v752) = (v759, v1222, v838, v842, v1072, v1073, v1074, v1128, v1129, v1130, v1134);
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
		(st.add(848) as *mut R<1>).write_unaligned(v151);
		(st.add(912) as *mut R<1>).write_unaligned(v156);
		(st.add(1248) as *mut u32).write_unaligned(v229);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(755, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v229: u32;
	let mut v1225: u32;
	v151 = (st.add(848) as *const R<1>).read_unaligned();
	v156 = (st.add(912) as *const R<1>).read_unaligned();
	v229 = (st.add(1248) as *const u32).read_unaligned();
	v1225 = 0u32;
	(st.add(848) as *mut R<1>).write_unaligned(v151);
	(st.add(912) as *mut R<1>).write_unaligned(v156);
	(st.add(1248) as *mut u32).write_unaligned(v229);
	(st.add(1264) as *mut u32).write_unaligned(v1225);
	return 4;
}

/// `label_parents`'s region 4 (Join(216)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v229: u32;
	let mut v1225: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v1227: u32;
	let mut v1228: u32;
	let mut v1232: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: bool;
	let mut v1243: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: bool;
	let mut v1256: R<1>;
	let mut v1258: R<1>;
	let mut v1262: R<1>;
	let mut v1266: u32;
	let mut v1271: u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v151 = (st.add(848) as *const R<1>).read_unaligned();
	v156 = (st.add(912) as *const R<1>).read_unaligned();
	v229 = (st.add(1248) as *const u32).read_unaligned();
	v1225 = (st.add(1264) as *const u32).read_unaligned();
	v1227 = 0u32;
	'l1: loop {
		'b6: {
			v1228 = v1227.wrapping_mul(64u32);
			v1232 = add64(splat64(v32 as u64), mul64(cat_w(add_r(splat(v1228 as u32), v93), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1233 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1228 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1234 = ceq_r(v1233, splat(4294967295u32 as u32));
			v1238 = orr_r(v1234, ceq_r(and_r(v1233, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1239 = bic_r(v13, v1238);
			v1240 = any(&v1239);
			if v1240 {
				v1243 = and_r(v1233, splat(((!2147483648u32)) as u32));
				v1245 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v1243.0[r], vdupq_n_s32(-5)))));
				v1246 = cge_r(v1245, splat(v229 as u32));
				v1250 = and_r(v1246, clt_r(v1245, splat(v229.wrapping_add(64u32) as u32)));
				v1251 = and_r(v1239, v1250);
				v1252 = any(&v1251);
				if v1252 {
					v1256 = mul_r(and_r(v1243, splat(31)), splat(64u32 as u32));
					v1258 = add_r(v1256, sub_r(v1245, splat(v229 as u32)));
					v1262 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1251, v1258), 4);
					{ let v: R<1> = bsl_r(v1251, v1262, v1233); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1228 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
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
			(st.add(848) as *mut R<1>).write_unaligned(v151);
			(st.add(912) as *mut R<1>).write_unaligned(v156);
			(st.add(1248) as *mut u32).write_unaligned(v229);
			(st.add(1264) as *mut u32).write_unaligned(v1225);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1270, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v229: u32;
	let mut v1225: u32;
	let mut v13: R<1>;
	let mut v91: R<1>;
	let mut v15: u64;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1271: u32;
	let mut v1275: R<1>;
	let mut v1276: bool;
	let mut v1280: u32;
	let mut v1282: R<1>;
	let mut v1285: R<2>;
	let mut v1286: u32;
	let mut v1287: R<1>;
	let mut v1291: R<1>;
	let mut v1296: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64).wrapping_add(0);
	v151 = (st.add(848) as *const R<1>).read_unaligned();
	v156 = (st.add(912) as *const R<1>).read_unaligned();
	v229 = (st.add(1248) as *const u32).read_unaligned();
	v1225 = (st.add(1264) as *const u32).read_unaligned();
	v1271 = v1225.wrapping_add(1u32);
	if ((v1271 < 3u32)) {
		v1225 = v1271;
		(st.add(848) as *mut R<1>).write_unaligned(v151);
		(st.add(912) as *mut R<1>).write_unaligned(v156);
		(st.add(1248) as *mut u32).write_unaligned(v229);
		(st.add(1264) as *mut u32).write_unaligned(v1225);
		return 4;
	} else {
		v1275 = v156;
		v1276 = any(&v1275);
		if v1276 {
			if v1276 {
				v1280 = 0u32;
				'l7: loop {
					v1282 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1280 as u32));
					v1285 = add64(splat64(v15 as u64), mul64(cat_w(v1282, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1286 = v1280.wrapping_mul(64u32);
					v1287 = add_r(splat(v1286 as u32), v93);
					v1291 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1275, v1287), 4);
					{ let i = words1(v1282); stj_u32(v1275, v1291, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn label_parents_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1153]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(16) as usize * 66304 + 65024);
	let states = frames.add(n.div_ceil(16) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(16) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 1280) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(16) as usize {
			let lid0 = (c * 16) as u32;
			let st = states.add(c * 1280);
			if (st as *const u32).read() == 4294967295 {
				continue;
			}
			let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 65024), tg, argv };
			let next = if lid0 + 16 <= n { b0_label_parents_f(cx, st) } else { b0_label_parents_p(cx, clt_r(iota(lid0), splat(n)), st) };
			(st as *mut u32).write(next);
			more |= next != 4294967295;
		}
		if !more {
			break;
		}
	}
}
