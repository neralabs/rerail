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
	core::array::from_fn(|j| b.wrapping_add(i[j] as u64 * s))
}
/// Each lane's 64-bit value at `b`, lane `j`'s at `b + 8 j` (memory's order, as a lane's pointer reads it), and
/// back: the registers hold the lanes' low halves, then their high halves.
#[inline(always)]
unsafe fn ld64n(b: u64) -> R<2> {
	r64(core::array::from_fn(|j| ((b + 8 * j as u64) as *const u64).read_unaligned()))
}
#[inline(always)]
unsafe fn st64n(b: u64, v: R<2>) {
	let a = l64(v);
	for j in 0..16 {
		((b + 8 * j as u64) as *mut u64).write_unaligned(a[j]);
	}
}
/// Each lane's address `b` and its lane times `s`, as lanes of 64 bits.
#[inline(always)]
unsafe fn fla(b: u64, s: u64) -> R<2> {
	r64(core::array::from_fn(|j| b + j as u64 * s))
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
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v159: u64;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: bool;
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
	let mut v225: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v228: R<1>;
	let mut v238: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: R<2>;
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
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v267: R<1>;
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
	let mut v268: R<1>;
	let mut v328: R<1>;
	let mut v338: R<1>;
	let mut v336: R<1>;
	let mut v340: u32;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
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
					v153 = lda_u32(add64(a0, v149), v99);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 1]));
					v157 = v154;
					break 'b18;
				} else {
					v157 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<1, 2>(and_r(v157, splat64(v159 as u64)));
				v164 = add64(v147, cat_w(add_r(v146, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v101 {
					v168 = lda_u32(add64(a0, v164), v99);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 1]));
					v172 = v169;
					break 'b21;
				} else {
					v172 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v174 = lo::<1, 2>(and_r(v172, splat64(v159 as u64)));
				v176 = false;
				if v176 {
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
						v202 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v174);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v174, v202);
						v207 = cat_w(v132, R([vdupq_n_u32(0); 1]));
						v209 = add64(v207, cat_w(v206, R([vdupq_n_u32(0); 1])));
						if v198 {
							if v198 {
								v232 = lda_u16(add64(a0, v209), v197);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 1]));
								v225 = v233;
								break 'b32;
							} else {
								v225 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v225 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v228 = bsl_r(v197, (lo::<1, 2>(and_r(v225, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v228;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v161, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v174);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v174, v214);
				v219 = cat_w(v132, R([vdupq_n_u32(0); 1]));
				v221 = add64(v219, cat_w(v218, R([vdupq_n_u32(0); 1])));
				if v101 {
					if v101 {
						v251 = lda_u16(add64(a0, v221), v99);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
						v238 = v252;
						break 'b37;
					} else {
						v238 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v238 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v240 = lo::<1, 2>(and_r(v238, splat64(65535u64 as u64)));
			v242 = add_r(v161, mul_r(splat(2u32 as u32), v192));
			v243 = and_r(a4, splat(255u32 as u32));
			v244 = (9259542123273814144u64 as u64);
			v247 = mul64(cat_w(v243, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v271 = clt_r(v256, v240);
						v272 = and_r(v255, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v242, v256);
							v278 = clt_r(v276, v174);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v174, bsl_r(v279, v276, v257));
							v283 = bsl_r(v272, v282, v258);
							v288 = lda_u64(add64(a0, add64(v219, cat_w(v283, R([vdupq_n_u32(0); 1])))), v272);
							v289 = bsl_w(v272, v288, v259);
							v290 = bsl_w(v272, v289, v260);
							v291 = bsl_w(v272, v290, v261);
							v292 = (v244 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v247;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v240, v256);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v262);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<1, 2>(v320)), v263);
							v324 = bsl_r(v272, add_r(v264, v322), v264);
							if v273 {
								v328 = bsl_r(v272, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l38;
							} else {
								v267 = v324;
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
					v268 = bsl_r(v99, v267, v212);
					if v176 {
						v338 = splat(16u32 as u32);
						break 'b48;
					} else {
						v336 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v99);
						v338 = v336;
						break 'b48;
					}
				}
				'b53: {
					v340 = (v115.wrapping_add(16u32) & 31u32);
					v342 = and_r(R(core::array::from_fn(|r| vshlq_u32(v338.0[r], vdupq_n_s32(-(((v340 as u32) % 32) as i32))))), splat(15u32 as u32));
					v345 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v347 = clt_r(v345, v174);
					v348 = bic_r(v99, v347);
					v351 = add64(v219, cat_w(bsl_r(v348, v174, v345), R([vdupq_n_u32(0); 1])));
					if v101 {
						if v101 {
							v382 = lda_u16(add64(a0, v351), v99);
							v383 = cat_w(v382, R([vdupq_n_u32(0); 1]));
							v355 = v383;
							break 'b53;
						} else {
							v355 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v355 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v358 = add_r(v242, (lo::<1, 2>(and_r(v355, splat64(65535u64 as u64)))));
				v360 = add_r(v358, mul_r(v268, v342));
				v362 = clt_r(v360, v174);
				v363 = bic_r(v99, v362);
				v369 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v363, v174, v360), R([vdupq_n_u32(0); 1])))), v99);
				v371 = cge_r(v342, splat(8u32 as u32));
				v372 = bic_r(v99, v371);
				v378 = and_r(v369, bsl_w(v372, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v342, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
				v122 = v378;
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
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v108: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v112: R<1>;
	let mut v132: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: bool;
	let mut v136: bool;
	let mut v145: u32;
	let mut v143: u32;
	let mut v146: R<1>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v159: u64;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: bool;
	let mut v185: u32;
	let mut v183: u32;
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
	let mut v207: u64;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v225: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v228: R<1>;
	let mut v238: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: R<2>;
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
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v267: R<1>;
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
	let mut v268: R<1>;
	let mut v328: R<1>;
	let mut v338: u32;
	let mut v336: u32;
	let mut v342: u32;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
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
					v110 = 16u32;
					break 'b8;
				} else {
					v108 = (((a1.wrapping_add((((v71.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = v108;
					break 'b8;
				}
			}
			v112 = add_r(v55, mul_r(v69, splat(v110 as u32)));
			v74 = v112;
			break 'b3;
		}
	}
	'b11: {
		v76 = splat(if ((v41 >= 8u32)) { u32::MAX } else { 0 });
		v77 = bic_r(v10, v76);
		v78 = (!0u64);
		v83 = if any(&v77) { 1u64.wrapping_shl(((v41.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v78 };
		v85 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v41 as u32));
		v86 = cat_w(v74, R([vdupq_n_u32(0); 1]));
		v93 = lda_u64(add64(splat64(a0 as u64), add64(v86, cat_w(v85, R([vdupq_n_u32(0); 1])))), v10);
		v96 = and_r(v93, splat64(v83 as u64));
		v98 = eq64(v96, splat64(v83 as u64));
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
					v132 = 16u32;
					break 'b12;
				} else {
					v130 = (((a1.wrapping_add((((v116.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = v130;
					break 'b12;
				}
			}
			'b15: {
				v133 = 60u32.wrapping_add(v115);
				v134 = (v133 == 12u32);
				v136 = v134;
				if v136 {
					v145 = 16u32;
					break 'b15;
				} else {
					v143 = (((a1.wrapping_add((((v133.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v145 = v143;
					break 'b15;
				}
			}
			'b18: {
				v146 = mul_r(v43, splat(4u32 as u32));
				v147 = (v145 as u64);
				v149 = add64(splat64(v147 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
				if v101 {
					v153 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v146), 1);
					v154 = cat_w(v153, R([vdupq_n_u32(0); 1]));
					v157 = v154;
					break 'b18;
				} else {
					v157 = splat64(v27 as u64);
					break 'b18;
				}
			}
			'b21: {
				v159 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v161 = lo::<1, 2>(and_r(v157, splat64(v159 as u64)));
				v162 = add_r(v146, splat(4u32 as u32));
				v164 = add64(splat64(v147 as u64), cat_w(v162, R([vdupq_n_u32(0); 1])));
				if v101 {
					v168 = ld_u32((0u64.wrapping_add((v147 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v162), 1);
					v169 = cat_w(v168, R([vdupq_n_u32(0); 1]));
					v172 = v169;
					break 'b21;
				} else {
					v172 = splat64(v27 as u64);
					break 'b21;
				}
			}
			'b24: {
				v174 = lo::<1, 2>(and_r(v172, splat64(v159 as u64)));
				v176 = false;
				if v176 {
					v185 = 16u32;
					break 'b24;
				} else {
					v183 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v185 = v183;
					break 'b24;
				}
			}
			'b29: {
				v188 = sub_r(splat(v185.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v146);
				v190 = clt_r(splat(4u32 as u32), v188);
				v191 = bic_r(v99, v190);
				v192 = bsl_r(v191, v188, splat(4u32 as u32));
				v194 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v196 = ceq_r(v194, splat(0u32 as u32));
				v197 = bic_r(v99, v196);
				v198 = any(&v197);
				if v198 {
					'b32: {
						v202 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v194, splat(1u32 as u32))));
						v204 = clt_r(v202, v174);
						v205 = bic_r(v197, v204);
						v206 = bsl_r(v205, v174, v202);
						v207 = (v132 as u64);
						v209 = add64(splat64(v207 as u64), cat_w(v206, R([vdupq_n_u32(0); 1])));
						if v198 {
							if v198 {
								v232 = ld_u16((0u64.wrapping_add((v207 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v206), 1);
								v233 = cat_w(v232, R([vdupq_n_u32(0); 1]));
								v225 = v233;
								break 'b32;
							} else {
								v225 = splat64(v27 as u64);
								break 'b32;
							}
						} else {
							v225 = splat64(v27 as u64);
							break 'b32;
						}
					}
					v228 = bsl_r(v197, (lo::<1, 2>(and_r(v225, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v212 = v228;
					break 'b29;
				} else {
					v212 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v214 = add_r(v161, mul_r(splat(2u32 as u32), v194));
				v216 = clt_r(v214, v174);
				v217 = bic_r(v99, v216);
				v218 = bsl_r(v217, v174, v214);
				v219 = (v132 as u64);
				v221 = add64(splat64(v219 as u64), cat_w(v218, R([vdupq_n_u32(0); 1])));
				if v101 {
					if v101 {
						v251 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v218), 1);
						v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
						v238 = v252;
						break 'b37;
					} else {
						v238 = splat64(v27 as u64);
						break 'b37;
					}
				} else {
					v238 = splat64(v27 as u64);
					break 'b37;
				}
			}
			v240 = lo::<1, 2>(and_r(v238, splat64(65535u64 as u64)));
			v242 = add_r(v161, mul_r(splat(2u32 as u32), v192));
			v243 = and_r(a4, splat(255u32 as u32));
			v244 = (9259542123273814144u64 as u64);
			v247 = mul64(cat_w(v243, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v99, v212, splat(v18 as u32), splat(v18 as u32), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64), splat(v18 as u32), v212);
			'l38: loop {
				'b43: {
					v265 = any(&v255);
					if v265 {
						v271 = clt_r(v256, v240);
						v272 = and_r(v255, v271);
						v273 = any(&v272);
						if v273 {
							v276 = add_r(v242, v256);
							v278 = clt_r(v276, v174);
							v279 = and_r(v272, v278);
							v280 = bic_r(v272, v278);
							v282 = bsl_r(v280, v174, bsl_r(v279, v276, v257));
							v283 = bsl_r(v272, v282, v258);
							v288 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v272, v283), 1);
							v289 = bsl_w(v272, v288, v259);
							v290 = bsl_w(v272, v289, v260);
							v291 = bsl_w(v272, v290, v261);
							v292 = (v244 as u64);
							v293 = orr_r(v291, splat64(v292 as u64));
							v294 = v247;
							v297 = sub64(v293, and_r(v294, splat64(((!v292)) as u64)));
							v299 = and_r(mvn_r(v291), v294);
							v301 = mvn_r(eor_r(v291, v294));
							v305 = and_r(splat64(v292 as u64), orr_r(v299, and_r(v301, mvn_r(v297))));
							v306 = sub_r(v240, v256);
							v308 = cge_r(v306, splat(8u32 as u32));
							v309 = and_r(v272, v308);
							v310 = bic_r(v272, v308);
							v311 = bsl_w(v309, v305, v262);
							v317 = bsl_w(v310, and_r(v305, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v306), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v311);
							v319 = v317;
							v320 = { let w0 = l64(v319); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v322 = bsl_r(v272, (lo::<1, 2>(v320)), v263);
							v324 = bsl_r(v272, add_r(v264, v322), v264);
							if v273 {
								v328 = bsl_r(v272, add_r(v256, splat(8u32 as u32)), v256);
								(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v272, v328, v282, v283, v289, v290, v291, v317, v322, v324);
								continue 'l38;
							} else {
								v267 = v324;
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
					v268 = bsl_r(v99, v267, v212);
					if v176 {
						v338 = 16u32;
						break 'b48;
					} else {
						v336 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v338 = v336;
						break 'b48;
					}
				}
				'b53: {
					v342 = (v338.wrapping_shr(((v115.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v345 = add_r(v161, mul_r(splat(2u32 as u32), sub_r(v192, splat(1u32 as u32))));
					v347 = clt_r(v345, v174);
					v348 = bic_r(v99, v347);
					v349 = bsl_r(v348, v174, v345);
					v351 = add64(splat64(v219 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
					if v101 {
						if v101 {
							v382 = ld_u16((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v349), 1);
							v383 = cat_w(v382, R([vdupq_n_u32(0); 1]));
							v355 = v383;
							break 'b53;
						} else {
							v355 = splat64(v27 as u64);
							break 'b53;
						}
					} else {
						v355 = splat64(v27 as u64);
						break 'b53;
					}
				}
				v358 = add_r(v242, (lo::<1, 2>(and_r(v355, splat64(65535u64 as u64)))));
				v360 = add_r(v358, mul_r(v268, splat(v342 as u32)));
				v362 = clt_r(v360, v174);
				v363 = bic_r(v99, v362);
				v364 = bsl_r(v363, v174, v360);
				v369 = ld_u64((0u64.wrapping_add((v219 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v99, v364), 1);
				v371 = splat(if ((v342 >= 8u32)) { u32::MAX } else { 0 });
				v372 = bic_r(v99, v371);
				v378 = and_r(v369, bsl_w(v372, splat64(1u64.wrapping_shl(((v342.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v78 as u64)));
				v122 = v378;
				break 'b11;
			}
		} else {
			v122 = splat64(v27 as u64);
			break 'b11;
		}
	}
	return bsl_w(v100, v96, v122);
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
	let mut v94: R<2>;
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
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v81: u32;
	let mut v86: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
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
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v464: R<1>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: u32;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v272: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: u32;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v319: u32;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v331: R<2>;
	let mut v333: bool;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: u64;
	let mut v351: u32;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v363: R<2>;
	let mut v365: bool;
	let mut v367: R<2>;
	let mut v368: u64;
	let mut v370: u32;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v380: R<2>;
	let mut v381: u64;
	let mut v383: u32;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v395: R<2>;
	let mut v397: bool;
	let mut v399: R<2>;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v412: R<2>;
	let mut v413: u64;
	let mut v415: u32;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v429: bool;
	let mut v431: R<2>;
	let mut v432: u64;
	let mut v434: u32;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v447: u32;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<2>;
	let mut v461: R<2>;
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
		v32 = (cx.tg as u64 + 0);
		v33 = (cx.tg as u64 + 8192);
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
	v94 = fla(cx.fp as u64 + 12032, 80);
	v95 = (cx.fp as u64 + 29440);
	(((v95 as u64)) as *mut u64).write_unaligned(v17);
	v97 = (cx.fp as u64 + 29448);
	(((v97 as u64)) as *mut u64).write_unaligned(v18);
	v99 = (cx.fp as u64 + 29456);
	(((v99 as u64)) as *mut u64).write_unaligned(v19);
	v101 = (cx.fp as u64 + 29464);
	(((v101 as u64)) as *mut u64).write_unaligned(v20);
	v103 = (cx.fp as u64 + 29472);
	(((v103 as u64)) as *mut u64).write_unaligned(v21);
	v105 = (cx.fp as u64 + 29480);
	(((v105 as u64)) as *mut u64).write_unaligned(v22);
	v107 = (cx.fp as u64 + 29488);
	(((v107 as u64)) as *mut u64).write_unaligned(v23);
	v109 = (cx.fp as u64 + 29496);
	(((v109 as u64)) as *mut u64).write_unaligned(v24);
	v111 = (cx.fp as u64 + 29504);
	(((v111 as u64)) as *mut u64).write_unaligned(v25);
	v113 = (cx.fp as u64 + 31744);
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 17152);
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 27136);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = fla(cx.fp as u64 + 29952, 80);
	cpy(at((cx.fp as u64 + 29952), iota(0), 80), [(v117 as u64); 16], &v13, 72);
	v121 = fla(cx.fp as u64 + 30024, 80);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v14.wrapping_add(((((v124 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 32768, 80);
	cpy(at((cx.fp as u64 + 32768), iota(0), 80), at((cx.fp as u64 + 29952), iota(0), 80), &v13, 80);
	v132 = fla(cx.fp as u64 + 14592, 80);
	cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 32768), iota(0), 80), &v13, 80);
	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v13, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v139, v140, v141) = (v13, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v142 = any(&v139);
				if v142 {
					v187 = cgt_r(sub_r(v140, v141), splat(1u32 as u32));
					v188 = and_r(v139, v187);
					v189 = any(&v188);
					if v189 {
						v193 = R(core::array::from_fn(|r| vshlq_u32(add_r(v141, v140).0[r], vdupq_n_s32(-1))));
						v198 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v188, v193), 136);
						v199 = R(core::array::from_fn(|r| vshlq_u32(v198.0[r], vdupq_n_s32(-5))));
						v203 = cle_r(add_r(v199, mul_r(splat(2u32 as u32), v193)), v91);
						v204 = and_r(v188, v203);
						v205 = bic_r(v188, v203);
						v206 = bsl_r(v204, v193, v141);
						v207 = bsl_r(v205, v193, v140);
						(v139, v140, v141) = (v188, v207, v206);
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
				v175 = add64(v94, splat64(64u64 as u64));
				v176 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v177 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v179 = (((v177.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ceq_r(splat(v179 as u32), v174);
				v182 = and_r(v13, v181);
				v183 = any(&v182);
				if v183 {
					v210 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v211 = (((cx.fp as u64 + 12032).wrapping_add(first(&v182) as u64 * 80)) as *const u64).read_unaligned();
					v212 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v213 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v182) as u64 * 80)) as *const u64).read_unaligned();
					v215 = (((v213.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v217 = v211.wrapping_sub(((v215 as u64)));
					(v220, v221) = (v182, v217);
					break 'b20;
				} else {
					(v220, v221) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v222 = bic_r(v13, v220);
				if ((v179 == 0u32)) {
					v225 = bsl_w(v222, splat64(0u64 as u64), splat64(v221 as u64));
					v229 = v225;
					break 'b23;
				} else {
					v227 = any(&v222);
					if v227 {
						'b31: {
							v239 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v240 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v222) as u64 * 80)) as *const u64).read_unaligned();
							v242 = (((v240.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v244 = ceq_r(splat(v242 as u32), v174);
							v245 = and_r(v222, v244);
							v246 = any(&v245);
							if v246 {
								v250 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v251 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v245) as u64 * 80)) as *const u64).read_unaligned();
								v252 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v253 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v245) as u64 * 80)) as *const u64).read_unaligned();
								v255 = (((v253.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v258 = bsl_w(v245, splat64(v251.wrapping_sub(((v255 as u64))) as u64), splat64(v221 as u64));
								v259 = orr_r(v220, v245);
								(v262, v263) = (v259, v258);
								break 'b31;
							} else {
								(v262, v263) = (v220, splat64(v221 as u64));
								break 'b31;
							}
						}
						v264 = bic_r(v222, v262);
						if ((v242 == 0u32)) {
							v267 = bsl_w(v264, splat64(0u64 as u64), v263);
							v229 = v267;
							break 'b23;
						} else {
							v269 = any(&v264);
							if v269 {
								'b38: {
									v271 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v272 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v264) as u64 * 80)) as *const u64).read_unaligned();
									v274 = (((v272.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v276 = ceq_r(splat(v274 as u32), v174);
									v277 = and_r(v264, v276);
									v278 = any(&v277);
									if v278 {
										v282 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v283 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v277) as u64 * 80)) as *const u64).read_unaligned();
										v284 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v285 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v277) as u64 * 80)) as *const u64).read_unaligned();
										v287 = (((v285.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v290 = bsl_w(v277, splat64(v283.wrapping_sub(((v287 as u64))) as u64), v263);
										v291 = orr_r(v262, v277);
										(v294, v295) = (v291, v290);
										break 'b38;
									} else {
										(v294, v295) = (v262, v263);
										break 'b38;
									}
								}
								v296 = bic_r(v264, v294);
								if ((v274 == 0u32)) {
									v299 = bsl_w(v296, splat64(0u64 as u64), v295);
									v229 = v299;
									break 'b23;
								} else {
									v301 = any(&v296);
									if v301 {
										'b45: {
											v303 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v304 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v296) as u64 * 80)) as *const u64).read_unaligned();
											v306 = (((v304.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v308 = ceq_r(splat(v306 as u32), v174);
											v309 = and_r(v296, v308);
											v310 = any(&v309);
											if v310 {
												v314 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v315 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v309) as u64 * 80)) as *const u64).read_unaligned();
												v316 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v317 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v309) as u64 * 80)) as *const u64).read_unaligned();
												v319 = (((v317.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v322 = bsl_w(v309, splat64(v315.wrapping_sub(((v319 as u64))) as u64), v295);
												v323 = orr_r(v294, v309);
												(v326, v327) = (v323, v322);
												break 'b45;
											} else {
												(v326, v327) = (v294, v295);
												break 'b45;
											}
										}
										v328 = bic_r(v296, v326);
										if ((v306 == 0u32)) {
											v331 = bsl_w(v328, splat64(0u64 as u64), v327);
											v229 = v331;
											break 'b23;
										} else {
											v333 = any(&v328);
											if v333 {
												'b52: {
													v335 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v336 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v328) as u64 * 80)) as *const u64).read_unaligned();
													v338 = (((v336.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v340 = ceq_r(splat(v338 as u32), v174);
													v341 = and_r(v328, v340);
													v342 = any(&v341);
													if v342 {
														v346 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v347 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v341) as u64 * 80)) as *const u64).read_unaligned();
														v348 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v349 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v341) as u64 * 80)) as *const u64).read_unaligned();
														v351 = (((v349.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v354 = bsl_w(v341, splat64(v347.wrapping_sub(((v351 as u64))) as u64), v327);
														v355 = orr_r(v326, v341);
														(v358, v359) = (v355, v354);
														break 'b52;
													} else {
														(v358, v359) = (v326, v327);
														break 'b52;
													}
												}
												v360 = bic_r(v328, v358);
												if ((v338 == 0u32)) {
													v363 = bsl_w(v360, splat64(0u64 as u64), v359);
													v229 = v363;
													break 'b23;
												} else {
													v365 = any(&v360);
													if v365 {
														'b59: {
															v367 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v368 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v360) as u64 * 80)) as *const u64).read_unaligned();
															v370 = (((v368.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v372 = ceq_r(splat(v370 as u32), v174);
															v373 = and_r(v360, v372);
															v374 = any(&v373);
															if v374 {
																v378 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v379 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v373) as u64 * 80)) as *const u64).read_unaligned();
																v380 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v381 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v373) as u64 * 80)) as *const u64).read_unaligned();
																v383 = (((v381.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v386 = bsl_w(v373, splat64(v379.wrapping_sub(((v383 as u64))) as u64), v359);
																v387 = orr_r(v358, v373);
																(v390, v391) = (v387, v386);
																break 'b59;
															} else {
																(v390, v391) = (v358, v359);
																break 'b59;
															}
														}
														v392 = bic_r(v360, v390);
														if ((v370 == 0u32)) {
															v395 = bsl_w(v392, splat64(0u64 as u64), v391);
															v229 = v395;
															break 'b23;
														} else {
															v397 = any(&v392);
															if v397 {
																'b66: {
																	v399 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v400 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v392) as u64 * 80)) as *const u64).read_unaligned();
																	v402 = (((v400.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v404 = ceq_r(splat(v402 as u32), v174);
																	v405 = and_r(v392, v404);
																	v406 = any(&v405);
																	if v406 {
																		v410 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v411 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v405) as u64 * 80)) as *const u64).read_unaligned();
																		v412 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v413 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v405) as u64 * 80)) as *const u64).read_unaligned();
																		v415 = (((v413.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v418 = bsl_w(v405, splat64(v411.wrapping_sub(((v415 as u64))) as u64), v391);
																		v419 = orr_r(v390, v405);
																		(v422, v423) = (v419, v418);
																		break 'b66;
																	} else {
																		(v422, v423) = (v390, v391);
																		break 'b66;
																	}
																}
																v424 = bic_r(v392, v422);
																if ((v402 == 0u32)) {
																	v427 = bsl_w(v424, splat64(0u64 as u64), v423);
																	v229 = v427;
																	break 'b23;
																} else {
																	v429 = any(&v424);
																	if v429 {
																		'b73: {
																			v431 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v432 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v424) as u64 * 80)) as *const u64).read_unaligned();
																			v434 = (((v432.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v436 = ceq_r(splat(v434 as u32), v174);
																			v437 = and_r(v424, v436);
																			v438 = any(&v437);
																			if v438 {
																				v442 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v443 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v437) as u64 * 80)) as *const u64).read_unaligned();
																				v444 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v445 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v437) as u64 * 80)) as *const u64).read_unaligned();
																				v447 = (((v445.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v450 = bsl_w(v437, splat64(v443.wrapping_sub(((v447 as u64))) as u64), v423);
																				v451 = orr_r(v422, v437);
																				(v454, v455) = (v451, v450);
																				break 'b73;
																			} else {
																				(v454, v455) = (v422, v423);
																				break 'b73;
																			}
																		}
																		v456 = bic_r(v424, v454);
																		if ((v434 == 0u32)) {
																			v459 = bsl_w(v456, splat64(0u64 as u64), v455);
																			v229 = v459;
																			break 'b23;
																		} else {
																			v461 = bsl_w(v456, splat64(0u64 as u64), v455);
																			v229 = v461;
																			break 'b23;
																		}
																	} else {
																		v229 = v423;
																		break 'b23;
																	}
																}
															} else {
																v229 = v391;
																break 'b23;
															}
														}
													} else {
														v229 = v359;
														break 'b23;
													}
												}
											} else {
												v229 = v327;
												break 'b23;
											}
										}
									} else {
										v229 = v295;
										break 'b23;
									}
								}
							} else {
								v229 = v263;
								break 'b23;
							}
						}
					} else {
						v229 = splat64(v221 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v230 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v13, v141), 136);
				v232 = add64(v229, cat_w(v230, R([vdupq_n_u32(0); 1])));
				v233 = v92.wrapping_mul(64u32);
				v235 = ceq_r(v93, splat(0u32 as u32));
				v236 = and_r(v13, v235);
				v237 = any(&v236);
				if v237 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v236); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v13);
			(st.add(80) as *mut u32).write_unaligned(v58);
			(st.add(96) as *mut R<2>).write_unaligned(v94);
			(st.add(224) as *mut R<2>).write_unaligned(v146);
			(st.add(352) as *mut R<1>).write_unaligned(v151);
			(st.add(416) as *mut R<1>).write_unaligned(v156);
			(st.add(480) as *mut R<1>).write_unaligned(v158);
			(st.add(544) as *mut R<1>).write_unaligned(v172);
			(st.add(608) as *mut R<2>).write_unaligned(v175);
			(st.add(736) as *mut R<2>).write_unaligned(v232);
			(st.add(864) as *mut u32).write_unaligned(v233);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(467, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: u64;
	let mut v499: R<1>;
	let mut v500: u64;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: u64;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v538: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v524: u32;
	let mut v530: bool;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v765: u32;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v493: u32;
	let mut v585: R<2>;
	let mut v591: bool;
	let mut v593: R<2>;
	let mut v594: u64;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: u64;
	let mut v599: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v604: R<1>;
	let mut v605: u64;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: u64;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v627: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v671: R<1>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v628: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v676: bool;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v681: u64;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v668: R<2>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v679: R<1>;
	let mut v698: R<1>;
	let mut v699: u64;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: u64;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v722: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v714: R<2>;
	let mut v723: R<2>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<2>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<2>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<2>;
	v37 = 0u64;
	v39 = 0u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v33 = (cx.tg as u64 + 8192);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const R<2>).read_unaligned();
	v146 = (st.add(224) as *const R<2>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v158 = (st.add(480) as *const R<1>).read_unaligned();
	v172 = (st.add(544) as *const R<1>).read_unaligned();
	v175 = (st.add(608) as *const R<2>).read_unaligned();
	v232 = (st.add(736) as *const R<2>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	let h497 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480) = (0u32, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v481 = add_r(v158, splat(v469 as u32));
			v484 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v469 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v487 = and_r(v484, cgt_r(v481, splat(0u32 as u32)));
			v488 = and_r(v13, v487);
			v489 = any(&v488);
			if v489 {
				'b7: {
					v496 = add64(v94, splat64(72u64 as u64));
					v497 = h497;
					v498 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v488) as u64 * 80)) as *const u64).read_unaligned();
					v499 = sub_r(v481, splat(1u32 as u32));
					v500 = (l64(v232)[first(&v488)] as u64);
					v502 = eq64(v232, splat64(v500 as u64));
					v503 = bic_r(v488, v502);
					v504 = (l64(v146)[first(&v488)] as u64);
					v506 = eq64(v146, splat64(v504 as u64));
					v507 = bic_r(v488, v506);
					v508 = orr_r(v503, v507);
					v509 = any(&v508);
					if v509 {
						v532 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v488, v232, v146, v498, 0u32, v499);
						v533 = bsl_w(v488, v532, v470);
						v538 = v533;
						break 'b7;
					} else {
						v535 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v488, v500, v504, v498, 0u32, v499);
						v536 = bsl_w(v488, v535, v470);
						v538 = v536;
						break 'b7;
					}
				}
				v539 = bsl_w(v488, v538, v471);
				v540 = lo::<1, 2>(v539);
				v543 = ceq_r(and_r(v540, splat(1u32 as u32)), splat(0u32 as u32));
				v544 = and_r(v488, v543);
				v545 = bic_r(v488, v543);
				v546 = bsl_r(v544, v499, v472);
				v549 = cne_r(and_r(v540, splat(2u32 as u32)), splat(0u32 as u32));
				v550 = and_r(v545, v549);
				v551 = bic_r(v545, v549);
				v553 = sub_r(v481, R(core::array::from_fn(|r| vshlq_u32(v540.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v554 = bsl_r(v550, v553, v473);
				v556 = bsl_r(v551, orr_r(splat(2147483648u32 as u32), v553), v554);
				v557 = bsl_r(v545, v556, v546);
				v558 = bsl_r(v488, v557, splat(4294967295u32 as u32));
				v560 = cne_r(and_r(v558, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v561 = v560;
				v562 = and_r(v488, v561);
				v564 = and_r(v558, splat(((!2147483648u32)) as u32));
				v569 = and_r(v560, clt_r(add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v564.0[r], vdupq_n_s32(-5))))), splat(v233 as u32)));
				v570 = and_r(v488, v569);
				v571 = any(&v570);
				if v571 {
					'b19: {
						v574 = { let b = bits(&v570); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v575 = bsl_r(v570, v574, v474);
						v577 = clt_r(v575, splat(256u32 as u32));
						v578 = and_r(v570, v577);
						v579 = bic_r(v570, v577);
						v580 = any(&v578);
						if v580 {
							v585 = add64(splat64(v33 as u64), mul64(cat_w(v575, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v575); stj_u32(v578, add_r(mul_r(v93, splat(32u32 as u32)), splat(v469 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v591 = any(&v579);
					if v591 {
						'b26: {
							v593 = h497;
							v594 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v579) as u64 * 80)) as *const u64).read_unaligned();
							v596 = ceq_r(v564, splat(0u32 as u32));
							v597 = and_r(v579, v596);
							v598 = (4294967295u32 as u64);
							v599 = bsl_w(v597, splat64(v598 as u64), v475);
							v600 = bic_r(v579, v597);
							v601 = any(&v600);
							if v601 {
								'b27: {
									v604 = sub_r(v564, splat(1u32 as u32));
									v605 = (l64(v232)[first(&v600)] as u64);
									v607 = eq64(v232, splat64(v605 as u64));
									v608 = bic_r(v600, v607);
									v609 = (l64(v146)[first(&v600)] as u64);
									v611 = eq64(v146, splat64(v609 as u64));
									v612 = bic_r(v600, v611);
									v613 = orr_r(v608, v612);
									v614 = any(&v613);
									if v614 {
										v621 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v600, v232, v146, v594, 0u32, v604);
										v622 = bsl_w(v600, v621, v476);
										v627 = v622;
										break 'b27;
									} else {
										v624 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v600, v605, v609, v594, 0u32, v604);
										v625 = bsl_w(v600, v624, v476);
										v627 = v625;
										break 'b27;
									}
								}
								v628 = bsl_w(v600, v627, v477);
								v631 = eq64(and_r(v628, splat64(1u64 as u64)), splat64(0u64 as u64));
								v632 = and_r(v600, v631);
								v634 = bsl_w(v632, cat_w(v604, R([vdupq_n_u32(0); 1])), v599);
								v635 = orr_r(v597, v632);
								v636 = bic_r(v600, v635);
								v637 = any(&v636);
								if v637 {
									v640 = lo::<1, 2>(shr64(v628, (2u64 as u32) % 64));
									v643 = cge_r(sub_r(v640, splat(1u32 as u32)), v564);
									v644 = and_r(v636, v643);
									v645 = bsl_w(v644, splat64(v598 as u64), v634);
									v646 = orr_r(v635, v644);
									v647 = bic_r(v636, v646);
									v648 = any(&v647);
									if v648 {
										v651 = sub_r(v564, v640);
										v654 = ne64(and_r(v628, splat64(2u64 as u64)), splat64(0u64 as u64));
										v655 = and_r(v647, v654);
										v656 = cat_w(v651, R([vdupq_n_u32(0); 1]));
										v657 = bsl_w(v655, v656, v645);
										v658 = orr_r(v646, v655);
										v659 = bic_r(v647, v658);
										v661 = ceq_r(v651, splat(0u32 as u32));
										v662 = and_r(v659, v661);
										v663 = bsl_w(v662, splat64(v598 as u64), v657);
										v664 = orr_r(v658, v662);
										v665 = bic_r(v659, v664);
										v668 = bsl_w(v665, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v656), v663);
										(v617, v618, v619) = (v668, v627, v628);
										break 'b26;
									} else {
										(v617, v618, v619) = (v645, v627, v628);
										break 'b26;
									}
								} else {
									(v617, v618, v619) = (v634, v627, v628);
									break 'b26;
								}
							} else {
								(v617, v618, v619) = (v599, v476, v477);
								break 'b26;
							}
						}
						(v671, v672, v673, v674, v675) = (v579, v617, v478, v479, v480);
						'l28: loop {
							'b37: {
								v676 = any(&v671);
								if v676 {
									v681 = 1u64.wrapping_shl(32u64 as u32);
									v684 = ne64(and_r(v672, splat64(v681 as u64)), splat64(0u64 as u64));
									v685 = and_r(v671, v684);
									v686 = any(&v685);
									if v686 {
										'b42: {
											v689 = lo::<1, 2>(v672);
											v691 = ceq_r(v689, splat(0u32 as u32));
											v692 = and_r(v685, v691);
											v693 = bsl_w(v692, splat64(v598 as u64), v673);
											v694 = bic_r(v685, v692);
											v695 = any(&v694);
											if v695 {
												'b43: {
													v698 = sub_r(v689, splat(1u32 as u32));
													v699 = (l64(v232)[first(&v694)] as u64);
													v701 = eq64(v232, splat64(v699 as u64));
													v702 = bic_r(v694, v701);
													v703 = (l64(v146)[first(&v694)] as u64);
													v705 = eq64(v146, splat64(v703 as u64));
													v706 = bic_r(v694, v705);
													v707 = orr_r(v702, v706);
													v708 = any(&v707);
													if v708 {
														v716 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v694, v232, v146, v594, 0u32, v698);
														v717 = bsl_w(v694, v716, v674);
														v722 = v717;
														break 'b43;
													} else {
														v719 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v694, v699, v703, v594, 0u32, v698);
														v720 = bsl_w(v694, v719, v674);
														v722 = v720;
														break 'b43;
													}
												}
												v723 = bsl_w(v694, v722, v675);
												v726 = eq64(and_r(v723, splat64(1u64 as u64)), splat64(0u64 as u64));
												v727 = and_r(v694, v726);
												v729 = bsl_w(v727, cat_w(v698, R([vdupq_n_u32(0); 1])), v693);
												v730 = orr_r(v692, v727);
												v731 = bic_r(v694, v730);
												v732 = any(&v731);
												if v732 {
													v735 = lo::<1, 2>(shr64(v723, (2u64 as u32) % 64));
													v738 = cge_r(sub_r(v735, splat(1u32 as u32)), v689);
													v739 = and_r(v731, v738);
													v740 = bsl_w(v739, splat64(v598 as u64), v729);
													v741 = orr_r(v730, v739);
													v742 = bic_r(v731, v741);
													v743 = any(&v742);
													if v743 {
														v746 = sub_r(v689, v735);
														v749 = ne64(and_r(v723, splat64(2u64 as u64)), splat64(0u64 as u64));
														v750 = and_r(v742, v749);
														v751 = cat_w(v746, R([vdupq_n_u32(0); 1]));
														v752 = bsl_w(v750, v751, v740);
														v753 = orr_r(v741, v750);
														v754 = bic_r(v742, v753);
														v756 = ceq_r(v746, splat(0u32 as u32));
														v757 = and_r(v754, v756);
														v758 = bsl_w(v757, splat64(v598 as u64), v752);
														v759 = orr_r(v753, v757);
														v760 = bic_r(v754, v759);
														v762 = bsl_w(v760, orr_r(splat64(v681 as u64), v751), v758);
														(v711, v712, v713) = (v762, v722, v723);
														break 'b42;
													} else {
														(v711, v712, v713) = (v740, v722, v723);
														break 'b42;
													}
												} else {
													(v711, v712, v713) = (v729, v722, v723);
													break 'b42;
												}
											} else {
												(v711, v712, v713) = (v693, v674, v675);
												break 'b42;
											}
										}
										v714 = bsl_w(v685, v711, v672);
										(v671, v672, v673, v674, v675) = (v685, v714, v711, v712, v713);
										continue 'l28;
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v679 = bsl_r(v579, (lo::<1, 2>(v672)), v558);
							(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v679, v538, v539, v557, v556, v575, v617, v618, v619, v673, v674, v675);
							break 'b6;
						}
					} else {
						(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v558, v538, v539, v557, v556, v575, v475, v476, v477, v478, v479, v480);
						break 'b6;
					}
				} else {
					(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (v558, v538, v539, v557, v556, v474, v475, v476, v477, v478, v479, v480);
					break 'b6;
				}
			} else {
				(v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523) = (splat(4294967295u32 as u32), v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480);
				break 'b6;
			}
		}
		'b14: {
			v524 = v469.wrapping_mul(64u32);
			stj_u32(v13, v512, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v524 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v530 = any(&v13);
			if v530 {
				v765 = v469.wrapping_add(1u32);
				if v530 {
					if ((v765 < 32u32)) {
						(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478, v479, v480) = (v765, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522, v523);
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
		(st.add(96) as *mut R<2>).write_unaligned(v94);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(608) as *mut R<2>).write_unaligned(v175);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(491, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: R<2>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v33: u64;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v493: u32;
	let mut v775: u32;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v1285: u32;
	let mut v809: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v839: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v813: R<2>;
	let mut v816: R<1>;
	let mut v819: R<2>;
	let mut v821: R<1>;
	let mut v822: R<2>;
	let mut v823: u64;
	let mut v825: u32;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v856: R<2>;
	let mut v857: u64;
	let mut v858: R<2>;
	let mut v859: u64;
	let mut v861: u32;
	let mut v864: R<2>;
	let mut v867: R<1>;
	let mut v868: R<2>;
	let mut v869: R<1>;
	let mut v872: R<2>;
	let mut v876: R<2>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v883: u64;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: u64;
	let mut v891: R<2>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v895: R<2>;
	let mut v896: u64;
	let mut v898: u32;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1119: R<1>;
	let mut v1120: u64;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: u64;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v906: R<2>;
	let mut v907: u64;
	let mut v908: R<2>;
	let mut v909: u64;
	let mut v911: u32;
	let mut v914: R<2>;
	let mut v915: R<1>;
	let mut v918: R<1>;
	let mut v919: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1142: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v920: R<1>;
	let mut v1143: R<2>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<2>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1191: bool;
	let mut v923: R<2>;
	let mut v925: bool;
	let mut v1155: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v1197: u64;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: bool;
	let mut v927: R<2>;
	let mut v928: u64;
	let mut v930: u32;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v1166: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1183: R<2>;
	let mut v1205: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<2>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v1194: R<1>;
	let mut v938: R<2>;
	let mut v939: u64;
	let mut v940: R<2>;
	let mut v941: u64;
	let mut v943: u32;
	let mut v946: R<2>;
	let mut v947: R<1>;
	let mut v950: R<1>;
	let mut v951: R<2>;
	let mut v1214: R<1>;
	let mut v1215: u64;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: u64;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: bool;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1282: R<1>;
	let mut v952: R<1>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1238: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1230: R<2>;
	let mut v955: R<2>;
	let mut v957: bool;
	let mut v1239: R<2>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1245: R<2>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: bool;
	let mut v959: R<2>;
	let mut v960: u64;
	let mut v962: u32;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v1251: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<2>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: bool;
	let mut v970: R<2>;
	let mut v971: u64;
	let mut v972: R<2>;
	let mut v973: u64;
	let mut v975: u32;
	let mut v978: R<2>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<2>;
	let mut v1262: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<2>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1278: R<2>;
	let mut v984: R<1>;
	let mut v987: R<2>;
	let mut v989: bool;
	let mut v991: R<2>;
	let mut v992: u64;
	let mut v994: u32;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: bool;
	let mut v1002: R<2>;
	let mut v1003: u64;
	let mut v1004: R<2>;
	let mut v1005: u64;
	let mut v1007: u32;
	let mut v1010: R<2>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<2>;
	let mut v1016: R<1>;
	let mut v1019: R<2>;
	let mut v1021: bool;
	let mut v1023: R<2>;
	let mut v1024: u64;
	let mut v1026: u32;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v1034: R<2>;
	let mut v1035: u64;
	let mut v1036: R<2>;
	let mut v1037: u64;
	let mut v1039: u32;
	let mut v1042: R<2>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v1051: R<2>;
	let mut v1053: bool;
	let mut v1055: R<2>;
	let mut v1056: u64;
	let mut v1058: u32;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v1066: R<2>;
	let mut v1067: u64;
	let mut v1068: R<2>;
	let mut v1069: u64;
	let mut v1071: u32;
	let mut v1074: R<2>;
	let mut v1075: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<2>;
	let mut v1080: R<1>;
	let mut v1083: R<2>;
	let mut v1085: bool;
	let mut v1087: R<2>;
	let mut v1088: u64;
	let mut v1090: u32;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: bool;
	let mut v1098: R<2>;
	let mut v1099: u64;
	let mut v1100: R<2>;
	let mut v1101: u64;
	let mut v1103: u32;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v1112: R<1>;
	let mut v1115: R<2>;
	let mut v1117: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64 + 0);
	v31 = R([vdupq_n_u32(0); 1]);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const R<2>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v175 = (st.add(608) as *const R<2>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	let h822 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h856 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h906 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h938 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h970 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h1002 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h1034 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h1066 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1098 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h882 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v493 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v493 < 256u32)) {
			v775 = v493;
			break 'b3;
		} else {
			v775 = 256u32;
			break 'b3;
		}
	}
	(v777, v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v788 = any(&v777);
			if v788 {
				v793 = clt_r(v778, splat(v775 as u32));
				v794 = and_r(v777, v793);
				v795 = any(&v794);
				if v795 {
					v801 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v794, v778), 4);
					v802 = R(core::array::from_fn(|r| vshlq_u32(v801.0[r], vdupq_n_s32(-5))));
					v803 = add_r(splat(v233 as u32), v802);
					(v806, v807, v808) = (v794, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v809 = any(&v806);
							if v809 {
								v833 = cgt_r(sub_r(v807, v808), splat(1u32 as u32));
								v834 = and_r(v806, v833);
								v835 = any(&v834);
								if v835 {
									v839 = R(core::array::from_fn(|r| vshlq_u32(add_r(v808, v807).0[r], vdupq_n_s32(-1))));
									v844 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v834, v839), 136);
									v845 = R(core::array::from_fn(|r| vshlq_u32(v844.0[r], vdupq_n_s32(-5))));
									v849 = cle_r(add_r(v845, mul_r(splat(2u32 as u32), v839)), v803);
									v850 = and_r(v834, v849);
									v851 = bic_r(v834, v849);
									v852 = bsl_r(v850, v839, v808);
									v853 = bsl_r(v851, v839, v807);
									(v806, v807, v808) = (v834, v853, v852);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v813 = add64(splat64(v14 as u64), mul64(cat_w(v808, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v816 = add_r(mul_r(and_r(v801, splat(31)), splat(64u32 as u32)), v802);
							v819 = add64(splat64(v32 as u64), mul64(cat_w(v816, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v821 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v794, v808), 136);
							v822 = h822;
							v823 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v794) as u64 * 80)) as *const u64).read_unaligned();
							v825 = (((v823.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v827 = ceq_r(splat(v825 as u32), v821);
							v828 = and_r(v794, v827);
							v829 = any(&v828);
							if v829 {
								v856 = h856;
								v857 = (((cx.fp as u64 + 12032).wrapping_add(first(&v828) as u64 * 80)) as *const u64).read_unaligned();
								v858 = h822;
								v859 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v828) as u64 * 80)) as *const u64).read_unaligned();
								v861 = (((v859.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v864 = bsl_w(v828, splat64(v857.wrapping_sub(((v861 as u64))) as u64), v779);
								(v867, v868) = (v828, v864);
								break 'b18;
							} else {
								(v867, v868) = (v31, v779);
								break 'b18;
							}
						}
						'b21: {
							v869 = bic_r(v794, v867);
							if ((v825 == 0u32)) {
								v872 = bsl_w(v869, splat64(0u64 as u64), v868);
								v876 = v872;
								break 'b21;
							} else {
								v874 = any(&v869);
								if v874 {
									'b31: {
										v895 = h822;
										v896 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v869) as u64 * 80)) as *const u64).read_unaligned();
										v898 = (((v896.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v900 = ceq_r(splat(v898 as u32), v821);
										v901 = and_r(v869, v900);
										v902 = any(&v901);
										if v902 {
											v906 = h906;
											v907 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v901) as u64 * 80)) as *const u64).read_unaligned();
											v908 = h822;
											v909 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v901) as u64 * 80)) as *const u64).read_unaligned();
											v911 = (((v909.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v914 = bsl_w(v901, splat64(v907.wrapping_sub(((v911 as u64))) as u64), v868);
											v915 = orr_r(v867, v901);
											(v918, v919) = (v915, v914);
											break 'b31;
										} else {
											(v918, v919) = (v867, v868);
											break 'b31;
										}
									}
									v920 = bic_r(v869, v918);
									if ((v898 == 0u32)) {
										v923 = bsl_w(v920, splat64(0u64 as u64), v919);
										v876 = v923;
										break 'b21;
									} else {
										v925 = any(&v920);
										if v925 {
											'b53: {
												v927 = h822;
												v928 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v920) as u64 * 80)) as *const u64).read_unaligned();
												v930 = (((v928.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v932 = ceq_r(splat(v930 as u32), v821);
												v933 = and_r(v920, v932);
												v934 = any(&v933);
												if v934 {
													v938 = h938;
													v939 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v933) as u64 * 80)) as *const u64).read_unaligned();
													v940 = h822;
													v941 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v933) as u64 * 80)) as *const u64).read_unaligned();
													v943 = (((v941.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v946 = bsl_w(v933, splat64(v939.wrapping_sub(((v943 as u64))) as u64), v919);
													v947 = orr_r(v918, v933);
													(v950, v951) = (v947, v946);
													break 'b53;
												} else {
													(v950, v951) = (v918, v919);
													break 'b53;
												}
											}
											v952 = bic_r(v920, v950);
											if ((v930 == 0u32)) {
												v955 = bsl_w(v952, splat64(0u64 as u64), v951);
												v876 = v955;
												break 'b21;
											} else {
												v957 = any(&v952);
												if v957 {
													'b68: {
														v959 = h822;
														v960 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v952) as u64 * 80)) as *const u64).read_unaligned();
														v962 = (((v960.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v964 = ceq_r(splat(v962 as u32), v821);
														v965 = and_r(v952, v964);
														v966 = any(&v965);
														if v966 {
															v970 = h970;
															v971 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v965) as u64 * 80)) as *const u64).read_unaligned();
															v972 = h822;
															v973 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v965) as u64 * 80)) as *const u64).read_unaligned();
															v975 = (((v973.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v978 = bsl_w(v965, splat64(v971.wrapping_sub(((v975 as u64))) as u64), v951);
															v979 = orr_r(v950, v965);
															(v982, v983) = (v979, v978);
															break 'b68;
														} else {
															(v982, v983) = (v950, v951);
															break 'b68;
														}
													}
													v984 = bic_r(v952, v982);
													if ((v962 == 0u32)) {
														v987 = bsl_w(v984, splat64(0u64 as u64), v983);
														v876 = v987;
														break 'b21;
													} else {
														v989 = any(&v984);
														if v989 {
															'b75: {
																v991 = h822;
																v992 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v984) as u64 * 80)) as *const u64).read_unaligned();
																v994 = (((v992.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v996 = ceq_r(splat(v994 as u32), v821);
																v997 = and_r(v984, v996);
																v998 = any(&v997);
																if v998 {
																	v1002 = h1002;
																	v1003 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v997) as u64 * 80)) as *const u64).read_unaligned();
																	v1004 = h822;
																	v1005 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v997) as u64 * 80)) as *const u64).read_unaligned();
																	v1007 = (((v1005.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v1010 = bsl_w(v997, splat64(v1003.wrapping_sub(((v1007 as u64))) as u64), v983);
																	v1011 = orr_r(v982, v997);
																	(v1014, v1015) = (v1011, v1010);
																	break 'b75;
																} else {
																	(v1014, v1015) = (v982, v983);
																	break 'b75;
																}
															}
															v1016 = bic_r(v984, v1014);
															if ((v994 == 0u32)) {
																v1019 = bsl_w(v1016, splat64(0u64 as u64), v1015);
																v876 = v1019;
																break 'b21;
															} else {
																v1021 = any(&v1016);
																if v1021 {
																	'b82: {
																		v1023 = h822;
																		v1024 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1016) as u64 * 80)) as *const u64).read_unaligned();
																		v1026 = (((v1024.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v1028 = ceq_r(splat(v1026 as u32), v821);
																		v1029 = and_r(v1016, v1028);
																		v1030 = any(&v1029);
																		if v1030 {
																			v1034 = h1034;
																			v1035 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v1029) as u64 * 80)) as *const u64).read_unaligned();
																			v1036 = h822;
																			v1037 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1029) as u64 * 80)) as *const u64).read_unaligned();
																			v1039 = (((v1037.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v1042 = bsl_w(v1029, splat64(v1035.wrapping_sub(((v1039 as u64))) as u64), v1015);
																			v1043 = orr_r(v1014, v1029);
																			(v1046, v1047) = (v1043, v1042);
																			break 'b82;
																		} else {
																			(v1046, v1047) = (v1014, v1015);
																			break 'b82;
																		}
																	}
																	v1048 = bic_r(v1016, v1046);
																	if ((v1026 == 0u32)) {
																		v1051 = bsl_w(v1048, splat64(0u64 as u64), v1047);
																		v876 = v1051;
																		break 'b21;
																	} else {
																		v1053 = any(&v1048);
																		if v1053 {
																			'b89: {
																				v1055 = h822;
																				v1056 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1048) as u64 * 80)) as *const u64).read_unaligned();
																				v1058 = (((v1056.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1060 = ceq_r(splat(v1058 as u32), v821);
																				v1061 = and_r(v1048, v1060);
																				v1062 = any(&v1061);
																				if v1062 {
																					v1066 = h1066;
																					v1067 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v1061) as u64 * 80)) as *const u64).read_unaligned();
																					v1068 = h822;
																					v1069 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1061) as u64 * 80)) as *const u64).read_unaligned();
																					v1071 = (((v1069.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1074 = bsl_w(v1061, splat64(v1067.wrapping_sub(((v1071 as u64))) as u64), v1047);
																					v1075 = orr_r(v1046, v1061);
																					(v1078, v1079) = (v1075, v1074);
																					break 'b89;
																				} else {
																					(v1078, v1079) = (v1046, v1047);
																					break 'b89;
																				}
																			}
																			v1080 = bic_r(v1048, v1078);
																			if ((v1058 == 0u32)) {
																				v1083 = bsl_w(v1080, splat64(0u64 as u64), v1079);
																				v876 = v1083;
																				break 'b21;
																			} else {
																				v1085 = any(&v1080);
																				if v1085 {
																					'b96: {
																						v1087 = h822;
																						v1088 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1080) as u64 * 80)) as *const u64).read_unaligned();
																						v1090 = (((v1088.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1092 = ceq_r(splat(v1090 as u32), v821);
																						v1093 = and_r(v1080, v1092);
																						v1094 = any(&v1093);
																						if v1094 {
																							v1098 = h1098;
																							v1099 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1093) as u64 * 80)) as *const u64).read_unaligned();
																							v1100 = h822;
																							v1101 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1093) as u64 * 80)) as *const u64).read_unaligned();
																							v1103 = (((v1101.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1106 = bsl_w(v1093, splat64(v1099.wrapping_sub(((v1103 as u64))) as u64), v1079);
																							v1107 = orr_r(v1078, v1093);
																							(v1110, v1111) = (v1107, v1106);
																							break 'b96;
																						} else {
																							(v1110, v1111) = (v1078, v1079);
																							break 'b96;
																						}
																					}
																					v1112 = bic_r(v1080, v1110);
																					if ((v1090 == 0u32)) {
																						v1115 = bsl_w(v1112, splat64(0u64 as u64), v1111);
																						v876 = v1115;
																						break 'b21;
																					} else {
																						v1117 = bsl_w(v1112, splat64(0u64 as u64), v1111);
																						v876 = v1117;
																						break 'b21;
																					}
																				} else {
																					v876 = v1079;
																					break 'b21;
																				}
																			}
																		} else {
																			v876 = v1047;
																			break 'b21;
																		}
																	}
																} else {
																	v876 = v1015;
																	break 'b21;
																}
															}
														} else {
															v876 = v983;
															break 'b21;
														}
													}
												} else {
													v876 = v951;
													break 'b21;
												}
											}
										} else {
											v876 = v919;
											break 'b21;
										}
									}
								} else {
									v876 = v868;
									break 'b21;
								}
							}
						}
						'b30: {
							v877 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v794, v808), 136);
							v880 = bsl_w(v794, add64(v876, cat_w(v877, R([vdupq_n_u32(0); 1]))), v780);
							v882 = h882;
							v883 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v794) as u64 * 80)) as *const u64).read_unaligned();
							v884 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v794, v816), 4);
							v886 = and_r(v884, splat(((!2147483648u32)) as u32));
							v888 = ceq_r(v886, splat(0u32 as u32));
							v889 = and_r(v794, v888);
							v890 = (4294967295u32 as u64);
							v891 = bsl_w(v889, splat64(v890 as u64), v781);
							v892 = bic_r(v794, v889);
							v893 = any(&v892);
							if v893 {
								'b32: {
									v1119 = sub_r(v886, splat(1u32 as u32));
									v1120 = (l64(v880)[first(&v892)] as u64);
									v1122 = eq64(v880, splat64(v1120 as u64));
									v1123 = bic_r(v892, v1122);
									v1124 = (l64(v813)[first(&v892)] as u64);
									v1126 = eq64(v813, splat64(v1124 as u64));
									v1127 = bic_r(v892, v1126);
									v1128 = orr_r(v1123, v1127);
									v1129 = any(&v1128);
									if v1129 {
										v1136 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v892, v880, v813, v883, 0u32, v1119);
										v1137 = bsl_w(v892, v1136, v782);
										v1142 = v1137;
										break 'b32;
									} else {
										v1139 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v892, v1120, v1124, v883, 0u32, v1119);
										v1140 = bsl_w(v892, v1139, v782);
										v1142 = v1140;
										break 'b32;
									}
								}
								v1143 = bsl_w(v892, v1142, v783);
								v1146 = eq64(and_r(v1143, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1147 = and_r(v892, v1146);
								v1149 = bsl_w(v1147, cat_w(v1119, R([vdupq_n_u32(0); 1])), v891);
								v1150 = orr_r(v889, v1147);
								v1151 = bic_r(v892, v1150);
								v1152 = any(&v1151);
								if v1152 {
									v1155 = lo::<1, 2>(shr64(v1143, (2u64 as u32) % 64));
									v1158 = cge_r(sub_r(v1155, splat(1u32 as u32)), v886);
									v1159 = and_r(v1151, v1158);
									v1160 = bsl_w(v1159, splat64(v890 as u64), v1149);
									v1161 = orr_r(v1150, v1159);
									v1162 = bic_r(v1151, v1161);
									v1163 = any(&v1162);
									if v1163 {
										v1166 = sub_r(v886, v1155);
										v1169 = ne64(and_r(v1143, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1170 = and_r(v1162, v1169);
										v1171 = cat_w(v1166, R([vdupq_n_u32(0); 1]));
										v1172 = bsl_w(v1170, v1171, v1160);
										v1173 = orr_r(v1161, v1170);
										v1174 = bic_r(v1162, v1173);
										v1176 = ceq_r(v1166, splat(0u32 as u32));
										v1177 = and_r(v1174, v1176);
										v1178 = bsl_w(v1177, splat64(v890 as u64), v1172);
										v1179 = orr_r(v1173, v1177);
										v1180 = bic_r(v1174, v1179);
										v1183 = bsl_w(v1180, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1171), v1178);
										(v1132, v1133, v1134) = (v1183, v1142, v1143);
										break 'b30;
									} else {
										(v1132, v1133, v1134) = (v1160, v1142, v1143);
										break 'b30;
									}
								} else {
									(v1132, v1133, v1134) = (v1149, v1142, v1143);
									break 'b30;
								}
							} else {
								(v1132, v1133, v1134) = (v891, v782, v783);
								break 'b30;
							}
						}
						(v1186, v1187, v1188, v1189, v1190) = (v794, v1132, v784, v785, v786);
						'l33: loop {
							'b46: {
								v1191 = any(&v1186);
								if v1191 {
									v1197 = 1u64.wrapping_shl(32u64 as u32);
									v1200 = ne64(and_r(v1187, splat64(v1197 as u64)), splat64(0u64 as u64));
									v1201 = and_r(v1186, v1200);
									v1202 = any(&v1201);
									if v1202 {
										'b56: {
											v1205 = lo::<1, 2>(v1187);
											v1207 = ceq_r(v1205, splat(0u32 as u32));
											v1208 = and_r(v1201, v1207);
											v1209 = bsl_w(v1208, splat64(v890 as u64), v1188);
											v1210 = bic_r(v1201, v1208);
											v1211 = any(&v1210);
											if v1211 {
												'b59: {
													v1214 = sub_r(v1205, splat(1u32 as u32));
													v1215 = (l64(v880)[first(&v1210)] as u64);
													v1217 = eq64(v880, splat64(v1215 as u64));
													v1218 = bic_r(v1210, v1217);
													v1219 = (l64(v813)[first(&v1210)] as u64);
													v1221 = eq64(v813, splat64(v1219 as u64));
													v1222 = bic_r(v1210, v1221);
													v1223 = orr_r(v1218, v1222);
													v1224 = any(&v1223);
													if v1224 {
														v1232 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1210, v880, v813, v883, 0u32, v1214);
														v1233 = bsl_w(v1210, v1232, v1189);
														v1238 = v1233;
														break 'b59;
													} else {
														v1235 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1210, v1215, v1219, v883, 0u32, v1214);
														v1236 = bsl_w(v1210, v1235, v1189);
														v1238 = v1236;
														break 'b59;
													}
												}
												v1239 = bsl_w(v1210, v1238, v1190);
												v1242 = eq64(and_r(v1239, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1243 = and_r(v1210, v1242);
												v1245 = bsl_w(v1243, cat_w(v1214, R([vdupq_n_u32(0); 1])), v1209);
												v1246 = orr_r(v1208, v1243);
												v1247 = bic_r(v1210, v1246);
												v1248 = any(&v1247);
												if v1248 {
													v1251 = lo::<1, 2>(shr64(v1239, (2u64 as u32) % 64));
													v1254 = cge_r(sub_r(v1251, splat(1u32 as u32)), v1205);
													v1255 = and_r(v1247, v1254);
													v1256 = bsl_w(v1255, splat64(v890 as u64), v1245);
													v1257 = orr_r(v1246, v1255);
													v1258 = bic_r(v1247, v1257);
													v1259 = any(&v1258);
													if v1259 {
														v1262 = sub_r(v1205, v1251);
														v1265 = ne64(and_r(v1239, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1266 = and_r(v1258, v1265);
														v1267 = cat_w(v1262, R([vdupq_n_u32(0); 1]));
														v1268 = bsl_w(v1266, v1267, v1256);
														v1269 = orr_r(v1257, v1266);
														v1270 = bic_r(v1258, v1269);
														v1272 = ceq_r(v1262, splat(0u32 as u32));
														v1273 = and_r(v1270, v1272);
														v1274 = bsl_w(v1273, splat64(v890 as u64), v1268);
														v1275 = orr_r(v1269, v1273);
														v1276 = bic_r(v1270, v1275);
														v1278 = bsl_w(v1276, orr_r(splat64(v1197 as u64), v1267), v1274);
														(v1227, v1228, v1229) = (v1278, v1238, v1239);
														break 'b56;
													} else {
														(v1227, v1228, v1229) = (v1256, v1238, v1239);
														break 'b56;
													}
												} else {
													(v1227, v1228, v1229) = (v1245, v1238, v1239);
													break 'b56;
												}
											} else {
												(v1227, v1228, v1229) = (v1209, v1189, v1190);
												break 'b56;
											}
										}
										v1230 = bsl_w(v1201, v1227, v1187);
										(v1186, v1187, v1188, v1189, v1190) = (v1201, v1230, v1227, v1228, v1229);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1194 = bsl_r(v794, (lo::<1, 2>(v1187)), v787);
							{ let i = words1(v816); stj_u32(v794, v1194, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v795 {
								v1282 = bsl_r(v794, add_r(v778, splat(64u32 as u32)), v778);
								(v777, v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v794, v1282, v876, v880, v1132, v1133, v1134, v1188, v1189, v1190, v1194);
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
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(790, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v151);
	(st.add(416) as *mut R<1>).write_unaligned(v156);
	(st.add(864) as *mut u32).write_unaligned(v233);
	(st.add(880) as *mut bool).write_unaligned(v530);
	(st.add(896) as *mut u32).write_unaligned(v1285);
	return 4;
}

/// `label_parents`'s region 4 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1292: u32;
	let mut v1293: u32;
	let mut v1294: R<1>;
	let mut v1297: R<2>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: bool;
	let mut v1313: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: bool;
	let mut v1326: R<1>;
	let mut v1328: R<1>;
	let mut v1332: R<1>;
	let mut v1336: u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	'b4: {
		if v530 {
			v1292 = 0u32;
			'l3: loop {
				'b11: {
					v1293 = v1292.wrapping_mul(64u32);
					v1294 = add_r(splat(v1293 as u32), v93);
					v1297 = add64(splat64(v32 as u64), mul64(cat_w(v1294, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1298 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v13, v1294), 4);
					v1299 = ceq_r(v1298, splat(4294967295u32 as u32));
					v1303 = orr_r(v1299, ceq_r(and_r(v1298, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1304 = and_r(v13, v1303);
					v1305 = bic_r(v13, v1304);
					v1306 = any(&v1305);
					if v1306 {
						v1313 = and_r(v1298, splat(((!2147483648u32)) as u32));
						v1315 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v1313.0[r], vdupq_n_s32(-5)))));
						v1316 = cge_r(v1315, splat(v233 as u32));
						v1320 = and_r(v1316, clt_r(v1315, splat(v233.wrapping_add(64u32) as u32)));
						v1321 = and_r(v1305, v1320);
						v1322 = any(&v1321);
						if v1322 {
							v1326 = mul_r(and_r(v1313, splat(31)), splat(64u32 as u32));
							v1328 = add_r(v1326, sub_r(v1315, splat(v233 as u32)));
							v1332 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1321, v1328), 4);
							stj_u32(v1321, v1332, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v1293 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v530 {
					v1336 = v1292.wrapping_add(1u32);
					if v530 {
						if ((v1336 < 32u32)) {
							v1292 = v1336;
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
	if v530 {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		(st.add(896) as *mut u32).write_unaligned(v1285);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v151);
		(st.add(416) as *mut R<1>).write_unaligned(v156);
		(st.add(864) as *mut u32).write_unaligned(v233);
		(st.add(880) as *mut bool).write_unaligned(v530);
		(st.add(896) as *mut u32).write_unaligned(v1285);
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
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	let mut v91: R<1>;
	let mut v15: u64;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1347: u32;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1289: bool;
	let mut v1357: u32;
	let mut v1359: R<1>;
	let mut v1362: R<2>;
	let mut v1363: u32;
	let mut v1364: R<1>;
	let mut v1368: R<1>;
	let mut v1373: u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	'b5: {
		if v530 {
			v1347 = v1285.wrapping_add(1u32);
			if v530 {
				if ((v1347 < 3u32)) {
					v1285 = v1347;
					(st.add(16) as *mut R<1>).write_unaligned(v13);
					(st.add(352) as *mut R<1>).write_unaligned(v151);
					(st.add(416) as *mut R<1>).write_unaligned(v156);
					(st.add(864) as *mut u32).write_unaligned(v233);
					(st.add(880) as *mut bool).write_unaligned(v530);
					(st.add(896) as *mut u32).write_unaligned(v1285);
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
	v1287 = v156;
	v1288 = and_r(v13, v1287);
	v1289 = any(&v1288);
	if v1289 {
		if v1289 {
			v1357 = 0u32;
			'l12: loop {
				v1359 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1357 as u32));
				v1362 = add64(splat64(v15 as u64), mul64(cat_w(v1359, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1363 = v1357.wrapping_mul(64u32);
				v1364 = add_r(splat(v1363 as u32), v93);
				v1368 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1288, v1364), 4);
				{ let i = words1(v1359); stj_u32(v1288, v1368, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1289 {
					v1373 = v1357.wrapping_add(1u32);
					if v1289 {
						if ((v1373 < 32u32)) {
							v1357 = v1373;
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

/// `label_parents`'s region 6 (Split(1344, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v233: u32;
	let mut v530: bool;
	let mut v1285: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v151 = (st.add(352) as *const R<1>).read_unaligned();
	v156 = (st.add(416) as *const R<1>).read_unaligned();
	v233 = (st.add(864) as *const u32).read_unaligned();
	v530 = (st.add(880) as *const bool).read_unaligned();
	v1285 = (st.add(896) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v151);
	(st.add(416) as *mut R<1>).write_unaligned(v156);
	(st.add(864) as *mut u32).write_unaligned(v233);
	(st.add(880) as *mut bool).write_unaligned(v530);
	(st.add(896) as *mut u32).write_unaligned(v1285);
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
	let mut v94: R<2>;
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
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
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
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: u64;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v462: R<1>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v253: u32;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v267: bool;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v272: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: u32;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v299: bool;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v304: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v331: bool;
	let mut v333: R<2>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v361: R<2>;
	let mut v363: bool;
	let mut v365: R<2>;
	let mut v366: u64;
	let mut v368: u32;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v393: R<2>;
	let mut v395: bool;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v400: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v413: u32;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v430: u64;
	let mut v432: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v440: R<2>;
	let mut v441: u64;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v445: u32;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v457: R<2>;
	let mut v459: R<2>;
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
		v32 = (cx.tg as u64 + 0);
		v33 = (cx.tg as u64 + 8192);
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
	v94 = fla(cx.fp as u64 + 12032, 80);
	v95 = (cx.fp as u64 + 29440);
	(((v95 as u64)) as *mut u64).write_unaligned(v17);
	v97 = (cx.fp as u64 + 29448);
	(((v97 as u64)) as *mut u64).write_unaligned(v18);
	v99 = (cx.fp as u64 + 29456);
	(((v99 as u64)) as *mut u64).write_unaligned(v19);
	v101 = (cx.fp as u64 + 29464);
	(((v101 as u64)) as *mut u64).write_unaligned(v20);
	v103 = (cx.fp as u64 + 29472);
	(((v103 as u64)) as *mut u64).write_unaligned(v21);
	v105 = (cx.fp as u64 + 29480);
	(((v105 as u64)) as *mut u64).write_unaligned(v22);
	v107 = (cx.fp as u64 + 29488);
	(((v107 as u64)) as *mut u64).write_unaligned(v23);
	v109 = (cx.fp as u64 + 29496);
	(((v109 as u64)) as *mut u64).write_unaligned(v24);
	v111 = (cx.fp as u64 + 29504);
	(((v111 as u64)) as *mut u64).write_unaligned(v25);
	v113 = (cx.fp as u64 + 31744);
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 17152);
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = (cx.fp as u64 + 27136);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v117 as u64) as *mut u8, 72); }
	v119 = fla(cx.fp as u64 + 29952, 80);
	cpy(at((cx.fp as u64 + 29952), iota(0), 80), [(v117 as u64); 16], &v13, 72);
	v121 = fla(cx.fp as u64 + 30024, 80);
	v124 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words1(iota(0)); stjf_u64(splat64(v14.wrapping_add(((((v124 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 32768, 80);
	cpy(at((cx.fp as u64 + 32768), iota(0), 80), at((cx.fp as u64 + 29952), iota(0), 80), &v13, 80);
	v132 = fla(cx.fp as u64 + 14592, 80);
	cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 32768), iota(0), 80), &v13, 80);
	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v13, 80);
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
				v175 = add64(v94, splat64(64u64 as u64));
				v176 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v177 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v179 = (((v177.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v181 = ceq_r(splat(v179 as u32), v174);
				v182 = any(&v181);
				if v182 {
					v209 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v210 = (((cx.fp as u64 + 12032).wrapping_add(first(&v181) as u64 * 80)) as *const u64).read_unaligned();
					v211 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v212 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v181) as u64 * 80)) as *const u64).read_unaligned();
					v214 = (((v212.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v216 = v210.wrapping_sub(((v214 as u64)));
					(v219, v220) = (v181, v216);
					break 'b20;
				} else {
					(v219, v220) = (v31, v47);
					break 'b20;
				}
			}
			'b23: {
				v221 = bic_r(v13, v219);
				if ((v179 == 0u32)) {
					v224 = bsl_w(v221, splat64(0u64 as u64), splat64(v220 as u64));
					v228 = v224;
					break 'b23;
				} else {
					v226 = any(&v221);
					if v226 {
						'b31: {
							v237 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v238 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v221) as u64 * 80)) as *const u64).read_unaligned();
							v240 = (((v238.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v242 = ceq_r(splat(v240 as u32), v174);
							v243 = and_r(v221, v242);
							v244 = any(&v243);
							if v244 {
								v248 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v249 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v250 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v251 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v253 = (((v251.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v256 = bsl_w(v243, splat64(v249.wrapping_sub(((v253 as u64))) as u64), splat64(v220 as u64));
								v257 = orr_r(v219, v243);
								(v260, v261) = (v257, v256);
								break 'b31;
							} else {
								(v260, v261) = (v219, splat64(v220 as u64));
								break 'b31;
							}
						}
						v262 = bic_r(v221, v260);
						if ((v240 == 0u32)) {
							v265 = bsl_w(v262, splat64(0u64 as u64), v261);
							v228 = v265;
							break 'b23;
						} else {
							v267 = any(&v262);
							if v267 {
								'b38: {
									v269 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v270 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v262) as u64 * 80)) as *const u64).read_unaligned();
									v272 = (((v270.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v274 = ceq_r(splat(v272 as u32), v174);
									v275 = and_r(v262, v274);
									v276 = any(&v275);
									if v276 {
										v280 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v281 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v275) as u64 * 80)) as *const u64).read_unaligned();
										v282 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v283 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v275) as u64 * 80)) as *const u64).read_unaligned();
										v285 = (((v283.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v288 = bsl_w(v275, splat64(v281.wrapping_sub(((v285 as u64))) as u64), v261);
										v289 = orr_r(v260, v275);
										(v292, v293) = (v289, v288);
										break 'b38;
									} else {
										(v292, v293) = (v260, v261);
										break 'b38;
									}
								}
								v294 = bic_r(v262, v292);
								if ((v272 == 0u32)) {
									v297 = bsl_w(v294, splat64(0u64 as u64), v293);
									v228 = v297;
									break 'b23;
								} else {
									v299 = any(&v294);
									if v299 {
										'b45: {
											v301 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v302 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v294) as u64 * 80)) as *const u64).read_unaligned();
											v304 = (((v302.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v306 = ceq_r(splat(v304 as u32), v174);
											v307 = and_r(v294, v306);
											v308 = any(&v307);
											if v308 {
												v312 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v313 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v307) as u64 * 80)) as *const u64).read_unaligned();
												v314 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v315 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v307) as u64 * 80)) as *const u64).read_unaligned();
												v317 = (((v315.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v320 = bsl_w(v307, splat64(v313.wrapping_sub(((v317 as u64))) as u64), v293);
												v321 = orr_r(v292, v307);
												(v324, v325) = (v321, v320);
												break 'b45;
											} else {
												(v324, v325) = (v292, v293);
												break 'b45;
											}
										}
										v326 = bic_r(v294, v324);
										if ((v304 == 0u32)) {
											v329 = bsl_w(v326, splat64(0u64 as u64), v325);
											v228 = v329;
											break 'b23;
										} else {
											v331 = any(&v326);
											if v331 {
												'b52: {
													v333 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v334 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v326) as u64 * 80)) as *const u64).read_unaligned();
													v336 = (((v334.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v338 = ceq_r(splat(v336 as u32), v174);
													v339 = and_r(v326, v338);
													v340 = any(&v339);
													if v340 {
														v344 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v345 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v339) as u64 * 80)) as *const u64).read_unaligned();
														v346 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v347 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v339) as u64 * 80)) as *const u64).read_unaligned();
														v349 = (((v347.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v352 = bsl_w(v339, splat64(v345.wrapping_sub(((v349 as u64))) as u64), v325);
														v353 = orr_r(v324, v339);
														(v356, v357) = (v353, v352);
														break 'b52;
													} else {
														(v356, v357) = (v324, v325);
														break 'b52;
													}
												}
												v358 = bic_r(v326, v356);
												if ((v336 == 0u32)) {
													v361 = bsl_w(v358, splat64(0u64 as u64), v357);
													v228 = v361;
													break 'b23;
												} else {
													v363 = any(&v358);
													if v363 {
														'b59: {
															v365 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v366 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v358) as u64 * 80)) as *const u64).read_unaligned();
															v368 = (((v366.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v370 = ceq_r(splat(v368 as u32), v174);
															v371 = and_r(v358, v370);
															v372 = any(&v371);
															if v372 {
																v376 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v377 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v371) as u64 * 80)) as *const u64).read_unaligned();
																v378 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v379 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v371) as u64 * 80)) as *const u64).read_unaligned();
																v381 = (((v379.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v384 = bsl_w(v371, splat64(v377.wrapping_sub(((v381 as u64))) as u64), v357);
																v385 = orr_r(v356, v371);
																(v388, v389) = (v385, v384);
																break 'b59;
															} else {
																(v388, v389) = (v356, v357);
																break 'b59;
															}
														}
														v390 = bic_r(v358, v388);
														if ((v368 == 0u32)) {
															v393 = bsl_w(v390, splat64(0u64 as u64), v389);
															v228 = v393;
															break 'b23;
														} else {
															v395 = any(&v390);
															if v395 {
																'b66: {
																	v397 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v398 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v390) as u64 * 80)) as *const u64).read_unaligned();
																	v400 = (((v398.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v402 = ceq_r(splat(v400 as u32), v174);
																	v403 = and_r(v390, v402);
																	v404 = any(&v403);
																	if v404 {
																		v408 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v409 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v403) as u64 * 80)) as *const u64).read_unaligned();
																		v410 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v411 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v403) as u64 * 80)) as *const u64).read_unaligned();
																		v413 = (((v411.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v416 = bsl_w(v403, splat64(v409.wrapping_sub(((v413 as u64))) as u64), v389);
																		v417 = orr_r(v388, v403);
																		(v420, v421) = (v417, v416);
																		break 'b66;
																	} else {
																		(v420, v421) = (v388, v389);
																		break 'b66;
																	}
																}
																v422 = bic_r(v390, v420);
																if ((v400 == 0u32)) {
																	v425 = bsl_w(v422, splat64(0u64 as u64), v421);
																	v228 = v425;
																	break 'b23;
																} else {
																	v427 = any(&v422);
																	if v427 {
																		'b73: {
																			v429 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v430 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v422) as u64 * 80)) as *const u64).read_unaligned();
																			v432 = (((v430.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v434 = ceq_r(splat(v432 as u32), v174);
																			v435 = and_r(v422, v434);
																			v436 = any(&v435);
																			if v436 {
																				v440 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v441 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v435) as u64 * 80)) as *const u64).read_unaligned();
																				v442 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v443 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v435) as u64 * 80)) as *const u64).read_unaligned();
																				v445 = (((v443.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v448 = bsl_w(v435, splat64(v441.wrapping_sub(((v445 as u64))) as u64), v421);
																				v449 = orr_r(v420, v435);
																				(v452, v453) = (v449, v448);
																				break 'b73;
																			} else {
																				(v452, v453) = (v420, v421);
																				break 'b73;
																			}
																		}
																		v454 = bic_r(v422, v452);
																		if ((v432 == 0u32)) {
																			v457 = bsl_w(v454, splat64(0u64 as u64), v453);
																			v228 = v457;
																			break 'b23;
																		} else {
																			v459 = bsl_w(v454, splat64(0u64 as u64), v453);
																			v228 = v459;
																			break 'b23;
																		}
																	} else {
																		v228 = v421;
																		break 'b23;
																	}
																}
															} else {
																v228 = v389;
																break 'b23;
															}
														}
													} else {
														v228 = v357;
														break 'b23;
													}
												}
											} else {
												v228 = v325;
												break 'b23;
											}
										}
									} else {
										v228 = v293;
										break 'b23;
									}
								}
							} else {
								v228 = v261;
								break 'b23;
							}
						}
					} else {
						v228 = splat64(v220 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v229 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, v141, 136);
				v231 = add64(v228, cat_w(v229, R([vdupq_n_u32(0); 1])));
				v232 = v92.wrapping_mul(64u32);
				v234 = ceq_r(v93, splat(0u32 as u32));
				v235 = any(&v234);
				if v235 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v234); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(912) as *mut u32).write_unaligned(v58);
			(st.add(928) as *mut R<2>).write_unaligned(v94);
			(st.add(1056) as *mut R<2>).write_unaligned(v146);
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1312) as *mut R<1>).write_unaligned(v158);
			(st.add(1376) as *mut R<1>).write_unaligned(v172);
			(st.add(1440) as *mut R<2>).write_unaligned(v175);
			(st.add(1568) as *mut R<2>).write_unaligned(v231);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(465, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: u64;
	let mut v491: R<1>;
	let mut v492: u64;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: u64;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v531: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v516: u32;
	let mut v522: u32;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v761: u32;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v578: R<2>;
	let mut v584: bool;
	let mut v586: R<2>;
	let mut v587: u64;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: u64;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v597: R<1>;
	let mut v598: u64;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: u64;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v620: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v621: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v669: bool;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v674: u64;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v661: R<2>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<2>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v672: R<1>;
	let mut v691: R<1>;
	let mut v692: u64;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: u64;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v715: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v707: R<2>;
	let mut v716: R<2>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v728: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<2>;
	v37 = 0u64;
	v39 = 0u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v33 = (cx.tg as u64 + 8192);
	v58 = (st.add(912) as *const u32).read_unaligned();
	v94 = (st.add(928) as *const R<2>).read_unaligned();
	v146 = (st.add(1056) as *const R<2>).read_unaligned();
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v158 = (st.add(1312) as *const R<1>).read_unaligned();
	v172 = (st.add(1376) as *const R<1>).read_unaligned();
	v175 = (st.add(1440) as *const R<2>).read_unaligned();
	v231 = (st.add(1568) as *const R<2>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	let h489 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	(v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (0u32, splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32), splat(v39 as u32), splat(v39 as u32), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64));
	'l1: loop {
		'b6: {
			v479 = add_r(v158, splat(v467 as u32));
			v482 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((v467 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v485 = and_r(v482, cgt_r(v479, splat(0u32 as u32)));
			v486 = any(&v485);
			if v486 {
				'b7: {
					v488 = add64(v94, splat64(72u64 as u64));
					v489 = h489;
					v490 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v485) as u64 * 80)) as *const u64).read_unaligned();
					v491 = sub_r(v479, splat(1u32 as u32));
					v492 = (l64(v231)[first(&v485)] as u64);
					v494 = eq64(v231, splat64(v492 as u64));
					v495 = bic_r(v485, v494);
					v496 = (l64(v146)[first(&v485)] as u64);
					v498 = eq64(v146, splat64(v496 as u64));
					v499 = bic_r(v485, v498);
					v500 = orr_r(v495, v499);
					v501 = any(&v500);
					if v501 {
						v525 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v485, v231, v146, v490, 0u32, v491);
						v526 = bsl_w(v485, v525, v468);
						v531 = v526;
						break 'b7;
					} else {
						v528 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v485, v492, v496, v490, 0u32, v491);
						v529 = bsl_w(v485, v528, v468);
						v531 = v529;
						break 'b7;
					}
				}
				v532 = bsl_w(v485, v531, v469);
				v533 = lo::<1, 2>(v532);
				v536 = ceq_r(and_r(v533, splat(1u32 as u32)), splat(0u32 as u32));
				v537 = and_r(v485, v536);
				v538 = bic_r(v485, v536);
				v539 = bsl_r(v537, v491, v470);
				v542 = cne_r(and_r(v533, splat(2u32 as u32)), splat(0u32 as u32));
				v543 = and_r(v538, v542);
				v544 = bic_r(v538, v542);
				v546 = sub_r(v479, R(core::array::from_fn(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v547 = bsl_r(v543, v546, v471);
				v549 = bsl_r(v544, orr_r(splat(2147483648u32 as u32), v546), v547);
				v550 = bsl_r(v538, v549, v539);
				v551 = bsl_r(v485, v550, splat(4294967295u32 as u32));
				v553 = cne_r(and_r(v551, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v554 = v553;
				v555 = and_r(v485, v554);
				v557 = and_r(v551, splat(((!2147483648u32)) as u32));
				v562 = and_r(v553, clt_r(add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v557.0[r], vdupq_n_s32(-5))))), splat(v232 as u32)));
				v563 = and_r(v485, v562);
				v564 = any(&v563);
				if v564 {
					'b14: {
						v567 = { let b = bits(&v563); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v568 = bsl_r(v563, v567, v472);
						v570 = clt_r(v568, splat(256u32 as u32));
						v571 = and_r(v563, v570);
						v572 = bic_r(v563, v570);
						v573 = any(&v571);
						if v573 {
							v578 = add64(splat64(v33 as u64), mul64(cat_w(v568, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v568); stj_u32(v571, add_r(mul_r(v93, splat(32u32 as u32)), splat(v467 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v584 = any(&v572);
					if v584 {
						'b21: {
							v586 = h489;
							v587 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v572) as u64 * 80)) as *const u64).read_unaligned();
							v589 = ceq_r(v557, splat(0u32 as u32));
							v590 = and_r(v572, v589);
							v591 = (4294967295u32 as u64);
							v592 = bsl_w(v590, splat64(v591 as u64), v473);
							v593 = bic_r(v572, v590);
							v594 = any(&v593);
							if v594 {
								'b22: {
									v597 = sub_r(v557, splat(1u32 as u32));
									v598 = (l64(v231)[first(&v593)] as u64);
									v600 = eq64(v231, splat64(v598 as u64));
									v601 = bic_r(v593, v600);
									v602 = (l64(v146)[first(&v593)] as u64);
									v604 = eq64(v146, splat64(v602 as u64));
									v605 = bic_r(v593, v604);
									v606 = orr_r(v601, v605);
									v607 = any(&v606);
									if v607 {
										v614 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v593, v231, v146, v587, 0u32, v597);
										v615 = bsl_w(v593, v614, v474);
										v620 = v615;
										break 'b22;
									} else {
										v617 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v593, v598, v602, v587, 0u32, v597);
										v618 = bsl_w(v593, v617, v474);
										v620 = v618;
										break 'b22;
									}
								}
								v621 = bsl_w(v593, v620, v475);
								v624 = eq64(and_r(v621, splat64(1u64 as u64)), splat64(0u64 as u64));
								v625 = and_r(v593, v624);
								v627 = bsl_w(v625, cat_w(v597, R([vdupq_n_u32(0); 1])), v592);
								v628 = orr_r(v590, v625);
								v629 = bic_r(v593, v628);
								v630 = any(&v629);
								if v630 {
									v633 = lo::<1, 2>(shr64(v621, (2u64 as u32) % 64));
									v636 = cge_r(sub_r(v633, splat(1u32 as u32)), v557);
									v637 = and_r(v629, v636);
									v638 = bsl_w(v637, splat64(v591 as u64), v627);
									v639 = orr_r(v628, v637);
									v640 = bic_r(v629, v639);
									v641 = any(&v640);
									if v641 {
										v644 = sub_r(v557, v633);
										v647 = ne64(and_r(v621, splat64(2u64 as u64)), splat64(0u64 as u64));
										v648 = and_r(v640, v647);
										v649 = cat_w(v644, R([vdupq_n_u32(0); 1]));
										v650 = bsl_w(v648, v649, v638);
										v651 = orr_r(v639, v648);
										v652 = bic_r(v640, v651);
										v654 = ceq_r(v644, splat(0u32 as u32));
										v655 = and_r(v652, v654);
										v656 = bsl_w(v655, splat64(v591 as u64), v650);
										v657 = orr_r(v651, v655);
										v658 = bic_r(v652, v657);
										v661 = bsl_w(v658, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v649), v656);
										(v610, v611, v612) = (v661, v620, v621);
										break 'b21;
									} else {
										(v610, v611, v612) = (v638, v620, v621);
										break 'b21;
									}
								} else {
									(v610, v611, v612) = (v627, v620, v621);
									break 'b21;
								}
							} else {
								(v610, v611, v612) = (v592, v474, v475);
								break 'b21;
							}
						}
						(v664, v665, v666, v667, v668) = (v572, v610, v476, v477, v478);
						'l23: loop {
							'b32: {
								v669 = any(&v664);
								if v669 {
									v674 = 1u64.wrapping_shl(32u64 as u32);
									v677 = ne64(and_r(v665, splat64(v674 as u64)), splat64(0u64 as u64));
									v678 = and_r(v664, v677);
									v679 = any(&v678);
									if v679 {
										'b37: {
											v682 = lo::<1, 2>(v665);
											v684 = ceq_r(v682, splat(0u32 as u32));
											v685 = and_r(v678, v684);
											v686 = bsl_w(v685, splat64(v591 as u64), v666);
											v687 = bic_r(v678, v685);
											v688 = any(&v687);
											if v688 {
												'b38: {
													v691 = sub_r(v682, splat(1u32 as u32));
													v692 = (l64(v231)[first(&v687)] as u64);
													v694 = eq64(v231, splat64(v692 as u64));
													v695 = bic_r(v687, v694);
													v696 = (l64(v146)[first(&v687)] as u64);
													v698 = eq64(v146, splat64(v696 as u64));
													v699 = bic_r(v687, v698);
													v700 = orr_r(v695, v699);
													v701 = any(&v700);
													if v701 {
														v709 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v687, v231, v146, v587, 0u32, v691);
														v710 = bsl_w(v687, v709, v667);
														v715 = v710;
														break 'b38;
													} else {
														v712 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v687, v692, v696, v587, 0u32, v691);
														v713 = bsl_w(v687, v712, v667);
														v715 = v713;
														break 'b38;
													}
												}
												v716 = bsl_w(v687, v715, v668);
												v719 = eq64(and_r(v716, splat64(1u64 as u64)), splat64(0u64 as u64));
												v720 = and_r(v687, v719);
												v722 = bsl_w(v720, cat_w(v691, R([vdupq_n_u32(0); 1])), v686);
												v723 = orr_r(v685, v720);
												v724 = bic_r(v687, v723);
												v725 = any(&v724);
												if v725 {
													v728 = lo::<1, 2>(shr64(v716, (2u64 as u32) % 64));
													v731 = cge_r(sub_r(v728, splat(1u32 as u32)), v682);
													v732 = and_r(v724, v731);
													v733 = bsl_w(v732, splat64(v591 as u64), v722);
													v734 = orr_r(v723, v732);
													v735 = bic_r(v724, v734);
													v736 = any(&v735);
													if v736 {
														v739 = sub_r(v682, v728);
														v742 = ne64(and_r(v716, splat64(2u64 as u64)), splat64(0u64 as u64));
														v743 = and_r(v735, v742);
														v744 = cat_w(v739, R([vdupq_n_u32(0); 1]));
														v745 = bsl_w(v743, v744, v733);
														v746 = orr_r(v734, v743);
														v747 = bic_r(v735, v746);
														v749 = ceq_r(v739, splat(0u32 as u32));
														v750 = and_r(v747, v749);
														v751 = bsl_w(v750, splat64(v591 as u64), v745);
														v752 = orr_r(v746, v750);
														v753 = bic_r(v747, v752);
														v755 = bsl_w(v753, orr_r(splat64(v674 as u64), v744), v751);
														(v704, v705, v706) = (v755, v715, v716);
														break 'b37;
													} else {
														(v704, v705, v706) = (v733, v715, v716);
														break 'b37;
													}
												} else {
													(v704, v705, v706) = (v722, v715, v716);
													break 'b37;
												}
											} else {
												(v704, v705, v706) = (v686, v667, v668);
												break 'b37;
											}
										}
										v707 = bsl_w(v678, v704, v665);
										(v664, v665, v666, v667, v668) = (v678, v707, v704, v705, v706);
										continue 'l23;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v672 = bsl_r(v572, (lo::<1, 2>(v665)), v551);
							(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v672, v531, v532, v550, v549, v568, v610, v611, v612, v666, v667, v668);
							break 'b6;
						}
					} else {
						(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v551, v531, v532, v550, v549, v568, v473, v474, v475, v476, v477, v478);
						break 'b6;
					}
				} else {
					(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (v551, v531, v532, v550, v549, v472, v473, v474, v475, v476, v477, v478);
					break 'b6;
				}
			} else {
				(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515) = (splat(4294967295u32 as u32), v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478);
				break 'b6;
			}
		}
		v516 = v467.wrapping_mul(64u32);
		{ let v: R<1> = v504; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v516 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v522 = v467.wrapping_add(1u32);
		if ((v522 < 32u32)) {
			(v467, v468, v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v522, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515);
			continue 'l1;
		} else {
			(st.add(912) as *mut u32).write_unaligned(v58);
			(st.add(928) as *mut R<2>).write_unaligned(v94);
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1440) as *mut R<2>).write_unaligned(v175);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(759, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v175: R<2>;
	let mut v232: u32;
	let mut v33: u64;
	let mut v13: R<1>;
	let mut v93: R<1>;
	let mut v47: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v761: u32;
	let mut v766: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v1276: u32;
	let mut v800: bool;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v830: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v804: R<2>;
	let mut v807: R<1>;
	let mut v810: R<2>;
	let mut v812: R<1>;
	let mut v813: R<2>;
	let mut v814: u64;
	let mut v816: u32;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v847: R<2>;
	let mut v848: u64;
	let mut v849: R<2>;
	let mut v850: u64;
	let mut v852: u32;
	let mut v855: R<2>;
	let mut v858: R<1>;
	let mut v859: R<2>;
	let mut v860: R<1>;
	let mut v863: R<2>;
	let mut v867: R<2>;
	let mut v865: bool;
	let mut v868: R<1>;
	let mut v871: R<2>;
	let mut v873: R<2>;
	let mut v874: u64;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: u64;
	let mut v882: R<2>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v886: R<2>;
	let mut v887: u64;
	let mut v889: u32;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v1110: R<1>;
	let mut v1111: u64;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: u64;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v897: R<2>;
	let mut v898: u64;
	let mut v899: R<2>;
	let mut v900: u64;
	let mut v902: u32;
	let mut v905: R<2>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v910: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1133: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v911: R<1>;
	let mut v1134: R<2>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<2>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: bool;
	let mut v1182: bool;
	let mut v914: R<2>;
	let mut v916: bool;
	let mut v1146: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1188: u64;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: bool;
	let mut v918: R<2>;
	let mut v919: u64;
	let mut v921: u32;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1157: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1174: R<2>;
	let mut v1196: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<2>;
	let mut v1201: R<1>;
	let mut v1202: bool;
	let mut v1185: R<1>;
	let mut v929: R<2>;
	let mut v930: u64;
	let mut v931: R<2>;
	let mut v932: u64;
	let mut v934: u32;
	let mut v937: R<2>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v1205: R<1>;
	let mut v1206: u64;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: u64;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: bool;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1273: R<1>;
	let mut v943: R<1>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1229: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1221: R<2>;
	let mut v946: R<2>;
	let mut v948: bool;
	let mut v1230: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1236: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v950: R<2>;
	let mut v951: u64;
	let mut v953: u32;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<2>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v961: R<2>;
	let mut v962: u64;
	let mut v963: R<2>;
	let mut v964: u64;
	let mut v966: u32;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v973: R<1>;
	let mut v974: R<2>;
	let mut v1253: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1265: R<2>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1269: R<2>;
	let mut v975: R<1>;
	let mut v978: R<2>;
	let mut v980: bool;
	let mut v982: R<2>;
	let mut v983: u64;
	let mut v985: u32;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v993: R<2>;
	let mut v994: u64;
	let mut v995: R<2>;
	let mut v996: u64;
	let mut v998: u32;
	let mut v1001: R<2>;
	let mut v1002: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<2>;
	let mut v1007: R<1>;
	let mut v1010: R<2>;
	let mut v1012: bool;
	let mut v1014: R<2>;
	let mut v1015: u64;
	let mut v1017: u32;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1025: R<2>;
	let mut v1026: u64;
	let mut v1027: R<2>;
	let mut v1028: u64;
	let mut v1030: u32;
	let mut v1033: R<2>;
	let mut v1034: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<2>;
	let mut v1039: R<1>;
	let mut v1042: R<2>;
	let mut v1044: bool;
	let mut v1046: R<2>;
	let mut v1047: u64;
	let mut v1049: u32;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: bool;
	let mut v1057: R<2>;
	let mut v1058: u64;
	let mut v1059: R<2>;
	let mut v1060: u64;
	let mut v1062: u32;
	let mut v1065: R<2>;
	let mut v1066: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<2>;
	let mut v1071: R<1>;
	let mut v1074: R<2>;
	let mut v1076: bool;
	let mut v1078: R<2>;
	let mut v1079: u64;
	let mut v1081: u32;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1089: R<2>;
	let mut v1090: u64;
	let mut v1091: R<2>;
	let mut v1092: u64;
	let mut v1094: u32;
	let mut v1097: R<2>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<2>;
	let mut v1103: R<1>;
	let mut v1106: R<2>;
	let mut v1108: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v93 = iota(cx.lid0);
	v47 = 0u64;
	v37 = 0u64;
	v39 = 0u32;
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64 + 0);
	v31 = R([vdupq_n_u32(0); 1]);
	v58 = (st.add(912) as *const u32).read_unaligned();
	v94 = (st.add(928) as *const R<2>).read_unaligned();
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v175 = (st.add(1440) as *const R<2>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	let h813 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h847 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h897 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h929 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h961 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h993 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h1025 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h1057 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1089 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h873 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v761 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v761 < 256u32)) {
			v766 = v761;
			break 'b3;
		} else {
			v766 = 256u32;
			break 'b3;
		}
	}
	(v768, v769, v770, v771, v772, v773, v774, v775, v776, v777, v778) = (v13, v93, splat64(v47 as u64), splat64(v47 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v39 as u32));
	'l4: loop {
		'b9: {
			v779 = any(&v768);
			if v779 {
				v784 = clt_r(v769, splat(v766 as u32));
				v785 = and_r(v768, v784);
				v786 = any(&v785);
				if v786 {
					v792 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v785, v769), 4);
					v793 = R(core::array::from_fn(|r| vshlq_u32(v792.0[r], vdupq_n_s32(-5))));
					v794 = add_r(splat(v232 as u32), v793);
					(v797, v798, v799) = (v785, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v800 = any(&v797);
							if v800 {
								v824 = cgt_r(sub_r(v798, v799), splat(1u32 as u32));
								v825 = and_r(v797, v824);
								v826 = any(&v825);
								if v826 {
									v830 = R(core::array::from_fn(|r| vshlq_u32(add_r(v799, v798).0[r], vdupq_n_s32(-1))));
									v835 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v825, v830), 136);
									v836 = R(core::array::from_fn(|r| vshlq_u32(v835.0[r], vdupq_n_s32(-5))));
									v840 = cle_r(add_r(v836, mul_r(splat(2u32 as u32), v830)), v794);
									v841 = and_r(v825, v840);
									v842 = bic_r(v825, v840);
									v843 = bsl_r(v841, v830, v799);
									v844 = bsl_r(v842, v830, v798);
									(v797, v798, v799) = (v825, v844, v843);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v804 = add64(splat64(v14 as u64), mul64(cat_w(v799, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v807 = add_r(mul_r(and_r(v792, splat(31)), splat(64u32 as u32)), v793);
							v810 = add64(splat64(v32 as u64), mul64(cat_w(v807, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v812 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v785, v799), 136);
							v813 = h813;
							v814 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v785) as u64 * 80)) as *const u64).read_unaligned();
							v816 = (((v814.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v818 = ceq_r(splat(v816 as u32), v812);
							v819 = and_r(v785, v818);
							v820 = any(&v819);
							if v820 {
								v847 = h847;
								v848 = (((cx.fp as u64 + 12032).wrapping_add(first(&v819) as u64 * 80)) as *const u64).read_unaligned();
								v849 = h813;
								v850 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v819) as u64 * 80)) as *const u64).read_unaligned();
								v852 = (((v850.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v855 = bsl_w(v819, splat64(v848.wrapping_sub(((v852 as u64))) as u64), v770);
								(v858, v859) = (v819, v855);
								break 'b18;
							} else {
								(v858, v859) = (v31, v770);
								break 'b18;
							}
						}
						'b21: {
							v860 = bic_r(v785, v858);
							if ((v816 == 0u32)) {
								v863 = bsl_w(v860, splat64(0u64 as u64), v859);
								v867 = v863;
								break 'b21;
							} else {
								v865 = any(&v860);
								if v865 {
									'b31: {
										v886 = h813;
										v887 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v860) as u64 * 80)) as *const u64).read_unaligned();
										v889 = (((v887.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v891 = ceq_r(splat(v889 as u32), v812);
										v892 = and_r(v860, v891);
										v893 = any(&v892);
										if v893 {
											v897 = h897;
											v898 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v892) as u64 * 80)) as *const u64).read_unaligned();
											v899 = h813;
											v900 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v892) as u64 * 80)) as *const u64).read_unaligned();
											v902 = (((v900.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v905 = bsl_w(v892, splat64(v898.wrapping_sub(((v902 as u64))) as u64), v859);
											v906 = orr_r(v858, v892);
											(v909, v910) = (v906, v905);
											break 'b31;
										} else {
											(v909, v910) = (v858, v859);
											break 'b31;
										}
									}
									v911 = bic_r(v860, v909);
									if ((v889 == 0u32)) {
										v914 = bsl_w(v911, splat64(0u64 as u64), v910);
										v867 = v914;
										break 'b21;
									} else {
										v916 = any(&v911);
										if v916 {
											'b53: {
												v918 = h813;
												v919 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v911) as u64 * 80)) as *const u64).read_unaligned();
												v921 = (((v919.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v923 = ceq_r(splat(v921 as u32), v812);
												v924 = and_r(v911, v923);
												v925 = any(&v924);
												if v925 {
													v929 = h929;
													v930 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v924) as u64 * 80)) as *const u64).read_unaligned();
													v931 = h813;
													v932 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v924) as u64 * 80)) as *const u64).read_unaligned();
													v934 = (((v932.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v937 = bsl_w(v924, splat64(v930.wrapping_sub(((v934 as u64))) as u64), v910);
													v938 = orr_r(v909, v924);
													(v941, v942) = (v938, v937);
													break 'b53;
												} else {
													(v941, v942) = (v909, v910);
													break 'b53;
												}
											}
											v943 = bic_r(v911, v941);
											if ((v921 == 0u32)) {
												v946 = bsl_w(v943, splat64(0u64 as u64), v942);
												v867 = v946;
												break 'b21;
											} else {
												v948 = any(&v943);
												if v948 {
													'b68: {
														v950 = h813;
														v951 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v943) as u64 * 80)) as *const u64).read_unaligned();
														v953 = (((v951.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v955 = ceq_r(splat(v953 as u32), v812);
														v956 = and_r(v943, v955);
														v957 = any(&v956);
														if v957 {
															v961 = h961;
															v962 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v956) as u64 * 80)) as *const u64).read_unaligned();
															v963 = h813;
															v964 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v956) as u64 * 80)) as *const u64).read_unaligned();
															v966 = (((v964.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v969 = bsl_w(v956, splat64(v962.wrapping_sub(((v966 as u64))) as u64), v942);
															v970 = orr_r(v941, v956);
															(v973, v974) = (v970, v969);
															break 'b68;
														} else {
															(v973, v974) = (v941, v942);
															break 'b68;
														}
													}
													v975 = bic_r(v943, v973);
													if ((v953 == 0u32)) {
														v978 = bsl_w(v975, splat64(0u64 as u64), v974);
														v867 = v978;
														break 'b21;
													} else {
														v980 = any(&v975);
														if v980 {
															'b75: {
																v982 = h813;
																v983 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v975) as u64 * 80)) as *const u64).read_unaligned();
																v985 = (((v983.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v987 = ceq_r(splat(v985 as u32), v812);
																v988 = and_r(v975, v987);
																v989 = any(&v988);
																if v989 {
																	v993 = h993;
																	v994 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v988) as u64 * 80)) as *const u64).read_unaligned();
																	v995 = h813;
																	v996 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v988) as u64 * 80)) as *const u64).read_unaligned();
																	v998 = (((v996.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v1001 = bsl_w(v988, splat64(v994.wrapping_sub(((v998 as u64))) as u64), v974);
																	v1002 = orr_r(v973, v988);
																	(v1005, v1006) = (v1002, v1001);
																	break 'b75;
																} else {
																	(v1005, v1006) = (v973, v974);
																	break 'b75;
																}
															}
															v1007 = bic_r(v975, v1005);
															if ((v985 == 0u32)) {
																v1010 = bsl_w(v1007, splat64(0u64 as u64), v1006);
																v867 = v1010;
																break 'b21;
															} else {
																v1012 = any(&v1007);
																if v1012 {
																	'b82: {
																		v1014 = h813;
																		v1015 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1007) as u64 * 80)) as *const u64).read_unaligned();
																		v1017 = (((v1015.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v1019 = ceq_r(splat(v1017 as u32), v812);
																		v1020 = and_r(v1007, v1019);
																		v1021 = any(&v1020);
																		if v1021 {
																			v1025 = h1025;
																			v1026 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v1020) as u64 * 80)) as *const u64).read_unaligned();
																			v1027 = h813;
																			v1028 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1020) as u64 * 80)) as *const u64).read_unaligned();
																			v1030 = (((v1028.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v1033 = bsl_w(v1020, splat64(v1026.wrapping_sub(((v1030 as u64))) as u64), v1006);
																			v1034 = orr_r(v1005, v1020);
																			(v1037, v1038) = (v1034, v1033);
																			break 'b82;
																		} else {
																			(v1037, v1038) = (v1005, v1006);
																			break 'b82;
																		}
																	}
																	v1039 = bic_r(v1007, v1037);
																	if ((v1017 == 0u32)) {
																		v1042 = bsl_w(v1039, splat64(0u64 as u64), v1038);
																		v867 = v1042;
																		break 'b21;
																	} else {
																		v1044 = any(&v1039);
																		if v1044 {
																			'b89: {
																				v1046 = h813;
																				v1047 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1039) as u64 * 80)) as *const u64).read_unaligned();
																				v1049 = (((v1047.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1051 = ceq_r(splat(v1049 as u32), v812);
																				v1052 = and_r(v1039, v1051);
																				v1053 = any(&v1052);
																				if v1053 {
																					v1057 = h1057;
																					v1058 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v1052) as u64 * 80)) as *const u64).read_unaligned();
																					v1059 = h813;
																					v1060 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1052) as u64 * 80)) as *const u64).read_unaligned();
																					v1062 = (((v1060.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1065 = bsl_w(v1052, splat64(v1058.wrapping_sub(((v1062 as u64))) as u64), v1038);
																					v1066 = orr_r(v1037, v1052);
																					(v1069, v1070) = (v1066, v1065);
																					break 'b89;
																				} else {
																					(v1069, v1070) = (v1037, v1038);
																					break 'b89;
																				}
																			}
																			v1071 = bic_r(v1039, v1069);
																			if ((v1049 == 0u32)) {
																				v1074 = bsl_w(v1071, splat64(0u64 as u64), v1070);
																				v867 = v1074;
																				break 'b21;
																			} else {
																				v1076 = any(&v1071);
																				if v1076 {
																					'b96: {
																						v1078 = h813;
																						v1079 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1071) as u64 * 80)) as *const u64).read_unaligned();
																						v1081 = (((v1079.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1083 = ceq_r(splat(v1081 as u32), v812);
																						v1084 = and_r(v1071, v1083);
																						v1085 = any(&v1084);
																						if v1085 {
																							v1089 = h1089;
																							v1090 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1084) as u64 * 80)) as *const u64).read_unaligned();
																							v1091 = h813;
																							v1092 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1084) as u64 * 80)) as *const u64).read_unaligned();
																							v1094 = (((v1092.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1097 = bsl_w(v1084, splat64(v1090.wrapping_sub(((v1094 as u64))) as u64), v1070);
																							v1098 = orr_r(v1069, v1084);
																							(v1101, v1102) = (v1098, v1097);
																							break 'b96;
																						} else {
																							(v1101, v1102) = (v1069, v1070);
																							break 'b96;
																						}
																					}
																					v1103 = bic_r(v1071, v1101);
																					if ((v1081 == 0u32)) {
																						v1106 = bsl_w(v1103, splat64(0u64 as u64), v1102);
																						v867 = v1106;
																						break 'b21;
																					} else {
																						v1108 = bsl_w(v1103, splat64(0u64 as u64), v1102);
																						v867 = v1108;
																						break 'b21;
																					}
																				} else {
																					v867 = v1070;
																					break 'b21;
																				}
																			}
																		} else {
																			v867 = v1038;
																			break 'b21;
																		}
																	}
																} else {
																	v867 = v1006;
																	break 'b21;
																}
															}
														} else {
															v867 = v974;
															break 'b21;
														}
													}
												} else {
													v867 = v942;
													break 'b21;
												}
											}
										} else {
											v867 = v910;
											break 'b21;
										}
									}
								} else {
									v867 = v859;
									break 'b21;
								}
							}
						}
						'b30: {
							v868 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v785, v799), 136);
							v871 = bsl_w(v785, add64(v867, cat_w(v868, R([vdupq_n_u32(0); 1]))), v771);
							v873 = h873;
							v874 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v785) as u64 * 80)) as *const u64).read_unaligned();
							v875 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v785, v807), 4);
							v877 = and_r(v875, splat(((!2147483648u32)) as u32));
							v879 = ceq_r(v877, splat(0u32 as u32));
							v880 = and_r(v785, v879);
							v881 = (4294967295u32 as u64);
							v882 = bsl_w(v880, splat64(v881 as u64), v772);
							v883 = bic_r(v785, v880);
							v884 = any(&v883);
							if v884 {
								'b32: {
									v1110 = sub_r(v877, splat(1u32 as u32));
									v1111 = (l64(v871)[first(&v883)] as u64);
									v1113 = eq64(v871, splat64(v1111 as u64));
									v1114 = bic_r(v883, v1113);
									v1115 = (l64(v804)[first(&v883)] as u64);
									v1117 = eq64(v804, splat64(v1115 as u64));
									v1118 = bic_r(v883, v1117);
									v1119 = orr_r(v1114, v1118);
									v1120 = any(&v1119);
									if v1120 {
										v1127 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v883, v871, v804, v874, 0u32, v1110);
										v1128 = bsl_w(v883, v1127, v773);
										v1133 = v1128;
										break 'b32;
									} else {
										v1130 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v883, v1111, v1115, v874, 0u32, v1110);
										v1131 = bsl_w(v883, v1130, v773);
										v1133 = v1131;
										break 'b32;
									}
								}
								v1134 = bsl_w(v883, v1133, v774);
								v1137 = eq64(and_r(v1134, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1138 = and_r(v883, v1137);
								v1140 = bsl_w(v1138, cat_w(v1110, R([vdupq_n_u32(0); 1])), v882);
								v1141 = orr_r(v880, v1138);
								v1142 = bic_r(v883, v1141);
								v1143 = any(&v1142);
								if v1143 {
									v1146 = lo::<1, 2>(shr64(v1134, (2u64 as u32) % 64));
									v1149 = cge_r(sub_r(v1146, splat(1u32 as u32)), v877);
									v1150 = and_r(v1142, v1149);
									v1151 = bsl_w(v1150, splat64(v881 as u64), v1140);
									v1152 = orr_r(v1141, v1150);
									v1153 = bic_r(v1142, v1152);
									v1154 = any(&v1153);
									if v1154 {
										v1157 = sub_r(v877, v1146);
										v1160 = ne64(and_r(v1134, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1161 = and_r(v1153, v1160);
										v1162 = cat_w(v1157, R([vdupq_n_u32(0); 1]));
										v1163 = bsl_w(v1161, v1162, v1151);
										v1164 = orr_r(v1152, v1161);
										v1165 = bic_r(v1153, v1164);
										v1167 = ceq_r(v1157, splat(0u32 as u32));
										v1168 = and_r(v1165, v1167);
										v1169 = bsl_w(v1168, splat64(v881 as u64), v1163);
										v1170 = orr_r(v1164, v1168);
										v1171 = bic_r(v1165, v1170);
										v1174 = bsl_w(v1171, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1162), v1169);
										(v1123, v1124, v1125) = (v1174, v1133, v1134);
										break 'b30;
									} else {
										(v1123, v1124, v1125) = (v1151, v1133, v1134);
										break 'b30;
									}
								} else {
									(v1123, v1124, v1125) = (v1140, v1133, v1134);
									break 'b30;
								}
							} else {
								(v1123, v1124, v1125) = (v882, v773, v774);
								break 'b30;
							}
						}
						(v1177, v1178, v1179, v1180, v1181) = (v785, v1123, v775, v776, v777);
						'l33: loop {
							'b46: {
								v1182 = any(&v1177);
								if v1182 {
									v1188 = 1u64.wrapping_shl(32u64 as u32);
									v1191 = ne64(and_r(v1178, splat64(v1188 as u64)), splat64(0u64 as u64));
									v1192 = and_r(v1177, v1191);
									v1193 = any(&v1192);
									if v1193 {
										'b56: {
											v1196 = lo::<1, 2>(v1178);
											v1198 = ceq_r(v1196, splat(0u32 as u32));
											v1199 = and_r(v1192, v1198);
											v1200 = bsl_w(v1199, splat64(v881 as u64), v1179);
											v1201 = bic_r(v1192, v1199);
											v1202 = any(&v1201);
											if v1202 {
												'b59: {
													v1205 = sub_r(v1196, splat(1u32 as u32));
													v1206 = (l64(v871)[first(&v1201)] as u64);
													v1208 = eq64(v871, splat64(v1206 as u64));
													v1209 = bic_r(v1201, v1208);
													v1210 = (l64(v804)[first(&v1201)] as u64);
													v1212 = eq64(v804, splat64(v1210 as u64));
													v1213 = bic_r(v1201, v1212);
													v1214 = orr_r(v1209, v1213);
													v1215 = any(&v1214);
													if v1215 {
														v1223 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1201, v871, v804, v874, 0u32, v1205);
														v1224 = bsl_w(v1201, v1223, v1180);
														v1229 = v1224;
														break 'b59;
													} else {
														v1226 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1201, v1206, v1210, v874, 0u32, v1205);
														v1227 = bsl_w(v1201, v1226, v1180);
														v1229 = v1227;
														break 'b59;
													}
												}
												v1230 = bsl_w(v1201, v1229, v1181);
												v1233 = eq64(and_r(v1230, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1234 = and_r(v1201, v1233);
												v1236 = bsl_w(v1234, cat_w(v1205, R([vdupq_n_u32(0); 1])), v1200);
												v1237 = orr_r(v1199, v1234);
												v1238 = bic_r(v1201, v1237);
												v1239 = any(&v1238);
												if v1239 {
													v1242 = lo::<1, 2>(shr64(v1230, (2u64 as u32) % 64));
													v1245 = cge_r(sub_r(v1242, splat(1u32 as u32)), v1196);
													v1246 = and_r(v1238, v1245);
													v1247 = bsl_w(v1246, splat64(v881 as u64), v1236);
													v1248 = orr_r(v1237, v1246);
													v1249 = bic_r(v1238, v1248);
													v1250 = any(&v1249);
													if v1250 {
														v1253 = sub_r(v1196, v1242);
														v1256 = ne64(and_r(v1230, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1257 = and_r(v1249, v1256);
														v1258 = cat_w(v1253, R([vdupq_n_u32(0); 1]));
														v1259 = bsl_w(v1257, v1258, v1247);
														v1260 = orr_r(v1248, v1257);
														v1261 = bic_r(v1249, v1260);
														v1263 = ceq_r(v1253, splat(0u32 as u32));
														v1264 = and_r(v1261, v1263);
														v1265 = bsl_w(v1264, splat64(v881 as u64), v1259);
														v1266 = orr_r(v1260, v1264);
														v1267 = bic_r(v1261, v1266);
														v1269 = bsl_w(v1267, orr_r(splat64(v1188 as u64), v1258), v1265);
														(v1218, v1219, v1220) = (v1269, v1229, v1230);
														break 'b56;
													} else {
														(v1218, v1219, v1220) = (v1247, v1229, v1230);
														break 'b56;
													}
												} else {
													(v1218, v1219, v1220) = (v1236, v1229, v1230);
													break 'b56;
												}
											} else {
												(v1218, v1219, v1220) = (v1200, v1180, v1181);
												break 'b56;
											}
										}
										v1221 = bsl_w(v1192, v1218, v1178);
										(v1177, v1178, v1179, v1180, v1181) = (v1192, v1221, v1218, v1219, v1220);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1185 = bsl_r(v785, (lo::<1, 2>(v1178)), v778);
							{ let i = words1(v807); stj_u32(v785, v1185, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v786 {
								v1273 = bsl_r(v785, add_r(v769, splat(64u32 as u32)), v769);
								(v768, v769, v770, v771, v772, v773, v774, v775, v776, v777, v778) = (v785, v1273, v867, v871, v1123, v1124, v1125, v1179, v1180, v1181, v1185);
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
		(st.add(1184) as *mut R<1>).write_unaligned(v151);
		(st.add(1248) as *mut R<1>).write_unaligned(v156);
		(st.add(1696) as *mut u32).write_unaligned(v232);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(781, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v1276: u32;
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = 0u32;
	(st.add(1184) as *mut R<1>).write_unaligned(v151);
	(st.add(1248) as *mut R<1>).write_unaligned(v156);
	(st.add(1696) as *mut u32).write_unaligned(v232);
	(st.add(1712) as *mut u32).write_unaligned(v1276);
	return 4;
}

/// `label_parents`'s region 4 (Join(216)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v1276: u32;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v1278: u32;
	let mut v1279: u32;
	let mut v1283: R<2>;
	let mut v1284: R<1>;
	let mut v1285: R<1>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1291: bool;
	let mut v1294: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: bool;
	let mut v1307: R<1>;
	let mut v1309: R<1>;
	let mut v1313: R<1>;
	let mut v1317: u32;
	let mut v1322: u32;
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = (st.add(1712) as *const u32).read_unaligned();
	v1278 = 0u32;
	'l1: loop {
		'b6: {
			v1279 = v1278.wrapping_mul(64u32);
			v1283 = add64(splat64(v32 as u64), mul64(cat_w(add_r(splat(v1279 as u32), v93), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1279 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1285 = ceq_r(v1284, splat(4294967295u32 as u32));
			v1289 = orr_r(v1285, ceq_r(and_r(v1284, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1290 = bic_r(v13, v1289);
			v1291 = any(&v1290);
			if v1291 {
				v1294 = and_r(v1284, splat(((!2147483648u32)) as u32));
				v1296 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(v1294.0[r], vdupq_n_s32(-5)))));
				v1297 = cge_r(v1296, splat(v232 as u32));
				v1301 = and_r(v1297, clt_r(v1296, splat(v232.wrapping_add(64u32) as u32)));
				v1302 = and_r(v1290, v1301);
				v1303 = any(&v1302);
				if v1303 {
					v1307 = mul_r(and_r(v1294, splat(31)), splat(64u32 as u32));
					v1309 = add_r(v1307, sub_r(v1296, splat(v232 as u32)));
					v1313 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1302, v1309), 4);
					{ let v: R<1> = bsl_r(v1302, v1313, v1284); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1279 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1317 = v1278.wrapping_add(1u32);
		if ((v1317 < 32u32)) {
			v1278 = v1317;
			continue 'l1;
		} else {
			(st.add(1184) as *mut R<1>).write_unaligned(v151);
			(st.add(1248) as *mut R<1>).write_unaligned(v156);
			(st.add(1696) as *mut u32).write_unaligned(v232);
			(st.add(1712) as *mut u32).write_unaligned(v1276);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1321, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v232: u32;
	let mut v1276: u32;
	let mut v13: R<1>;
	let mut v91: R<1>;
	let mut v15: u64;
	let mut v93: R<1>;
	let mut v32: u64;
	let mut v1322: u32;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v1331: u32;
	let mut v1333: R<1>;
	let mut v1336: R<2>;
	let mut v1337: u32;
	let mut v1338: R<1>;
	let mut v1342: R<1>;
	let mut v1347: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v151 = (st.add(1184) as *const R<1>).read_unaligned();
	v156 = (st.add(1248) as *const R<1>).read_unaligned();
	v232 = (st.add(1696) as *const u32).read_unaligned();
	v1276 = (st.add(1712) as *const u32).read_unaligned();
	v1322 = v1276.wrapping_add(1u32);
	if ((v1322 < 3u32)) {
		v1276 = v1322;
		(st.add(1184) as *mut R<1>).write_unaligned(v151);
		(st.add(1248) as *mut R<1>).write_unaligned(v156);
		(st.add(1696) as *mut u32).write_unaligned(v232);
		(st.add(1712) as *mut u32).write_unaligned(v1276);
		return 4;
	} else {
		v1326 = v156;
		v1327 = any(&v1326);
		if v1327 {
			if v1327 {
				v1331 = 0u32;
				'l7: loop {
					v1333 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1331 as u32));
					v1336 = add64(splat64(v15 as u64), mul64(cat_w(v1333, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1337 = v1331.wrapping_mul(64u32);
					v1338 = add_r(splat(v1337 as u32), v93);
					v1342 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1326, v1338), 4);
					{ let i = words1(v1333); stj_u32(v1326, v1342, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1327 {
						v1347 = v1331.wrapping_add(1u32);
						if v1327 {
							if ((v1347 < 32u32)) {
								v1331 = v1347;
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
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(16) as usize * 66752 + 65024;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	let states = frames.add(n.div_ceil(16) as usize * 65024 + 65024);
	for c in 0..n.div_ceil(16) as usize {
		let fp = frames.add(c * 65024);
		
		(states.add(c * 1728) as *mut u32).write(0);
	}
	loop {
		let mut more = false;
		for c in 0..n.div_ceil(16) as usize {
			let lid0 = (c * 16) as u32;
			let st = states.add(c * 1728);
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
