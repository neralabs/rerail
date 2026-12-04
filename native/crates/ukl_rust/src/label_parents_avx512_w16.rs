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
	let mut v26: u64;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v107: R<1>;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v129: R<1>;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: R<1>;
	let mut v182: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v276: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v320: R<1>;
	let mut v318: R<1>;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v337: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v360: R<2>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
		v38 = 4u32.wrapping_mul(a3);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v38 as u32) % 32) as i32))))), splat(15u32 as u32));
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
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
				v64 = sub_r(v62, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = splat(16u32 as u32);
					break 'b8;
				} else {
					v107 = lda_u32(add64(a1, splat64((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v10);
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, v109));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = cge_r(v40, splat(8u32 as u32));
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = bsl_w(v76, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v40, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64));
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), v40);
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(a0, add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
		v95 = and_r(v92, v82);
		v97 = eq64(v95, v82);
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = splat(16u32 as u32);
					break 'b12;
				} else {
					v129 = lda_u32(add64(a1, splat64((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = splat(16u32 as u32);
					break 'b15;
				} else {
					v142 = lda_u32(add64(a1, splat64((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = cat_w(v144, R([vdupq_n_u32(0); 1]));
				v148 = add64(v146, cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = lda_u32(add64(a0, v148), v98);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<1, 2>(and_r(v156, splat64(v158 as u64)));
				v163 = add64(v146, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = lda_u32(add64(a0, v163), v98);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 1]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<1, 2>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = splat(16u32 as u32);
					break 'b24;
				} else {
					v182 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v184, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = cat_w(v131, R([vdupq_n_u32(0); 1]));
						v208 = add64(v206, cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = lda_u16(add64(a0, v208), v196);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 1]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = cat_w(v131, R([vdupq_n_u32(0); 1]));
				v220 = add64(v218, cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = lda_u16(add64(a0, v220), v98);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 1]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v276 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v270, v173, v267), R([vdupq_n_u32(0); 1])))), v263);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<1, 2>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = splat(16u32 as u32);
						break 'b48;
					} else {
						v318 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v98);
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v322 = (v114.wrapping_add(16u32) & 31u32);
					v324 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v322 as u32) % 32) as i32))))), splat(15u32 as u32));
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v333 = add64(v218, cat_w(bsl_r(v330, v173, v327), R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v364 = lda_u16(add64(a0, v333), v98);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 1]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<1, 2>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, v324));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v351 = lda_u64(add64(a0, add64(v218, cat_w(bsl_r(v345, v173, v342), R([vdupq_n_u32(0); 1])))), v98);
				v353 = cge_r(v324, splat(8u32 as u32));
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v324, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b2_clif_f16_get(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v73: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v111: R<1>;
	let mut v131: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v144: u32;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: bool;
	let mut v184: u32;
	let mut v182: u32;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v220: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v227: R<1>;
	let mut v237: R<2>;
	let mut v250: R<1>;
	let mut v251: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v246: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v320: u32;
	let mut v318: u32;
	let mut v324: u32;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v337: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v360: R<2>;
	'b3: {
		v10 = k;
		v26 = 0u64;
		v37 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v37.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v41 = 1u32.wrapping_add(a3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32)))));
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
				v64 = sub_r(splat(v62 as u32), R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v66 = clt_r(v64, splat(1024u32 as u32));
				v67 = bic_r(v10, v66);
				v68 = bsl_r(v67, splat(1024u32 as u32), v64);
				v70 = 20u32.wrapping_add(4u32.wrapping_mul(v41));
				if ((v70 == 12u32)) {
					v109 = 16u32;
					break 'b8;
				} else {
					v107 = (((a1.wrapping_add((((v70.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = v107;
					break 'b8;
				}
			}
			v111 = add_r(v54, mul_r(v68, splat(v109 as u32)));
			v73 = v111;
			break 'b3;
		}
	}
	'b11: {
		v75 = splat(if ((v40 >= 8u32)) { u32::MAX } else { 0 });
		v76 = bic_r(v10, v75);
		v77 = (!0u64);
		v82 = if any(&v76) { 1u64.wrapping_shl(((v40.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) } else { v77 };
		v84 = mul_r(and_r(a4, splat(1023u32 as u32)), splat(v40 as u32));
		v85 = cat_w(v73, R([vdupq_n_u32(0); 1]));
		v92 = lda_u64(add64(splat64(a0 as u64), add64(v85, cat_w(v84, R([vdupq_n_u32(0); 1])))), v10);
		v95 = and_r(v92, splat64(v82 as u64));
		v97 = eq64(v95, splat64(v82 as u64));
		v98 = and_r(v10, v97);
		v99 = bic_r(v10, v97);
		v100 = any(&v98);
		if v100 {
			'b12: {
				v114 = 4u32.wrapping_mul(a3.wrapping_add(1u32));
				v115 = 44u32.wrapping_add(v114);
				v116 = (v115 == 12u32);
				v118 = v116;
				if v118 {
					v131 = 16u32;
					break 'b12;
				} else {
					v129 = (((a1.wrapping_add((((v115.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = v129;
					break 'b12;
				}
			}
			'b15: {
				v132 = 60u32.wrapping_add(v114);
				v133 = (v132 == 12u32);
				v135 = v133;
				if v135 {
					v144 = 16u32;
					break 'b15;
				} else {
					v142 = (((a1.wrapping_add((((v132.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v144 = v142;
					break 'b15;
				}
			}
			'b18: {
				v145 = mul_r(v42, splat(4u32 as u32));
				v146 = (v144 as u64);
				v148 = add64(splat64(v146 as u64), cat_w(v145, R([vdupq_n_u32(0); 1])));
				if v100 {
					v152 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v145), 1);
					v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
					v156 = v153;
					break 'b18;
				} else {
					v156 = splat64(v26 as u64);
					break 'b18;
				}
			}
			'b21: {
				v158 = 1u64.wrapping_shl(32u64 as u32).wrapping_sub(1u64);
				v160 = lo::<1, 2>(and_r(v156, splat64(v158 as u64)));
				v161 = add_r(v145, splat(4u32 as u32));
				v163 = add64(splat64(v146 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
				if v100 {
					v167 = ld_u32((0u64.wrapping_add((v146 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v161), 1);
					v168 = cat_w(v167, R([vdupq_n_u32(0); 1]));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat64(v26 as u64);
					break 'b21;
				}
			}
			'b24: {
				v173 = lo::<1, 2>(and_r(v171, splat64(v158 as u64)));
				v175 = false;
				if v175 {
					v184 = 16u32;
					break 'b24;
				} else {
					v182 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v184 = v182;
					break 'b24;
				}
			}
			'b29: {
				v187 = sub_r(splat(v184.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v145);
				v189 = clt_r(splat(4u32 as u32), v187);
				v190 = bic_r(v98, v189);
				v191 = bsl_r(v190, v187, splat(4u32 as u32));
				v193 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v195 = ceq_r(v193, splat(0u32 as u32));
				v196 = bic_r(v98, v195);
				v197 = any(&v196);
				if v197 {
					'b32: {
						v201 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v193, splat(1u32 as u32))));
						v203 = clt_r(v201, v173);
						v204 = bic_r(v196, v203);
						v205 = bsl_r(v204, v173, v201);
						v206 = (v131 as u64);
						v208 = add64(splat64(v206 as u64), cat_w(v205, R([vdupq_n_u32(0); 1])));
						if v197 {
							if v197 {
								v231 = ld_u16((0u64.wrapping_add((v206 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v196, v205), 1);
								v232 = cat_w(v231, R([vdupq_n_u32(0); 1]));
								v224 = v232;
								break 'b32;
							} else {
								v224 = splat64(v26 as u64);
								break 'b32;
							}
						} else {
							v224 = splat64(v26 as u64);
							break 'b32;
						}
					}
					v227 = bsl_r(v196, (lo::<1, 2>(and_r(v224, splat64(65535u64 as u64)))), splat(0u32 as u32));
					v211 = v227;
					break 'b29;
				} else {
					v211 = splat(0u32 as u32);
					break 'b29;
				}
			}
			'b37: {
				v213 = add_r(v160, mul_r(splat(2u32 as u32), v193));
				v215 = clt_r(v213, v173);
				v216 = bic_r(v98, v215);
				v217 = bsl_r(v216, v173, v213);
				v218 = (v131 as u64);
				v220 = add64(splat64(v218 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
				if v100 {
					if v100 {
						v250 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v217), 1);
						v251 = cat_w(v250, R([vdupq_n_u32(0); 1]));
						v237 = v251;
						break 'b37;
					} else {
						v237 = splat64(v26 as u64);
						break 'b37;
					}
				} else {
					v237 = splat64(v26 as u64);
					break 'b37;
				}
			}
			v239 = lo::<1, 2>(and_r(v237, splat64(65535u64 as u64)));
			v241 = add_r(v160, mul_r(splat(2u32 as u32), v191));
			v242 = and_r(a4, splat(255u32 as u32));
			v243 = (9259542123273814144u64 as u64);
			v246 = mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v254, v255, v256) = (v98, v211, v211);
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v262 = clt_r(v255, v239);
						v263 = and_r(v254, v262);
						v264 = any(&v263);
						if v264 {
							v267 = add_r(v241, v255);
							v269 = clt_r(v267, v173);
							v270 = bic_r(v263, v269);
							v271 = bsl_r(v270, v173, v267);
							v276 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v263, v271), 1);
							v277 = (v243 as u64);
							v278 = orr_r(v276, splat64(v277 as u64));
							v279 = v246;
							v282 = sub64(v278, and_r(v279, splat64(((!v277)) as u64)));
							v284 = and_r(mvn_r(v276), v279);
							v286 = mvn_r(eor_r(v276, v279));
							v290 = and_r(splat64(v277 as u64), orr_r(v284, and_r(v286, mvn_r(v282))));
							v291 = sub_r(v239, v255);
							v293 = cge_r(v291, splat(8u32 as u32));
							v294 = bic_r(v263, v293);
							v302 = bsl_w(v294, and_r(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v291), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v290);
							v303 = { let w0 = l64(v302); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v306 = bsl_r(v263, add_r(v256, (lo::<1, 2>(v303))), v256);
							if v264 {
								v310 = bsl_r(v263, add_r(v255, splat(8u32 as u32)), v255);
								(v254, v255, v256) = (v263, v310, v306);
								continue 'l38;
							} else {
								v259 = v306;
								break 'b43;
							}
						} else {
							v259 = v256;
							break 'b43;
						}
					} else {
						v259 = v256;
						break 'b43;
					}
				}
				'b48: {
					if v175 {
						v320 = 16u32;
						break 'b48;
					} else {
						v318 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v320 = v318;
						break 'b48;
					}
				}
				'b53: {
					v324 = (v320.wrapping_shr(((v114.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
					v327 = add_r(v160, mul_r(splat(2u32 as u32), sub_r(v191, splat(1u32 as u32))));
					v329 = clt_r(v327, v173);
					v330 = bic_r(v98, v329);
					v331 = bsl_r(v330, v173, v327);
					v333 = add64(splat64(v218 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
					if v100 {
						if v100 {
							v364 = ld_u16((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v331), 1);
							v365 = cat_w(v364, R([vdupq_n_u32(0); 1]));
							v337 = v365;
							break 'b53;
						} else {
							v337 = splat64(v26 as u64);
							break 'b53;
						}
					} else {
						v337 = splat64(v26 as u64);
						break 'b53;
					}
				}
				v340 = add_r(v241, (lo::<1, 2>(and_r(v337, splat64(65535u64 as u64)))));
				v342 = add_r(v340, mul_r(v259, splat(v324 as u32)));
				v344 = clt_r(v342, v173);
				v345 = bic_r(v98, v344);
				v346 = bsl_r(v345, v173, v342);
				v351 = ld_u64((0u64.wrapping_add((v218 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v98, v346), 1);
				v353 = splat(if ((v324 >= 8u32)) { u32::MAX } else { 0 });
				v354 = bic_r(v98, v353);
				v360 = and_r(v351, bsl_w(v354, splat64(1u64.wrapping_shl(((v324.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64) as u64), splat64(v77 as u64)));
				v121 = v360;
				break 'b11;
			}
		} else {
			v121 = splat64(v26 as u64);
			break 'b11;
		}
	}
	return bsl_w(v99, v95, v121);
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
	let mut v45: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: u64;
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
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: u64;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v79: u32;
	let mut v84: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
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
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: u64;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v233: R<1>;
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
		v45 = 0u64;
		v56 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v92 = fla(cx.fp as u64 + 12032, 80);
	v93 = (cx.fp as u64 + 29440);
	(((v93 as u64)) as *mut u64).write_unaligned(v17);
	v95 = (cx.fp as u64 + 29448);
	(((v95 as u64)) as *mut u64).write_unaligned(v18);
	v97 = (cx.fp as u64 + 29456);
	(((v97 as u64)) as *mut u64).write_unaligned(v19);
	v99 = (cx.fp as u64 + 29464);
	(((v99 as u64)) as *mut u64).write_unaligned(v20);
	v101 = (cx.fp as u64 + 29472);
	(((v101 as u64)) as *mut u64).write_unaligned(v21);
	v103 = (cx.fp as u64 + 29480);
	(((v103 as u64)) as *mut u64).write_unaligned(v22);
	v105 = (cx.fp as u64 + 29488);
	(((v105 as u64)) as *mut u64).write_unaligned(v23);
	v107 = (cx.fp as u64 + 29496);
	(((v107 as u64)) as *mut u64).write_unaligned(v24);
	v109 = (cx.fp as u64 + 29504);
	(((v109 as u64)) as *mut u64).write_unaligned(v25);
	v111 = (cx.fp as u64 + 31744);
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v111 as u64) as *mut u8, 72); }
	v113 = (cx.fp as u64 + 17152);
	{ let f = [(v111 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 27136);
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = fla(cx.fp as u64 + 29952, 80);
	cpy(at((cx.fp as u64 + 29952), iota(0), 80), [(v115 as u64); 16], &v13, 72);
	v119 = fla(cx.fp as u64 + 30024, 80);
	v122 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words1(iota(0)); stj_u64(v13, splat64(v14.wrapping_add(((((v122 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 32768, 80);
	cpy(at((cx.fp as u64 + 32768), iota(0), 80), at((cx.fp as u64 + 29952), iota(0), 80), &v13, 80);
	v130 = fla(cx.fp as u64 + 14592, 80);
	cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 32768), iota(0), 80), &v13, 80);
	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v13, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v137, v138, v139) = (v13, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v140 = any(&v137);
				if v140 {
					v185 = cgt_r(sub_r(v138, v139), splat(1u32 as u32));
					v186 = and_r(v137, v185);
					v187 = any(&v186);
					if v187 {
						v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v138).0[r], vdupq_n_s32(-1))));
						v196 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v186, v191), 136);
						v197 = R(core::array::from_fn(|r| vshlq_u32(v196.0[r], vdupq_n_s32(-5))));
						v201 = cle_r(add_r(v197, mul_r(splat(2u32 as u32), v191)), v89);
						v202 = and_r(v186, v201);
						v203 = bic_r(v186, v201);
						v204 = bsl_r(v202, v191, v139);
						v205 = bsl_r(v203, v191, v138);
						(v137, v138, v139) = (v186, v205, v204);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = add64(splat64(v14 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v146 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v13, v139), 136);
				v147 = R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-5))));
				v149 = add_r(v147, mul_r(splat(2u32 as u32), v139));
				v151 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v13, v139), 136);
				v152 = sub_r(v89, v149);
				v153 = cge_r(v89, v149);
				v154 = clt_r(v89, splat(v58 as u32));
				v155 = and_r(v153, v154);
				v156 = mul_r(v152, splat(32u32 as u32));
				v160 = ceq_r(and_r(v155, clt_r(v156, v151)), R([vdupq_n_u32(0); 1]));
				v161 = bic_r(v13, v160);
				v164 = cle_r(add_r(v156, splat(32u32 as u32)), v151);
				v165 = bic_r(v161, v164);
				v170 = bsl_r(v161, bsl_r(v165, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v151, v156).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v172 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v13, v139), 136);
				v173 = add64(v92, splat64(64u64 as u64));
				v174 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v175 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v177 = (((v175.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ceq_r(splat(v177 as u32), v172);
				v180 = and_r(v13, v179);
				v181 = any(&v180);
				if v181 {
					v208 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v209 = (((cx.fp as u64 + 12032).wrapping_add(first(&v180) as u64 * 80)) as *const u64).read_unaligned();
					v210 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v211 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v180) as u64 * 80)) as *const u64).read_unaligned();
					v213 = (((v211.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v215 = v209.wrapping_sub(((v213 as u64)));
					(v218, v219) = (v180, v215);
					break 'b20;
				} else {
					(v218, v219) = (v31, v45);
					break 'b20;
				}
			}
			'b23: {
				v220 = bic_r(v13, v218);
				if ((v177 == 0u32)) {
					v223 = bsl_w(v220, splat64(0u64 as u64), splat64(v219 as u64));
					v227 = v223;
					break 'b23;
				} else {
					v225 = any(&v220);
					if v225 {
						'b31: {
							v237 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v238 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v220) as u64 * 80)) as *const u64).read_unaligned();
							v240 = (((v238.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v242 = ceq_r(splat(v240 as u32), v172);
							v243 = and_r(v220, v242);
							v244 = any(&v243);
							if v244 {
								v248 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v249 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v250 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v251 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v243) as u64 * 80)) as *const u64).read_unaligned();
								v253 = (((v251.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v256 = bsl_w(v243, splat64(v249.wrapping_sub(((v253 as u64))) as u64), splat64(v219 as u64));
								v257 = orr_r(v218, v243);
								(v260, v261) = (v257, v256);
								break 'b31;
							} else {
								(v260, v261) = (v218, splat64(v219 as u64));
								break 'b31;
							}
						}
						v262 = bic_r(v220, v260);
						if ((v240 == 0u32)) {
							v265 = bsl_w(v262, splat64(0u64 as u64), v261);
							v227 = v265;
							break 'b23;
						} else {
							v267 = any(&v262);
							if v267 {
								'b38: {
									v269 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v270 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v262) as u64 * 80)) as *const u64).read_unaligned();
									v272 = (((v270.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v274 = ceq_r(splat(v272 as u32), v172);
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
									v227 = v297;
									break 'b23;
								} else {
									v299 = any(&v294);
									if v299 {
										'b45: {
											v301 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v302 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v294) as u64 * 80)) as *const u64).read_unaligned();
											v304 = (((v302.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v306 = ceq_r(splat(v304 as u32), v172);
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
											v227 = v329;
											break 'b23;
										} else {
											v331 = any(&v326);
											if v331 {
												'b52: {
													v333 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v334 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v326) as u64 * 80)) as *const u64).read_unaligned();
													v336 = (((v334.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v338 = ceq_r(splat(v336 as u32), v172);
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
													v227 = v361;
													break 'b23;
												} else {
													v363 = any(&v358);
													if v363 {
														'b59: {
															v365 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v366 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v358) as u64 * 80)) as *const u64).read_unaligned();
															v368 = (((v366.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v370 = ceq_r(splat(v368 as u32), v172);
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
															v227 = v393;
															break 'b23;
														} else {
															v395 = any(&v390);
															if v395 {
																'b66: {
																	v397 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v398 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v390) as u64 * 80)) as *const u64).read_unaligned();
																	v400 = (((v398.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v402 = ceq_r(splat(v400 as u32), v172);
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
																	v227 = v425;
																	break 'b23;
																} else {
																	v427 = any(&v422);
																	if v427 {
																		'b73: {
																			v429 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v430 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v422) as u64 * 80)) as *const u64).read_unaligned();
																			v432 = (((v430.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v434 = ceq_r(splat(v432 as u32), v172);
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
																			v227 = v457;
																			break 'b23;
																		} else {
																			v459 = bsl_w(v454, splat64(0u64 as u64), v453);
																			v227 = v459;
																			break 'b23;
																		}
																	} else {
																		v227 = v421;
																		break 'b23;
																	}
																}
															} else {
																v227 = v389;
																break 'b23;
															}
														}
													} else {
														v227 = v357;
														break 'b23;
													}
												}
											} else {
												v227 = v325;
												break 'b23;
											}
										}
									} else {
										v227 = v293;
										break 'b23;
									}
								}
							} else {
								v227 = v261;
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
				v228 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v13, v139), 136);
				v230 = add64(v227, cat_w(v228, R([vdupq_n_u32(0); 1])));
				v231 = v90.wrapping_mul(64u32);
				v233 = ceq_r(v91, splat(0u32 as u32));
				v234 = and_r(v13, v233);
				v235 = any(&v234);
				if v235 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v234); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v13);
			(st.add(80) as *mut u32).write_unaligned(v56);
			(st.add(96) as *mut R<2>).write_unaligned(v92);
			(st.add(224) as *mut R<2>).write_unaligned(v144);
			(st.add(352) as *mut R<1>).write_unaligned(v149);
			(st.add(416) as *mut R<1>).write_unaligned(v154);
			(st.add(480) as *mut R<1>).write_unaligned(v156);
			(st.add(544) as *mut R<1>).write_unaligned(v170);
			(st.add(608) as *mut R<2>).write_unaligned(v173);
			(st.add(736) as *mut R<2>).write_unaligned(v230);
			(st.add(864) as *mut u32).write_unaligned(v231);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(465, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v92: R<2>;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v467: u32;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v486: R<1>;
	let mut v487: u64;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v508: R<2>;
	let mut v512: R<2>;
	let mut v510: R<2>;
	let mut v500: u32;
	let mut v506: bool;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v716: u32;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v480: u32;
	let mut v553: R<2>;
	let mut v559: bool;
	let mut v561: R<2>;
	let mut v562: u64;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: u64;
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
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v584: R<2>;
	let mut v588: R<2>;
	let mut v586: R<2>;
	let mut v633: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v638: u64;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<2>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v636: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v628: R<2>;
	let mut v654: R<1>;
	let mut v655: u64;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: u64;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v667: R<2>;
	let mut v670: R<2>;
	let mut v674: R<2>;
	let mut v672: R<2>;
	let mut v668: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<2>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v713: R<2>;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v33 = (cx.tg as u64 + 8192);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const R<2>).read_unaligned();
	v144 = (st.add(224) as *const R<2>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v156 = (st.add(480) as *const R<1>).read_unaligned();
	v170 = (st.add(544) as *const R<1>).read_unaligned();
	v173 = (st.add(608) as *const R<2>).read_unaligned();
	v230 = (st.add(736) as *const R<2>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	let h484 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	v467 = 0u32;
	'l1: loop {
		'b6: {
			v468 = add_r(v156, splat(v467 as u32));
			v471 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((v467 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v474 = and_r(v471, cgt_r(v468, splat(0u32 as u32)));
			v475 = and_r(v13, v474);
			v476 = any(&v475);
			if v476 {
				'b7: {
					v483 = add64(v92, splat64(72u64 as u64));
					v484 = h484;
					v485 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v475) as u64 * 80)) as *const u64).read_unaligned();
					v486 = sub_r(v468, splat(1u32 as u32));
					v487 = (l64(v230)[first(&v475)] as u64);
					v489 = eq64(v230, splat64(v487 as u64));
					v490 = bic_r(v475, v489);
					v491 = (l64(v144)[first(&v475)] as u64);
					v493 = eq64(v144, splat64(v491 as u64));
					v494 = bic_r(v475, v493);
					v495 = orr_r(v490, v494);
					v496 = any(&v495);
					if v496 {
						v508 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v475, v230, v144, v485, 0u32, v486);
						v512 = v508;
						break 'b7;
					} else {
						v510 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v475, v487, v491, v485, 0u32, v486);
						v512 = v510;
						break 'b7;
					}
				}
				v513 = lo::<1, 2>(v512);
				v516 = ceq_r(and_r(v513, splat(1u32 as u32)), splat(0u32 as u32));
				v517 = bic_r(v475, v516);
				v520 = cne_r(and_r(v513, splat(2u32 as u32)), splat(0u32 as u32));
				v521 = bic_r(v517, v520);
				v523 = sub_r(v468, R(core::array::from_fn(|r| vshlq_u32(v513.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v527 = bsl_r(v475, bsl_r(v517, bsl_r(v521, orr_r(splat(2147483648u32 as u32), v523), v523), v486), splat(4294967295u32 as u32));
				v529 = cne_r(and_r(v527, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v530 = v529;
				v531 = and_r(v475, v530);
				v533 = and_r(v527, splat(((!2147483648u32)) as u32));
				v538 = and_r(v529, clt_r(add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-5))))), splat(v231 as u32)));
				v539 = and_r(v475, v538);
				v540 = any(&v539);
				if v540 {
					'b19: {
						v543 = { let b = bits(&v539); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v545 = clt_r(v543, splat(256u32 as u32));
						v546 = and_r(v539, v545);
						v547 = bic_r(v539, v545);
						v548 = any(&v546);
						if v548 {
							v553 = add64(splat64(v33 as u64), mul64(cat_w(v543, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v543); stj_u32(v546, add_r(mul_r(v91, splat(32u32 as u32)), splat(v467 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v559 = any(&v547);
					if v559 {
						'b26: {
							v561 = h484;
							v562 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v547) as u64 * 80)) as *const u64).read_unaligned();
							v564 = ceq_r(v533, splat(0u32 as u32));
							v565 = and_r(v547, v564);
							v566 = (4294967295u32 as u64);
							v567 = bic_r(v547, v565);
							v568 = any(&v567);
							if v568 {
								'b27: {
									v571 = sub_r(v533, splat(1u32 as u32));
									v572 = (l64(v230)[first(&v567)] as u64);
									v574 = eq64(v230, splat64(v572 as u64));
									v575 = bic_r(v567, v574);
									v576 = (l64(v144)[first(&v567)] as u64);
									v578 = eq64(v144, splat64(v576 as u64));
									v579 = bic_r(v567, v578);
									v580 = orr_r(v575, v579);
									v581 = any(&v580);
									if v581 {
										v584 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v567, v230, v144, v562, 0u32, v571);
										v588 = v584;
										break 'b27;
									} else {
										v586 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v567, v572, v576, v562, 0u32, v571);
										v588 = v586;
										break 'b27;
									}
								}
								v591 = eq64(and_r(v588, splat64(1u64 as u64)), splat64(0u64 as u64));
								v592 = and_r(v567, v591);
								v594 = bsl_w(v592, cat_w(v571, R([vdupq_n_u32(0); 1])), splat64(v566 as u64));
								v595 = orr_r(v565, v592);
								v596 = bic_r(v567, v595);
								v597 = any(&v596);
								if v597 {
									v600 = lo::<1, 2>(shr64(v588, (2u64 as u32) % 64));
									v603 = cge_r(sub_r(v600, splat(1u32 as u32)), v533);
									v604 = and_r(v596, v603);
									v605 = bsl_w(v604, splat64(v566 as u64), v594);
									v606 = orr_r(v595, v604);
									v607 = bic_r(v596, v606);
									v608 = any(&v607);
									if v608 {
										v611 = sub_r(v533, v600);
										v614 = ne64(and_r(v588, splat64(2u64 as u64)), splat64(0u64 as u64));
										v615 = and_r(v607, v614);
										v616 = cat_w(v611, R([vdupq_n_u32(0); 1]));
										v617 = bsl_w(v615, v616, v605);
										v618 = orr_r(v606, v615);
										v619 = bic_r(v607, v618);
										v621 = ceq_r(v611, splat(0u32 as u32));
										v622 = and_r(v619, v621);
										v623 = bsl_w(v622, splat64(v566 as u64), v617);
										v624 = orr_r(v618, v622);
										v625 = bic_r(v619, v624);
										v628 = bsl_w(v625, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v616), v623);
										(v631, v632) = (v547, v628);
										break 'b26;
									} else {
										(v631, v632) = (v547, v605);
										break 'b26;
									}
								} else {
									(v631, v632) = (v547, v594);
									break 'b26;
								}
							} else {
								(v631, v632) = (v547, splat64(v566 as u64));
								break 'b26;
							}
						}
						'l26: loop {
							'b34: {
								v633 = any(&v631);
								if v633 {
									v638 = 1u64.wrapping_shl(32u64 as u32);
									v641 = ne64(and_r(v632, splat64(v638 as u64)), splat64(0u64 as u64));
									v642 = and_r(v631, v641);
									v643 = any(&v642);
									if v643 {
										'b41: {
											v646 = lo::<1, 2>(v632);
											v648 = ceq_r(v646, splat(0u32 as u32));
											v649 = and_r(v642, v648);
											v650 = bic_r(v642, v649);
											v651 = any(&v650);
											if v651 {
												'b42: {
													v654 = sub_r(v646, splat(1u32 as u32));
													v655 = (l64(v230)[first(&v650)] as u64);
													v657 = eq64(v230, splat64(v655 as u64));
													v658 = bic_r(v650, v657);
													v659 = (l64(v144)[first(&v650)] as u64);
													v661 = eq64(v144, splat64(v659 as u64));
													v662 = bic_r(v650, v661);
													v663 = orr_r(v658, v662);
													v664 = any(&v663);
													if v664 {
														v670 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v650, v230, v144, v562, 0u32, v654);
														v674 = v670;
														break 'b42;
													} else {
														v672 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v650, v655, v659, v562, 0u32, v654);
														v674 = v672;
														break 'b42;
													}
												}
												v677 = eq64(and_r(v674, splat64(1u64 as u64)), splat64(0u64 as u64));
												v678 = and_r(v650, v677);
												v680 = bsl_w(v678, cat_w(v654, R([vdupq_n_u32(0); 1])), splat64(v566 as u64));
												v681 = orr_r(v649, v678);
												v682 = bic_r(v650, v681);
												v683 = any(&v682);
												if v683 {
													v686 = lo::<1, 2>(shr64(v674, (2u64 as u32) % 64));
													v689 = cge_r(sub_r(v686, splat(1u32 as u32)), v646);
													v690 = and_r(v682, v689);
													v691 = bsl_w(v690, splat64(v566 as u64), v680);
													v692 = orr_r(v681, v690);
													v693 = bic_r(v682, v692);
													v694 = any(&v693);
													if v694 {
														v697 = sub_r(v646, v686);
														v700 = ne64(and_r(v674, splat64(2u64 as u64)), splat64(0u64 as u64));
														v701 = and_r(v693, v700);
														v702 = cat_w(v697, R([vdupq_n_u32(0); 1]));
														v703 = bsl_w(v701, v702, v691);
														v704 = orr_r(v692, v701);
														v705 = bic_r(v693, v704);
														v707 = ceq_r(v697, splat(0u32 as u32));
														v708 = and_r(v705, v707);
														v709 = bsl_w(v708, splat64(v566 as u64), v703);
														v710 = orr_r(v704, v708);
														v711 = bic_r(v705, v710);
														v713 = bsl_w(v711, orr_r(splat64(v638 as u64), v702), v709);
														v667 = v713;
														break 'b41;
													} else {
														v667 = v691;
														break 'b41;
													}
												} else {
													v667 = v680;
													break 'b41;
												}
											} else {
												v667 = splat64(v566 as u64);
												break 'b41;
											}
										}
										v668 = bsl_w(v642, v667, v632);
										(v631, v632) = (v642, v668);
										continue 'l26;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v636 = bsl_r(v547, (lo::<1, 2>(v632)), v527);
							v499 = v636;
							break 'b6;
						}
					} else {
						v499 = v527;
						break 'b6;
					}
				} else {
					v499 = v527;
					break 'b6;
				}
			} else {
				v499 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		'b14: {
			v500 = v467.wrapping_mul(64u32);
			stj_u32(v13, v499, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v500 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			v506 = any(&v13);
			if v506 {
				v716 = v467.wrapping_add(1u32);
				if v506 {
					if ((v716 < 32u32)) {
						v467 = v716;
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
		(st.add(80) as *mut u32).write_unaligned(v56);
		(st.add(96) as *mut R<2>).write_unaligned(v92);
		(st.add(352) as *mut R<1>).write_unaligned(v149);
		(st.add(416) as *mut R<1>).write_unaligned(v154);
		(st.add(608) as *mut R<2>).write_unaligned(v173);
		(st.add(864) as *mut u32).write_unaligned(v231);
		(st.add(880) as *mut bool).write_unaligned(v506);
		return 2;
	}
}

/// `label_parents`'s region 2 (Split(478, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p2(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v56: u32;
	let mut v92: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v173: R<2>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v33: u64;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v45: u64;
	let mut v480: u32;
	let mut v726: u32;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v1207: u32;
	let mut v751: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v781: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v755: R<2>;
	let mut v758: R<1>;
	let mut v761: R<2>;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v765: u64;
	let mut v767: u32;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v798: R<2>;
	let mut v799: u64;
	let mut v800: R<2>;
	let mut v801: u64;
	let mut v803: u32;
	let mut v805: u64;
	let mut v808: R<1>;
	let mut v809: u64;
	let mut v810: R<1>;
	let mut v813: R<2>;
	let mut v817: R<2>;
	let mut v815: bool;
	let mut v818: R<1>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: u64;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: u64;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v834: R<2>;
	let mut v835: u64;
	let mut v837: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v1058: R<1>;
	let mut v1059: u64;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: u64;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v1118: R<1>;
	let mut v1119: R<2>;
	let mut v845: R<2>;
	let mut v846: u64;
	let mut v847: R<2>;
	let mut v848: u64;
	let mut v850: u32;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<2>;
	let mut v1071: R<2>;
	let mut v1075: R<2>;
	let mut v1073: R<2>;
	let mut v1120: bool;
	let mut v859: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<2>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v1125: u64;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: bool;
	let mut v862: R<2>;
	let mut v864: bool;
	let mut v1087: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<2>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v1133: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: bool;
	let mut v866: R<2>;
	let mut v867: u64;
	let mut v869: u32;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<2>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1115: R<2>;
	let mut v1141: R<1>;
	let mut v1142: u64;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: u64;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: bool;
	let mut v1154: R<2>;
	let mut v1204: R<1>;
	let mut v877: R<2>;
	let mut v878: u64;
	let mut v879: R<2>;
	let mut v880: u64;
	let mut v882: u32;
	let mut v885: R<2>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v890: R<2>;
	let mut v1157: R<2>;
	let mut v1161: R<2>;
	let mut v1159: R<2>;
	let mut v1155: R<2>;
	let mut v891: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1167: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: bool;
	let mut v894: R<2>;
	let mut v896: bool;
	let mut v1173: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: bool;
	let mut v898: R<2>;
	let mut v899: u64;
	let mut v901: u32;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v1184: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<2>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1200: R<2>;
	let mut v909: R<2>;
	let mut v910: u64;
	let mut v911: R<2>;
	let mut v912: u64;
	let mut v914: u32;
	let mut v917: R<2>;
	let mut v918: R<1>;
	let mut v921: R<1>;
	let mut v922: R<2>;
	let mut v923: R<1>;
	let mut v926: R<2>;
	let mut v928: bool;
	let mut v930: R<2>;
	let mut v931: u64;
	let mut v933: u32;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v941: R<2>;
	let mut v942: u64;
	let mut v943: R<2>;
	let mut v944: u64;
	let mut v946: u32;
	let mut v949: R<2>;
	let mut v950: R<1>;
	let mut v953: R<1>;
	let mut v954: R<2>;
	let mut v955: R<1>;
	let mut v958: R<2>;
	let mut v960: bool;
	let mut v962: R<2>;
	let mut v963: u64;
	let mut v965: u32;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v973: R<2>;
	let mut v974: u64;
	let mut v975: R<2>;
	let mut v976: u64;
	let mut v978: u32;
	let mut v981: R<2>;
	let mut v982: R<1>;
	let mut v985: R<1>;
	let mut v986: R<2>;
	let mut v987: R<1>;
	let mut v990: R<2>;
	let mut v992: bool;
	let mut v994: R<2>;
	let mut v995: u64;
	let mut v997: u32;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v1005: R<2>;
	let mut v1006: u64;
	let mut v1007: R<2>;
	let mut v1008: u64;
	let mut v1010: u32;
	let mut v1013: R<2>;
	let mut v1014: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<2>;
	let mut v1019: R<1>;
	let mut v1022: R<2>;
	let mut v1024: bool;
	let mut v1026: R<2>;
	let mut v1027: u64;
	let mut v1029: u32;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1037: R<2>;
	let mut v1038: u64;
	let mut v1039: R<2>;
	let mut v1040: u64;
	let mut v1042: u32;
	let mut v1045: R<2>;
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<2>;
	let mut v1051: R<1>;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v91 = iota(cx.lid0);
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64 + 0);
	v31 = R([vdupq_n_u32(0); 1]);
	v45 = 0u64;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v56 = (st.add(80) as *const u32).read_unaligned();
	v92 = (st.add(96) as *const R<2>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v173 = (st.add(608) as *const R<2>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	v506 = (st.add(880) as *const bool).read_unaligned();
	let h764 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h798 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h845 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h877 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h909 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h941 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h973 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h1005 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1037 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h822 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v480 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v480 < 256u32)) {
			v726 = v480;
			break 'b3;
		} else {
			v726 = 256u32;
			break 'b3;
		}
	}
	(v728, v729) = (v13, v91);
	'l4: loop {
		'b9: {
			v730 = any(&v728);
			if v730 {
				v735 = clt_r(v729, splat(v726 as u32));
				v736 = and_r(v728, v735);
				v737 = any(&v736);
				if v737 {
					v743 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v736, v729), 4);
					v744 = R(core::array::from_fn(|r| vshlq_u32(v743.0[r], vdupq_n_s32(-5))));
					v745 = add_r(splat(v231 as u32), v744);
					(v748, v749, v750) = (v736, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v751 = any(&v748);
							if v751 {
								v775 = cgt_r(sub_r(v749, v750), splat(1u32 as u32));
								v776 = and_r(v748, v775);
								v777 = any(&v776);
								if v777 {
									v781 = R(core::array::from_fn(|r| vshlq_u32(add_r(v750, v749).0[r], vdupq_n_s32(-1))));
									v786 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v776, v781), 136);
									v787 = R(core::array::from_fn(|r| vshlq_u32(v786.0[r], vdupq_n_s32(-5))));
									v791 = cle_r(add_r(v787, mul_r(splat(2u32 as u32), v781)), v745);
									v792 = and_r(v776, v791);
									v793 = bic_r(v776, v791);
									v794 = bsl_r(v792, v781, v750);
									v795 = bsl_r(v793, v781, v749);
									(v748, v749, v750) = (v776, v795, v794);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v755 = add64(splat64(v14 as u64), mul64(cat_w(v750, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v758 = add_r(mul_r(and_r(v743, splat(31)), splat(64u32 as u32)), v744);
							v761 = add64(splat64(v32 as u64), mul64(cat_w(v758, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v763 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v736, v750), 136);
							v764 = h764;
							v765 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v736) as u64 * 80)) as *const u64).read_unaligned();
							v767 = (((v765.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v769 = ceq_r(splat(v767 as u32), v763);
							v770 = and_r(v736, v769);
							v771 = any(&v770);
							if v771 {
								v798 = h798;
								v799 = (((cx.fp as u64 + 12032).wrapping_add(first(&v770) as u64 * 80)) as *const u64).read_unaligned();
								v800 = h764;
								v801 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v770) as u64 * 80)) as *const u64).read_unaligned();
								v803 = (((v801.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v805 = v799.wrapping_sub(((v803 as u64)));
								(v808, v809) = (v770, v805);
								break 'b18;
							} else {
								(v808, v809) = (v31, v45);
								break 'b18;
							}
						}
						'b21: {
							v810 = bic_r(v736, v808);
							if ((v767 == 0u32)) {
								v813 = bsl_w(v810, splat64(0u64 as u64), splat64(v809 as u64));
								v817 = v813;
								break 'b21;
							} else {
								v815 = any(&v810);
								if v815 {
									'b31: {
										v834 = h764;
										v835 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v810) as u64 * 80)) as *const u64).read_unaligned();
										v837 = (((v835.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v839 = ceq_r(splat(v837 as u32), v763);
										v840 = and_r(v810, v839);
										v841 = any(&v840);
										if v841 {
											v845 = h845;
											v846 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v840) as u64 * 80)) as *const u64).read_unaligned();
											v847 = h764;
											v848 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v840) as u64 * 80)) as *const u64).read_unaligned();
											v850 = (((v848.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v853 = bsl_w(v840, splat64(v846.wrapping_sub(((v850 as u64))) as u64), splat64(v809 as u64));
											v854 = orr_r(v808, v840);
											(v857, v858) = (v854, v853);
											break 'b31;
										} else {
											(v857, v858) = (v808, splat64(v809 as u64));
											break 'b31;
										}
									}
									v859 = bic_r(v810, v857);
									if ((v837 == 0u32)) {
										v862 = bsl_w(v859, splat64(0u64 as u64), v858);
										v817 = v862;
										break 'b21;
									} else {
										v864 = any(&v859);
										if v864 {
											'b55: {
												v866 = h764;
												v867 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v859) as u64 * 80)) as *const u64).read_unaligned();
												v869 = (((v867.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v871 = ceq_r(splat(v869 as u32), v763);
												v872 = and_r(v859, v871);
												v873 = any(&v872);
												if v873 {
													v877 = h877;
													v878 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v872) as u64 * 80)) as *const u64).read_unaligned();
													v879 = h764;
													v880 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v872) as u64 * 80)) as *const u64).read_unaligned();
													v882 = (((v880.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v885 = bsl_w(v872, splat64(v878.wrapping_sub(((v882 as u64))) as u64), v858);
													v886 = orr_r(v857, v872);
													(v889, v890) = (v886, v885);
													break 'b55;
												} else {
													(v889, v890) = (v857, v858);
													break 'b55;
												}
											}
											v891 = bic_r(v859, v889);
											if ((v869 == 0u32)) {
												v894 = bsl_w(v891, splat64(0u64 as u64), v890);
												v817 = v894;
												break 'b21;
											} else {
												v896 = any(&v891);
												if v896 {
													'b67: {
														v898 = h764;
														v899 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v891) as u64 * 80)) as *const u64).read_unaligned();
														v901 = (((v899.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v903 = ceq_r(splat(v901 as u32), v763);
														v904 = and_r(v891, v903);
														v905 = any(&v904);
														if v905 {
															v909 = h909;
															v910 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v904) as u64 * 80)) as *const u64).read_unaligned();
															v911 = h764;
															v912 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v904) as u64 * 80)) as *const u64).read_unaligned();
															v914 = (((v912.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v917 = bsl_w(v904, splat64(v910.wrapping_sub(((v914 as u64))) as u64), v890);
															v918 = orr_r(v889, v904);
															(v921, v922) = (v918, v917);
															break 'b67;
														} else {
															(v921, v922) = (v889, v890);
															break 'b67;
														}
													}
													v923 = bic_r(v891, v921);
													if ((v901 == 0u32)) {
														v926 = bsl_w(v923, splat64(0u64 as u64), v922);
														v817 = v926;
														break 'b21;
													} else {
														v928 = any(&v923);
														if v928 {
															'b74: {
																v930 = h764;
																v931 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v923) as u64 * 80)) as *const u64).read_unaligned();
																v933 = (((v931.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v935 = ceq_r(splat(v933 as u32), v763);
																v936 = and_r(v923, v935);
																v937 = any(&v936);
																if v937 {
																	v941 = h941;
																	v942 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v936) as u64 * 80)) as *const u64).read_unaligned();
																	v943 = h764;
																	v944 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v936) as u64 * 80)) as *const u64).read_unaligned();
																	v946 = (((v944.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v949 = bsl_w(v936, splat64(v942.wrapping_sub(((v946 as u64))) as u64), v922);
																	v950 = orr_r(v921, v936);
																	(v953, v954) = (v950, v949);
																	break 'b74;
																} else {
																	(v953, v954) = (v921, v922);
																	break 'b74;
																}
															}
															v955 = bic_r(v923, v953);
															if ((v933 == 0u32)) {
																v958 = bsl_w(v955, splat64(0u64 as u64), v954);
																v817 = v958;
																break 'b21;
															} else {
																v960 = any(&v955);
																if v960 {
																	'b81: {
																		v962 = h764;
																		v963 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v955) as u64 * 80)) as *const u64).read_unaligned();
																		v965 = (((v963.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v967 = ceq_r(splat(v965 as u32), v763);
																		v968 = and_r(v955, v967);
																		v969 = any(&v968);
																		if v969 {
																			v973 = h973;
																			v974 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v968) as u64 * 80)) as *const u64).read_unaligned();
																			v975 = h764;
																			v976 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v968) as u64 * 80)) as *const u64).read_unaligned();
																			v978 = (((v976.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v981 = bsl_w(v968, splat64(v974.wrapping_sub(((v978 as u64))) as u64), v954);
																			v982 = orr_r(v953, v968);
																			(v985, v986) = (v982, v981);
																			break 'b81;
																		} else {
																			(v985, v986) = (v953, v954);
																			break 'b81;
																		}
																	}
																	v987 = bic_r(v955, v985);
																	if ((v965 == 0u32)) {
																		v990 = bsl_w(v987, splat64(0u64 as u64), v986);
																		v817 = v990;
																		break 'b21;
																	} else {
																		v992 = any(&v987);
																		if v992 {
																			'b88: {
																				v994 = h764;
																				v995 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v987) as u64 * 80)) as *const u64).read_unaligned();
																				v997 = (((v995.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v999 = ceq_r(splat(v997 as u32), v763);
																				v1000 = and_r(v987, v999);
																				v1001 = any(&v1000);
																				if v1001 {
																					v1005 = h1005;
																					v1006 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v1000) as u64 * 80)) as *const u64).read_unaligned();
																					v1007 = h764;
																					v1008 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1000) as u64 * 80)) as *const u64).read_unaligned();
																					v1010 = (((v1008.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1013 = bsl_w(v1000, splat64(v1006.wrapping_sub(((v1010 as u64))) as u64), v986);
																					v1014 = orr_r(v985, v1000);
																					(v1017, v1018) = (v1014, v1013);
																					break 'b88;
																				} else {
																					(v1017, v1018) = (v985, v986);
																					break 'b88;
																				}
																			}
																			v1019 = bic_r(v987, v1017);
																			if ((v997 == 0u32)) {
																				v1022 = bsl_w(v1019, splat64(0u64 as u64), v1018);
																				v817 = v1022;
																				break 'b21;
																			} else {
																				v1024 = any(&v1019);
																				if v1024 {
																					'b95: {
																						v1026 = h764;
																						v1027 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1019) as u64 * 80)) as *const u64).read_unaligned();
																						v1029 = (((v1027.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1031 = ceq_r(splat(v1029 as u32), v763);
																						v1032 = and_r(v1019, v1031);
																						v1033 = any(&v1032);
																						if v1033 {
																							v1037 = h1037;
																							v1038 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1032) as u64 * 80)) as *const u64).read_unaligned();
																							v1039 = h764;
																							v1040 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1032) as u64 * 80)) as *const u64).read_unaligned();
																							v1042 = (((v1040.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1045 = bsl_w(v1032, splat64(v1038.wrapping_sub(((v1042 as u64))) as u64), v1018);
																							v1046 = orr_r(v1017, v1032);
																							(v1049, v1050) = (v1046, v1045);
																							break 'b95;
																						} else {
																							(v1049, v1050) = (v1017, v1018);
																							break 'b95;
																						}
																					}
																					v1051 = bic_r(v1019, v1049);
																					if ((v1029 == 0u32)) {
																						v1054 = bsl_w(v1051, splat64(0u64 as u64), v1050);
																						v817 = v1054;
																						break 'b21;
																					} else {
																						v1056 = bsl_w(v1051, splat64(0u64 as u64), v1050);
																						v817 = v1056;
																						break 'b21;
																					}
																				} else {
																					v817 = v1018;
																					break 'b21;
																				}
																			}
																		} else {
																			v817 = v986;
																			break 'b21;
																		}
																	}
																} else {
																	v817 = v954;
																	break 'b21;
																}
															}
														} else {
															v817 = v922;
															break 'b21;
														}
													}
												} else {
													v817 = v890;
													break 'b21;
												}
											}
										} else {
											v817 = v858;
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
							v818 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v736, v750), 136);
							v820 = add64(v817, cat_w(v818, R([vdupq_n_u32(0); 1])));
							v822 = h822;
							v823 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v736) as u64 * 80)) as *const u64).read_unaligned();
							v824 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v736, v758), 4);
							v826 = and_r(v824, splat(((!2147483648u32)) as u32));
							v828 = ceq_r(v826, splat(0u32 as u32));
							v829 = and_r(v736, v828);
							v830 = (4294967295u32 as u64);
							v831 = bic_r(v736, v829);
							v832 = any(&v831);
							if v832 {
								'b32: {
									v1058 = sub_r(v826, splat(1u32 as u32));
									v1059 = (l64(v820)[first(&v831)] as u64);
									v1061 = eq64(v820, splat64(v1059 as u64));
									v1062 = bic_r(v831, v1061);
									v1063 = (l64(v755)[first(&v831)] as u64);
									v1065 = eq64(v755, splat64(v1063 as u64));
									v1066 = bic_r(v831, v1065);
									v1067 = orr_r(v1062, v1066);
									v1068 = any(&v1067);
									if v1068 {
										v1071 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v831, v820, v755, v823, 0u32, v1058);
										v1075 = v1071;
										break 'b32;
									} else {
										v1073 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v831, v1059, v1063, v823, 0u32, v1058);
										v1075 = v1073;
										break 'b32;
									}
								}
								v1078 = eq64(and_r(v1075, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1079 = and_r(v831, v1078);
								v1081 = bsl_w(v1079, cat_w(v1058, R([vdupq_n_u32(0); 1])), splat64(v830 as u64));
								v1082 = orr_r(v829, v1079);
								v1083 = bic_r(v831, v1082);
								v1084 = any(&v1083);
								if v1084 {
									v1087 = lo::<1, 2>(shr64(v1075, (2u64 as u32) % 64));
									v1090 = cge_r(sub_r(v1087, splat(1u32 as u32)), v826);
									v1091 = and_r(v1083, v1090);
									v1092 = bsl_w(v1091, splat64(v830 as u64), v1081);
									v1093 = orr_r(v1082, v1091);
									v1094 = bic_r(v1083, v1093);
									v1095 = any(&v1094);
									if v1095 {
										v1098 = sub_r(v826, v1087);
										v1101 = ne64(and_r(v1075, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1102 = and_r(v1094, v1101);
										v1103 = cat_w(v1098, R([vdupq_n_u32(0); 1]));
										v1104 = bsl_w(v1102, v1103, v1092);
										v1105 = orr_r(v1093, v1102);
										v1106 = bic_r(v1094, v1105);
										v1108 = ceq_r(v1098, splat(0u32 as u32));
										v1109 = and_r(v1106, v1108);
										v1110 = bsl_w(v1109, splat64(v830 as u64), v1104);
										v1111 = orr_r(v1105, v1109);
										v1112 = bic_r(v1106, v1111);
										v1115 = bsl_w(v1112, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1103), v1110);
										(v1118, v1119) = (v736, v1115);
										break 'b30;
									} else {
										(v1118, v1119) = (v736, v1092);
										break 'b30;
									}
								} else {
									(v1118, v1119) = (v736, v1081);
									break 'b30;
								}
							} else {
								(v1118, v1119) = (v736, splat64(v830 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1120 = any(&v1118);
								if v1120 {
									v1125 = 1u64.wrapping_shl(32u64 as u32);
									v1128 = ne64(and_r(v1119, splat64(v1125 as u64)), splat64(0u64 as u64));
									v1129 = and_r(v1118, v1128);
									v1130 = any(&v1129);
									if v1130 {
										'b54: {
											v1133 = lo::<1, 2>(v1119);
											v1135 = ceq_r(v1133, splat(0u32 as u32));
											v1136 = and_r(v1129, v1135);
											v1137 = bic_r(v1129, v1136);
											v1138 = any(&v1137);
											if v1138 {
												'b56: {
													v1141 = sub_r(v1133, splat(1u32 as u32));
													v1142 = (l64(v820)[first(&v1137)] as u64);
													v1144 = eq64(v820, splat64(v1142 as u64));
													v1145 = bic_r(v1137, v1144);
													v1146 = (l64(v755)[first(&v1137)] as u64);
													v1148 = eq64(v755, splat64(v1146 as u64));
													v1149 = bic_r(v1137, v1148);
													v1150 = orr_r(v1145, v1149);
													v1151 = any(&v1150);
													if v1151 {
														v1157 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1137, v820, v755, v823, 0u32, v1141);
														v1161 = v1157;
														break 'b56;
													} else {
														v1159 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1137, v1142, v1146, v823, 0u32, v1141);
														v1161 = v1159;
														break 'b56;
													}
												}
												v1164 = eq64(and_r(v1161, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1165 = and_r(v1137, v1164);
												v1167 = bsl_w(v1165, cat_w(v1141, R([vdupq_n_u32(0); 1])), splat64(v830 as u64));
												v1168 = orr_r(v1136, v1165);
												v1169 = bic_r(v1137, v1168);
												v1170 = any(&v1169);
												if v1170 {
													v1173 = lo::<1, 2>(shr64(v1161, (2u64 as u32) % 64));
													v1176 = cge_r(sub_r(v1173, splat(1u32 as u32)), v1133);
													v1177 = and_r(v1169, v1176);
													v1178 = bsl_w(v1177, splat64(v830 as u64), v1167);
													v1179 = orr_r(v1168, v1177);
													v1180 = bic_r(v1169, v1179);
													v1181 = any(&v1180);
													if v1181 {
														v1184 = sub_r(v1133, v1173);
														v1187 = ne64(and_r(v1161, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1188 = and_r(v1180, v1187);
														v1189 = cat_w(v1184, R([vdupq_n_u32(0); 1]));
														v1190 = bsl_w(v1188, v1189, v1178);
														v1191 = orr_r(v1179, v1188);
														v1192 = bic_r(v1180, v1191);
														v1194 = ceq_r(v1184, splat(0u32 as u32));
														v1195 = and_r(v1192, v1194);
														v1196 = bsl_w(v1195, splat64(v830 as u64), v1190);
														v1197 = orr_r(v1191, v1195);
														v1198 = bic_r(v1192, v1197);
														v1200 = bsl_w(v1198, orr_r(splat64(v1125 as u64), v1189), v1196);
														v1154 = v1200;
														break 'b54;
													} else {
														v1154 = v1178;
														break 'b54;
													}
												} else {
													v1154 = v1167;
													break 'b54;
												}
											} else {
												v1154 = splat64(v830 as u64);
												break 'b54;
											}
										}
										v1155 = bsl_w(v1129, v1154, v1119);
										(v1118, v1119) = (v1129, v1155);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words1(v758); stj_u32(v736, (lo::<1, 2>(v1119)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v737 {
								v1204 = bsl_r(v736, add_r(v729, splat(64u32 as u32)), v729);
								(v728, v729) = (v736, v1204);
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
		(st.add(352) as *mut R<1>).write_unaligned(v149);
		(st.add(416) as *mut R<1>).write_unaligned(v154);
		(st.add(864) as *mut u32).write_unaligned(v231);
		(st.add(880) as *mut bool).write_unaligned(v506);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(732, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1207: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	v506 = (st.add(880) as *const bool).read_unaligned();
	v1207 = 0u32;
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v149);
	(st.add(416) as *mut R<1>).write_unaligned(v154);
	(st.add(864) as *mut u32).write_unaligned(v231);
	(st.add(880) as *mut bool).write_unaligned(v506);
	(st.add(896) as *mut u32).write_unaligned(v1207);
	return 4;
}

/// `label_parents`'s region 4 (Join(219)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1207: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1214: u32;
	let mut v1215: u32;
	let mut v1216: R<1>;
	let mut v1219: R<2>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: bool;
	let mut v1235: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: bool;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1254: R<1>;
	let mut v1258: u32;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	v506 = (st.add(880) as *const bool).read_unaligned();
	v1207 = (st.add(896) as *const u32).read_unaligned();
	'b4: {
		if v506 {
			v1214 = 0u32;
			'l3: loop {
				'b11: {
					v1215 = v1214.wrapping_mul(64u32);
					v1216 = add_r(splat(v1215 as u32), v91);
					v1219 = add64(splat64(v32 as u64), mul64(cat_w(v1216, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1220 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v13, v1216), 4);
					v1221 = ceq_r(v1220, splat(4294967295u32 as u32));
					v1225 = orr_r(v1221, ceq_r(and_r(v1220, splat(2147483648u32 as u32)), splat(0u32 as u32)));
					v1226 = and_r(v13, v1225);
					v1227 = bic_r(v13, v1226);
					v1228 = any(&v1227);
					if v1228 {
						v1235 = and_r(v1220, splat(((!2147483648u32)) as u32));
						v1237 = add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v1235.0[r], vdupq_n_s32(-5)))));
						v1238 = cge_r(v1237, splat(v231 as u32));
						v1242 = and_r(v1238, clt_r(v1237, splat(v231.wrapping_add(64u32) as u32)));
						v1243 = and_r(v1227, v1242);
						v1244 = any(&v1243);
						if v1244 {
							v1248 = mul_r(and_r(v1235, splat(31)), splat(64u32 as u32));
							v1250 = add_r(v1248, sub_r(v1237, splat(v231 as u32)));
							v1254 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1243, v1250), 4);
							stj_u32(v1243, v1254, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(((((v1215 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				if v506 {
					v1258 = v1214.wrapping_add(1u32);
					if v506 {
						if ((v1258 < 32u32)) {
							v1214 = v1258;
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
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v149);
		(st.add(416) as *mut R<1>).write_unaligned(v154);
		(st.add(864) as *mut u32).write_unaligned(v231);
		(st.add(880) as *mut bool).write_unaligned(v506);
		(st.add(896) as *mut u32).write_unaligned(v1207);
		return 6;
	} else {
		(st.add(16) as *mut R<1>).write_unaligned(v13);
		(st.add(352) as *mut R<1>).write_unaligned(v149);
		(st.add(416) as *mut R<1>).write_unaligned(v154);
		(st.add(864) as *mut u32).write_unaligned(v231);
		(st.add(880) as *mut bool).write_unaligned(v506);
		(st.add(896) as *mut u32).write_unaligned(v1207);
		return 5;
	}
}

/// `label_parents`'s region 5 (Join(221)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1207: u32;
	let mut v89: R<1>;
	let mut v15: u64;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1269: u32;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v1279: u32;
	let mut v1281: R<1>;
	let mut v1284: R<2>;
	let mut v1285: u32;
	let mut v1286: R<1>;
	let mut v1290: R<1>;
	let mut v1295: u32;
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	v506 = (st.add(880) as *const bool).read_unaligned();
	v1207 = (st.add(896) as *const u32).read_unaligned();
	'b5: {
		if v506 {
			v1269 = v1207.wrapping_add(1u32);
			if v506 {
				if ((v1269 < 3u32)) {
					v1207 = v1269;
					(st.add(16) as *mut R<1>).write_unaligned(v13);
					(st.add(352) as *mut R<1>).write_unaligned(v149);
					(st.add(416) as *mut R<1>).write_unaligned(v154);
					(st.add(864) as *mut u32).write_unaligned(v231);
					(st.add(880) as *mut bool).write_unaligned(v506);
					(st.add(896) as *mut u32).write_unaligned(v1207);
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
	v1209 = v154;
	v1210 = and_r(v13, v1209);
	v1211 = any(&v1210);
	if v1211 {
		if v1211 {
			v1279 = 0u32;
			'l12: loop {
				v1281 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1279 as u32));
				v1284 = add64(splat64(v15 as u64), mul64(cat_w(v1281, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v1285 = v1279.wrapping_mul(64u32);
				v1286 = add_r(splat(v1285 as u32), v91);
				v1290 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1210, v1286), 4);
				{ let i = words1(v1281); stj_u32(v1210, v1290, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v1211 {
					v1295 = v1279.wrapping_add(1u32);
					if v1211 {
						if ((v1295 < 32u32)) {
							v1279 = v1295;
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

/// `label_parents`'s region 6 (Split(1266, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_p6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v231: u32;
	let mut v506: bool;
	let mut v1207: u32;
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v149 = (st.add(352) as *const R<1>).read_unaligned();
	v154 = (st.add(416) as *const R<1>).read_unaligned();
	v231 = (st.add(864) as *const u32).read_unaligned();
	v506 = (st.add(880) as *const bool).read_unaligned();
	v1207 = (st.add(896) as *const u32).read_unaligned();
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(352) as *mut R<1>).write_unaligned(v149);
	(st.add(416) as *mut R<1>).write_unaligned(v154);
	(st.add(864) as *mut u32).write_unaligned(v231);
	(st.add(880) as *mut bool).write_unaligned(v506);
	(st.add(896) as *mut u32).write_unaligned(v1207);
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
	let mut v45: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: u64;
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
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: u64;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v79: u32;
	let mut v84: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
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
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v209: R<2>;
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
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v460: R<1>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v251: u32;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v465: u32;
	let mut v260: R<1>;
	let mut v263: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v268: u64;
	let mut v270: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v283: u32;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v295: R<2>;
	let mut v297: bool;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v329: bool;
	let mut v331: R<2>;
	let mut v332: u64;
	let mut v334: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v342: R<2>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v359: R<2>;
	let mut v361: bool;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v374: R<2>;
	let mut v375: u64;
	let mut v376: R<2>;
	let mut v377: u64;
	let mut v379: u32;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v391: R<2>;
	let mut v393: bool;
	let mut v395: R<2>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v406: R<2>;
	let mut v407: u64;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v411: u32;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v425: bool;
	let mut v427: R<2>;
	let mut v428: u64;
	let mut v430: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v440: R<2>;
	let mut v441: u64;
	let mut v443: u32;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v455: R<2>;
	let mut v457: R<2>;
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
		v45 = 0u64;
		v56 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return 4294967295;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return 4294967295;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	v92 = fla(cx.fp as u64 + 12032, 80);
	v93 = (cx.fp as u64 + 29440);
	(((v93 as u64)) as *mut u64).write_unaligned(v17);
	v95 = (cx.fp as u64 + 29448);
	(((v95 as u64)) as *mut u64).write_unaligned(v18);
	v97 = (cx.fp as u64 + 29456);
	(((v97 as u64)) as *mut u64).write_unaligned(v19);
	v99 = (cx.fp as u64 + 29464);
	(((v99 as u64)) as *mut u64).write_unaligned(v20);
	v101 = (cx.fp as u64 + 29472);
	(((v101 as u64)) as *mut u64).write_unaligned(v21);
	v103 = (cx.fp as u64 + 29480);
	(((v103 as u64)) as *mut u64).write_unaligned(v22);
	v105 = (cx.fp as u64 + 29488);
	(((v105 as u64)) as *mut u64).write_unaligned(v23);
	v107 = (cx.fp as u64 + 29496);
	(((v107 as u64)) as *mut u64).write_unaligned(v24);
	v109 = (cx.fp as u64 + 29504);
	(((v109 as u64)) as *mut u64).write_unaligned(v25);
	v111 = (cx.fp as u64 + 31744);
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v111 as u64) as *mut u8, 72); }
	v113 = (cx.fp as u64 + 17152);
	{ let f = [(v111 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v113 as u64) as *mut u8, 72); }
	v115 = (cx.fp as u64 + 27136);
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v115 as u64) as *mut u8, 72); }
	v117 = fla(cx.fp as u64 + 29952, 80);
	cpy(at((cx.fp as u64 + 29952), iota(0), 80), [(v115 as u64); 16], &v13, 72);
	v119 = fla(cx.fp as u64 + 30024, 80);
	v122 = (((v56 as u64)).wrapping_mul(136u64)).wrapping_add(63u64);
	{ let i = words1(iota(0)); stjf_u64(splat64(v14.wrapping_add(((((v122 & ((!63u64)))) as u64))) as u64), |j| (((cx.fp as u64 + 30024)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 32768, 80);
	cpy(at((cx.fp as u64 + 32768), iota(0), 80), at((cx.fp as u64 + 29952), iota(0), 80), &v13, 80);
	v130 = fla(cx.fp as u64 + 14592, 80);
	cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 32768), iota(0), 80), &v13, 80);
	cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v13, 80);
	if ((v56 == 0u32)) {
		return 4294967295;
	} else {
		(v137, v138, v139) = (v13, splat(v56 as u32), splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v140 = any(&v137);
				if v140 {
					v184 = cgt_r(sub_r(v138, v139), splat(1u32 as u32));
					v185 = and_r(v137, v184);
					v186 = any(&v185);
					if v186 {
						v190 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v138).0[r], vdupq_n_s32(-1))));
						v195 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v185, v190), 136);
						v196 = R(core::array::from_fn(|r| vshlq_u32(v195.0[r], vdupq_n_s32(-5))));
						v200 = cle_r(add_r(v196, mul_r(splat(2u32 as u32), v190)), v89);
						v201 = and_r(v185, v200);
						v202 = bic_r(v185, v200);
						v203 = bsl_r(v201, v190, v139);
						v204 = bsl_r(v202, v190, v138);
						(v137, v138, v139) = (v185, v204, v203);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b20: {
				v144 = add64(splat64(v14 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
				v146 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, v139, 136);
				v147 = R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-5))));
				v149 = add_r(v147, mul_r(splat(2u32 as u32), v139));
				v151 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(4u64)) as *const u8, v139, 136);
				v152 = sub_r(v89, v149);
				v153 = cge_r(v89, v149);
				v154 = clt_r(v89, splat(v58 as u32));
				v155 = and_r(v153, v154);
				v156 = mul_r(v152, splat(32u32 as u32));
				v160 = ceq_r(and_r(v155, clt_r(v156, v151)), R([vdupq_n_u32(0); 1]));
				v161 = bic_r(v13, v160);
				v164 = cle_r(add_r(v156, splat(32u32 as u32)), v151);
				v165 = bic_r(v161, v164);
				v170 = bsl_r(v161, bsl_r(v165, sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(v151, v156).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32)), splat(0u32 as u32));
				v172 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, v139, 136);
				v173 = add64(v92, splat64(64u64 as u64));
				v174 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
				v175 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v13) as u64 * 80)) as *const u64).read_unaligned();
				v177 = (((v175.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = ceq_r(splat(v177 as u32), v172);
				v180 = any(&v179);
				if v180 {
					v207 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
					v208 = (((cx.fp as u64 + 12032).wrapping_add(first(&v179) as u64 * 80)) as *const u64).read_unaligned();
					v209 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
					v210 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v179) as u64 * 80)) as *const u64).read_unaligned();
					v212 = (((v210.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v214 = v208.wrapping_sub(((v212 as u64)));
					(v217, v218) = (v179, v214);
					break 'b20;
				} else {
					(v217, v218) = (v31, v45);
					break 'b20;
				}
			}
			'b23: {
				v219 = bic_r(v13, v217);
				if ((v177 == 0u32)) {
					v222 = bsl_w(v219, splat64(0u64 as u64), splat64(v218 as u64));
					v226 = v222;
					break 'b23;
				} else {
					v224 = any(&v219);
					if v224 {
						'b31: {
							v235 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
							v236 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v219) as u64 * 80)) as *const u64).read_unaligned();
							v238 = (((v236.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v240 = ceq_r(splat(v238 as u32), v172);
							v241 = and_r(v219, v240);
							v242 = any(&v241);
							if v242 {
								v246 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
								v247 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v241) as u64 * 80)) as *const u64).read_unaligned();
								v248 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
								v249 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v241) as u64 * 80)) as *const u64).read_unaligned();
								v251 = (((v249.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v254 = bsl_w(v241, splat64(v247.wrapping_sub(((v251 as u64))) as u64), splat64(v218 as u64));
								v255 = orr_r(v217, v241);
								(v258, v259) = (v255, v254);
								break 'b31;
							} else {
								(v258, v259) = (v217, splat64(v218 as u64));
								break 'b31;
							}
						}
						v260 = bic_r(v219, v258);
						if ((v238 == 0u32)) {
							v263 = bsl_w(v260, splat64(0u64 as u64), v259);
							v226 = v263;
							break 'b23;
						} else {
							v265 = any(&v260);
							if v265 {
								'b38: {
									v267 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
									v268 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v260) as u64 * 80)) as *const u64).read_unaligned();
									v270 = (((v268.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v272 = ceq_r(splat(v270 as u32), v172);
									v273 = and_r(v260, v272);
									v274 = any(&v273);
									if v274 {
										v278 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
										v279 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v273) as u64 * 80)) as *const u64).read_unaligned();
										v280 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
										v281 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v273) as u64 * 80)) as *const u64).read_unaligned();
										v283 = (((v281.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v286 = bsl_w(v273, splat64(v279.wrapping_sub(((v283 as u64))) as u64), v259);
										v287 = orr_r(v258, v273);
										(v290, v291) = (v287, v286);
										break 'b38;
									} else {
										(v290, v291) = (v258, v259);
										break 'b38;
									}
								}
								v292 = bic_r(v260, v290);
								if ((v270 == 0u32)) {
									v295 = bsl_w(v292, splat64(0u64 as u64), v291);
									v226 = v295;
									break 'b23;
								} else {
									v297 = any(&v292);
									if v297 {
										'b45: {
											v299 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
											v300 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v292) as u64 * 80)) as *const u64).read_unaligned();
											v302 = (((v300.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v304 = ceq_r(splat(v302 as u32), v172);
											v305 = and_r(v292, v304);
											v306 = any(&v305);
											if v306 {
												v310 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
												v311 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v305) as u64 * 80)) as *const u64).read_unaligned();
												v312 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
												v313 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v305) as u64 * 80)) as *const u64).read_unaligned();
												v315 = (((v313.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v318 = bsl_w(v305, splat64(v311.wrapping_sub(((v315 as u64))) as u64), v291);
												v319 = orr_r(v290, v305);
												(v322, v323) = (v319, v318);
												break 'b45;
											} else {
												(v322, v323) = (v290, v291);
												break 'b45;
											}
										}
										v324 = bic_r(v292, v322);
										if ((v302 == 0u32)) {
											v327 = bsl_w(v324, splat64(0u64 as u64), v323);
											v226 = v327;
											break 'b23;
										} else {
											v329 = any(&v324);
											if v329 {
												'b52: {
													v331 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
													v332 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v324) as u64 * 80)) as *const u64).read_unaligned();
													v334 = (((v332.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
													v336 = ceq_r(splat(v334 as u32), v172);
													v337 = and_r(v324, v336);
													v338 = any(&v337);
													if v338 {
														v342 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
														v343 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v337) as u64 * 80)) as *const u64).read_unaligned();
														v344 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
														v345 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v337) as u64 * 80)) as *const u64).read_unaligned();
														v347 = (((v345.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v350 = bsl_w(v337, splat64(v343.wrapping_sub(((v347 as u64))) as u64), v323);
														v351 = orr_r(v322, v337);
														(v354, v355) = (v351, v350);
														break 'b52;
													} else {
														(v354, v355) = (v322, v323);
														break 'b52;
													}
												}
												v356 = bic_r(v324, v354);
												if ((v334 == 0u32)) {
													v359 = bsl_w(v356, splat64(0u64 as u64), v355);
													v226 = v359;
													break 'b23;
												} else {
													v361 = any(&v356);
													if v361 {
														'b59: {
															v363 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
															v364 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v356) as u64 * 80)) as *const u64).read_unaligned();
															v366 = (((v364.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
															v368 = ceq_r(splat(v366 as u32), v172);
															v369 = and_r(v356, v368);
															v370 = any(&v369);
															if v370 {
																v374 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
																v375 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v369) as u64 * 80)) as *const u64).read_unaligned();
																v376 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																v377 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v369) as u64 * 80)) as *const u64).read_unaligned();
																v379 = (((v377.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v382 = bsl_w(v369, splat64(v375.wrapping_sub(((v379 as u64))) as u64), v355);
																v383 = orr_r(v354, v369);
																(v386, v387) = (v383, v382);
																break 'b59;
															} else {
																(v386, v387) = (v354, v355);
																break 'b59;
															}
														}
														v388 = bic_r(v356, v386);
														if ((v366 == 0u32)) {
															v391 = bsl_w(v388, splat64(0u64 as u64), v387);
															v226 = v391;
															break 'b23;
														} else {
															v393 = any(&v388);
															if v393 {
																'b66: {
																	v395 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																	v396 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v388) as u64 * 80)) as *const u64).read_unaligned();
																	v398 = (((v396.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																	v400 = ceq_r(splat(v398 as u32), v172);
																	v401 = and_r(v388, v400);
																	v402 = any(&v401);
																	if v402 {
																		v406 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
																		v407 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v401) as u64 * 80)) as *const u64).read_unaligned();
																		v408 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																		v409 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v401) as u64 * 80)) as *const u64).read_unaligned();
																		v411 = (((v409.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v414 = bsl_w(v401, splat64(v407.wrapping_sub(((v411 as u64))) as u64), v387);
																		v415 = orr_r(v386, v401);
																		(v418, v419) = (v415, v414);
																		break 'b66;
																	} else {
																		(v418, v419) = (v386, v387);
																		break 'b66;
																	}
																}
																v420 = bic_r(v388, v418);
																if ((v398 == 0u32)) {
																	v423 = bsl_w(v420, splat64(0u64 as u64), v419);
																	v226 = v423;
																	break 'b23;
																} else {
																	v425 = any(&v420);
																	if v425 {
																		'b73: {
																			v427 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																			v428 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v420) as u64 * 80)) as *const u64).read_unaligned();
																			v430 = (((v428.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																			v432 = ceq_r(splat(v430 as u32), v172);
																			v433 = and_r(v420, v432);
																			v434 = any(&v433);
																			if v434 {
																				v438 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
																				v439 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v433) as u64 * 80)) as *const u64).read_unaligned();
																				v440 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
																				v441 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v433) as u64 * 80)) as *const u64).read_unaligned();
																				v443 = (((v441.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v446 = bsl_w(v433, splat64(v439.wrapping_sub(((v443 as u64))) as u64), v419);
																				v447 = orr_r(v418, v433);
																				(v450, v451) = (v447, v446);
																				break 'b73;
																			} else {
																				(v450, v451) = (v418, v419);
																				break 'b73;
																			}
																		}
																		v452 = bic_r(v420, v450);
																		if ((v430 == 0u32)) {
																			v455 = bsl_w(v452, splat64(0u64 as u64), v451);
																			v226 = v455;
																			break 'b23;
																		} else {
																			v457 = bsl_w(v452, splat64(0u64 as u64), v451);
																			v226 = v457;
																			break 'b23;
																		}
																	} else {
																		v226 = v419;
																		break 'b23;
																	}
																}
															} else {
																v226 = v387;
																break 'b23;
															}
														}
													} else {
														v226 = v355;
														break 'b23;
													}
												}
											} else {
												v226 = v323;
												break 'b23;
											}
										}
									} else {
										v226 = v291;
										break 'b23;
									}
								}
							} else {
								v226 = v259;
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
				v227 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, v139, 136);
				v229 = add64(v226, cat_w(v227, R([vdupq_n_u32(0); 1])));
				v230 = v90.wrapping_mul(64u32);
				v232 = ceq_r(v91, splat(0u32 as u32));
				v233 = any(&v232);
				if v233 {
					{ let a = [(v33.wrapping_add(1024u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = [0; 16]; let b = bits(&v232); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b30;
				} else {
					break 'b30;
				}
			}
			(st.add(912) as *mut u32).write_unaligned(v56);
			(st.add(928) as *mut R<2>).write_unaligned(v92);
			(st.add(1056) as *mut R<2>).write_unaligned(v144);
			(st.add(1184) as *mut R<1>).write_unaligned(v149);
			(st.add(1248) as *mut R<1>).write_unaligned(v154);
			(st.add(1312) as *mut R<1>).write_unaligned(v156);
			(st.add(1376) as *mut R<1>).write_unaligned(v170);
			(st.add(1440) as *mut R<2>).write_unaligned(v173);
			(st.add(1568) as *mut R<2>).write_unaligned(v229);
			(st.add(1696) as *mut u32).write_unaligned(v230);
			return 1;
		}
	}
}

