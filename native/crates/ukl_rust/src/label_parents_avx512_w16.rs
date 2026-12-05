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
	let mut v326: R<1>;
	let mut v336: R<1>;
	let mut v334: R<1>;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v374: R<2>;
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
					v349 = add64(v219, cat_w(bsl_r(v346, v168, v343), R([vdupq_n_u32(0); 1])));
					if v101 {
						if v101 {
							v380 = lda_u16(add64(a0, v349), v99);
							v381 = cat_w(v380, R([vdupq_n_u32(0); 1]));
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
				v354 = add_r(v240, (lo::<1, 2>(and_r(v351, splat64(65535u64 as u64)))));
				v356 = add_r(v354, mul_r(v267, v340));
				v358 = clt_r(v356, v168);
				v359 = bic_r(v99, v358);
				v365 = lda_u64(add64(a0, add64(v219, cat_w(bsl_r(v359, v168, v356), R([vdupq_n_u32(0); 1])))), v99);
				v367 = cge_r(v340, splat(8u32 as u32));
				v368 = bic_r(v99, v367);
				v374 = and_r(v365, bsl_w(v368, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v340, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v78 as u64)));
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
	let mut v327: R<1>;
	let mut v337: u32;
	let mut v335: u32;
	let mut v341: u32;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v366: R<2>;
	let mut v377: u64;
	let mut v384: u64;
	let mut v382: u64;
	let mut v385: R<2>;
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
					v350 = add64(splat64(v220 as u64), cat_w(v348, R([vdupq_n_u32(0); 1])));
					if v113 {
						if v113 {
							v373 = ld_u16((0u64.wrapping_add((v220 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v111, v348), 1);
							v374 = cat_w(v373, R([vdupq_n_u32(0); 1]));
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
					v355 = add_r(v241, (lo::<1, 2>(and_r(v352, splat64(65535u64 as u64)))));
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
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
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v45: u64;
	let mut v47: u32;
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
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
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
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u32;
	let mut v179: R<1>;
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
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u64;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v439: R<1>;
	let mut v245: u64;
	let mut v246: u64;
	let mut v248: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v257: R<1>;
	let mut v260: R<2>;
	let mut v262: bool;
	let mut v264: u64;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v274: u64;
	let mut v275: u64;
	let mut v277: u32;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v289: R<2>;
	let mut v291: bool;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: u32;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v318: R<2>;
	let mut v320: bool;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v332: u64;
	let mut v333: u64;
	let mut v335: u32;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v347: R<2>;
	let mut v349: bool;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v361: u64;
	let mut v362: u64;
	let mut v364: u32;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v376: R<2>;
	let mut v378: bool;
	let mut v380: u64;
	let mut v382: u32;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v390: u64;
	let mut v391: u64;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v405: R<2>;
	let mut v407: bool;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v419: u64;
	let mut v420: u64;
	let mut v422: u32;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v431: R<1>;
	let mut v434: R<2>;
	let mut v436: R<2>;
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
		v30 = R([vdupq_n_u32(0); 1]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v33 = 0u64;
		v45 = 0u64;
		v47 = 0u32;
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
	v94 = (cx.fp as u64).wrapping_add(12032);
	v95 = (cx.fp as u64).wrapping_add(31744);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v114 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(30024);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v13.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v138, v139, v140) = (v12, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v185 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v186 = and_r(v138, v185);
					v187 = any(&v186);
					if v187 {
						v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v196 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v186, v191), 136);
						v197 = R(core::array::from_fn(|r| vshlq_u32(v196.0[r], vdupq_n_s32(-5))));
						v201 = cle_r(add_r(v197, mul_r(splat(2u32 as u32), v191)), v91);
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
				v145 = add64(splat64(v13 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v147 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v12, v140), 136);
				v148 = R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-5))));
				v150 = add_r(v148, mul_r(splat(2u32 as u32), v140));
				v152 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v12, v140), 136);
				v153 = sub_r(v91, v150);
				v154 = cge_r(v91, v150);
				v155 = clt_r(v91, splat(v60 as u32));
				v156 = and_r(v154, v155);
				v157 = mul_r(v153, splat(32u32 as u32));
				v161 = ceq_r(and_r(v156, clt_r(v157, v152)), R([vdupq_n_u32(0); 1]));
				v162 = bic_r(v12, v161);
				v165 = cle_r(add_r(v157, splat(32u32 as u32)), v152);
				v166 = bic_r(v162, v165);
				v171 = bsl_r(v162, bsl_r(v166, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v152, v157).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v173 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v12, v140), 136);
				v174 = v94.wrapping_add(64u64);
				v175 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (((v175.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ceq_r(splat(v177 as u32), v173);
				v180 = and_r(v12, v179);
				v181 = any(&v180);
				if v181 {
					v208 = (((v94 as u64)) as *const u64).read_unaligned();
					v209 = (((v174 as u64)) as *const u64).read_unaligned();
					v211 = (((v209.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v213 = v208.wrapping_sub(((v211 as u64)));
					(v216, v217) = (v180, v213);
					break 'b20;
				} else {
					(v216, v217) = (v30, v33);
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
								v245 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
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
										v274 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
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
												v303 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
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
														v332 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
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
																v361 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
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
																		v390 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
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
																				v419 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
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
				v228 = add64(v225, cat_w(v226, R([vdupq_n_u32(0); 1])));
				v229 = v92.wrapping_mul(64u32);
				v231 = ceq_r(v93, splat(0u32 as u32));
				v232 = and_r(v12, v231);
				v233 = any(&v232);
				if v233 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v232); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v12);
			(st.add(80) as *mut u32).write_unaligned(v58);
			(st.add(96) as *mut u64).write_unaligned(v94);
			(st.add(112) as *mut R<2>).write_unaligned(v145);
			(st.add(240) as *mut R<1>).write_unaligned(v150);
			(st.add(304) as *mut R<1>).write_unaligned(v155);
			(st.add(368) as *mut R<1>).write_unaligned(v157);
			(st.add(432) as *mut R<1>).write_unaligned(v171);
			(st.add(496) as *mut u64).write_unaligned(v174);
			(st.add(512) as *mut R<2>).write_unaligned(v228);
			(st.add(640) as *mut u32).write_unaligned(v229);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(442, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v145: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v171: R<1>;
	let mut v174: u64;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v471: u64;
	let mut v472: u64;
	let mut v473: R<1>;
	let mut v474: u64;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: u64;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v512: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v498: u32;
	let mut v504: bool;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v738: u32;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v468: u32;
	let mut v559: R<2>;
	let mut v565: bool;
	let mut v567: u64;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: u64;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v577: R<1>;
	let mut v578: u64;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: u64;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v600: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v601: R<2>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v649: bool;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v654: u64;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v641: R<2>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v652: R<1>;
	let mut v671: R<1>;
	let mut v672: u64;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: u64;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v695: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v687: R<2>;
	let mut v696: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v708: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<2>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v719: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<2>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v735: R<2>;
	v45 = 0u64;
	v47 = 0u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const u64).read_unaligned();
	v145 = (st.add(112) as *const R<2>).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v157 = (st.add(368) as *const R<1>).read_unaligned();
	v171 = (st.add(432) as *const R<1>).read_unaligned();
	v174 = (st.add(496) as *const u64).read_unaligned();
	v228 = (st.add(512) as *const R<2>).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	(v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (0u32, splat64(v45 as u64), splat64(v45 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64));
	'l1: loop {
		'b6: {
			v456 = add_r(v157, splat(v444 as u32));
			v459 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32(-(((v444 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v462 = and_r(v459, cgt_r(v456, splat(0u32 as u32)));
			v463 = and_r(v12, v462);
			v464 = any(&v463);
			if v464 {
				'b7: {
					v471 = v94.wrapping_add(72u64);
					v472 = (((v471 as u64)) as *const u64).read_unaligned();
					v473 = sub_r(v456, splat(1u32 as u32));
					v474 = (l64(v228)[first(&v463) & 15] as u64);
					v476 = eq64(v228, splat64(v474 as u64));
					v477 = bic_r(v463, v476);
					v478 = (l64(v145)[first(&v463) & 15] as u64);
					v480 = eq64(v145, splat64(v478 as u64));
					v481 = bic_r(v463, v480);
					v482 = orr_r(v477, v481);
					v483 = any(&v482);
					if v483 {
						v506 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v463, v228, v145, v472, 0u32, v473);
						v507 = bsl_w(v463, v506, v445);
						v512 = v507;
						break 'b7;
					} else {
						v509 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v463, v474, v478, v472, 0u32, v473);
						v510 = bsl_w(v463, v509, v445);
						v512 = v510;
						break 'b7;
					}
				}
				v513 = bsl_w(v463, v512, v446);
				v514 = lo::<1, 2>(v513);
				v517 = ceq_r(and_r(v514, splat(1u32 as u32)), splat(0u32 as u32));
				v518 = and_r(v463, v517);
				v519 = bic_r(v463, v517);
				v520 = bsl_r(v518, v473, v447);
				v523 = cne_r(and_r(v514, splat(2u32 as u32)), splat(0u32 as u32));
				v524 = and_r(v519, v523);
				v525 = bic_r(v519, v523);
				v527 = sub_r(v456, R(core::array::from_fn(|r| vshlq_u32(v514.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v528 = bsl_r(v524, v527, v448);
				v530 = bsl_r(v525, orr_r(splat(2147483648u32 as u32), v527), v528);
				v531 = bsl_r(v519, v530, v520);
				v532 = bsl_r(v463, v531, splat(4294967295u32 as u32));
				v534 = cne_r(and_r(v532, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v535 = v534;
				v536 = and_r(v463, v535);
				v538 = and_r(v532, splat(((!2147483648u32)) as u32));
				v543 = and_r(v534, clt_r(add_r(v150, R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32(-5))))), splat(v229 as u32)));
				v544 = and_r(v463, v543);
				v545 = any(&v544);
				if v545 {
					'b19: {
						v548 = { let b = bits(&v544); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v549 = bsl_r(v544, v548, v449);
						v551 = clt_r(v549, splat(256u32 as u32));
						v552 = and_r(v544, v551);
						v553 = bic_r(v544, v551);
						v554 = any(&v552);
						if v554 {
							v559 = add64(splat64(v32 as u64), mul64(cat_w(v549, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v549); stj_u32(v552, add_r(mul_r(v93, splat(32u32 as u32)), splat(v444 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v565 = any(&v553);
					if v565 {
						'b26: {
							v567 = (((v471 as u64)) as *const u64).read_unaligned();
							v569 = ceq_r(v538, splat(0u32 as u32));
							v570 = and_r(v553, v569);
							v571 = (4294967295u32 as u64);
							v572 = bsl_w(v570, splat64(v571 as u64), v450);
							v573 = bic_r(v553, v570);
							v574 = any(&v573);
							if v574 {
								'b27: {
									v577 = sub_r(v538, splat(1u32 as u32));
									v578 = (l64(v228)[first(&v573) & 15] as u64);
									v580 = eq64(v228, splat64(v578 as u64));
									v581 = bic_r(v573, v580);
									v582 = (l64(v145)[first(&v573) & 15] as u64);
									v584 = eq64(v145, splat64(v582 as u64));
									v585 = bic_r(v573, v584);
									v586 = orr_r(v581, v585);
									v587 = any(&v586);
									if v587 {
										v594 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v573, v228, v145, v567, 0u32, v577);
										v595 = bsl_w(v573, v594, v451);
										v600 = v595;
										break 'b27;
									} else {
										v597 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v573, v578, v582, v567, 0u32, v577);
										v598 = bsl_w(v573, v597, v451);
										v600 = v598;
										break 'b27;
									}
								}
								v601 = bsl_w(v573, v600, v452);
								v604 = eq64(and_r(v601, splat64(1u64 as u64)), splat64(0u64 as u64));
								v605 = and_r(v573, v604);
								v607 = bsl_w(v605, cat_w(v577, R([vdupq_n_u32(0); 1])), v572);
								v608 = orr_r(v570, v605);
								v609 = bic_r(v573, v608);
								v610 = any(&v609);
								if v610 {
									v613 = lo::<1, 2>(shr64(v601, (2u64 as u32) % 64));
									v616 = cge_r(sub_r(v613, splat(1u32 as u32)), v538);
									v617 = and_r(v609, v616);
									v618 = bsl_w(v617, splat64(v571 as u64), v607);
									v619 = orr_r(v608, v617);
									v620 = bic_r(v609, v619);
									v621 = any(&v620);
									if v621 {
										v624 = sub_r(v538, v613);
										v627 = ne64(and_r(v601, splat64(2u64 as u64)), splat64(0u64 as u64));
										v628 = and_r(v620, v627);
										v629 = cat_w(v624, R([vdupq_n_u32(0); 1]));
										v630 = bsl_w(v628, v629, v618);
										v631 = orr_r(v619, v628);
										v632 = bic_r(v620, v631);
										v634 = ceq_r(v624, splat(0u32 as u32));
										v635 = and_r(v632, v634);
										v636 = bsl_w(v635, splat64(v571 as u64), v630);
										v637 = orr_r(v631, v635);
										v638 = bic_r(v632, v637);
										v641 = bsl_w(v638, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v629), v636);
										(v590, v591, v592) = (v641, v600, v601);
										break 'b26;
									} else {
										(v590, v591, v592) = (v618, v600, v601);
										break 'b26;
									}
								} else {
									(v590, v591, v592) = (v607, v600, v601);
									break 'b26;
								}
							} else {
								(v590, v591, v592) = (v572, v451, v452);
								break 'b26;
							}
						}
						(v644, v645, v646, v647, v648) = (v553, v590, v453, v454, v455);
						'l28: loop {
							'b37: {
								v649 = any(&v644);
								if v649 {
									v654 = 1u64.wrapping_shl(32u64 as u32);
									v657 = ne64(and_r(v645, splat64(v654 as u64)), splat64(0u64 as u64));
									v658 = and_r(v644, v657);
									v659 = any(&v658);
									if v659 {
										'b42: {
											v662 = lo::<1, 2>(v645);
											v664 = ceq_r(v662, splat(0u32 as u32));
											v665 = and_r(v658, v664);
											v666 = bsl_w(v665, splat64(v571 as u64), v646);
											v667 = bic_r(v658, v665);
											v668 = any(&v667);
											if v668 {
												'b43: {
													v671 = sub_r(v662, splat(1u32 as u32));
													v672 = (l64(v228)[first(&v667) & 15] as u64);
													v674 = eq64(v228, splat64(v672 as u64));
													v675 = bic_r(v667, v674);
													v676 = (l64(v145)[first(&v667) & 15] as u64);
													v678 = eq64(v145, splat64(v676 as u64));
													v679 = bic_r(v667, v678);
													v680 = orr_r(v675, v679);
													v681 = any(&v680);
													if v681 {
														v689 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v667, v228, v145, v567, 0u32, v671);
														v690 = bsl_w(v667, v689, v647);
														v695 = v690;
														break 'b43;
													} else {
														v692 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v667, v672, v676, v567, 0u32, v671);
														v693 = bsl_w(v667, v692, v647);
														v695 = v693;
														break 'b43;
													}
												}
												v696 = bsl_w(v667, v695, v648);
												v699 = eq64(and_r(v696, splat64(1u64 as u64)), splat64(0u64 as u64));
												v700 = and_r(v667, v699);
												v702 = bsl_w(v700, cat_w(v671, R([vdupq_n_u32(0); 1])), v666);
												v703 = orr_r(v665, v700);
												v704 = bic_r(v667, v703);
												v705 = any(&v704);
												if v705 {
													v708 = lo::<1, 2>(shr64(v696, (2u64 as u32) % 64));
													v711 = cge_r(sub_r(v708, splat(1u32 as u32)), v662);
													v712 = and_r(v704, v711);
													v713 = bsl_w(v712, splat64(v571 as u64), v702);
													v714 = orr_r(v703, v712);
													v715 = bic_r(v704, v714);
													v716 = any(&v715);
													if v716 {
														v719 = sub_r(v662, v708);
														v722 = ne64(and_r(v696, splat64(2u64 as u64)), splat64(0u64 as u64));
														v723 = and_r(v715, v722);
														v724 = cat_w(v719, R([vdupq_n_u32(0); 1]));
														v725 = bsl_w(v723, v724, v713);
														v726 = orr_r(v714, v723);
														v727 = bic_r(v715, v726);
														v729 = ceq_r(v719, splat(0u32 as u32));
														v730 = and_r(v727, v729);
														v731 = bsl_w(v730, splat64(v571 as u64), v725);
														v732 = orr_r(v726, v730);
														v733 = bic_r(v727, v732);
														v735 = bsl_w(v733, orr_r(splat64(v654 as u64), v724), v731);
														(v684, v685, v686) = (v735, v695, v696);
														break 'b42;
													} else {
														(v684, v685, v686) = (v713, v695, v696);
														break 'b42;
													}
												} else {
													(v684, v685, v686) = (v702, v695, v696);
													break 'b42;
												}
											} else {
												(v684, v685, v686) = (v666, v647, v648);
												break 'b42;
											}
										}
										v687 = bsl_w(v658, v684, v645);
										(v644, v645, v646, v647, v648) = (v658, v687, v684, v685, v686);
										continue 'l28;
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v652 = bsl_r(v553, (lo::<1, 2>(v645)), v532);
							(v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497) = (v652, v512, v513, v531, v530, v549, v590, v591, v592, v646, v647, v648);
							break 'b6;
						}
					} else {
						(v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497) = (v532, v512, v513, v531, v530, v549, v450, v451, v452, v453, v454, v455);
						break 'b6;
					}
				} else {
					(v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497) = (v532, v512, v513, v531, v530, v449, v450, v451, v452, v453, v454, v455);
					break 'b6;
				}
			} else {
				(v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497) = (splat(4294967295u32 as u32), v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455);
				break 'b6;
			}
		}
		'b14: {
			v498 = v444.wrapping_mul(64u32);
			stj_u32(v12, v486, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v498 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v504 = any(&v12);
			if v504 {
				v738 = v444.wrapping_add(1u32);
				if v504 {
					if ((v738 < 32u32)) {
						(v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v738, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497);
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
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(80) as *mut u32).write_unaligned(v58);
		(st.add(96) as *mut u64).write_unaligned(v94);
		(st.add(240) as *mut R<1>).write_unaligned(v150);
		(st.add(304) as *mut R<1>).write_unaligned(v155);
		(st.add(496) as *mut u64).write_unaligned(v174);
		(st.add(640) as *mut u32).write_unaligned(v229);
		(st.add(656) as *mut bool).write_unaligned(v504);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(466, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v94: u64;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v174: u64;
	let mut v229: u32;
	let mut v504: bool;
	let mut v32: u64;
	let mut v93: R<1>;
	let mut v33: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<1>;
	let mut v468: u32;
	let mut v748: u32;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v1232: u32;
	let mut v782: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v811: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v786: R<2>;
	let mut v789: R<1>;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v795: u64;
	let mut v797: u32;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v828: u64;
	let mut v829: u64;
	let mut v831: u32;
	let mut v834: R<2>;
	let mut v837: R<1>;
	let mut v838: R<2>;
	let mut v839: R<1>;
	let mut v842: R<2>;
	let mut v846: R<2>;
	let mut v844: bool;
	let mut v847: R<1>;
	let mut v850: R<2>;
	let mut v852: u64;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: u64;
	let mut v860: R<2>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v864: u64;
	let mut v866: u32;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v1067: R<1>;
	let mut v1068: u64;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: u64;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: bool;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v874: u64;
	let mut v875: u64;
	let mut v877: u32;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v884: R<1>;
	let mut v885: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1090: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1134: R<1>;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<2>;
	let mut v886: R<1>;
	let mut v1091: R<2>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<2>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v1139: bool;
	let mut v889: R<2>;
	let mut v891: bool;
	let mut v1103: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<2>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v1145: u64;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v893: u64;
	let mut v895: u32;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v1114: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1131: R<2>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<2>;
	let mut v1158: R<1>;
	let mut v1159: bool;
	let mut v1142: R<1>;
	let mut v903: u64;
	let mut v904: u64;
	let mut v906: u32;
	let mut v909: R<2>;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v914: R<2>;
	let mut v1162: R<1>;
	let mut v1163: u64;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: u64;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1229: R<1>;
	let mut v915: R<1>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1186: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1178: R<2>;
	let mut v918: R<2>;
	let mut v920: bool;
	let mut v1187: R<2>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1193: R<2>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: bool;
	let mut v922: u64;
	let mut v924: u32;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v1199: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<2>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: bool;
	let mut v932: u64;
	let mut v933: u64;
	let mut v935: u32;
	let mut v938: R<2>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v943: R<2>;
	let mut v1210: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<2>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1226: R<2>;
	let mut v944: R<1>;
	let mut v947: R<2>;
	let mut v949: bool;
	let mut v951: u64;
	let mut v953: u32;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v961: u64;
	let mut v962: u64;
	let mut v964: u32;
	let mut v967: R<2>;
	let mut v968: R<1>;
	let mut v971: R<1>;
	let mut v972: R<2>;
	let mut v973: R<1>;
	let mut v976: R<2>;
	let mut v978: bool;
	let mut v980: u64;
	let mut v982: u32;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v990: u64;
	let mut v991: u64;
	let mut v993: u32;
	let mut v996: R<2>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<2>;
	let mut v1002: R<1>;
	let mut v1005: R<2>;
	let mut v1007: bool;
	let mut v1009: u64;
	let mut v1011: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1019: u64;
	let mut v1020: u64;
	let mut v1022: u32;
	let mut v1025: R<2>;
	let mut v1026: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<2>;
	let mut v1031: R<1>;
	let mut v1034: R<2>;
	let mut v1036: bool;
	let mut v1038: u64;
	let mut v1040: u32;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1048: u64;
	let mut v1049: u64;
	let mut v1051: u32;
	let mut v1054: R<2>;
	let mut v1055: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v1063: R<2>;
	let mut v1065: R<2>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v93 = iota(cx.lid0);
	v33 = 0u64;
	v45 = 0u64;
	v47 = 0u32;
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 1]);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v58 = (st.add(80) as *const u32).read_unaligned();
	v94 = (st.add(96) as *const u64).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v174 = (st.add(496) as *const u64).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	v504 = (st.add(656) as *const bool).read_unaligned();
	'b3: {
		v468 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v468 < 256u32)) {
			v748 = v468;
			break 'b3;
		} else {
			v748 = 256u32;
			break 'b3;
		}
	}
	(v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760) = (v12, v93, splat64(v33 as u64), splat64(v33 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat(v47 as u32));
	'l4: loop {
		'b9: {
			v761 = any(&v750);
			if v761 {
				v766 = clt_r(v751, splat(v748 as u32));
				v767 = and_r(v750, v766);
				v768 = any(&v767);
				if v768 {
					v774 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v767, v751), 4);
					v775 = R(core::array::from_fn(|r| vshlq_u32(v774.0[r], vdupq_n_s32(-5))));
					v776 = add_r(splat(v229 as u32), v775);
					(v779, v780, v781) = (v767, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v782 = any(&v779);
							if v782 {
								v805 = cgt_r(sub_r(v780, v781), splat(1u32 as u32));
								v806 = and_r(v779, v805);
								v807 = any(&v806);
								if v807 {
									v811 = R(core::array::from_fn(|r| vshlq_u32(add_r(v781, v780).0[r], vdupq_n_s32(-1))));
									v816 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v806, v811), 136);
									v817 = R(core::array::from_fn(|r| vshlq_u32(v816.0[r], vdupq_n_s32(-5))));
									v821 = cle_r(add_r(v817, mul_r(splat(2u32 as u32), v811)), v776);
									v822 = and_r(v806, v821);
									v823 = bic_r(v806, v821);
									v824 = bsl_r(v822, v811, v781);
									v825 = bsl_r(v823, v811, v780);
									(v779, v780, v781) = (v806, v825, v824);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v786 = add64(splat64(v13 as u64), mul64(cat_w(v781, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v789 = add_r(mul_r(and_r(v774, splat(31)), splat(64u32 as u32)), v775);
							v792 = add64(splat64(v31 as u64), mul64(cat_w(v789, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v794 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v767, v781), 136);
							v795 = (((v174 as u64)) as *const u64).read_unaligned();
							v797 = (((v795.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v799 = ceq_r(splat(v797 as u32), v794);
							v800 = and_r(v767, v799);
							v801 = any(&v800);
							if v801 {
								v828 = (((v94 as u64)) as *const u64).read_unaligned();
								v829 = (((v174 as u64)) as *const u64).read_unaligned();
								v831 = (((v829.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v834 = bsl_w(v800, splat64(v828.wrapping_sub(((v831 as u64))) as u64), v752);
								(v837, v838) = (v800, v834);
								break 'b18;
							} else {
								(v837, v838) = (v30, v752);
								break 'b18;
							}
						}
						'b21: {
							v839 = bic_r(v767, v837);
							if ((v797 == 0u32)) {
								v842 = bsl_w(v839, splat64(0u64 as u64), v838);
								v846 = v842;
								break 'b21;
							} else {
								v844 = any(&v839);
								if v844 {
									'b31: {
										v864 = (((v174 as u64)) as *const u64).read_unaligned();
										v866 = (((v864.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v868 = ceq_r(splat(v866 as u32), v794);
										v869 = and_r(v839, v868);
										v870 = any(&v869);
										if v870 {
											v874 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v875 = (((v174 as u64)) as *const u64).read_unaligned();
											v877 = (((v875.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v880 = bsl_w(v869, splat64(v874.wrapping_sub(((v877 as u64))) as u64), v838);
											v881 = orr_r(v837, v869);
											(v884, v885) = (v881, v880);
											break 'b31;
										} else {
											(v884, v885) = (v837, v838);
											break 'b31;
										}
									}
									v886 = bic_r(v839, v884);
									if ((v866 == 0u32)) {
										v889 = bsl_w(v886, splat64(0u64 as u64), v885);
										v846 = v889;
										break 'b21;
									} else {
										v891 = any(&v886);
										if v891 {
											'b53: {
												v893 = (((v174 as u64)) as *const u64).read_unaligned();
												v895 = (((v893.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v897 = ceq_r(splat(v895 as u32), v794);
												v898 = and_r(v886, v897);
												v899 = any(&v898);
												if v899 {
													v903 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v904 = (((v174 as u64)) as *const u64).read_unaligned();
													v906 = (((v904.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v909 = bsl_w(v898, splat64(v903.wrapping_sub(((v906 as u64))) as u64), v885);
													v910 = orr_r(v884, v898);
													(v913, v914) = (v910, v909);
													break 'b53;
												} else {
													(v913, v914) = (v884, v885);
													break 'b53;
												}
											}
											v915 = bic_r(v886, v913);
											if ((v895 == 0u32)) {
												v918 = bsl_w(v915, splat64(0u64 as u64), v914);
												v846 = v918;
												break 'b21;
											} else {
												v920 = any(&v915);
												if v920 {
													'b68: {
														v922 = (((v174 as u64)) as *const u64).read_unaligned();
														v924 = (((v922.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v926 = ceq_r(splat(v924 as u32), v794);
														v927 = and_r(v915, v926);
														v928 = any(&v927);
														if v928 {
															v932 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v933 = (((v174 as u64)) as *const u64).read_unaligned();
															v935 = (((v933.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v938 = bsl_w(v927, splat64(v932.wrapping_sub(((v935 as u64))) as u64), v914);
															v939 = orr_r(v913, v927);
															(v942, v943) = (v939, v938);
															break 'b68;
														} else {
															(v942, v943) = (v913, v914);
															break 'b68;
														}
													}
													v944 = bic_r(v915, v942);
													if ((v924 == 0u32)) {
														v947 = bsl_w(v944, splat64(0u64 as u64), v943);
														v846 = v947;
														break 'b21;
													} else {
														v949 = any(&v944);
														if v949 {
															'b75: {
																v951 = (((v174 as u64)) as *const u64).read_unaligned();
																v953 = (((v951.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v955 = ceq_r(splat(v953 as u32), v794);
																v956 = and_r(v944, v955);
																v957 = any(&v956);
																if v957 {
																	v961 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v962 = (((v174 as u64)) as *const u64).read_unaligned();
																	v964 = (((v962.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v967 = bsl_w(v956, splat64(v961.wrapping_sub(((v964 as u64))) as u64), v943);
																	v968 = orr_r(v942, v956);
																	(v971, v972) = (v968, v967);
																	break 'b75;
																} else {
																	(v971, v972) = (v942, v943);
																	break 'b75;
																}
															}
															v973 = bic_r(v944, v971);
															if ((v953 == 0u32)) {
																v976 = bsl_w(v973, splat64(0u64 as u64), v972);
																v846 = v976;
																break 'b21;
															} else {
																v978 = any(&v973);
																if v978 {
																	'b82: {
																		v980 = (((v174 as u64)) as *const u64).read_unaligned();
																		v982 = (((v980.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v984 = ceq_r(splat(v982 as u32), v794);
																		v985 = and_r(v973, v984);
																		v986 = any(&v985);
																		if v986 {
																			v990 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v991 = (((v174 as u64)) as *const u64).read_unaligned();
																			v993 = (((v991.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v996 = bsl_w(v985, splat64(v990.wrapping_sub(((v993 as u64))) as u64), v972);
																			v997 = orr_r(v971, v985);
																			(v1000, v1001) = (v997, v996);
																			break 'b82;
																		} else {
																			(v1000, v1001) = (v971, v972);
																			break 'b82;
																		}
																	}
																	v1002 = bic_r(v973, v1000);
																	if ((v982 == 0u32)) {
																		v1005 = bsl_w(v1002, splat64(0u64 as u64), v1001);
																		v846 = v1005;
																		break 'b21;
																	} else {
																		v1007 = any(&v1002);
																		if v1007 {
																			'b89: {
																				v1009 = (((v174 as u64)) as *const u64).read_unaligned();
																				v1011 = (((v1009.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1013 = ceq_r(splat(v1011 as u32), v794);
																				v1014 = and_r(v1002, v1013);
																				v1015 = any(&v1014);
																				if v1015 {
																					v1019 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1020 = (((v174 as u64)) as *const u64).read_unaligned();
																					v1022 = (((v1020.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1025 = bsl_w(v1014, splat64(v1019.wrapping_sub(((v1022 as u64))) as u64), v1001);
																					v1026 = orr_r(v1000, v1014);
																					(v1029, v1030) = (v1026, v1025);
																					break 'b89;
																				} else {
																					(v1029, v1030) = (v1000, v1001);
																					break 'b89;
																				}
																			}
																			v1031 = bic_r(v1002, v1029);
																			if ((v1011 == 0u32)) {
																				v1034 = bsl_w(v1031, splat64(0u64 as u64), v1030);
																				v846 = v1034;
																				break 'b21;
																			} else {
																				v1036 = any(&v1031);
																				if v1036 {
																					'b96: {
																						v1038 = (((v174 as u64)) as *const u64).read_unaligned();
																						v1040 = (((v1038.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1042 = ceq_r(splat(v1040 as u32), v794);
																						v1043 = and_r(v1031, v1042);
																						v1044 = any(&v1043);
																						if v1044 {
																							v1048 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1049 = (((v174 as u64)) as *const u64).read_unaligned();
																							v1051 = (((v1049.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1054 = bsl_w(v1043, splat64(v1048.wrapping_sub(((v1051 as u64))) as u64), v1030);
																							v1055 = orr_r(v1029, v1043);
																							(v1058, v1059) = (v1055, v1054);
																							break 'b96;
																						} else {
																							(v1058, v1059) = (v1029, v1030);
																							break 'b96;
																						}
																					}
																					v1060 = bic_r(v1031, v1058);
																					if ((v1040 == 0u32)) {
																						v1063 = bsl_w(v1060, splat64(0u64 as u64), v1059);
																						v846 = v1063;
																						break 'b21;
																					} else {
																						v1065 = bsl_w(v1060, splat64(0u64 as u64), v1059);
																						v846 = v1065;
																						break 'b21;
																					}
																				} else {
																					v846 = v1030;
																					break 'b21;
																				}
																			}
																		} else {
																			v846 = v1001;
																			break 'b21;
																		}
																	}
																} else {
																	v846 = v972;
																	break 'b21;
																}
															}
														} else {
															v846 = v943;
															break 'b21;
														}
													}
												} else {
													v846 = v914;
													break 'b21;
												}
											}
										} else {
											v846 = v885;
											break 'b21;
										}
									}
								} else {
									v846 = v838;
									break 'b21;
								}
							}
						}
						'b30: {
							v847 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v767, v781), 136);
							v850 = bsl_w(v767, add64(v846, cat_w(v847, R([vdupq_n_u32(0); 1]))), v753);
							v852 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v853 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v767, v789), 4);
							v855 = and_r(v853, splat(((!2147483648u32)) as u32));
							v857 = ceq_r(v855, splat(0u32 as u32));
							v858 = and_r(v767, v857);
							v859 = (4294967295u32 as u64);
							v860 = bsl_w(v858, splat64(v859 as u64), v754);
							v861 = bic_r(v767, v858);
							v862 = any(&v861);
							if v862 {
								'b32: {
									v1067 = sub_r(v855, splat(1u32 as u32));
									v1068 = (l64(v850)[first(&v861) & 15] as u64);
									v1070 = eq64(v850, splat64(v1068 as u64));
									v1071 = bic_r(v861, v1070);
									v1072 = (l64(v786)[first(&v861) & 15] as u64);
									v1074 = eq64(v786, splat64(v1072 as u64));
									v1075 = bic_r(v861, v1074);
									v1076 = orr_r(v1071, v1075);
									v1077 = any(&v1076);
									if v1077 {
										v1084 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v861, v850, v786, v852, 0u32, v1067);
										v1085 = bsl_w(v861, v1084, v755);
										v1090 = v1085;
										break 'b32;
									} else {
										v1087 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v861, v1068, v1072, v852, 0u32, v1067);
										v1088 = bsl_w(v861, v1087, v755);
										v1090 = v1088;
										break 'b32;
									}
								}
								v1091 = bsl_w(v861, v1090, v756);
								v1094 = eq64(and_r(v1091, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1095 = and_r(v861, v1094);
								v1097 = bsl_w(v1095, cat_w(v1067, R([vdupq_n_u32(0); 1])), v860);
								v1098 = orr_r(v858, v1095);
								v1099 = bic_r(v861, v1098);
								v1100 = any(&v1099);
								if v1100 {
									v1103 = lo::<1, 2>(shr64(v1091, (2u64 as u32) % 64));
									v1106 = cge_r(sub_r(v1103, splat(1u32 as u32)), v855);
									v1107 = and_r(v1099, v1106);
									v1108 = bsl_w(v1107, splat64(v859 as u64), v1097);
									v1109 = orr_r(v1098, v1107);
									v1110 = bic_r(v1099, v1109);
									v1111 = any(&v1110);
									if v1111 {
										v1114 = sub_r(v855, v1103);
										v1117 = ne64(and_r(v1091, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1118 = and_r(v1110, v1117);
										v1119 = cat_w(v1114, R([vdupq_n_u32(0); 1]));
										v1120 = bsl_w(v1118, v1119, v1108);
										v1121 = orr_r(v1109, v1118);
										v1122 = bic_r(v1110, v1121);
										v1124 = ceq_r(v1114, splat(0u32 as u32));
										v1125 = and_r(v1122, v1124);
										v1126 = bsl_w(v1125, splat64(v859 as u64), v1120);
										v1127 = orr_r(v1121, v1125);
										v1128 = bic_r(v1122, v1127);
										v1131 = bsl_w(v1128, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1119), v1126);
										(v1080, v1081, v1082) = (v1131, v1090, v1091);
										break 'b30;
									} else {
										(v1080, v1081, v1082) = (v1108, v1090, v1091);
										break 'b30;
									}
								} else {
									(v1080, v1081, v1082) = (v1097, v1090, v1091);
									break 'b30;
								}
							} else {
								(v1080, v1081, v1082) = (v860, v755, v756);
								break 'b30;
							}
						}
						(v1134, v1135, v1136, v1137, v1138) = (v767, v1080, v757, v758, v759);
						'l33: loop {
							'b46: {
								v1139 = any(&v1134);
								if v1139 {
									v1145 = 1u64.wrapping_shl(32u64 as u32);
									v1148 = ne64(and_r(v1135, splat64(v1145 as u64)), splat64(0u64 as u64));
									v1149 = and_r(v1134, v1148);
									v1150 = any(&v1149);
									if v1150 {
										'b56: {
											v1153 = lo::<1, 2>(v1135);
											v1155 = ceq_r(v1153, splat(0u32 as u32));
											v1156 = and_r(v1149, v1155);
											v1157 = bsl_w(v1156, splat64(v859 as u64), v1136);
											v1158 = bic_r(v1149, v1156);
											v1159 = any(&v1158);
											if v1159 {
												'b59: {
													v1162 = sub_r(v1153, splat(1u32 as u32));
													v1163 = (l64(v850)[first(&v1158) & 15] as u64);
													v1165 = eq64(v850, splat64(v1163 as u64));
													v1166 = bic_r(v1158, v1165);
													v1167 = (l64(v786)[first(&v1158) & 15] as u64);
													v1169 = eq64(v786, splat64(v1167 as u64));
													v1170 = bic_r(v1158, v1169);
													v1171 = orr_r(v1166, v1170);
													v1172 = any(&v1171);
													if v1172 {
														v1180 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1158, v850, v786, v852, 0u32, v1162);
														v1181 = bsl_w(v1158, v1180, v1137);
														v1186 = v1181;
														break 'b59;
													} else {
														v1183 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1158, v1163, v1167, v852, 0u32, v1162);
														v1184 = bsl_w(v1158, v1183, v1137);
														v1186 = v1184;
														break 'b59;
													}
												}
												v1187 = bsl_w(v1158, v1186, v1138);
												v1190 = eq64(and_r(v1187, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1191 = and_r(v1158, v1190);
												v1193 = bsl_w(v1191, cat_w(v1162, R([vdupq_n_u32(0); 1])), v1157);
												v1194 = orr_r(v1156, v1191);
												v1195 = bic_r(v1158, v1194);
												v1196 = any(&v1195);
												if v1196 {
													v1199 = lo::<1, 2>(shr64(v1187, (2u64 as u32) % 64));
													v1202 = cge_r(sub_r(v1199, splat(1u32 as u32)), v1153);
													v1203 = and_r(v1195, v1202);
													v1204 = bsl_w(v1203, splat64(v859 as u64), v1193);
													v1205 = orr_r(v1194, v1203);
													v1206 = bic_r(v1195, v1205);
													v1207 = any(&v1206);
													if v1207 {
														v1210 = sub_r(v1153, v1199);
														v1213 = ne64(and_r(v1187, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1214 = and_r(v1206, v1213);
														v1215 = cat_w(v1210, R([vdupq_n_u32(0); 1]));
														v1216 = bsl_w(v1214, v1215, v1204);
														v1217 = orr_r(v1205, v1214);
														v1218 = bic_r(v1206, v1217);
														v1220 = ceq_r(v1210, splat(0u32 as u32));
														v1221 = and_r(v1218, v1220);
														v1222 = bsl_w(v1221, splat64(v859 as u64), v1216);
														v1223 = orr_r(v1217, v1221);
														v1224 = bic_r(v1218, v1223);
														v1226 = bsl_w(v1224, orr_r(splat64(v1145 as u64), v1215), v1222);
														(v1175, v1176, v1177) = (v1226, v1186, v1187);
														break 'b56;
													} else {
														(v1175, v1176, v1177) = (v1204, v1186, v1187);
														break 'b56;
													}
												} else {
													(v1175, v1176, v1177) = (v1193, v1186, v1187);
													break 'b56;
												}
											} else {
												(v1175, v1176, v1177) = (v1157, v1137, v1138);
												break 'b56;
											}
										}
										v1178 = bsl_w(v1149, v1175, v1135);
										(v1134, v1135, v1136, v1137, v1138) = (v1149, v1178, v1175, v1176, v1177);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1142 = bsl_r(v767, (lo::<1, 2>(v1135)), v760);
							{ let i = words1(v789); stj_u32(v767, v1142, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v768 {
								v1229 = add_r(v751, splat(64u32 as u32));
								(v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760) = (v767, v1229, v846, v850, v1080, v1081, v1082, v1136, v1137, v1138, v1142);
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
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v150);
		(st.add(304) as *mut R<1>).write_unaligned(v155);
		(st.add(640) as *mut u32).write_unaligned(v229);
		(st.add(656) as *mut bool).write_unaligned(v504);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(763, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v229: u32;
	let mut v504: bool;
	let mut v1232: u32;
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	v504 = (st.add(656) as *const bool).read_unaligned();
	v1232 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v12);
	(st.add(240) as *mut R<1>).write_unaligned(v150);
	(st.add(304) as *mut R<1>).write_unaligned(v155);
	(st.add(640) as *mut u32).write_unaligned(v229);
	(st.add(656) as *mut bool).write_unaligned(v504);
	(st.add(672) as *mut u32).write_unaligned(v1232);
	return 4;
}

/// `label_parents`'s region 4 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v229: u32;
	let mut v504: bool;
	let mut v1232: u32;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v1239: u32;
	let mut v1240: u32;
	let mut v1241: R<1>;
	let mut v1244: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: bool;
	let mut v1260: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1269: bool;
	let mut v1273: R<1>;
	let mut v1275: R<1>;
	let mut v1279: R<1>;
	let mut v1283: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	v504 = (st.add(656) as *const bool).read_unaligned();
	v1232 = (st.add(672) as *const u32).read_unaligned();
	'b4: {
		if v504 {
			v1239 = 0u32;
			'l3: loop {
				'b11: {
					v1240 = v1239.wrapping_mul(64u32);
					v1241 = add_r(splat(v1240 as u32), v93);
					v1244 = add64(splat64(v31 as u64), mul64(cat_w(v1241, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1245 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v12, v1241), 4);
					v1246 = ceq_r(v1245, splat(4294967295u32 as u32));
					v1250 = orr_r(v1246, ceq_r(and_r(v1245, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1251 = and_r(v12, v1250);
					v1252 = bic_r(v12, v1251);
					v1253 = any(&v1252);
					if v1253 {
						v1260 = and_r(v1245, splat(((!2147483648u32)) as u32));
						v1262 = add_r(v150, R(core::array::from_fn(|r| vshlq_u32(v1260.0[r], vdupq_n_s32(-5)))));
						v1263 = cge_r(v1262, splat(v229 as u32));
						v1267 = and_r(v1263, clt_r(v1262, splat(v229.wrapping_add(64u32) as u32)));
						v1268 = and_r(v1252, v1267);
						v1269 = any(&v1268);
						if v1269 {
							v1273 = mul_r(and_r(v1260, splat(31)), splat(64u32 as u32));
							v1275 = add_r(v1273, sub_r(v1262, splat(v229 as u32)));
							v1279 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1268, v1275), 4);
							stj_u32(v1268, v1279, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(((((v1240 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v504 {
					v1283 = v1239.wrapping_add(1u32);
					if v504 {
						if ((v1283 < 32u32)) {
							v1239 = v1283;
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
	if v504 {
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v150);
		(st.add(304) as *mut R<1>).write_unaligned(v155);
		(st.add(640) as *mut u32).write_unaligned(v229);
		(st.add(656) as *mut bool).write_unaligned(v504);
		(st.add(672) as *mut u32).write_unaligned(v1232);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v12);
		(st.add(240) as *mut R<1>).write_unaligned(v150);
		(st.add(304) as *mut R<1>).write_unaligned(v155);
		(st.add(640) as *mut u32).write_unaligned(v229);
		(st.add(656) as *mut bool).write_unaligned(v504);
		(st.add(672) as *mut u32).write_unaligned(v1232);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(223)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v229: u32;
	let mut v504: bool;
	let mut v1232: u32;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v1294: u32;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: bool;
	let mut v1304: u32;
	let mut v1306: R<1>;
	let mut v1309: R<2>;
	let mut v1310: u32;
	let mut v1311: R<1>;
	let mut v1315: R<1>;
	let mut v1320: u32;
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	v504 = (st.add(656) as *const bool).read_unaligned();
	v1232 = (st.add(672) as *const u32).read_unaligned();
	'b5: {
		if v504 {
			v1294 = v1232.wrapping_add(1u32);
			if v504 {
				if ((v1294 < 3u32)) {
					v1232 = v1294;
					(st.add(16) as *mut R<1>).write_unaligned(v12);
					(st.add(240) as *mut R<1>).write_unaligned(v150);
					(st.add(304) as *mut R<1>).write_unaligned(v155);
					(st.add(640) as *mut u32).write_unaligned(v229);
					(st.add(656) as *mut bool).write_unaligned(v504);
					(st.add(672) as *mut u32).write_unaligned(v1232);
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
	v1234 = v155;
	v1235 = and_r(v12, v1234);
	v1236 = any(&v1235);
	if v1236 {
		if v1236 {
			v1304 = 0u32;
			'l12: loop {
				v1306 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1304 as u32));
				v1309 = add64(splat64(v14 as u64), mul64(cat_w(v1306, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1310 = v1304.wrapping_mul(64u32);
				v1311 = add_r(splat(v1310 as u32), v93);
				v1315 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1235, v1311), 4);
				{ let i = words1(v1306); stj_u32(v1235, v1315, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1236 {
					v1320 = v1304.wrapping_add(1u32);
					if v1236 {
						if ((v1320 < 32u32)) {
							v1304 = v1320;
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

/// `label_parents`'s region 6 (Split(1291, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v12: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v229: u32;
	let mut v504: bool;
	let mut v1232: u32;
	v12 = (st.add(16) as *const R<1>).read_unaligned();
	v150 = (st.add(240) as *const R<1>).read_unaligned();
	v155 = (st.add(304) as *const R<1>).read_unaligned();
	v229 = (st.add(640) as *const u32).read_unaligned();
	v504 = (st.add(656) as *const bool).read_unaligned();
	v1232 = (st.add(672) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v12);
	(st.add(240) as *mut R<1>).write_unaligned(v150);
	(st.add(304) as *mut R<1>).write_unaligned(v155);
	(st.add(640) as *mut u32).write_unaligned(v229);
	(st.add(656) as *mut bool).write_unaligned(v504);
	(st.add(672) as *mut u32).write_unaligned(v1232);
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
	let mut v12: R<1>;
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
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v45: u64;
	let mut v47: u32;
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
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v222: bool;
	let mut v225: R<1>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v437: R<1>;
	let mut v243: u64;
	let mut v244: u64;
	let mut v246: u32;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v255: R<1>;
	let mut v258: R<2>;
	let mut v260: bool;
	let mut v262: u64;
	let mut v264: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v287: R<2>;
	let mut v289: bool;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v316: R<2>;
	let mut v318: bool;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u32;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v345: R<2>;
	let mut v347: bool;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u32;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v374: R<2>;
	let mut v376: bool;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v388: u64;
	let mut v389: u64;
	let mut v391: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v417: u64;
	let mut v418: u64;
	let mut v420: u32;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v30 = R([vdupq_n_u32(0); 1]);
		v31 = (cx.tg as u64).wrapping_add(0);
		v32 = (cx.tg as u64).wrapping_add(8192);
		v33 = 0u64;
		v45 = 0u64;
		v47 = 0u32;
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
	v94 = (cx.fp as u64).wrapping_add(12032);
	v95 = (cx.fp as u64).wrapping_add(31744);
	(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v16);
	(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v17);
	(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v18);
	(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v19);
	(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v20);
	(((v95.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v21);
	(((v95.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(v22);
	(((v95.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v95.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(v24);
	v114 = (cx.fp as u64).wrapping_add(17152);
	core::ptr::copy((v95 as u64) as *const u8, (v114 as u64) as *mut u8, 72);
	v116 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v114 as u64) as *const u8, (v116 as u64) as *mut u8, 72);
	v118 = (cx.fp as u64).wrapping_add(29952);
	core::ptr::copy((v116 as u64) as *const u8, (v118 as u64) as *mut u8, 72);
	v120 = (cx.fp as u64).wrapping_add(30024);
	v123 = (((v58 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	(((v120 as u64)) as *mut u64).write_unaligned(v13.wrapping_add(((((v123 & ((!63u64)))) as u64))));
	v129 = (cx.fp as u64).wrapping_add(32768);
	core::ptr::copy((v118 as u64) as *const u8, (v129 as u64) as *mut u8, 80);
	v131 = (cx.fp as u64).wrapping_add(14592);
	core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 80);
	core::ptr::copy((v131 as u64) as *const u8, (v94 as u64) as *mut u8, 80);
	if ((v58 == 0u32)) {
		return 4294967295;
	} else {
		(v138, v139, v140) = (v12, splat(v58 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v141 = any(&v138);
				if v141 {
					v184 = cgt_r(sub_r(v139, v140), splat(1u32 as u32));
					v185 = and_r(v138, v184);
					v186 = any(&v185);
					if v186 {
						v190 = R(core::array::from_fn(|r| vshlq_u32(add_r(v140, v139).0[r], vdupq_n_s32(-1))));
						v195 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v185, v190), 136);
						v196 = R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-5))));
						v200 = cle_r(add_r(v196, mul_r(splat(2u32 as u32), v190)), v91);
						v201 = and_r(v185, v200);
						v202 = bic_r(v185, v200);
						v203 = bsl_r(v201, v190, v140);
						v204 = bsl_r(v202, v190, v139);
						(v138, v139, v140) = (v185, v204, v203);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v145 = add64(splat64(v13 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v147 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, v140, 136);
				v148 = R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-5))));
				v150 = add_r(v148, mul_r(splat(2u32 as u32), v140));
				v152 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(4u64)) as *const u8, v140, 136);
				v153 = sub_r(v91, v150);
				v154 = cge_r(v91, v150);
				v155 = clt_r(v91, splat(v60 as u32));
				v156 = and_r(v154, v155);
				v157 = mul_r(v153, splat(32u32 as u32));
				v161 = ceq_r(and_r(v156, clt_r(v157, v152)), R([vdupq_n_u32(0); 1]));
				v162 = bic_r(v12, v161);
				v165 = cle_r(add_r(v157, splat(32u32 as u32)), v152);
				v166 = bic_r(v162, v165);
				v171 = bsl_r(v162, bsl_r(v166, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v152, v157).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v173 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, v140, 136);
				v174 = v94.wrapping_add(64u64);
				v175 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (((v175.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ceq_r(splat(v177 as u32), v173);
				v180 = any(&v179);
				if v180 {
					v207 = (((v94 as u64)) as *const u64).read_unaligned();
					v208 = (((v174 as u64)) as *const u64).read_unaligned();
					v210 = (((v208.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v212 = v207.wrapping_sub(((v210 as u64)));
					(v215, v216) = (v179, v212);
					break 'b20;
				} else {
					(v215, v216) = (v30, v33);
					break 'b20;
				}
			}
			'b23: {
				v217 = bic_r(v12, v215);
				if ((v177 == 0u32)) {
					v220 = bsl_w(v217, splat64(0u64 as u64), splat64(v216 as u64));
					v224 = v220;
					break 'b23;
				} else {
					v222 = any(&v217);
					if v222 {
						'b31: {
							v233 = (((v174 as u64)) as *const u64).read_unaligned();
							v235 = (((v233.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v237 = ceq_r(splat(v235 as u32), v173);
							v238 = and_r(v217, v237);
							v239 = any(&v238);
							if v239 {
								v243 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
								v244 = (((v174 as u64)) as *const u64).read_unaligned();
								v246 = (((v244.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v249 = bsl_w(v238, splat64(v243.wrapping_sub(((v246 as u64))) as u64), splat64(v216 as u64));
								v250 = orr_r(v215, v238);
								(v253, v254) = (v250, v249);
								break 'b31;
							} else {
								(v253, v254) = (v215, splat64(v216 as u64));
								break 'b31;
							}
						}
						v255 = bic_r(v217, v253);
						if ((v235 == 0u32)) {
							v258 = bsl_w(v255, splat64(0u64 as u64), v254);
							v224 = v258;
							break 'b23;
						} else {
							v260 = any(&v255);
							if v260 {
								'b38: {
									v262 = (((v174 as u64)) as *const u64).read_unaligned();
									v264 = (((v262.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v266 = ceq_r(splat(v264 as u32), v173);
									v267 = and_r(v255, v266);
									v268 = any(&v267);
									if v268 {
										v272 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
										v273 = (((v174 as u64)) as *const u64).read_unaligned();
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
									v224 = v287;
									break 'b23;
								} else {
									v289 = any(&v284);
									if v289 {
										'b45: {
											v291 = (((v174 as u64)) as *const u64).read_unaligned();
											v293 = (((v291.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v295 = ceq_r(splat(v293 as u32), v173);
											v296 = and_r(v284, v295);
											v297 = any(&v296);
											if v297 {
												v301 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v302 = (((v174 as u64)) as *const u64).read_unaligned();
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
											v224 = v316;
											break 'b23;
										} else {
											v318 = any(&v313);
											if v318 {
												'b52: {
													v320 = (((v174 as u64)) as *const u64).read_unaligned();
													v322 = (((v320.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v324 = ceq_r(splat(v322 as u32), v173);
													v325 = and_r(v313, v324);
													v326 = any(&v325);
													if v326 {
														v330 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
														v331 = (((v174 as u64)) as *const u64).read_unaligned();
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
													v224 = v345;
													break 'b23;
												} else {
													v347 = any(&v342);
													if v347 {
														'b59: {
															v349 = (((v174 as u64)) as *const u64).read_unaligned();
															v351 = (((v349.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v353 = ceq_r(splat(v351 as u32), v173);
															v354 = and_r(v342, v353);
															v355 = any(&v354);
															if v355 {
																v359 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																v360 = (((v174 as u64)) as *const u64).read_unaligned();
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
															v224 = v374;
															break 'b23;
														} else {
															v376 = any(&v371);
															if v376 {
																'b66: {
																	v378 = (((v174 as u64)) as *const u64).read_unaligned();
																	v380 = (((v378.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v382 = ceq_r(splat(v380 as u32), v173);
																	v383 = and_r(v371, v382);
																	v384 = any(&v383);
																	if v384 {
																		v388 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																		v389 = (((v174 as u64)) as *const u64).read_unaligned();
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
																	v224 = v403;
																	break 'b23;
																} else {
																	v405 = any(&v400);
																	if v405 {
																		'b73: {
																			v407 = (((v174 as u64)) as *const u64).read_unaligned();
																			v409 = (((v407.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v411 = ceq_r(splat(v409 as u32), v173);
																			v412 = and_r(v400, v411);
																			v413 = any(&v412);
																			if v413 {
																				v417 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																				v418 = (((v174 as u64)) as *const u64).read_unaligned();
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
																			v224 = v432;
																			break 'b23;
																		} else {
																			v434 = bsl_w(v429, splat64(0u64 as u64), v428);
																			v224 = v434;
																			break 'b23;
																		}
																	} else {
																		v224 = v399;
																		break 'b23;
																	}
																}
															} else {
																v224 = v370;
																break 'b23;
															}
														}
													} else {
														v224 = v341;
														break 'b23;
													}
												}
											} else {
												v224 = v312;
												break 'b23;
											}
										}
									} else {
										v224 = v283;
										break 'b23;
									}
								}
							} else {
								v224 = v254;
								break 'b23;
							}
						}
					} else {
						v224 = splat64(v216 as u64);
						break 'b23;
					}
				}
			}
			'b30: {
				v225 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, v140, 136);
				v227 = add64(v224, cat_w(v225, R([vdupq_n_u32(0); 1])));
				v228 = v92.wrapping_mul(64u32);
				v230 = ceq_r(v93, splat(0u32 as u32));
				v231 = any(&v230);
				if v231 {
					{ let a = [(v32.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v230); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(688) as *mut u32).write_unaligned(v58);
			(st.add(704) as *mut u64).write_unaligned(v94);
			(st.add(720) as *mut R<2>).write_unaligned(v145);
			(st.add(848) as *mut R<1>).write_unaligned(v150);
			(st.add(912) as *mut R<1>).write_unaligned(v155);
			(st.add(976) as *mut R<1>).write_unaligned(v157);
			(st.add(1040) as *mut R<1>).write_unaligned(v171);
			(st.add(1104) as *mut u64).write_unaligned(v174);
			(st.add(1120) as *mut R<2>).write_unaligned(v227);
			(st.add(1248) as *mut u32).write_unaligned(v228);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(440, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: u64;
	let mut v145: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v171: R<1>;
	let mut v174: u64;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v12: R<1>;
	let mut v32: u64;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v463: u64;
	let mut v464: u64;
	let mut v465: R<1>;
	let mut v466: u64;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: u64;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v505: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v490: u32;
	let mut v496: u32;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v734: u32;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v552: R<2>;
	let mut v558: bool;
	let mut v560: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: u64;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v570: R<1>;
	let mut v571: u64;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: u64;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v593: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v594: R<2>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v642: bool;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v647: u64;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v634: R<2>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<2>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v645: R<1>;
	let mut v664: R<1>;
	let mut v665: u64;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: u64;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v688: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v680: R<2>;
	let mut v689: R<2>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v695: R<2>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v701: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: bool;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<2>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v728: R<2>;
	v45 = 0u64;
	v47 = 0u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (cx.tg as u64).wrapping_add(8192);
	v58 = (st.add(688) as *const u32).read_unaligned();
	v94 = (st.add(704) as *const u64).read_unaligned();
	v145 = (st.add(720) as *const R<2>).read_unaligned();
	v150 = (st.add(848) as *const R<1>).read_unaligned();
	v155 = (st.add(912) as *const R<1>).read_unaligned();
	v157 = (st.add(976) as *const R<1>).read_unaligned();
	v171 = (st.add(1040) as *const R<1>).read_unaligned();
	v174 = (st.add(1104) as *const u64).read_unaligned();
	v227 = (st.add(1120) as *const R<2>).read_unaligned();
	v228 = (st.add(1248) as *const u32).read_unaligned();
	(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453) = (0u32, splat64(v45 as u64), splat64(v45 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64));
	'l1: loop {
		'b6: {
			v454 = add_r(v157, splat(v442 as u32));
			v457 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32(-(((v442 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v460 = and_r(v457, cgt_r(v454, splat(0u32 as u32)));
			v461 = any(&v460);
			if v461 {
				'b7: {
					v463 = v94.wrapping_add(72u64);
					v464 = (((v463 as u64)) as *const u64).read_unaligned();
					v465 = sub_r(v454, splat(1u32 as u32));
					v466 = (l64(v227)[first(&v460) & 15] as u64);
					v468 = eq64(v227, splat64(v466 as u64));
					v469 = bic_r(v460, v468);
					v470 = (l64(v145)[first(&v460) & 15] as u64);
					v472 = eq64(v145, splat64(v470 as u64));
					v473 = bic_r(v460, v472);
					v474 = orr_r(v469, v473);
					v475 = any(&v474);
					if v475 {
						v499 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v460, v227, v145, v464, 0u32, v465);
						v500 = bsl_w(v460, v499, v443);
						v505 = v500;
						break 'b7;
					} else {
						v502 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v460, v466, v470, v464, 0u32, v465);
						v503 = bsl_w(v460, v502, v443);
						v505 = v503;
						break 'b7;
					}
				}
				v506 = bsl_w(v460, v505, v444);
				v507 = lo::<1, 2>(v506);
				v510 = ceq_r(and_r(v507, splat(1u32 as u32)), splat(0u32 as u32));
				v511 = and_r(v460, v510);
				v512 = bic_r(v460, v510);
				v513 = bsl_r(v511, v465, v445);
				v516 = cne_r(and_r(v507, splat(2u32 as u32)), splat(0u32 as u32));
				v517 = and_r(v512, v516);
				v518 = bic_r(v512, v516);
				v520 = sub_r(v454, R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v521 = bsl_r(v517, v520, v446);
				v523 = bsl_r(v518, orr_r(splat(2147483648u32 as u32), v520), v521);
				v524 = bsl_r(v512, v523, v513);
				v525 = bsl_r(v460, v524, splat(4294967295u32 as u32));
				v527 = cne_r(and_r(v525, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v528 = v527;
				v529 = and_r(v460, v528);
				v531 = and_r(v525, splat(((!2147483648u32)) as u32));
				v536 = and_r(v527, clt_r(add_r(v150, R(core::array::from_fn(|r| vshlq_u32(v531.0[r], vdupq_n_s32(-5))))), splat(v228 as u32)));
				v537 = and_r(v460, v536);
				v538 = any(&v537);
				if v538 {
					'b14: {
						v541 = { let b = bits(&v537); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v542 = bsl_r(v537, v541, v447);
						v544 = clt_r(v542, splat(256u32 as u32));
						v545 = and_r(v537, v544);
						v546 = bic_r(v537, v544);
						v547 = any(&v545);
						if v547 {
							v552 = add64(splat64(v32 as u64), mul64(cat_w(v542, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v542); stj_u32(v545, add_r(mul_r(v93, splat(32u32 as u32)), splat(v442 as u32)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v558 = any(&v546);
					if v558 {
						'b21: {
							v560 = (((v463 as u64)) as *const u64).read_unaligned();
							v562 = ceq_r(v531, splat(0u32 as u32));
							v563 = and_r(v546, v562);
							v564 = (4294967295u32 as u64);
							v565 = bsl_w(v563, splat64(v564 as u64), v448);
							v566 = bic_r(v546, v563);
							v567 = any(&v566);
							if v567 {
								'b22: {
									v570 = sub_r(v531, splat(1u32 as u32));
									v571 = (l64(v227)[first(&v566) & 15] as u64);
									v573 = eq64(v227, splat64(v571 as u64));
									v574 = bic_r(v566, v573);
									v575 = (l64(v145)[first(&v566) & 15] as u64);
									v577 = eq64(v145, splat64(v575 as u64));
									v578 = bic_r(v566, v577);
									v579 = orr_r(v574, v578);
									v580 = any(&v579);
									if v580 {
										v587 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v566, v227, v145, v560, 0u32, v570);
										v588 = bsl_w(v566, v587, v449);
										v593 = v588;
										break 'b22;
									} else {
										v590 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v566, v571, v575, v560, 0u32, v570);
										v591 = bsl_w(v566, v590, v449);
										v593 = v591;
										break 'b22;
									}
								}
								v594 = bsl_w(v566, v593, v450);
								v597 = eq64(and_r(v594, splat64(1u64 as u64)), splat64(0u64 as u64));
								v598 = and_r(v566, v597);
								v600 = bsl_w(v598, cat_w(v570, R([vdupq_n_u32(0); 1])), v565);
								v601 = orr_r(v563, v598);
								v602 = bic_r(v566, v601);
								v603 = any(&v602);
								if v603 {
									v606 = lo::<1, 2>(shr64(v594, (2u64 as u32) % 64));
									v609 = cge_r(sub_r(v606, splat(1u32 as u32)), v531);
									v610 = and_r(v602, v609);
									v611 = bsl_w(v610, splat64(v564 as u64), v600);
									v612 = orr_r(v601, v610);
									v613 = bic_r(v602, v612);
									v614 = any(&v613);
									if v614 {
										v617 = sub_r(v531, v606);
										v620 = ne64(and_r(v594, splat64(2u64 as u64)), splat64(0u64 as u64));
										v621 = and_r(v613, v620);
										v622 = cat_w(v617, R([vdupq_n_u32(0); 1]));
										v623 = bsl_w(v621, v622, v611);
										v624 = orr_r(v612, v621);
										v625 = bic_r(v613, v624);
										v627 = ceq_r(v617, splat(0u32 as u32));
										v628 = and_r(v625, v627);
										v629 = bsl_w(v628, splat64(v564 as u64), v623);
										v630 = orr_r(v624, v628);
										v631 = bic_r(v625, v630);
										v634 = bsl_w(v631, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v622), v629);
										(v583, v584, v585) = (v634, v593, v594);
										break 'b21;
									} else {
										(v583, v584, v585) = (v611, v593, v594);
										break 'b21;
									}
								} else {
									(v583, v584, v585) = (v600, v593, v594);
									break 'b21;
								}
							} else {
								(v583, v584, v585) = (v565, v449, v450);
								break 'b21;
							}
						}
						(v637, v638, v639, v640, v641) = (v546, v583, v451, v452, v453);
						'l23: loop {
							'b32: {
								v642 = any(&v637);
								if v642 {
									v647 = 1u64.wrapping_shl(32u64 as u32);
									v650 = ne64(and_r(v638, splat64(v647 as u64)), splat64(0u64 as u64));
									v651 = and_r(v637, v650);
									v652 = any(&v651);
									if v652 {
										'b37: {
											v655 = lo::<1, 2>(v638);
											v657 = ceq_r(v655, splat(0u32 as u32));
											v658 = and_r(v651, v657);
											v659 = bsl_w(v658, splat64(v564 as u64), v639);
											v660 = bic_r(v651, v658);
											v661 = any(&v660);
											if v661 {
												'b38: {
													v664 = sub_r(v655, splat(1u32 as u32));
													v665 = (l64(v227)[first(&v660) & 15] as u64);
													v667 = eq64(v227, splat64(v665 as u64));
													v668 = bic_r(v660, v667);
													v669 = (l64(v145)[first(&v660) & 15] as u64);
													v671 = eq64(v145, splat64(v669 as u64));
													v672 = bic_r(v660, v671);
													v673 = orr_r(v668, v672);
													v674 = any(&v673);
													if v674 {
														v682 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v660, v227, v145, v560, 0u32, v664);
														v683 = bsl_w(v660, v682, v640);
														v688 = v683;
														break 'b38;
													} else {
														v685 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v660, v665, v669, v560, 0u32, v664);
														v686 = bsl_w(v660, v685, v640);
														v688 = v686;
														break 'b38;
													}
												}
												v689 = bsl_w(v660, v688, v641);
												v692 = eq64(and_r(v689, splat64(1u64 as u64)), splat64(0u64 as u64));
												v693 = and_r(v660, v692);
												v695 = bsl_w(v693, cat_w(v664, R([vdupq_n_u32(0); 1])), v659);
												v696 = orr_r(v658, v693);
												v697 = bic_r(v660, v696);
												v698 = any(&v697);
												if v698 {
													v701 = lo::<1, 2>(shr64(v689, (2u64 as u32) % 64));
													v704 = cge_r(sub_r(v701, splat(1u32 as u32)), v655);
													v705 = and_r(v697, v704);
													v706 = bsl_w(v705, splat64(v564 as u64), v695);
													v707 = orr_r(v696, v705);
													v708 = bic_r(v697, v707);
													v709 = any(&v708);
													if v709 {
														v712 = sub_r(v655, v701);
														v715 = ne64(and_r(v689, splat64(2u64 as u64)), splat64(0u64 as u64));
														v716 = and_r(v708, v715);
														v717 = cat_w(v712, R([vdupq_n_u32(0); 1]));
														v718 = bsl_w(v716, v717, v706);
														v719 = orr_r(v707, v716);
														v720 = bic_r(v708, v719);
														v722 = ceq_r(v712, splat(0u32 as u32));
														v723 = and_r(v720, v722);
														v724 = bsl_w(v723, splat64(v564 as u64), v718);
														v725 = orr_r(v719, v723);
														v726 = bic_r(v720, v725);
														v728 = bsl_w(v726, orr_r(splat64(v647 as u64), v717), v724);
														(v677, v678, v679) = (v728, v688, v689);
														break 'b37;
													} else {
														(v677, v678, v679) = (v706, v688, v689);
														break 'b37;
													}
												} else {
													(v677, v678, v679) = (v695, v688, v689);
													break 'b37;
												}
											} else {
												(v677, v678, v679) = (v659, v640, v641);
												break 'b37;
											}
										}
										v680 = bsl_w(v651, v677, v638);
										(v637, v638, v639, v640, v641) = (v651, v680, v677, v678, v679);
										continue 'l23;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v645 = bsl_r(v546, (lo::<1, 2>(v638)), v525);
							(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v645, v505, v506, v524, v523, v542, v583, v584, v585, v639, v640, v641);
							break 'b6;
						}
					} else {
						(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v525, v505, v506, v524, v523, v542, v448, v449, v450, v451, v452, v453);
						break 'b6;
					}
				} else {
					(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v525, v505, v506, v524, v523, v447, v448, v449, v450, v451, v452, v453);
					break 'b6;
				}
			} else {
				(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (splat(4294967295u32 as u32), v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453);
				break 'b6;
			}
		}
		v490 = v442.wrapping_mul(64u32);
		{ let v: R<1> = v478; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v490 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v496 = v442.wrapping_add(1u32);
		if ((v496 < 32u32)) {
			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453) = (v496, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489);
			continue 'l1;
		} else {
			(st.add(688) as *mut u32).write_unaligned(v58);
			(st.add(704) as *mut u64).write_unaligned(v94);
			(st.add(848) as *mut R<1>).write_unaligned(v150);
			(st.add(912) as *mut R<1>).write_unaligned(v155);
			(st.add(1104) as *mut u64).write_unaligned(v174);
			(st.add(1248) as *mut u32).write_unaligned(v228);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(732, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v58: u32;
	let mut v94: u64;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v174: u64;
	let mut v228: u32;
	let mut v32: u64;
	let mut v12: R<1>;
	let mut v93: R<1>;
	let mut v33: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v13: u64;
	let mut v31: u64;
	let mut v30: R<1>;
	let mut v734: u32;
	let mut v739: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: bool;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v1223: u32;
	let mut v773: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v802: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v777: R<2>;
	let mut v780: R<1>;
	let mut v783: R<2>;
	let mut v785: R<1>;
	let mut v786: u64;
	let mut v788: u32;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v822: u32;
	let mut v825: R<2>;
	let mut v828: R<1>;
	let mut v829: R<2>;
	let mut v830: R<1>;
	let mut v833: R<2>;
	let mut v837: R<2>;
	let mut v835: bool;
	let mut v838: R<1>;
	let mut v841: R<2>;
	let mut v843: u64;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: u64;
	let mut v851: R<2>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v855: u64;
	let mut v857: u32;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v1058: R<1>;
	let mut v1059: u64;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: u64;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v865: u64;
	let mut v866: u64;
	let mut v868: u32;
	let mut v871: R<2>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v876: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1081: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v877: R<1>;
	let mut v1082: R<2>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<2>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: bool;
	let mut v1130: bool;
	let mut v880: R<2>;
	let mut v882: bool;
	let mut v1094: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<2>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v1136: u64;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v884: u64;
	let mut v886: u32;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v1105: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<2>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1122: R<2>;
	let mut v1144: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1133: R<1>;
	let mut v894: u64;
	let mut v895: u64;
	let mut v897: u32;
	let mut v900: R<2>;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v905: R<2>;
	let mut v1153: R<1>;
	let mut v1154: u64;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: u64;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1220: R<1>;
	let mut v906: R<1>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1177: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1169: R<2>;
	let mut v909: R<2>;
	let mut v911: bool;
	let mut v1178: R<2>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1184: R<2>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: bool;
	let mut v913: u64;
	let mut v915: u32;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v1190: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: bool;
	let mut v923: u64;
	let mut v924: u64;
	let mut v926: u32;
	let mut v929: R<2>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v934: R<2>;
	let mut v1201: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<2>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1217: R<2>;
	let mut v935: R<1>;
	let mut v938: R<2>;
	let mut v940: bool;
	let mut v942: u64;
	let mut v944: u32;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v952: u64;
	let mut v953: u64;
	let mut v955: u32;
	let mut v958: R<2>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v964: R<1>;
	let mut v967: R<2>;
	let mut v969: bool;
	let mut v971: u64;
	let mut v973: u32;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v981: u64;
	let mut v982: u64;
	let mut v984: u32;
	let mut v987: R<2>;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v992: R<2>;
	let mut v993: R<1>;
	let mut v996: R<2>;
	let mut v998: bool;
	let mut v1000: u64;
	let mut v1002: u32;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v1010: u64;
	let mut v1011: u64;
	let mut v1013: u32;
	let mut v1016: R<2>;
	let mut v1017: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<2>;
	let mut v1022: R<1>;
	let mut v1025: R<2>;
	let mut v1027: bool;
	let mut v1029: u64;
	let mut v1031: u32;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v1039: u64;
	let mut v1040: u64;
	let mut v1042: u32;
	let mut v1045: R<2>;
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<2>;
	let mut v1051: R<1>;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	v32 = (cx.tg as u64).wrapping_add(8192);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v93 = iota(cx.lid0);
	v33 = 0u64;
	v45 = 0u64;
	v47 = 0u32;
	v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v31 = (cx.tg as u64).wrapping_add(0);
	v30 = R([vdupq_n_u32(0); 1]);
	v58 = (st.add(688) as *const u32).read_unaligned();
	v94 = (st.add(704) as *const u64).read_unaligned();
	v150 = (st.add(848) as *const R<1>).read_unaligned();
	v155 = (st.add(912) as *const R<1>).read_unaligned();
	v174 = (st.add(1104) as *const u64).read_unaligned();
	v228 = (st.add(1248) as *const u32).read_unaligned();
	'b3: {
		v734 = (if true { AtomicU32::from_ptr((v32.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v734 < 256u32)) {
			v739 = v734;
			break 'b3;
		} else {
			v739 = 256u32;
			break 'b3;
		}
	}
	(v741, v742, v743, v744, v745, v746, v747, v748, v749, v750, v751) = (v12, v93, splat64(v33 as u64), splat64(v33 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat64(v45 as u64), splat(v47 as u32));
	'l4: loop {
		'b9: {
			v752 = any(&v741);
			if v752 {
				v757 = clt_r(v742, splat(v739 as u32));
				v758 = and_r(v741, v757);
				v759 = any(&v758);
				if v759 {
					v765 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v758, v742), 4);
					v766 = R(core::array::from_fn(|r| vshlq_u32(v765.0[r], vdupq_n_s32(-5))));
					v767 = add_r(splat(v228 as u32), v766);
					(v770, v771, v772) = (v758, splat(v58 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v773 = any(&v770);
							if v773 {
								v796 = cgt_r(sub_r(v771, v772), splat(1u32 as u32));
								v797 = and_r(v770, v796);
								v798 = any(&v797);
								if v798 {
									v802 = R(core::array::from_fn(|r| vshlq_u32(add_r(v772, v771).0[r], vdupq_n_s32(-1))));
									v807 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v797, v802), 136);
									v808 = R(core::array::from_fn(|r| vshlq_u32(v807.0[r], vdupq_n_s32(-5))));
									v812 = cle_r(add_r(v808, mul_r(splat(2u32 as u32), v802)), v767);
									v813 = and_r(v797, v812);
									v814 = bic_r(v797, v812);
									v815 = bsl_r(v813, v802, v772);
									v816 = bsl_r(v814, v802, v771);
									(v770, v771, v772) = (v797, v816, v815);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v777 = add64(splat64(v13 as u64), mul64(cat_w(v772, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v780 = add_r(mul_r(and_r(v765, splat(31)), splat(64u32 as u32)), v766);
							v783 = add64(splat64(v31 as u64), mul64(cat_w(v780, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v785 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v758, v772), 136);
							v786 = (((v174 as u64)) as *const u64).read_unaligned();
							v788 = (((v786.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v790 = ceq_r(splat(v788 as u32), v785);
							v791 = and_r(v758, v790);
							v792 = any(&v791);
							if v792 {
								v819 = (((v94 as u64)) as *const u64).read_unaligned();
								v820 = (((v174 as u64)) as *const u64).read_unaligned();
								v822 = (((v820.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v825 = bsl_w(v791, splat64(v819.wrapping_sub(((v822 as u64))) as u64), v743);
								(v828, v829) = (v791, v825);
								break 'b18;
							} else {
								(v828, v829) = (v30, v743);
								break 'b18;
							}
						}
						'b21: {
							v830 = bic_r(v758, v828);
							if ((v788 == 0u32)) {
								v833 = bsl_w(v830, splat64(0u64 as u64), v829);
								v837 = v833;
								break 'b21;
							} else {
								v835 = any(&v830);
								if v835 {
									'b31: {
										v855 = (((v174 as u64)) as *const u64).read_unaligned();
										v857 = (((v855.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v859 = ceq_r(splat(v857 as u32), v785);
										v860 = and_r(v830, v859);
										v861 = any(&v860);
										if v861 {
											v865 = (((v94.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
											v866 = (((v174 as u64)) as *const u64).read_unaligned();
											v868 = (((v866.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v871 = bsl_w(v860, splat64(v865.wrapping_sub(((v868 as u64))) as u64), v829);
											v872 = orr_r(v828, v860);
											(v875, v876) = (v872, v871);
											break 'b31;
										} else {
											(v875, v876) = (v828, v829);
											break 'b31;
										}
									}
									v877 = bic_r(v830, v875);
									if ((v857 == 0u32)) {
										v880 = bsl_w(v877, splat64(0u64 as u64), v876);
										v837 = v880;
										break 'b21;
									} else {
										v882 = any(&v877);
										if v882 {
											'b53: {
												v884 = (((v174 as u64)) as *const u64).read_unaligned();
												v886 = (((v884.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v888 = ceq_r(splat(v886 as u32), v785);
												v889 = and_r(v877, v888);
												v890 = any(&v889);
												if v890 {
													v894 = (((v94.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
													v895 = (((v174 as u64)) as *const u64).read_unaligned();
													v897 = (((v895.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v900 = bsl_w(v889, splat64(v894.wrapping_sub(((v897 as u64))) as u64), v876);
													v901 = orr_r(v875, v889);
													(v904, v905) = (v901, v900);
													break 'b53;
												} else {
													(v904, v905) = (v875, v876);
													break 'b53;
												}
											}
											v906 = bic_r(v877, v904);
											if ((v886 == 0u32)) {
												v909 = bsl_w(v906, splat64(0u64 as u64), v905);
												v837 = v909;
												break 'b21;
											} else {
												v911 = any(&v906);
												if v911 {
													'b68: {
														v913 = (((v174 as u64)) as *const u64).read_unaligned();
														v915 = (((v913.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v917 = ceq_r(splat(v915 as u32), v785);
														v918 = and_r(v906, v917);
														v919 = any(&v918);
														if v919 {
															v923 = (((v94.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
															v924 = (((v174 as u64)) as *const u64).read_unaligned();
															v926 = (((v924.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v929 = bsl_w(v918, splat64(v923.wrapping_sub(((v926 as u64))) as u64), v905);
															v930 = orr_r(v904, v918);
															(v933, v934) = (v930, v929);
															break 'b68;
														} else {
															(v933, v934) = (v904, v905);
															break 'b68;
														}
													}
													v935 = bic_r(v906, v933);
													if ((v915 == 0u32)) {
														v938 = bsl_w(v935, splat64(0u64 as u64), v934);
														v837 = v938;
														break 'b21;
													} else {
														v940 = any(&v935);
														if v940 {
															'b75: {
																v942 = (((v174 as u64)) as *const u64).read_unaligned();
																v944 = (((v942.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v946 = ceq_r(splat(v944 as u32), v785);
																v947 = and_r(v935, v946);
																v948 = any(&v947);
																if v948 {
																	v952 = (((v94.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
																	v953 = (((v174 as u64)) as *const u64).read_unaligned();
																	v955 = (((v953.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v958 = bsl_w(v947, splat64(v952.wrapping_sub(((v955 as u64))) as u64), v934);
																	v959 = orr_r(v933, v947);
																	(v962, v963) = (v959, v958);
																	break 'b75;
																} else {
																	(v962, v963) = (v933, v934);
																	break 'b75;
																}
															}
															v964 = bic_r(v935, v962);
															if ((v944 == 0u32)) {
																v967 = bsl_w(v964, splat64(0u64 as u64), v963);
																v837 = v967;
																break 'b21;
															} else {
																v969 = any(&v964);
																if v969 {
																	'b82: {
																		v971 = (((v174 as u64)) as *const u64).read_unaligned();
																		v973 = (((v971.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v975 = ceq_r(splat(v973 as u32), v785);
																		v976 = and_r(v964, v975);
																		v977 = any(&v976);
																		if v977 {
																			v981 = (((v94.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
																			v982 = (((v174 as u64)) as *const u64).read_unaligned();
																			v984 = (((v982.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v987 = bsl_w(v976, splat64(v981.wrapping_sub(((v984 as u64))) as u64), v963);
																			v988 = orr_r(v962, v976);
																			(v991, v992) = (v988, v987);
																			break 'b82;
																		} else {
																			(v991, v992) = (v962, v963);
																			break 'b82;
																		}
																	}
																	v993 = bic_r(v964, v991);
																	if ((v973 == 0u32)) {
																		v996 = bsl_w(v993, splat64(0u64 as u64), v992);
																		v837 = v996;
																		break 'b21;
																	} else {
																		v998 = any(&v993);
																		if v998 {
																			'b89: {
																				v1000 = (((v174 as u64)) as *const u64).read_unaligned();
																				v1002 = (((v1000.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v1004 = ceq_r(splat(v1002 as u32), v785);
																				v1005 = and_r(v993, v1004);
																				v1006 = any(&v1005);
																				if v1006 {
																					v1010 = (((v94.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
																					v1011 = (((v174 as u64)) as *const u64).read_unaligned();
																					v1013 = (((v1011.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1016 = bsl_w(v1005, splat64(v1010.wrapping_sub(((v1013 as u64))) as u64), v992);
																					v1017 = orr_r(v991, v1005);
																					(v1020, v1021) = (v1017, v1016);
																					break 'b89;
																				} else {
																					(v1020, v1021) = (v991, v992);
																					break 'b89;
																				}
																			}
																			v1022 = bic_r(v993, v1020);
																			if ((v1002 == 0u32)) {
																				v1025 = bsl_w(v1022, splat64(0u64 as u64), v1021);
																				v837 = v1025;
																				break 'b21;
																			} else {
																				v1027 = any(&v1022);
																				if v1027 {
																					'b96: {
																						v1029 = (((v174 as u64)) as *const u64).read_unaligned();
																						v1031 = (((v1029.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1033 = ceq_r(splat(v1031 as u32), v785);
																						v1034 = and_r(v1022, v1033);
																						v1035 = any(&v1034);
																						if v1035 {
																							v1039 = (((v94.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
																							v1040 = (((v174 as u64)) as *const u64).read_unaligned();
																							v1042 = (((v1040.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1045 = bsl_w(v1034, splat64(v1039.wrapping_sub(((v1042 as u64))) as u64), v1021);
																							v1046 = orr_r(v1020, v1034);
																							(v1049, v1050) = (v1046, v1045);
																							break 'b96;
																						} else {
																							(v1049, v1050) = (v1020, v1021);
																							break 'b96;
																						}
																					}
																					v1051 = bic_r(v1022, v1049);
																					if ((v1031 == 0u32)) {
																						v1054 = bsl_w(v1051, splat64(0u64 as u64), v1050);
																						v837 = v1054;
																						break 'b21;
																					} else {
																						v1056 = bsl_w(v1051, splat64(0u64 as u64), v1050);
																						v837 = v1056;
																						break 'b21;
																					}
																				} else {
																					v837 = v1021;
																					break 'b21;
																				}
																			}
																		} else {
																			v837 = v992;
																			break 'b21;
																		}
																	}
																} else {
																	v837 = v963;
																	break 'b21;
																}
															}
														} else {
															v837 = v934;
															break 'b21;
														}
													}
												} else {
													v837 = v905;
													break 'b21;
												}
											}
										} else {
											v837 = v876;
											break 'b21;
										}
									}
								} else {
									v837 = v829;
									break 'b21;
								}
							}
						}
						'b30: {
							v838 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v758, v772), 136);
							v841 = bsl_w(v758, add64(v837, cat_w(v838, R([vdupq_n_u32(0); 1]))), v744);
							v843 = (((v94.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
							v844 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v758, v780), 4);
							v846 = and_r(v844, splat(((!2147483648u32)) as u32));
							v848 = ceq_r(v846, splat(0u32 as u32));
							v849 = and_r(v758, v848);
							v850 = (4294967295u32 as u64);
							v851 = bsl_w(v849, splat64(v850 as u64), v745);
							v852 = bic_r(v758, v849);
							v853 = any(&v852);
							if v853 {
								'b32: {
									v1058 = sub_r(v846, splat(1u32 as u32));
									v1059 = (l64(v841)[first(&v852) & 15] as u64);
									v1061 = eq64(v841, splat64(v1059 as u64));
									v1062 = bic_r(v852, v1061);
									v1063 = (l64(v777)[first(&v852) & 15] as u64);
									v1065 = eq64(v777, splat64(v1063 as u64));
									v1066 = bic_r(v852, v1065);
									v1067 = orr_r(v1062, v1066);
									v1068 = any(&v1067);
									if v1068 {
										v1075 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v852, v841, v777, v843, 0u32, v1058);
										v1076 = bsl_w(v852, v1075, v746);
										v1081 = v1076;
										break 'b32;
									} else {
										v1078 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v852, v1059, v1063, v843, 0u32, v1058);
										v1079 = bsl_w(v852, v1078, v746);
										v1081 = v1079;
										break 'b32;
									}
								}
								v1082 = bsl_w(v852, v1081, v747);
								v1085 = eq64(and_r(v1082, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1086 = and_r(v852, v1085);
								v1088 = bsl_w(v1086, cat_w(v1058, R([vdupq_n_u32(0); 1])), v851);
								v1089 = orr_r(v849, v1086);
								v1090 = bic_r(v852, v1089);
								v1091 = any(&v1090);
								if v1091 {
									v1094 = lo::<1, 2>(shr64(v1082, (2u64 as u32) % 64));
									v1097 = cge_r(sub_r(v1094, splat(1u32 as u32)), v846);
									v1098 = and_r(v1090, v1097);
									v1099 = bsl_w(v1098, splat64(v850 as u64), v1088);
									v1100 = orr_r(v1089, v1098);
									v1101 = bic_r(v1090, v1100);
									v1102 = any(&v1101);
									if v1102 {
										v1105 = sub_r(v846, v1094);
										v1108 = ne64(and_r(v1082, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1109 = and_r(v1101, v1108);
										v1110 = cat_w(v1105, R([vdupq_n_u32(0); 1]));
										v1111 = bsl_w(v1109, v1110, v1099);
										v1112 = orr_r(v1100, v1109);
										v1113 = bic_r(v1101, v1112);
										v1115 = ceq_r(v1105, splat(0u32 as u32));
										v1116 = and_r(v1113, v1115);
										v1117 = bsl_w(v1116, splat64(v850 as u64), v1111);
										v1118 = orr_r(v1112, v1116);
										v1119 = bic_r(v1113, v1118);
										v1122 = bsl_w(v1119, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1110), v1117);
										(v1071, v1072, v1073) = (v1122, v1081, v1082);
										break 'b30;
									} else {
										(v1071, v1072, v1073) = (v1099, v1081, v1082);
										break 'b30;
									}
								} else {
									(v1071, v1072, v1073) = (v1088, v1081, v1082);
									break 'b30;
								}
							} else {
								(v1071, v1072, v1073) = (v851, v746, v747);
								break 'b30;
							}
						}
						(v1125, v1126, v1127, v1128, v1129) = (v758, v1071, v748, v749, v750);
						'l33: loop {
							'b46: {
								v1130 = any(&v1125);
								if v1130 {
									v1136 = 1u64.wrapping_shl(32u64 as u32);
									v1139 = ne64(and_r(v1126, splat64(v1136 as u64)), splat64(0u64 as u64));
									v1140 = and_r(v1125, v1139);
									v1141 = any(&v1140);
									if v1141 {
										'b56: {
											v1144 = lo::<1, 2>(v1126);
											v1146 = ceq_r(v1144, splat(0u32 as u32));
											v1147 = and_r(v1140, v1146);
											v1148 = bsl_w(v1147, splat64(v850 as u64), v1127);
											v1149 = bic_r(v1140, v1147);
											v1150 = any(&v1149);
											if v1150 {
												'b59: {
													v1153 = sub_r(v1144, splat(1u32 as u32));
													v1154 = (l64(v841)[first(&v1149) & 15] as u64);
													v1156 = eq64(v841, splat64(v1154 as u64));
													v1157 = bic_r(v1149, v1156);
													v1158 = (l64(v777)[first(&v1149) & 15] as u64);
													v1160 = eq64(v777, splat64(v1158 as u64));
													v1161 = bic_r(v1149, v1160);
													v1162 = orr_r(v1157, v1161);
													v1163 = any(&v1162);
													if v1163 {
														v1171 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1149, v841, v777, v843, 0u32, v1153);
														v1172 = bsl_w(v1149, v1171, v1128);
														v1177 = v1172;
														break 'b59;
													} else {
														v1174 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1149, v1154, v1158, v843, 0u32, v1153);
														v1175 = bsl_w(v1149, v1174, v1128);
														v1177 = v1175;
														break 'b59;
													}
												}
												v1178 = bsl_w(v1149, v1177, v1129);
												v1181 = eq64(and_r(v1178, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1182 = and_r(v1149, v1181);
												v1184 = bsl_w(v1182, cat_w(v1153, R([vdupq_n_u32(0); 1])), v1148);
												v1185 = orr_r(v1147, v1182);
												v1186 = bic_r(v1149, v1185);
												v1187 = any(&v1186);
												if v1187 {
													v1190 = lo::<1, 2>(shr64(v1178, (2u64 as u32) % 64));
													v1193 = cge_r(sub_r(v1190, splat(1u32 as u32)), v1144);
													v1194 = and_r(v1186, v1193);
													v1195 = bsl_w(v1194, splat64(v850 as u64), v1184);
													v1196 = orr_r(v1185, v1194);
													v1197 = bic_r(v1186, v1196);
													v1198 = any(&v1197);
													if v1198 {
														v1201 = sub_r(v1144, v1190);
														v1204 = ne64(and_r(v1178, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1205 = and_r(v1197, v1204);
														v1206 = cat_w(v1201, R([vdupq_n_u32(0); 1]));
														v1207 = bsl_w(v1205, v1206, v1195);
														v1208 = orr_r(v1196, v1205);
														v1209 = bic_r(v1197, v1208);
														v1211 = ceq_r(v1201, splat(0u32 as u32));
														v1212 = and_r(v1209, v1211);
														v1213 = bsl_w(v1212, splat64(v850 as u64), v1207);
														v1214 = orr_r(v1208, v1212);
														v1215 = bic_r(v1209, v1214);
														v1217 = bsl_w(v1215, orr_r(splat64(v1136 as u64), v1206), v1213);
														(v1166, v1167, v1168) = (v1217, v1177, v1178);
														break 'b56;
													} else {
														(v1166, v1167, v1168) = (v1195, v1177, v1178);
														break 'b56;
													}
												} else {
													(v1166, v1167, v1168) = (v1184, v1177, v1178);
													break 'b56;
												}
											} else {
												(v1166, v1167, v1168) = (v1148, v1128, v1129);
												break 'b56;
											}
										}
										v1169 = bsl_w(v1140, v1166, v1126);
										(v1125, v1126, v1127, v1128, v1129) = (v1140, v1169, v1166, v1167, v1168);
										continue 'l33;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							v1133 = bsl_r(v758, (lo::<1, 2>(v1126)), v751);
							{ let i = words1(v780); stj_u32(v758, v1133, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v759 {
								v1220 = add_r(v742, splat(64u32 as u32));
								(v741, v742, v743, v744, v745, v746, v747, v748, v749, v750, v751) = (v758, v1220, v837, v841, v1071, v1072, v1073, v1127, v1128, v1129, v1133);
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
		(st.add(848) as *mut R<1>).write_unaligned(v150);
		(st.add(912) as *mut R<1>).write_unaligned(v155);
		(st.add(1248) as *mut u32).write_unaligned(v228);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(754, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v228: u32;
	let mut v1223: u32;
	v150 = (st.add(848) as *const R<1>).read_unaligned();
	v155 = (st.add(912) as *const R<1>).read_unaligned();
	v228 = (st.add(1248) as *const u32).read_unaligned();
	v1223 = 0u32;
	(st.add(848) as *mut R<1>).write_unaligned(v150);
	(st.add(912) as *mut R<1>).write_unaligned(v155);
	(st.add(1248) as *mut u32).write_unaligned(v228);
	(st.add(1264) as *mut u32).write_unaligned(v1223);
	return 4;
}

/// `label_parents`'s region 4 (Join(216)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v228: u32;
	let mut v1223: u32;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v12: R<1>;
	let mut v1225: u32;
	let mut v1226: u32;
	let mut v1230: R<2>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v1241: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1260: R<1>;
	let mut v1264: u32;
	let mut v1269: u32;
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v150 = (st.add(848) as *const R<1>).read_unaligned();
	v155 = (st.add(912) as *const R<1>).read_unaligned();
	v228 = (st.add(1248) as *const u32).read_unaligned();
	v1223 = (st.add(1264) as *const u32).read_unaligned();
	v1225 = 0u32;
	'l1: loop {
		'b6: {
			v1226 = v1225.wrapping_mul(64u32);
			v1230 = add64(splat64(v31 as u64), mul64(cat_w(add_r(splat(v1226 as u32), v93), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1231 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1226 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1232 = ceq_r(v1231, splat(4294967295u32 as u32));
			v1236 = orr_r(v1232, ceq_r(and_r(v1231, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1237 = bic_r(v12, v1236);
			v1238 = any(&v1237);
			if v1238 {
				v1241 = and_r(v1231, splat(((!2147483648u32)) as u32));
				v1243 = add_r(v150, R(core::array::from_fn(|r| vshlq_u32(v1241.0[r], vdupq_n_s32(-5)))));
				v1244 = cge_r(v1243, splat(v228 as u32));
				v1248 = and_r(v1244, clt_r(v1243, splat(v228.wrapping_add(64u32) as u32)));
				v1249 = and_r(v1237, v1248);
				v1250 = any(&v1249);
				if v1250 {
					v1254 = mul_r(and_r(v1241, splat(31)), splat(64u32 as u32));
					v1256 = add_r(v1254, sub_r(v1243, splat(v228 as u32)));
					v1260 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1249, v1256), 4);
					{ let v: R<1> = bsl_r(v1249, v1260, v1231); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v31 as u64)).wrapping_add((v1226 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1264 = v1225.wrapping_add(1u32);
		if ((v1264 < 32u32)) {
			v1225 = v1264;
			continue 'l1;
		} else {
			(st.add(848) as *mut R<1>).write_unaligned(v150);
			(st.add(912) as *mut R<1>).write_unaligned(v155);
			(st.add(1248) as *mut u32).write_unaligned(v228);
			(st.add(1264) as *mut u32).write_unaligned(v1223);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1268, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v228: u32;
	let mut v1223: u32;
	let mut v12: R<1>;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v93: R<1>;
	let mut v31: u64;
	let mut v1269: u32;
	let mut v1273: R<1>;
	let mut v1274: bool;
	let mut v1278: u32;
	let mut v1280: R<1>;
	let mut v1283: R<2>;
	let mut v1284: u32;
	let mut v1285: R<1>;
	let mut v1289: R<1>;
	let mut v1294: u32;
	v12 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v93 = iota(cx.lid0);
	v31 = (cx.tg as u64).wrapping_add(0);
	v150 = (st.add(848) as *const R<1>).read_unaligned();
	v155 = (st.add(912) as *const R<1>).read_unaligned();
	v228 = (st.add(1248) as *const u32).read_unaligned();
	v1223 = (st.add(1264) as *const u32).read_unaligned();
	v1269 = v1223.wrapping_add(1u32);
	if ((v1269 < 3u32)) {
		v1223 = v1269;
		(st.add(848) as *mut R<1>).write_unaligned(v150);
		(st.add(912) as *mut R<1>).write_unaligned(v155);
		(st.add(1248) as *mut u32).write_unaligned(v228);
		(st.add(1264) as *mut u32).write_unaligned(v1223);
		return 4;
	} else {
		v1273 = v155;
		v1274 = any(&v1273);
		if v1274 {
			if v1274 {
				v1278 = 0u32;
				'l7: loop {
					v1280 = add_r(mul_r(v91, splat(32u32 as u32)), splat(v1278 as u32));
					v1283 = add64(splat64(v14 as u64), mul64(cat_w(v1280, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1284 = v1278.wrapping_mul(64u32);
					v1285 = add_r(splat(v1284 as u32), v93);
					v1289 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v1273, v1285), 4);
					{ let i = words1(v1280); stj_u32(v1273, v1289, |j| ((0u64.wrapping_add((v14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1274 {
						v1294 = v1278.wrapping_add(1u32);
						if v1274 {
							if ((v1294 < 32u32)) {
								v1278 = v1294;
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