/// `label_parents`'s region 1 (Split(463, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f1(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: R<2>;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v465: u32;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: u64;
	let mut v478: R<1>;
	let mut v479: u64;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: u64;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v491: R<1>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v492: u32;
	let mut v498: u32;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v712: u32;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v546: R<2>;
	let mut v552: bool;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: u64;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: u64;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v624: R<1>;
	let mut v625: R<2>;
	let mut v577: R<2>;
	let mut v581: R<2>;
	let mut v579: R<2>;
	let mut v626: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v631: u64;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v629: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<2>;
	let mut v647: R<1>;
	let mut v648: u64;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: u64;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v667: R<2>;
	let mut v665: R<2>;
	let mut v661: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v679: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v706: R<2>;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v33 = (cx.tg as u64 + 8192);
	v56 = (st.add(912) as *const u32).read_unaligned();
	v92 = (st.add(928) as *const R<2>).read_unaligned();
	v144 = (st.add(1056) as *const R<2>).read_unaligned();
	v149 = (st.add(1184) as *const R<1>).read_unaligned();
	v154 = (st.add(1248) as *const R<1>).read_unaligned();
	v156 = (st.add(1312) as *const R<1>).read_unaligned();
	v170 = (st.add(1376) as *const R<1>).read_unaligned();
	v173 = (st.add(1440) as *const R<2>).read_unaligned();
	v229 = (st.add(1568) as *const R<2>).read_unaligned();
	v230 = (st.add(1696) as *const u32).read_unaligned();
	let h476 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	v465 = 0u32;
	'l1: loop {
		'b6: {
			v466 = add_r(v156, splat(v465 as u32));
			v469 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((v465 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v472 = and_r(v469, cgt_r(v466, splat(0u32 as u32)));
			v473 = any(&v472);
			if v473 {
				'b7: {
					v475 = add64(v92, splat64(72u64 as u64));
					v476 = h476;
					v477 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v472) as u64 * 80)) as *const u64).read_unaligned();
					v478 = sub_r(v466, splat(1u32 as u32));
					v479 = (l64(v229)[first(&v472)] as u64);
					v481 = eq64(v229, splat64(v479 as u64));
					v482 = bic_r(v472, v481);
					v483 = (l64(v144)[first(&v472)] as u64);
					v485 = eq64(v144, splat64(v483 as u64));
					v486 = bic_r(v472, v485);
					v487 = orr_r(v482, v486);
					v488 = any(&v487);
					if v488 {
						v501 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v472, v229, v144, v477, 0u32, v478);
						v505 = v501;
						break 'b7;
					} else {
						v503 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v472, v479, v483, v477, 0u32, v478);
						v505 = v503;
						break 'b7;
					}
				}
				v506 = lo::<1, 2>(v505);
				v509 = ceq_r(and_r(v506, splat(1u32 as u32)), splat(0u32 as u32));
				v510 = bic_r(v472, v509);
				v513 = cne_r(and_r(v506, splat(2u32 as u32)), splat(0u32 as u32));
				v514 = bic_r(v510, v513);
				v516 = sub_r(v466, R(core::array::from_fn(|r| vshlq_u32(v506.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))));
				v520 = bsl_r(v472, bsl_r(v510, bsl_r(v514, orr_r(splat(2147483648u32 as u32), v516), v516), v478), splat(4294967295u32 as u32));
				v522 = cne_r(and_r(v520, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v523 = v522;
				v524 = and_r(v472, v523);
				v526 = and_r(v520, splat(((!2147483648u32)) as u32));
				v531 = and_r(v522, clt_r(add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v526.0[r], vdupq_n_s32(-5))))), splat(v230 as u32)));
				v532 = and_r(v472, v531);
				v533 = any(&v532);
				if v533 {
					'b14: {
						v536 = { let b = bits(&v532); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
						v538 = clt_r(v536, splat(256u32 as u32));
						v539 = and_r(v532, v538);
						v540 = bic_r(v532, v538);
						v541 = any(&v539);
						if v541 {
							v546 = add64(splat64(v33 as u64), mul64(cat_w(v536, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							{ let i = words1(v536); stj_u32(v539, add_r(mul_r(v91, splat(32u32 as u32)), splat(v465 as u32)), |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v552 = any(&v540);
					if v552 {
						'b21: {
							v554 = h476;
							v555 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v540) as u64 * 80)) as *const u64).read_unaligned();
							v557 = ceq_r(v526, splat(0u32 as u32));
							v558 = and_r(v540, v557);
							v559 = (4294967295u32 as u64);
							v560 = bic_r(v540, v558);
							v561 = any(&v560);
							if v561 {
								'b22: {
									v564 = sub_r(v526, splat(1u32 as u32));
									v565 = (l64(v229)[first(&v560)] as u64);
									v567 = eq64(v229, splat64(v565 as u64));
									v568 = bic_r(v560, v567);
									v569 = (l64(v144)[first(&v560)] as u64);
									v571 = eq64(v144, splat64(v569 as u64));
									v572 = bic_r(v560, v571);
									v573 = orr_r(v568, v572);
									v574 = any(&v573);
									if v574 {
										v577 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v560, v229, v144, v555, 0u32, v564);
										v581 = v577;
										break 'b22;
									} else {
										v579 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v560, v565, v569, v555, 0u32, v564);
										v581 = v579;
										break 'b22;
									}
								}
								v584 = eq64(and_r(v581, splat64(1u64 as u64)), splat64(0u64 as u64));
								v585 = and_r(v560, v584);
								v587 = bsl_w(v585, cat_w(v564, R([vdupq_n_u32(0); 1])), splat64(v559 as u64));
								v588 = orr_r(v558, v585);
								v589 = bic_r(v560, v588);
								v590 = any(&v589);
								if v590 {
									v593 = lo::<1, 2>(shr64(v581, (2u64 as u32) % 64));
									v596 = cge_r(sub_r(v593, splat(1u32 as u32)), v526);
									v597 = and_r(v589, v596);
									v598 = bsl_w(v597, splat64(v559 as u64), v587);
									v599 = orr_r(v588, v597);
									v600 = bic_r(v589, v599);
									v601 = any(&v600);
									if v601 {
										v604 = sub_r(v526, v593);
										v607 = ne64(and_r(v581, splat64(2u64 as u64)), splat64(0u64 as u64));
										v608 = and_r(v600, v607);
										v609 = cat_w(v604, R([vdupq_n_u32(0); 1]));
										v610 = bsl_w(v608, v609, v598);
										v611 = orr_r(v599, v608);
										v612 = bic_r(v600, v611);
										v614 = ceq_r(v604, splat(0u32 as u32));
										v615 = and_r(v612, v614);
										v616 = bsl_w(v615, splat64(v559 as u64), v610);
										v617 = orr_r(v611, v615);
										v618 = bic_r(v612, v617);
										v621 = bsl_w(v618, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v609), v616);
										(v624, v625) = (v540, v621);
										break 'b21;
									} else {
										(v624, v625) = (v540, v598);
										break 'b21;
									}
								} else {
									(v624, v625) = (v540, v587);
									break 'b21;
								}
							} else {
								(v624, v625) = (v540, splat64(v559 as u64));
								break 'b21;
							}
						}
						'l21: loop {
							'b29: {
								v626 = any(&v624);
								if v626 {
									v631 = 1u64.wrapping_shl(32u64 as u32);
									v634 = ne64(and_r(v625, splat64(v631 as u64)), splat64(0u64 as u64));
									v635 = and_r(v624, v634);
									v636 = any(&v635);
									if v636 {
										'b36: {
											v639 = lo::<1, 2>(v625);
											v641 = ceq_r(v639, splat(0u32 as u32));
											v642 = and_r(v635, v641);
											v643 = bic_r(v635, v642);
											v644 = any(&v643);
											if v644 {
												'b37: {
													v647 = sub_r(v639, splat(1u32 as u32));
													v648 = (l64(v229)[first(&v643)] as u64);
													v650 = eq64(v229, splat64(v648 as u64));
													v651 = bic_r(v643, v650);
													v652 = (l64(v144)[first(&v643)] as u64);
													v654 = eq64(v144, splat64(v652 as u64));
													v655 = bic_r(v643, v654);
													v656 = orr_r(v651, v655);
													v657 = any(&v656);
													if v657 {
														v663 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v643, v229, v144, v555, 0u32, v647);
														v667 = v663;
														break 'b37;
													} else {
														v665 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v643, v648, v652, v555, 0u32, v647);
														v667 = v665;
														break 'b37;
													}
												}
												v670 = eq64(and_r(v667, splat64(1u64 as u64)), splat64(0u64 as u64));
												v671 = and_r(v643, v670);
												v673 = bsl_w(v671, cat_w(v647, R([vdupq_n_u32(0); 1])), splat64(v559 as u64));
												v674 = orr_r(v642, v671);
												v675 = bic_r(v643, v674);
												v676 = any(&v675);
												if v676 {
													v679 = lo::<1, 2>(shr64(v667, (2u64 as u32) % 64));
													v682 = cge_r(sub_r(v679, splat(1u32 as u32)), v639);
													v683 = and_r(v675, v682);
													v684 = bsl_w(v683, splat64(v559 as u64), v673);
													v685 = orr_r(v674, v683);
													v686 = bic_r(v675, v685);
													v687 = any(&v686);
													if v687 {
														v690 = sub_r(v639, v679);
														v693 = ne64(and_r(v667, splat64(2u64 as u64)), splat64(0u64 as u64));
														v694 = and_r(v686, v693);
														v695 = cat_w(v690, R([vdupq_n_u32(0); 1]));
														v696 = bsl_w(v694, v695, v684);
														v697 = orr_r(v685, v694);
														v698 = bic_r(v686, v697);
														v700 = ceq_r(v690, splat(0u32 as u32));
														v701 = and_r(v698, v700);
														v702 = bsl_w(v701, splat64(v559 as u64), v696);
														v703 = orr_r(v697, v701);
														v704 = bic_r(v698, v703);
														v706 = bsl_w(v704, orr_r(splat64(v631 as u64), v695), v702);
														v660 = v706;
														break 'b36;
													} else {
														v660 = v684;
														break 'b36;
													}
												} else {
													v660 = v673;
													break 'b36;
												}
											} else {
												v660 = splat64(v559 as u64);
												break 'b36;
											}
										}
										v661 = bsl_w(v635, v660, v625);
										(v624, v625) = (v635, v661);
										continue 'l21;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v629 = bsl_r(v540, (lo::<1, 2>(v625)), v520);
							v491 = v629;
							break 'b6;
						}
					} else {
						v491 = v520;
						break 'b6;
					}
				} else {
					v491 = v520;
					break 'b6;
				}
			} else {
				v491 = splat(4294967295u32 as u32);
				break 'b6;
			}
		}
		v492 = v465.wrapping_mul(64u32);
		{ let v: R<1> = v491; for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v492 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
		v498 = v465.wrapping_add(1u32);
		if ((v498 < 32u32)) {
			v465 = v498;
			continue 'l1;
		} else {
			(st.add(912) as *mut u32).write_unaligned(v56);
			(st.add(928) as *mut R<2>).write_unaligned(v92);
			(st.add(1184) as *mut R<1>).write_unaligned(v149);
			(st.add(1248) as *mut R<1>).write_unaligned(v154);
			(st.add(1440) as *mut R<2>).write_unaligned(v173);
			(st.add(1696) as *mut u32).write_unaligned(v230);
			return 2;
		}
	}
}

/// `label_parents`'s region 2 (Split(710, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f2(cx: Cx, st: *mut u8) -> u32 {
	let mut v56: u32;
	let mut v92: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v173: R<2>;
	let mut v230: u32;
	let mut v33: u64;
	let mut v13: R<1>;
	let mut v91: R<1>;
	let mut v14: u64;
	let mut v32: u64;
	let mut v31: R<1>;
	let mut v45: u64;
	let mut v712: u32;
	let mut v717: u32;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v1198: u32;
	let mut v742: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v772: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v746: R<2>;
	let mut v749: R<1>;
	let mut v752: R<2>;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: u64;
	let mut v758: u32;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v789: R<2>;
	let mut v790: u64;
	let mut v791: R<2>;
	let mut v792: u64;
	let mut v794: u32;
	let mut v796: u64;
	let mut v799: R<1>;
	let mut v800: u64;
	let mut v801: R<1>;
	let mut v804: R<2>;
	let mut v808: R<2>;
	let mut v806: bool;
	let mut v809: R<1>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: u64;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: u64;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v825: R<2>;
	let mut v826: u64;
	let mut v828: u32;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v1049: R<1>;
	let mut v1050: u64;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: u64;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v1109: R<1>;
	let mut v1110: R<2>;
	let mut v836: R<2>;
	let mut v837: u64;
	let mut v838: R<2>;
	let mut v839: u64;
	let mut v841: u32;
	let mut v844: R<2>;
	let mut v845: R<1>;
	let mut v848: R<1>;
	let mut v849: R<2>;
	let mut v1062: R<2>;
	let mut v1066: R<2>;
	let mut v1064: R<2>;
	let mut v1111: bool;
	let mut v850: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1072: R<2>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: bool;
	let mut v1116: u64;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: bool;
	let mut v853: R<2>;
	let mut v855: bool;
	let mut v1078: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<2>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: bool;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v857: R<2>;
	let mut v858: u64;
	let mut v860: u32;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v1089: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<2>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1106: R<2>;
	let mut v1132: R<1>;
	let mut v1133: u64;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: u64;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: bool;
	let mut v1145: R<2>;
	let mut v1195: R<1>;
	let mut v868: R<2>;
	let mut v869: u64;
	let mut v870: R<2>;
	let mut v871: u64;
	let mut v873: u32;
	let mut v876: R<2>;
	let mut v877: R<1>;
	let mut v880: R<1>;
	let mut v881: R<2>;
	let mut v1148: R<2>;
	let mut v1152: R<2>;
	let mut v1150: R<2>;
	let mut v1146: R<2>;
	let mut v882: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: bool;
	let mut v885: R<2>;
	let mut v887: bool;
	let mut v1164: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v889: R<2>;
	let mut v890: u64;
	let mut v892: u32;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v1175: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v900: R<2>;
	let mut v901: u64;
	let mut v902: R<2>;
	let mut v903: u64;
	let mut v905: u32;
	let mut v908: R<2>;
	let mut v909: R<1>;
	let mut v912: R<1>;
	let mut v913: R<2>;
	let mut v914: R<1>;
	let mut v917: R<2>;
	let mut v919: bool;
	let mut v921: R<2>;
	let mut v922: u64;
	let mut v924: u32;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v932: R<2>;
	let mut v933: u64;
	let mut v934: R<2>;
	let mut v935: u64;
	let mut v937: u32;
	let mut v940: R<2>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<2>;
	let mut v946: R<1>;
	let mut v949: R<2>;
	let mut v951: bool;
	let mut v953: R<2>;
	let mut v954: u64;
	let mut v956: u32;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v964: R<2>;
	let mut v965: u64;
	let mut v966: R<2>;
	let mut v967: u64;
	let mut v969: u32;
	let mut v972: R<2>;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v977: R<2>;
	let mut v978: R<1>;
	let mut v981: R<2>;
	let mut v983: bool;
	let mut v985: R<2>;
	let mut v986: u64;
	let mut v988: u32;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v996: R<2>;
	let mut v997: u64;
	let mut v998: R<2>;
	let mut v999: u64;
	let mut v1001: u32;
	let mut v1004: R<2>;
	let mut v1005: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v1013: R<2>;
	let mut v1015: bool;
	let mut v1017: R<2>;
	let mut v1018: u64;
	let mut v1020: u32;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: bool;
	let mut v1028: R<2>;
	let mut v1029: u64;
	let mut v1030: R<2>;
	let mut v1031: u64;
	let mut v1033: u32;
	let mut v1036: R<2>;
	let mut v1037: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<1>;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	v33 = (cx.tg as u64 + 8192);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v91 = iota(cx.lid0);
	v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
	v32 = (cx.tg as u64 + 0);
	v31 = R([vdupq_n_u32(0); 1]);
	v45 = 0u64;
	v56 = (st.add(912) as *const u32).read_unaligned();
	v92 = (st.add(928) as *const R<2>).read_unaligned();
	v149 = (st.add(1184) as *const R<1>).read_unaligned();
	v154 = (st.add(1248) as *const R<1>).read_unaligned();
	v173 = (st.add(1440) as *const R<2>).read_unaligned();
	v230 = (st.add(1696) as *const u32).read_unaligned();
	let h755 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(64u64)) as *const u8, iota(0), 80);
	let h789 = ld_u64(((cx.fp as u64 + 12032)) as *const u8, iota(0), 80);
	let h836 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(8u64)) as *const u8, iota(0), 80);
	let h868 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(16u64)) as *const u8, iota(0), 80);
	let h900 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(24u64)) as *const u8, iota(0), 80);
	let h932 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(32u64)) as *const u8, iota(0), 80);
	let h964 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(40u64)) as *const u8, iota(0), 80);
	let h996 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(48u64)) as *const u8, iota(0), 80);
	let h1028 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(56u64)) as *const u8, iota(0), 80);
	let h813 = ld_u64(((cx.fp as u64 + 12032).wrapping_add(72u64)) as *const u8, iota(0), 80);
	'b3: {
		v712 = (if true { AtomicU32::from_ptr((v33.wrapping_add(1024u64) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
		if ((v712 < 256u32)) {
			v717 = v712;
			break 'b3;
		} else {
			v717 = 256u32;
			break 'b3;
		}
	}
	(v719, v720) = (v13, v91);
	'l4: loop {
		'b9: {
			v721 = any(&v719);
			if v721 {
				v726 = clt_r(v720, splat(v717 as u32));
				v727 = and_r(v719, v726);
				v728 = any(&v727);
				if v728 {
					v734 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v727, v720), 4);
					v735 = R(core::array::from_fn(|r| vshlq_u32(v734.0[r], vdupq_n_s32(-5))));
					v736 = add_r(splat(v230 as u32), v735);
					(v739, v740, v741) = (v727, splat(v56 as u32), splat(0u32 as u32));
					'l10: loop {
						'b15: {
							v742 = any(&v739);
							if v742 {
								v766 = cgt_r(sub_r(v740, v741), splat(1u32 as u32));
								v767 = and_r(v739, v766);
								v768 = any(&v767);
								if v768 {
									v772 = R(core::array::from_fn(|r| vshlq_u32(add_r(v741, v740).0[r], vdupq_n_s32(-1))));
									v777 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v767, v772), 136);
									v778 = R(core::array::from_fn(|r| vshlq_u32(v777.0[r], vdupq_n_s32(-5))));
									v782 = cle_r(add_r(v778, mul_r(splat(2u32 as u32), v772)), v736);
									v783 = and_r(v767, v782);
									v784 = bic_r(v767, v782);
									v785 = bsl_r(v783, v772, v741);
									v786 = bsl_r(v784, v772, v740);
									(v739, v740, v741) = (v767, v786, v785);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
						'b18: {
							v746 = add64(splat64(v14 as u64), mul64(cat_w(v741, R([vdupq_n_u32(0); 1])), splat64(136u64 as u64)));
							v749 = add_r(mul_r(and_r(v734, splat(31)), splat(64u32 as u32)), v735);
							v752 = add64(splat64(v32 as u64), mul64(cat_w(v749, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v754 = ld_u32((0u64.wrapping_add((v14 as u64)).wrapping_add(124u64)) as *const u8, ix_on(v727, v741), 136);
							v755 = h755;
							v756 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v727) as u64 * 80)) as *const u64).read_unaligned();
							v758 = (((v756.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v760 = ceq_r(splat(v758 as u32), v754);
							v761 = and_r(v727, v760);
							v762 = any(&v761);
							if v762 {
								v789 = h789;
								v790 = (((cx.fp as u64 + 12032).wrapping_add(first(&v761) as u64 * 80)) as *const u64).read_unaligned();
								v791 = h755;
								v792 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v761) as u64 * 80)) as *const u64).read_unaligned();
								v794 = (((v792.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v796 = v790.wrapping_sub(((v794 as u64)));
								(v799, v800) = (v761, v796);
								break 'b18;
							} else {
								(v799, v800) = (v31, v45);
								break 'b18;
							}
						}
						'b21: {
							v801 = bic_r(v727, v799);
							if ((v758 == 0u32)) {
								v804 = bsl_w(v801, splat64(0u64 as u64), splat64(v800 as u64));
								v808 = v804;
								break 'b21;
							} else {
								v806 = any(&v801);
								if v806 {
									'b31: {
										v825 = h755;
										v826 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v801) as u64 * 80)) as *const u64).read_unaligned();
										v828 = (((v826.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
										v830 = ceq_r(splat(v828 as u32), v754);
										v831 = and_r(v801, v830);
										v832 = any(&v831);
										if v832 {
											v836 = h836;
											v837 = (((cx.fp as u64 + 12032).wrapping_add(8u64).wrapping_add(first(&v831) as u64 * 80)) as *const u64).read_unaligned();
											v838 = h755;
											v839 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v831) as u64 * 80)) as *const u64).read_unaligned();
											v841 = (((v839.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
											v844 = bsl_w(v831, splat64(v837.wrapping_sub(((v841 as u64))) as u64), splat64(v800 as u64));
											v845 = orr_r(v799, v831);
											(v848, v849) = (v845, v844);
											break 'b31;
										} else {
											(v848, v849) = (v799, splat64(v800 as u64));
											break 'b31;
										}
									}
									v850 = bic_r(v801, v848);
									if ((v828 == 0u32)) {
										v853 = bsl_w(v850, splat64(0u64 as u64), v849);
										v808 = v853;
										break 'b21;
									} else {
										v855 = any(&v850);
										if v855 {
											'b55: {
												v857 = h755;
												v858 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v850) as u64 * 80)) as *const u64).read_unaligned();
												v860 = (((v858.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v862 = ceq_r(splat(v860 as u32), v754);
												v863 = and_r(v850, v862);
												v864 = any(&v863);
												if v864 {
													v868 = h868;
													v869 = (((cx.fp as u64 + 12032).wrapping_add(16u64).wrapping_add(first(&v863) as u64 * 80)) as *const u64).read_unaligned();
													v870 = h755;
													v871 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v863) as u64 * 80)) as *const u64).read_unaligned();
													v873 = (((v871.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
													v876 = bsl_w(v863, splat64(v869.wrapping_sub(((v873 as u64))) as u64), v849);
													v877 = orr_r(v848, v863);
													(v880, v881) = (v877, v876);
													break 'b55;
												} else {
													(v880, v881) = (v848, v849);
													break 'b55;
												}
											}
											v882 = bic_r(v850, v880);
											if ((v860 == 0u32)) {
												v885 = bsl_w(v882, splat64(0u64 as u64), v881);
												v808 = v885;
												break 'b21;
											} else {
												v887 = any(&v882);
												if v887 {
													'b67: {
														v889 = h755;
														v890 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v882) as u64 * 80)) as *const u64).read_unaligned();
														v892 = (((v890.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
														v894 = ceq_r(splat(v892 as u32), v754);
														v895 = and_r(v882, v894);
														v896 = any(&v895);
														if v896 {
															v900 = h900;
															v901 = (((cx.fp as u64 + 12032).wrapping_add(24u64).wrapping_add(first(&v895) as u64 * 80)) as *const u64).read_unaligned();
															v902 = h755;
															v903 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v895) as u64 * 80)) as *const u64).read_unaligned();
															v905 = (((v903.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
															v908 = bsl_w(v895, splat64(v901.wrapping_sub(((v905 as u64))) as u64), v881);
															v909 = orr_r(v880, v895);
															(v912, v913) = (v909, v908);
															break 'b67;
														} else {
															(v912, v913) = (v880, v881);
															break 'b67;
														}
													}
													v914 = bic_r(v882, v912);
													if ((v892 == 0u32)) {
														v917 = bsl_w(v914, splat64(0u64 as u64), v913);
														v808 = v917;
														break 'b21;
													} else {
														v919 = any(&v914);
														if v919 {
															'b74: {
																v921 = h755;
																v922 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v914) as u64 * 80)) as *const u64).read_unaligned();
																v924 = (((v922.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
																v926 = ceq_r(splat(v924 as u32), v754);
																v927 = and_r(v914, v926);
																v928 = any(&v927);
																if v928 {
																	v932 = h932;
																	v933 = (((cx.fp as u64 + 12032).wrapping_add(32u64).wrapping_add(first(&v927) as u64 * 80)) as *const u64).read_unaligned();
																	v934 = h755;
																	v935 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v927) as u64 * 80)) as *const u64).read_unaligned();
																	v937 = (((v935.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v940 = bsl_w(v927, splat64(v933.wrapping_sub(((v937 as u64))) as u64), v913);
																	v941 = orr_r(v912, v927);
																	(v944, v945) = (v941, v940);
																	break 'b74;
																} else {
																	(v944, v945) = (v912, v913);
																	break 'b74;
																}
															}
															v946 = bic_r(v914, v944);
															if ((v924 == 0u32)) {
																v949 = bsl_w(v946, splat64(0u64 as u64), v945);
																v808 = v949;
																break 'b21;
															} else {
																v951 = any(&v946);
																if v951 {
																	'b81: {
																		v953 = h755;
																		v954 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v946) as u64 * 80)) as *const u64).read_unaligned();
																		v956 = (((v954.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
																		v958 = ceq_r(splat(v956 as u32), v754);
																		v959 = and_r(v946, v958);
																		v960 = any(&v959);
																		if v960 {
																			v964 = h964;
																			v965 = (((cx.fp as u64 + 12032).wrapping_add(40u64).wrapping_add(first(&v959) as u64 * 80)) as *const u64).read_unaligned();
																			v966 = h755;
																			v967 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v959) as u64 * 80)) as *const u64).read_unaligned();
																			v969 = (((v967.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v972 = bsl_w(v959, splat64(v965.wrapping_sub(((v969 as u64))) as u64), v945);
																			v973 = orr_r(v944, v959);
																			(v976, v977) = (v973, v972);
																			break 'b81;
																		} else {
																			(v976, v977) = (v944, v945);
																			break 'b81;
																		}
																	}
																	v978 = bic_r(v946, v976);
																	if ((v956 == 0u32)) {
																		v981 = bsl_w(v978, splat64(0u64 as u64), v977);
																		v808 = v981;
																		break 'b21;
																	} else {
																		v983 = any(&v978);
																		if v983 {
																			'b88: {
																				v985 = h755;
																				v986 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v978) as u64 * 80)) as *const u64).read_unaligned();
																				v988 = (((v986.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v990 = ceq_r(splat(v988 as u32), v754);
																				v991 = and_r(v978, v990);
																				v992 = any(&v991);
																				if v992 {
																					v996 = h996;
																					v997 = (((cx.fp as u64 + 12032).wrapping_add(48u64).wrapping_add(first(&v991) as u64 * 80)) as *const u64).read_unaligned();
																					v998 = h755;
																					v999 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v991) as u64 * 80)) as *const u64).read_unaligned();
																					v1001 = (((v999.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																					v1004 = bsl_w(v991, splat64(v997.wrapping_sub(((v1001 as u64))) as u64), v977);
																					v1005 = orr_r(v976, v991);
																					(v1008, v1009) = (v1005, v1004);
																					break 'b88;
																				} else {
																					(v1008, v1009) = (v976, v977);
																					break 'b88;
																				}
																			}
																			v1010 = bic_r(v978, v1008);
																			if ((v988 == 0u32)) {
																				v1013 = bsl_w(v1010, splat64(0u64 as u64), v1009);
																				v808 = v1013;
																				break 'b21;
																			} else {
																				v1015 = any(&v1010);
																				if v1015 {
																					'b95: {
																						v1017 = h755;
																						v1018 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1010) as u64 * 80)) as *const u64).read_unaligned();
																						v1020 = (((v1018.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
																						v1022 = ceq_r(splat(v1020 as u32), v754);
																						v1023 = and_r(v1010, v1022);
																						v1024 = any(&v1023);
																						if v1024 {
																							v1028 = h1028;
																							v1029 = (((cx.fp as u64 + 12032).wrapping_add(56u64).wrapping_add(first(&v1023) as u64 * 80)) as *const u64).read_unaligned();
																							v1030 = h755;
																							v1031 = (((cx.fp as u64 + 12032).wrapping_add(64u64).wrapping_add(first(&v1023) as u64 * 80)) as *const u64).read_unaligned();
																							v1033 = (((v1031.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																							v1036 = bsl_w(v1023, splat64(v1029.wrapping_sub(((v1033 as u64))) as u64), v1009);
																							v1037 = orr_r(v1008, v1023);
																							(v1040, v1041) = (v1037, v1036);
																							break 'b95;
																						} else {
																							(v1040, v1041) = (v1008, v1009);
																							break 'b95;
																						}
																					}
																					v1042 = bic_r(v1010, v1040);
																					if ((v1020 == 0u32)) {
																						v1045 = bsl_w(v1042, splat64(0u64 as u64), v1041);
																						v808 = v1045;
																						break 'b21;
																					} else {
																						v1047 = bsl_w(v1042, splat64(0u64 as u64), v1041);
																						v808 = v1047;
																						break 'b21;
																					}
																				} else {
																					v808 = v1009;
																					break 'b21;
																				}
																			}
																		} else {
																			v808 = v977;
																			break 'b21;
																		}
																	}
																} else {
																	v808 = v945;
																	break 'b21;
																}
															}
														} else {
															v808 = v913;
															break 'b21;
														}
													}
												} else {
													v808 = v881;
													break 'b21;
												}
											}
										} else {
											v808 = v849;
											break 'b21;
										}
									}
								} else {
									v808 = splat64(v800 as u64);
									break 'b21;
								}
							}
						}
						'b30: {
							v809 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v727, v741), 136);
							v811 = add64(v808, cat_w(v809, R([vdupq_n_u32(0); 1])));
							v813 = h813;
							v814 = (((cx.fp as u64 + 12032).wrapping_add(72u64).wrapping_add(first(&v727) as u64 * 80)) as *const u64).read_unaligned();
							v815 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v727, v749), 4);
							v817 = and_r(v815, splat(((!2147483648u32)) as u32));
							v819 = ceq_r(v817, splat(0u32 as u32));
							v820 = and_r(v727, v819);
							v821 = (4294967295u32 as u64);
							v822 = bic_r(v727, v820);
							v823 = any(&v822);
							if v823 {
								'b32: {
									v1049 = sub_r(v817, splat(1u32 as u32));
									v1050 = (l64(v811)[first(&v822)] as u64);
									v1052 = eq64(v811, splat64(v1050 as u64));
									v1053 = bic_r(v822, v1052);
									v1054 = (l64(v746)[first(&v822)] as u64);
									v1056 = eq64(v746, splat64(v1054 as u64));
									v1057 = bic_r(v822, v1056);
									v1058 = orr_r(v1053, v1057);
									v1059 = any(&v1058);
									if v1059 {
										v1062 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v822, v811, v746, v814, 0u32, v1049);
										v1066 = v1062;
										break 'b32;
									} else {
										v1064 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v822, v1050, v1054, v814, 0u32, v1049);
										v1066 = v1064;
										break 'b32;
									}
								}
								v1069 = eq64(and_r(v1066, splat64(1u64 as u64)), splat64(0u64 as u64));
								v1070 = and_r(v822, v1069);
								v1072 = bsl_w(v1070, cat_w(v1049, R([vdupq_n_u32(0); 1])), splat64(v821 as u64));
								v1073 = orr_r(v820, v1070);
								v1074 = bic_r(v822, v1073);
								v1075 = any(&v1074);
								if v1075 {
									v1078 = lo::<1, 2>(shr64(v1066, (2u64 as u32) % 64));
									v1081 = cge_r(sub_r(v1078, splat(1u32 as u32)), v817);
									v1082 = and_r(v1074, v1081);
									v1083 = bsl_w(v1082, splat64(v821 as u64), v1072);
									v1084 = orr_r(v1073, v1082);
									v1085 = bic_r(v1074, v1084);
									v1086 = any(&v1085);
									if v1086 {
										v1089 = sub_r(v817, v1078);
										v1092 = ne64(and_r(v1066, splat64(2u64 as u64)), splat64(0u64 as u64));
										v1093 = and_r(v1085, v1092);
										v1094 = cat_w(v1089, R([vdupq_n_u32(0); 1]));
										v1095 = bsl_w(v1093, v1094, v1083);
										v1096 = orr_r(v1084, v1093);
										v1097 = bic_r(v1085, v1096);
										v1099 = ceq_r(v1089, splat(0u32 as u32));
										v1100 = and_r(v1097, v1099);
										v1101 = bsl_w(v1100, splat64(v821 as u64), v1095);
										v1102 = orr_r(v1096, v1100);
										v1103 = bic_r(v1097, v1102);
										v1106 = bsl_w(v1103, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v1094), v1101);
										(v1109, v1110) = (v727, v1106);
										break 'b30;
									} else {
										(v1109, v1110) = (v727, v1083);
										break 'b30;
									}
								} else {
									(v1109, v1110) = (v727, v1072);
									break 'b30;
								}
							} else {
								(v1109, v1110) = (v727, splat64(v821 as u64));
								break 'b30;
							}
						}
						'l30: loop {
							'b41: {
								v1111 = any(&v1109);
								if v1111 {
									v1116 = 1u64.wrapping_shl(32u64 as u32);
									v1119 = ne64(and_r(v1110, splat64(v1116 as u64)), splat64(0u64 as u64));
									v1120 = and_r(v1109, v1119);
									v1121 = any(&v1120);
									if v1121 {
										'b54: {
											v1124 = lo::<1, 2>(v1110);
											v1126 = ceq_r(v1124, splat(0u32 as u32));
											v1127 = and_r(v1120, v1126);
											v1128 = bic_r(v1120, v1127);
											v1129 = any(&v1128);
											if v1129 {
												'b56: {
													v1132 = sub_r(v1124, splat(1u32 as u32));
													v1133 = (l64(v811)[first(&v1128)] as u64);
													v1135 = eq64(v811, splat64(v1133 as u64));
													v1136 = bic_r(v1128, v1135);
													v1137 = (l64(v746)[first(&v1128)] as u64);
													v1139 = eq64(v746, splat64(v1137 as u64));
													v1140 = bic_r(v1128, v1139);
													v1141 = orr_r(v1136, v1140);
													v1142 = any(&v1141);
													if v1142 {
														v1148 = b1_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1128, v811, v746, v814, 0u32, v1132);
														v1152 = v1148;
														break 'b56;
													} else {
														v1150 = b2_clif_f16_get(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1128, v1133, v1137, v814, 0u32, v1132);
														v1152 = v1150;
														break 'b56;
													}
												}
												v1155 = eq64(and_r(v1152, splat64(1u64 as u64)), splat64(0u64 as u64));
												v1156 = and_r(v1128, v1155);
												v1158 = bsl_w(v1156, cat_w(v1132, R([vdupq_n_u32(0); 1])), splat64(v821 as u64));
												v1159 = orr_r(v1127, v1156);
												v1160 = bic_r(v1128, v1159);
												v1161 = any(&v1160);
												if v1161 {
													v1164 = lo::<1, 2>(shr64(v1152, (2u64 as u32) % 64));
													v1167 = cge_r(sub_r(v1164, splat(1u32 as u32)), v1124);
													v1168 = and_r(v1160, v1167);
													v1169 = bsl_w(v1168, splat64(v821 as u64), v1158);
													v1170 = orr_r(v1159, v1168);
													v1171 = bic_r(v1160, v1170);
													v1172 = any(&v1171);
													if v1172 {
														v1175 = sub_r(v1124, v1164);
														v1178 = ne64(and_r(v1152, splat64(2u64 as u64)), splat64(0u64 as u64));
														v1179 = and_r(v1171, v1178);
														v1180 = cat_w(v1175, R([vdupq_n_u32(0); 1]));
														v1181 = bsl_w(v1179, v1180, v1169);
														v1182 = orr_r(v1170, v1179);
														v1183 = bic_r(v1171, v1182);
														v1185 = ceq_r(v1175, splat(0u32 as u32));
														v1186 = and_r(v1183, v1185);
														v1187 = bsl_w(v1186, splat64(v821 as u64), v1181);
														v1188 = orr_r(v1182, v1186);
														v1189 = bic_r(v1183, v1188);
														v1191 = bsl_w(v1189, orr_r(splat64(v1116 as u64), v1180), v1187);
														v1145 = v1191;
														break 'b54;
													} else {
														v1145 = v1169;
														break 'b54;
													}
												} else {
													v1145 = v1158;
													break 'b54;
												}
											} else {
												v1145 = splat64(v821 as u64);
												break 'b54;
											}
										}
										v1146 = bsl_w(v1120, v1145, v1110);
										(v1109, v1110) = (v1120, v1146);
										continue 'l30;
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
							{ let i = words1(v749); stj_u32(v727, (lo::<1, 2>(v1110)), |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							if v728 {
								v1195 = bsl_r(v727, add_r(v720, splat(64u32 as u32)), v720);
								(v719, v720) = (v727, v1195);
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
		(st.add(1184) as *mut R<1>).write_unaligned(v149);
		(st.add(1248) as *mut R<1>).write_unaligned(v154);
		(st.add(1696) as *mut u32).write_unaligned(v230);
		return 3;
	}
}

/// `label_parents`'s region 3 (Split(723, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f3(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v230: u32;
	let mut v1198: u32;
	v149 = (st.add(1184) as *const R<1>).read_unaligned();
	v154 = (st.add(1248) as *const R<1>).read_unaligned();
	v230 = (st.add(1696) as *const u32).read_unaligned();
	v1198 = 0u32;
	(st.add(1184) as *mut R<1>).write_unaligned(v149);
	(st.add(1248) as *mut R<1>).write_unaligned(v154);
	(st.add(1696) as *mut u32).write_unaligned(v230);
	(st.add(1712) as *mut u32).write_unaligned(v1198);
	return 4;
}

/// `label_parents`'s region 4 (Join(214)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f4(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v230: u32;
	let mut v1198: u32;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v13: R<1>;
	let mut v1200: u32;
	let mut v1201: u32;
	let mut v1205: R<2>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v1216: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: bool;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1235: R<1>;
	let mut v1239: u32;
	let mut v1244: u32;
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v149 = (st.add(1184) as *const R<1>).read_unaligned();
	v154 = (st.add(1248) as *const R<1>).read_unaligned();
	v230 = (st.add(1696) as *const u32).read_unaligned();
	v1198 = (st.add(1712) as *const u32).read_unaligned();
	v1200 = 0u32;
	'l1: loop {
		'b6: {
			v1201 = v1200.wrapping_mul(64u32);
			v1205 = add64(splat64(v32 as u64), mul64(cat_w(add_r(splat(v1201 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v1206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1201 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *const u32).add(16 * r))));
			v1207 = ceq_r(v1206, splat(4294967295u32 as u32));
			v1211 = orr_r(v1207, ceq_r(and_r(v1206, splat(2147483648u32 as u32)), splat(0u32 as u32)));
			v1212 = bic_r(v13, v1211);
			v1213 = any(&v1212);
			if v1213 {
				v1216 = and_r(v1206, splat(((!2147483648u32)) as u32));
				v1218 = add_r(v149, R(core::array::from_fn(|r| vshlq_u32(v1216.0[r], vdupq_n_s32(-5)))));
				v1219 = cge_r(v1218, splat(v230 as u32));
				v1223 = and_r(v1219, clt_r(v1218, splat(v230.wrapping_add(64u32) as u32)));
				v1224 = and_r(v1212, v1223);
				v1225 = any(&v1224);
				if v1225 {
					v1229 = mul_r(and_r(v1216, splat(31)), splat(64u32 as u32));
					v1231 = add_r(v1229, sub_r(v1218, splat(v230 as u32)));
					v1235 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1224, v1231), 4);
					{ let v: R<1> = bsl_r(v1224, v1235, v1206); for r in 0..1 { vst1q_u32(((0u64.wrapping_add((v32 as u64)).wrapping_add((v1201 as u64).wrapping_add((cx.lid0 as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v1239 = v1200.wrapping_add(1u32);
		if ((v1239 < 32u32)) {
			v1200 = v1239;
			continue 'l1;
		} else {
			(st.add(1184) as *mut R<1>).write_unaligned(v149);
			(st.add(1248) as *mut R<1>).write_unaligned(v154);
			(st.add(1696) as *mut u32).write_unaligned(v230);
			(st.add(1712) as *mut u32).write_unaligned(v1198);
			return 5;
		}
	}
}

/// `label_parents`'s region 5 (Split(1243, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
unsafe fn b0_label_parents_f5(cx: Cx, st: *mut u8) -> u32 {
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v230: u32;
	let mut v1198: u32;
	let mut v13: R<1>;
	let mut v89: R<1>;
	let mut v15: u64;
	let mut v91: R<1>;
	let mut v32: u64;
	let mut v1244: u32;
	let mut v1248: R<1>;
	let mut v1249: bool;
	let mut v1253: u32;
	let mut v1255: R<1>;
	let mut v1258: R<2>;
	let mut v1259: u32;
	let mut v1260: R<1>;
	let mut v1264: R<1>;
	let mut v1269: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v89 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
	v91 = iota(cx.lid0);
	v32 = (cx.tg as u64 + 0);
	v149 = (st.add(1184) as *const R<1>).read_unaligned();
	v154 = (st.add(1248) as *const R<1>).read_unaligned();
	v230 = (st.add(1696) as *const u32).read_unaligned();
	v1198 = (st.add(1712) as *const u32).read_unaligned();
	v1244 = v1198.wrapping_add(1u32);
	if ((v1244 < 3u32)) {
		v1198 = v1244;
		(st.add(1184) as *mut R<1>).write_unaligned(v149);
		(st.add(1248) as *mut R<1>).write_unaligned(v154);
		(st.add(1696) as *mut u32).write_unaligned(v230);
		(st.add(1712) as *mut u32).write_unaligned(v1198);
		return 4;
	} else {
		v1248 = v154;
		v1249 = any(&v1248);
		if v1249 {
			if v1249 {
				v1253 = 0u32;
				'l7: loop {
					v1255 = add_r(mul_r(v89, splat(32u32 as u32)), splat(v1253 as u32));
					v1258 = add64(splat64(v15 as u64), mul64(cat_w(v1255, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v1259 = v1253.wrapping_mul(64u32);
					v1260 = add_r(splat(v1259 as u32), v91);
					v1264 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1248, v1260), 4);
					{ let i = words1(v1255); stj_u32(v1248, v1264, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v1249 {
						v1269 = v1253.wrapping_add(1u32);
						if v1249 {
							if ((v1269 < 32u32)) {
								v1253 = v1269;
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
