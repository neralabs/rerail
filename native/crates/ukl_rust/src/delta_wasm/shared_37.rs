//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ic_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i702c3d36d97447ef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v77: R<4>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: R<4>;
	let mut v155: u64;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v229: u64;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v171: R<4>;
	let mut v175: R<4>;
	let mut v177: i64;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v185: u64;
	let mut v238: u64;
	let mut v346: u64;
	let mut v121: u64;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v205: R<4>;
	let mut v207: u64;
	let mut v210: u64;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v250: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v258: R<4>;
	let mut v259: u64;
	let mut v261: R<4>;
	let mut v264: u64;
	let mut v267: u64;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v366: R<4>;
	let mut v367: u64;
	let mut v368: u64;
	let mut v369: R<4>;
	let mut v372: u64;
	let mut v375: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v272: u64;
	let mut v380: u64;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: u64;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<4>;
	let mut v321: R<2>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: u64;
	let mut v341: u64;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v402: R<4>;
	let mut v404: u64;
	let mut v407: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i956a659849854fd2(cx, fp.wrapping_add(4096), v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 2]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = lo::<2, 4>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<2, 4>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<2, 4>(cat_w(v59, R([vdupq_n_u32(0); 2]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v100 = sub_r(v90, v91);
								v102 = cgt_r(v100, splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = add_r(v91, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v100.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
									v109 = i94836d66719d5af9(cx, fp.wrapping_add(4096), v103, a0, v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i956a659849854fd2(cx, fp.wrapping_add(4096), v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i956a659849854fd2(cx, fp.wrapping_add(4096), v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 2]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v185 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v207 = (!0u64);
											v185 = v207;
											break 'b34;
										} else {
											v210 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v185 = v210;
											break 'b34;
										}
									}
								}
								v187 = lo::<2, 4>(shr64(v158, (6u64 as u32) % 64));
								v189 = lo::<2, 4>(and_r(v158, splat64(63u64 as u64)));
								v190 = mul_r(splat(8u32 as u32), v187);
								v193 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v190), 1);
								v194 = add_r(v190, splat(8u32 as u32));
								v197 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v194), 1);
								v199 = shrv64(v193, and_r(lo::<2, 4>(cat_w(v189, R([vdupq_n_u32(0); 2]))), splat(63)));
								v200 = shl64(v197, (1u64 as u32) % 64);
								v205 = and_r(orr_r(v199, shlv64(v200, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v189), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v185 as u64));
								v160 = v205;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v166 = mul64(v163, splat64(((((v162 as u32)) as u64)) as u64));
						v167 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v171 = shl64(mul64(v167, splat64(v162.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v175 = add64(splat64(v36 as u64), add64(v171, shr64(v166, (16u64 as u32) % 64)));
						v177 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v178 = add64(v175, splat64(v177 as u64));
						v180 = add64(v178, v160);
						v42 = v180;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v212 = i3c1decf99773ebc6(cx, fp.wrapping_add(4096), v17, a0);
								v213 = (v212 as u64);
								v214 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) };
								v216 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v217 = (v216 as u64);
								v218 = (v32 as u64);
								v223 = v217.wrapping_mul(v218).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v224 = (v213 as u64);
								v225 = cat_w(v214, R([vdupq_n_u32(0); 2]));
								v226 = mul64(v225, splat64(v218 as u64));
								if ((v32 == 0u32)) {
									v238 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v264 = (!0u64);
										v238 = v264;
										break 'b37;
									} else {
										v267 = 1u64.wrapping_shl(v218 as u32).wrapping_sub(1u64);
										v238 = v267;
										break 'b37;
									}
								}
							}
							'b50: {
								v240 = lo::<2, 4>(shr64(v226, (6u64 as u32) % 64));
								v242 = lo::<2, 4>(and_r(v226, splat64(63u64 as u64)));
								v243 = mul_r(splat(8u32 as u32), v240);
								v246 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v243), 1);
								v247 = add_r(v243, splat(8u32 as u32));
								v250 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v247), 1);
								v252 = shrv64(v246, and_r(lo::<2, 4>(cat_w(v242, R([vdupq_n_u32(0); 2]))), splat(63)));
								v253 = shl64(v250, (1u64 as u32) % 64);
								v258 = and_r(orr_r(v252, shlv64(v253, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v242), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v238 as u64));
								v259 = (v34 as u64);
								v261 = add64(splat64(v223 as u64), mul64(v225, splat64(v259 as u64)));
								if ((v34 == 0u32)) {
									v272 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v338 = (!0u64);
										v272 = v338;
										break 'b50;
									} else {
										v341 = 1u64.wrapping_shl(v259 as u32).wrapping_sub(1u64);
										v272 = v341;
										break 'b50;
									}
								}
							}
							v274 = lo::<2, 4>(shr64(v261, (6u64 as u32) % 64));
							v276 = lo::<2, 4>(and_r(v261, splat64(63u64 as u64)));
							v277 = mul_r(splat(8u32 as u32), v274);
							v280 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v277), 1);
							v281 = add_r(v277, splat(8u32 as u32));
							v284 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v281), 1);
							v286 = shrv64(v280, and_r(lo::<2, 4>(cat_w(v276, R([vdupq_n_u32(0); 2]))), splat(63)));
							v287 = shl64(v284, (1u64 as u32) % 64);
							v292 = and_r(orr_r(v286, shlv64(v287, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v276), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v272 as u64));
							v294 = lo::<2, 4>(and_r(v292, splat64(127u64 as u64)));
							v295 = i956a659849854fd2(cx, fp.wrapping_add(4096), v17, a0);
							v296 = shr64(v292, (7u64 as u32) % 64);
							v298 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v299 = cat_w(v294, R([vdupq_n_u32(0); 2]));
							v301 = add64(v296, mul64(v298, v299));
							v303 = ceq_r(v294, splat(0u32 as u32));
							v304 = bic_r(v17, v303);
							v306 = cge_r(v294, splat(64u32 as u32));
							v307 = bic_r(v304, v306);
							v308 = (!0u64);
							v312 = bsl_w(v304, bsl_w(v307, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v299), splat(63))), splat64(1u64 as u64)), splat64(v308 as u64)), splat64(0u64 as u64));
							v314 = lo::<2, 4>(shr64(v301, (6u64 as u32) % 64));
							v316 = lo::<2, 4>(and_r(v301, splat64(63u64 as u64)));
							v317 = mul_r(splat(8u32 as u32), v314);
							v320 = ldg_u64_o((0u64.wrapping_add((v295 as u64))) as *const u8, ix_on(v17, v317), 1);
							v321 = add_r(v317, splat(8u32 as u32));
							v324 = ldg_u64_o((0u64.wrapping_add((v295 as u64))) as *const u8, ix_on(v17, v321), 1);
							v326 = shrv64(v320, and_r(lo::<2, 4>(cat_w(v316, R([vdupq_n_u32(0); 2]))), splat(63)));
							v327 = shl64(v324, (1u64 as u32) % 64);
							v332 = and_r(orr_r(v326, shlv64(v327, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v316), R([vdupq_n_u32(0); 2]))), splat(63)))), v312);
							v334 = add64(splat64(v36 as u64), v258);
							v336 = add64(v334, v332);
							v42 = v336;
							break 'b3;
						} else {
							'b40: {
								v229 = i956a659849854fd2(cx, fp.wrapping_add(4096), v17, a0);
								v230 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v231 = (v34 as u64);
								v232 = mul64(v230, splat64(v231 as u64));
								if ((v34 == 0u32)) {
									v346 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v372 = (!0u64);
										v346 = v372;
										break 'b40;
									} else {
										v375 = 1u64.wrapping_shl(v231 as u32).wrapping_sub(1u64);
										v346 = v375;
										break 'b40;
									}
								}
							}
							'b53: {
								v348 = lo::<2, 4>(shr64(v232, (6u64 as u32) % 64));
								v350 = lo::<2, 4>(and_r(v232, splat64(63u64 as u64)));
								v351 = mul_r(splat(8u32 as u32), v348);
								v354 = ldg_u64_o((0u64.wrapping_add((v229 as u64))) as *const u8, ix_on(v17, v351), 1);
								v355 = add_r(v351, splat(8u32 as u32));
								v358 = ldg_u64_o((0u64.wrapping_add((v229 as u64))) as *const u8, ix_on(v17, v355), 1);
								v360 = shrv64(v354, and_r(lo::<2, 4>(cat_w(v350, R([vdupq_n_u32(0); 2]))), splat(63)));
								v361 = shl64(v358, (1u64 as u32) % 64);
								v366 = and_r(orr_r(v360, shlv64(v361, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v350), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v346 as u64));
								v367 = i3c1decf99773ebc6(cx, fp.wrapping_add(4096), v17, a0);
								v368 = (v32 as u64);
								v369 = mul64(v366, splat64(v368 as u64));
								if ((v32 == 0u32)) {
									v380 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v404 = (!0u64);
										v380 = v404;
										break 'b53;
									} else {
										v407 = 1u64.wrapping_shl(v368 as u32).wrapping_sub(1u64);
										v380 = v407;
										break 'b53;
									}
								}
							}
							v382 = lo::<2, 4>(shr64(v369, (6u64 as u32) % 64));
							v384 = lo::<2, 4>(and_r(v369, splat64(63u64 as u64)));
							v385 = mul_r(splat(8u32 as u32), v382);
							v388 = ldg_u64_o((0u64.wrapping_add((v367 as u64))) as *const u8, ix_on(v17, v385), 1);
							v389 = add_r(v385, splat(8u32 as u32));
							v392 = ldg_u64_o((0u64.wrapping_add((v367 as u64))) as *const u8, ix_on(v17, v389), 1);
							v394 = shrv64(v388, and_r(lo::<2, 4>(cat_w(v384, R([vdupq_n_u32(0); 2]))), splat(63)));
							v395 = shl64(v392, (1u64 as u32) % 64);
							v402 = add64(splat64(v36 as u64), and_r(orr_r(v394, shlv64(v395, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v384), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v380 as u64)));
							v42 = v402;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i702dc558326aa635(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>, a5: bool) -> R<2> {
	let mut v3: R<2>;
	let mut v17: u32;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v395: bool;
	let mut v454: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v495: R<4>;
	let mut v496: u64;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v418: R<2>;
	let mut v525: R<4>;
	let mut v529: R<4>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v430: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v554: u64;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v242: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v562: R<4>;
	let mut v566: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v451: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v645: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v577: bool;
	let mut v648: R<4>;
	let mut v649: u64;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v646: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v657: R<4>;
	let mut v661: R<4>;
	let mut v673: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v694: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v325: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v762: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v769: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v777: R<4>;
	let mut v778: u64;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v786: R<4>;
	let mut v790: R<4>;
	let mut v798: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v813: bool;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v942: R<2>;
	let mut v943: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v827: u64;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v947: bool;
	let mut v835: R<4>;
	let mut v839: R<4>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: u32;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v853: bool;
	let mut v968: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v874: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v991: R<2>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v890: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v996: R<2>;
	let mut v998: R<2>;
	let mut v1001: R<2>;
	let mut v895: R<2>;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v910: R<2>;
	let mut v1019: R<2>;
	let mut v1022: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: u32;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v928: R<2>;
	let mut v931: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v937: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v34 = add64(a0, splat64(184u64 as u64));
		v35 = lda_u64(v34, v3);
		v36 = add64(a0, splat64(176u64 as u64));
		v37 = lda_u64(v36, v3);
		v41 = lda_u32_o(add64(v37, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v42 = i8096fd2ab1584026(cx, fp.wrapping_add(38912), v3, v35, v41);
		if a5 {
			v44 = lda_u64(v36, v3);
			v48 = lda_u32_o(add64(v44, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = sub_r(v48, splat(1u32 as u32));
			v52 = v49;
			break 'b3;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v54 = ceq_r(v42, splat(4294967295u32 as u32));
		v55 = and_r(v3, v54);
		v56 = bic_r(v3, v55);
		v57 = any(&v56);
		if v57 {
			'b11: {
				v59 = lda_u64(v36, v56);
				v61 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v63 = lda_u32_o(add64(v59, v61), v56);
				v67 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v56, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = lda_u64(v36, v68);
						v76 = lda_u32_o(add64(v74, v61), v68);
						v78 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v79 = add64(a0, splat64(192u64 as u64));
						v80 = lda_u64(v79, v68);
						v81 = lda_u64(v79, v68);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = lda_u32(v82, v68);
						v85 = lda_u32_o(add64(v81, splat64(324u64 as u64)), v68);
						v92 = lda_u32_o(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
						v94 = i58c4101c20c1db75(cx, fp.wrapping_add(38912), v68, a0, v42, v78, v92);
						v95 = lda_u64(v34, v68);
						v96 = add64(a0, splat64(208u64 as u64));
						v97 = i38e8d9c44228eb5b(cx, fp.wrapping_add(38912), v68, v95, v96, v42);
						v99 = ceq_r(v94, splat(4294967295u32 as u32));
						v100 = and_r(v68, v99);
						v101 = any(&v100);
						if v101 {
							'b17: {
								v111 = cne_r(v97, splat(4294967295u32 as u32));
								v112 = and_r(v100, v111);
								v113 = bic_r(v100, v111);
								v114 = any(&v112);
								if v114 {
									v122 = i014b0980e83c0e10(cx, fp.wrapping_add(38912), v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
									v125 = v122;
									break 'b17;
								} else {
									v125 = splat(v17 as u32);
									break 'b17;
								}
							}
							v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
							v128 = orr_r(v55, v100);
							(v117, v118) = (v128, v127);
							break 'b14;
						} else {
							(v117, v118) = (v55, splat(0u32 as u32));
							break 'b14;
						}
					}
					v119 = bic_r(v68, v117);
					v120 = any(&v119);
					if v120 {
						v130 = lda_u64(v36, v119);
						v132 = lda_u32_o(add64(v130, v61), v119);
						v135 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v136 = lda_u64(v34, v119);
						v143 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
						v144 = ceq_r(v143, splat(4294967295u32 as u32));
						v146 = and_r(v135, v144);
						v147 = and_r(v119, v146);
						v148 = bsl_r(v147, splat(0u32 as u32), v118);
						v149 = orr_r(v117, v147);
						v150 = bic_r(v119, v149);
						v151 = any(&v150);
						if v151 {
							'b34: {
								v154 = v135;
								v155 = and_r(v150, v154);
								v156 = bic_r(v150, v154);
								v157 = any(&v155);
								if v157 {
									v160 = v144;
									v161 = bic_r(v155, v160);
									v162 = any(&v161);
									if v162 {
										'b48: {
											v179 = fla((fp as u64).wrapping_add(44800), 80);
											v180 = (l64(a0)[first(&v161) & 7] as u64);
											v182 = eq64(a0, splat64(v180 as u64));
											v183 = bic_r(v161, v182);
											v184 = any(&v183);
											if v184 {
												id2aa1989480f0019(cx, fp.wrapping_add(48128), v161, a0, v143);
												v188 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											} else {
												ie5f0a6a442c06732(cx, fp.wrapping_add(48128), v161, v180, v143);
												v192 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											}
										}
										v196 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v197 = bsl_r(v161, v196, splat(0u32 as u32));
										v165 = v197;
										break 'b34;
									} else {
										v165 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v165 = splat(v17 as u32);
									break 'b34;
								}
							}
							'b49: {
								v166 = bsl_r(v156, splat(0u32 as u32), v165);
								v167 = lda_u64(v34, v150);
								v168 = i38e8d9c44228eb5b(cx, fp.wrapping_add(38912), v150, v167, v96, v42);
								v169 = lda_u64(v36, v150);
								v171 = lda_u32_o(add64(v169, v61), v150);
								v174 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v175 = v174;
								v176 = and_r(v150, v175);
								v177 = any(&v176);
								if v177 {
									v199 = lda_u64(v79, v176);
									v200 = lda_u64(v79, v176);
									v201 = lda_u32(v82, v176);
									v203 = lda_u32_o(add64(v200, splat64(324u64 as u64)), v176);
									v210 = lda_u32_o(add64(v199, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v201), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v176);
									v213 = bsl_r(v176, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v174);
									v216 = v213;
									break 'b49;
								} else {
									v216 = v174;
									break 'b49;
								}
							}
							'b61: {
								v217 = fla((fp as u64).wrapping_add(13056), 384);
								v218 = fla((fp as u64).wrapping_add(25344), 384);
								v219 = (l64(a0)[first(&v150) & 7] as u64);
								v221 = eq64(a0, splat64(v219 as u64));
								v222 = bic_r(v150, v221);
								v223 = any(&v222);
								if v223 {
									ie94a3136d34b8c3c(cx, fp.wrapping_add(38912), v150, a0, a1, v42, v94);
									v226 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								} else {
									if45a87e43cc40c6e(cx, fp.wrapping_add(38912), v150, v219, a1, v42, v94);
									v230 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25344), &v150, 384);
							ic27cdf732c3ca92a(cx, fp.wrapping_add(38912), v150, a0, v217, a1, v42, v168);
							v235 = iefd9649b1efbedb3(cx, fp.wrapping_add(38912), v150, v217);
							(v237, v238, v239, v240, v241) = (v150, v235, v149, splat(0u32 as u32), v148);
							'l67: loop {
								'b84: {
									v242 = any(&v237);
									if v242 {
										v251 = cne_r(v238, splat(4294967295u32 as u32));
										v252 = and_r(v237, v251);
										v253 = any(&v252);
										if v253 {
											'b100: {
												v256 = and_r(v252, v154);
												v257 = any(&v256);
												if v257 {
													'b109: {
														v260 = cge_r(v238, v166);
														v261 = v260;
														v262 = bic_r(v256, v261);
														v263 = any(&v262);
														if v263 {
															v273 = if831128beabe879b(cx, fp.wrapping_add(38912), v262, a0, v143, v238);
															v275 = bsl_r(v262, ceq_r(v273, R([vdupq_n_u32(0); 2])), v260);
															v278 = v275;
															break 'b109;
														} else {
															v278 = v260;
															break 'b109;
														}
													}
													v279 = bsl_r(v256, v278, v135);
													v266 = v279;
													break 'b100;
												} else {
													v266 = v135;
													break 'b100;
												}
											}
											'b120: {
												v267 = v266;
												v268 = and_r(v252, v267);
												v269 = bic_r(v252, v268);
												v270 = bic_r(v269, v239);
												v271 = any(&v270);
												if v271 {
													v281 = i70cd42f9a2459a08(cx, fp.wrapping_add(49664), v270, a0, a1, v42, v94, v238, splat(4294967295u32 as u32));
													v283 = ceq_r(v281, R([vdupq_n_u32(0); 2]));
													v284 = and_r(v270, v283);
													v285 = orr_r(v268, v284);
													v286 = bic_r(v270, v285);
													v287 = bic_r(v286, v239);
													v288 = any(&v287);
													if v288 {
														'b135: {
															v297 = cne_r(v168, splat(4294967295u32 as u32));
															v298 = v297;
															v299 = and_r(v287, v298);
															v300 = any(&v299);
															if v300 {
																v303 = lda_u64(v34, v299);
																v304 = ibcefc059caa6c234(cx, fp.wrapping_add(38912), v299, a0, v303, v96, v42, v168, v94, v238, v216);
																v306 = bsl_r(v299, ceq_r(v304, R([vdupq_n_u32(0); 2])), v297);
																v309 = v306;
																break 'b135;
															} else {
																v309 = v297;
																break 'b135;
															}
														}
														v310 = v309;
														v311 = and_r(v287, v310);
														v312 = orr_r(v285, v311);
														v313 = bic_r(v287, v312);
														v314 = bic_r(v313, v239);
														v315 = any(&v314);
														if v315 {
															v317 = i183c43c9098ba5cc(cx, fp.wrapping_add(38912), v314, a0, a1, v238, splat((1i64 as i32) as u32), a3, a4, v240);
															v318 = bsl_r(v314, v317, v240);
															if a2 {
																v321 = bsl_r(v314, v317, v241);
																v322 = orr_r(v239, v314);
																(v291, v292, v293) = (v322, v318, v321);
																break 'b120;
															} else {
																(v291, v292, v293) = (v239, v318, v241);
																break 'b120;
															}
														} else {
															(v291, v292, v293) = (v239, v240, v241);
															break 'b120;
														}
													} else {
														(v291, v292, v293) = (v239, v240, v241);
														break 'b120;
													}
												} else {
													(v291, v292, v293) = (v239, v240, v241);
													break 'b120;
												}
											}
											v294 = bic_r(v252, v291);
											v295 = any(&v294);
											if v295 {
												v325 = iefd9649b1efbedb3(cx, fp.wrapping_add(38912), v294, v217);
												(v237, v238, v239, v240, v241) = (v294, v325, v291, v292, v293);
												continue 'l67;
											} else {
												(v244, v245, v246) = (v291, v292, v293);
												break 'b84;
											}
										} else {
											(v244, v245, v246) = (v239, v240, v241);
											break 'b84;
										}
									} else {
										(v244, v245, v246) = (v239, v240, v241);
										break 'b84;
									}
								}
								v247 = bic_r(v150, v244);
								v248 = any(&v247);
								if v248 {
									'b112: {
										v329 = cne_r(v168, splat(4294967295u32 as u32));
										v330 = and_r(v247, v329);
										v331 = bic_r(v247, v329);
										v332 = any(&v330);
										if v332 {
											v335 = i014b0980e83c0e10(cx, fp.wrapping_add(38912), v330, a0, a1, v168, a2, a3, a4, v245);
											v338 = v335;
											break 'b112;
										} else {
											v338 = splat(v17 as u32);
											break 'b112;
										}
									}
									v340 = bsl_r(v247, bsl_r(v331, v245, v338), v246);
									v341 = orr_r(v244, v247);
									(v104, v105, v106) = (v341, v340, v245);
									break 'b11;
								} else {
									(v104, v105, v106) = (v244, v246, v245);
									break 'b11;
								}
							}
						} else {
							(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v104, v105, v106) = (v55, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v107 = bic_r(v56, v104);
			v108 = any(&v107);
			if v108 {
				'b26: {
					v343 = lda_u64(v34, v107);
					v344 = add64(a0, splat64(208u64 as u64));
					v345 = i270af7355fdaf75b(cx, fp.wrapping_add(38912), v107, v343, v344, v42);
					v347 = cne_r(v345, splat(4294967295u32 as u32));
					v348 = and_r(v107, v347);
					v349 = any(&v348);
					if v349 {
						v352 = fla((fp as u64).wrapping_add(38912), 56);
						cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v348, 56);
						v354 = fla((fp as u64).wrapping_add(38920), 56);
						v355 = ld_u64(((fp as u64).wrapping_add(38920)) as *const u8, iota(0), 56);
						v360 = lda_u32_o(add64(v355, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v345)), R([vdupq_n_u32(0); 2]))), v348);
						v361 = ie6ecf062b3af6037(cx, fp.wrapping_add(38912), v348, v344, v345);
						v363 = cge_r(v360, v361);
						v364 = and_r(v348, v363);
						v365 = bsl_r(v364, splat(0u32 as u32), v105);
						v366 = orr_r(v104, v364);
						v367 = bic_r(v348, v366);
						v368 = any(&v367);
						if v368 {
							v377 = fla((fp as u64).wrapping_add(44544), 56);
							cpy(at((fp as u64).wrapping_add(44544), iota(0), 56), l64(v344), &v367, 56);
							v379 = ld_u64(((fp as u64).wrapping_add(44544)) as *const u8, iota(0), 56);
							v380 = fla((fp as u64).wrapping_add(44576), 56);
							v381 = ld_u32(((fp as u64).wrapping_add(44576)) as *const u8, iota(0), 56);
							v386 = lda_u32_o(add64(v379, mul64(cat_w(add_r(v381, v345), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v367);
							v387 = i3156f28262064e8b(cx, fp.wrapping_add(47104), v367, a0, v386);
							(v390, v391, v392, v393, v394) = (v367, v360, v366, v106, v365);
							'l29: loop {
								'b45: {
									v395 = any(&v390);
									if v395 {
										v405 = clt_r(v391, v361);
										v406 = and_r(v390, v405);
										v407 = any(&v406);
										if v407 {
											'b57: {
												v410 = i28bff93f3d188b52(cx, fp.wrapping_add(38912), v406, a0);
												v412 = ne64(v410, splat64(0u64 as u64));
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													{ let mut b = bits(&v413); if b != 0 { let a = l64(add64(v410, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v421 = i0995e18f01bafdb7(cx, fp.wrapping_add(38912), v406, a0, a1, v387, v391);
												v423 = ceq_r(v421, R([vdupq_n_u32(0); 2]));
												v424 = and_r(v406, v423);
												v425 = bic_r(v406, v424);
												v426 = bic_r(v425, v392);
												v427 = any(&v426);
												if v427 {
													v430 = lda_u64(add64(v387, splat64(600u64 as u64)), v426);
													v436 = lda_u32(add64(v387, add64(v430, mul64(splat64(4u64 as u64), cat_w(v391, R([vdupq_n_u32(0); 2]))))), v426);
													v437 = i183c43c9098ba5cc(cx, fp.wrapping_add(38912), v426, a0, a1, v391, v436, a3, a4, v393);
													v438 = bsl_r(v426, v437, v393);
													if a2 {
														v447 = bsl_r(v426, v437, v394);
														v448 = orr_r(v392, v426);
														(v441, v442, v443) = (v448, v438, v447);
														break 'b70;
													} else {
														(v441, v442, v443) = (v392, v438, v394);
														break 'b70;
													}
												} else {
													(v441, v442, v443) = (v392, v393, v394);
													break 'b70;
												}
											}
											v444 = bic_r(v406, v441);
											v445 = any(&v444);
											if v445 {
												v451 = add_r(v391, splat(1u32 as u32));
												(v390, v391, v392, v393, v394) = (v444, v451, v441, v442, v443);
												continue 'l29;
											} else {
												(v397, v398, v399) = (v441, v442, v443);
												break 'b45;
											}
										} else {
											(v397, v398, v399) = (v392, v393, v394);
											break 'b45;
										}
									} else {
										(v397, v398, v399) = (v392, v393, v394);
										break 'b45;
									}
								}
								v400 = bic_r(v367, v397);
								v401 = bsl_r(v400, v398, v399);
								v402 = orr_r(v397, v400);
								(v371, v372, v373) = (v402, v401, v398);
								break 'b26;
							}
						} else {
							(v371, v372, v373) = (v366, v365, v106);
							break 'b26;
						}
					} else {
						(v371, v372, v373) = (v104, v105, v106);
						break 'b26;
					}
				}
				v374 = bic_r(v107, v371);
				v375 = any(&v374);
				if v375 {
					v454 = fla((fp as u64).wrapping_add(38912), 56);
					cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v374, 56);
					v456 = fla((fp as u64).wrapping_add(38952), 56);
					v457 = ld_u32(((fp as u64).wrapping_add(38952)) as *const u8, iota(0), 56);
					v458 = cle_r(v457, splat(1u32 as u32));
					v459 = v458;
					v460 = bic_r(v374, v459);
					v461 = fla((fp as u64).wrapping_add(38956), 56);
					v462 = ld_u32(((fp as u64).wrapping_add(38956)) as *const u8, iota(0), 56);
					v466 = ceq_r(orr_r(v458, ceq_r(v462, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v467 = and_r(v374, v466);
					v468 = bsl_r(v467, splat(0u32 as u32), v372);
					v469 = orr_r(v371, v467);
					v470 = bic_r(v374, v469);
					v471 = any(&v470);
					if v471 {
						'b54: {
							v474 = lda_u64(v34, v470);
							v475 = mul_r(splat(8u32 as u32), v42);
							v481 = lda_u32_o(add64(v474, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v482 = lda_u64(v34, v470);
							v488 = lda_u32_o(add64(v482, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v489 = ceq_r(v481, splat(4294967295u32 as u32));
							v490 = v489;
							v491 = bic_r(v470, v490);
							v492 = any(&v491);
							if v492 {
								'b58: {
									v495 = fla((fp as u64).wrapping_add(44800), 80);
									v496 = (l64(a0)[first(&v491) & 7] as u64);
									v498 = eq64(a0, splat64(v496 as u64));
									v499 = bic_r(v491, v498);
									v500 = any(&v499);
									if v500 {
										id2aa1989480f0019(cx, fp.wrapping_add(48128), v491, a0, v481);
										v525 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									} else {
										ie5f0a6a442c06732(cx, fp.wrapping_add(48128), v491, v496, v481);
										v529 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									}
								}
								v533 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v534 = bsl_r(v491, v533, splat(0u32 as u32));
								v503 = v534;
								break 'b54;
							} else {
								v503 = splat(0u32 as u32);
								break 'b54;
							}
						}
						'b66: {
							v504 = lda_u64(v36, v470);
							v506 = lda_u32_o(add64(v504, v61), v470);
							v510 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v506.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v511 = bic_r(v470, v510);
							v513 = bsl_r(v511, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v514 = i8b2b87351bb9cec4(cx, fp.wrapping_add(38912), v470, a0);
							v515 = v513;
							v516 = i0563a662b96a799b(cx, fp.wrapping_add(38912), v470, v344, v515, v514);
							v517 = sub_r(R([vdupq_n_u32(0); 2]), v515);
							v518 = i0563a662b96a799b(cx, fp.wrapping_add(38912), v470, v344, v517, v514);
							v520 = ceq_r(v488, splat(4294967295u32 as u32));
							v521 = and_r(v470, v520);
							v522 = any(&v521);
							if v522 {
								v538 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
								v539 = and_r(v521, v538);
								v540 = bsl_r(v539, splat(0u32 as u32), v468);
								v541 = orr_r(v469, v539);
								v542 = bic_r(v521, v541);
								v543 = any(&v542);
								if v543 {
									'b79: {
										v552 = fla((fp as u64).wrapping_add(13312), 384);
										v553 = fla((fp as u64).wrapping_add(25600), 384);
										v554 = (l64(a0)[first(&v542) & 7] as u64);
										v556 = eq64(a0, splat64(v554 as u64));
										v557 = bic_r(v542, v556);
										v558 = any(&v557);
										if v558 {
											i846ba6f6cb546105(cx, fp.wrapping_add(38912), v542, a0, v481);
											v562 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										} else {
											i7e5b3182e06603c7(cx, fp.wrapping_add(38912), v542, v554, v481);
											v566 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25600), &v542, 384);
									v570 = iefd9649b1efbedb3(cx, fp.wrapping_add(38912), v542, v552);
									(v572, v573, v574, v575, v576) = (v542, v570, v541, v373, v540);
									'l85: loop {
										'b105: {
											v577 = any(&v572);
											if v577 {
												v587 = cne_r(v573, splat(4294967295u32 as u32));
												v588 = and_r(v572, v587);
												v589 = any(&v588);
												if v589 {
													'b121: {
														v592 = i70cd42f9a2459a08(cx, fp.wrapping_add(38912), v588, a0, a1, v42, v481, v573, v52);
														v593 = ceq_r(v592, R([vdupq_n_u32(0); 2]));
														v594 = v593;
														v595 = bic_r(v588, v594);
														v596 = any(&v595);
														if v596 {
															v599 = i844dd274c26df6fb(cx, fp.wrapping_add(38912), v595, a0, a1, v42, v573, (-1i64 as i32));
															v601 = bsl_r(v595, ceq_r(v599, R([vdupq_n_u32(0); 2])), v593);
															v604 = v601;
															break 'b121;
														} else {
															v604 = v593;
															break 'b121;
														}
													}
													'b138: {
														v605 = v604;
														v606 = and_r(v588, v605);
														v607 = bic_r(v588, v606);
														v608 = bic_r(v607, v574);
														v609 = any(&v608);
														if v609 {
															'b144: {
																v611 = i886e042d65886c3e(cx, fp.wrapping_add(38912), v608, a0, a1, v42, a5, v573, v517, v481, a3, a4, v575);
																v612 = bsl_r(v608, v611, v575);
																if a2 {
																	v622 = bsl_r(v608, cgt_r(v612, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																	v625 = v622;
																	break 'b144;
																} else {
																	v625 = splat(if a2 { u32::MAX } else { 0 });
																	break 'b144;
																}
															}
															v626 = v625;
															v627 = and_r(v608, v626);
															v628 = bsl_r(v627, v612, v576);
															v629 = orr_r(v574, v627);
															(v615, v616, v617) = (v629, v612, v628);
															break 'b138;
														} else {
															(v615, v616, v617) = (v574, v575, v576);
															break 'b138;
														}
													}
													v618 = bic_r(v588, v615);
													v619 = any(&v618);
													if v619 {
														v631 = iefd9649b1efbedb3(cx, fp.wrapping_add(38912), v618, v552);
														(v572, v573, v574, v575, v576) = (v618, v631, v615, v616, v617);
														continue 'l85;
													} else {
														(v579, v580, v581) = (v615, v616, v617);
														break 'b105;
													}
												} else {
													(v579, v580, v581) = (v574, v575, v576);
													break 'b105;
												}
											} else {
												(v579, v580, v581) = (v574, v575, v576);
												break 'b105;
											}
										}
										v582 = bic_r(v542, v579);
										v583 = bsl_r(v582, v580, v581);
										v584 = orr_r(v579, v582);
										(v546, v547, v548) = (v584, v580, v583);
										break 'b66;
									}
								} else {
									(v546, v547, v548) = (v541, v373, v540);
									break 'b66;
								}
							} else {
								(v546, v547, v548) = (v469, v373, v468);
								break 'b66;
							}
						}
						v549 = bic_r(v470, v546);
						v550 = any(&v549);
						if v550 {
							'b88: {
								v634 = i28bff93f3d188b52(cx, fp.wrapping_add(38912), v549, a0);
								v635 = v516;
								v636 = and_r(v549, v635);
								v637 = bic_r(v549, v635);
								v638 = any(&v636);
								if v638 {
									v641 = bic_r(v636, v520);
									v642 = any(&v641);
									if v642 {
										'b106: {
											v648 = fla((fp as u64).wrapping_add(44800), 80);
											v649 = (l64(a0)[first(&v641) & 7] as u64);
											v651 = eq64(a0, splat64(v649 as u64));
											v652 = bic_r(v641, v651);
											v653 = any(&v652);
											if v653 {
												id2aa1989480f0019(cx, fp.wrapping_add(48128), v641, a0, v488);
												v657 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											} else {
												ie5f0a6a442c06732(cx, fp.wrapping_add(48128), v641, v649, v488);
												v661 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											}
										}
										v665 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v666 = bsl_r(v641, v665, splat(0u32 as u32));
										v645 = v666;
										break 'b88;
									} else {
										v645 = splat(0u32 as u32);
										break 'b88;
									}
								} else {
									v645 = splat(v17 as u32);
									break 'b88;
								}
							}
							v646 = bsl_r(v637, v503, v645);
							(v668, v669, v670, v671, v672) = (v549, v503, v546, v547, v548);
							'l97: loop {
								'b117: {
									v673 = any(&v668);
									if v673 {
										v682 = clt_r(v669, v646);
										v683 = and_r(v668, v682);
										v684 = any(&v683);
										if v684 {
											'b132: {
												v688 = ne64(v634, splat64(0u64 as u64));
												v689 = and_r(v683, v688);
												v690 = any(&v689);
												if v690 {
													{ let mut b = bits(&v689); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v697 = if831128beabe879b(cx, fp.wrapping_add(38912), v683, a0, v488, v669);
												v698 = ceq_r(v697, R([vdupq_n_u32(0); 2]));
												v699 = v698;
												v700 = bic_r(v683, v699);
												v701 = any(&v700);
												if v701 {
													v703 = i70cd42f9a2459a08(cx, fp.wrapping_add(38912), v700, a0, a1, v42, v488, v669, v52);
													v705 = bsl_r(v700, ceq_r(v703, R([vdupq_n_u32(0); 2])), v698);
													v708 = v705;
													break 'b147;
												} else {
													v708 = v698;
													break 'b147;
												}
											}
											'b157: {
												v709 = v708;
												v710 = bic_r(v683, v709);
												v711 = any(&v710);
												if v711 {
													v713 = i844dd274c26df6fb(cx, fp.wrapping_add(38912), v710, a0, a1, v42, v669, (1i64 as i32));
													v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 2])), v708);
													v718 = v715;
													break 'b157;
												} else {
													v718 = v708;
													break 'b157;
												}
											}
											'b169: {
												v719 = v718;
												v720 = and_r(v683, v719);
												v721 = bic_r(v683, v720);
												v722 = bic_r(v721, v670);
												v723 = any(&v722);
												if v723 {
													'b174: {
														v725 = i886e042d65886c3e(cx, fp.wrapping_add(38912), v722, a0, a1, v42, a5, v669, v515, v488, a3, a4, v671);
														v726 = bsl_r(v722, v725, v671);
														if a2 {
															v736 = bsl_r(v722, cgt_r(v726, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
															v739 = v736;
															break 'b174;
														} else {
															v739 = splat(if a2 { u32::MAX } else { 0 });
															break 'b174;
														}
													}
													v740 = v739;
													v741 = and_r(v722, v740);
													v742 = bsl_r(v741, v726, v672);
													v743 = orr_r(v670, v741);
													(v729, v730, v731) = (v743, v726, v742);
													break 'b169;
												} else {
													(v729, v730, v731) = (v670, v671, v672);
													break 'b169;
												}
											}
											v732 = bic_r(v683, v729);
											v733 = any(&v732);
											if v733 {
												v745 = add_r(v669, splat(1u32 as u32));
												(v668, v669, v670, v671, v672) = (v732, v745, v729, v730, v731);
												continue 'l97;
											} else {
												(v675, v676, v677) = (v729, v730, v731);
												break 'b117;
											}
										} else {
											(v675, v676, v677) = (v670, v671, v672);
											break 'b117;
										}
									} else {
										(v675, v676, v677) = (v670, v671, v672);
										break 'b117;
									}
								}
								v678 = bic_r(v549, v675);
								v679 = any(&v678);
								if v679 {
									v750 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
									v751 = and_r(v678, v750);
									v752 = bsl_r(v751, v676, v677);
									v753 = orr_r(v675, v751);
									v754 = bic_r(v678, v753);
									v755 = any(&v754);
									if v755 {
										(v760, v761) = (v754, v488);
										'l141: loop {
											'b156: {
												v762 = any(&v760);
												if v762 {
													v769 = cne_r(v761, splat(4294967295u32 as u32));
													v772 = and_r(v769, cne_r(v761, v481));
													v773 = and_r(v760, v772);
													v774 = any(&v773);
													if v774 {
														'b164: {
															v777 = fla((fp as u64).wrapping_add(13824), 80);
															v778 = (l64(a0)[first(&v773) & 7] as u64);
															v780 = eq64(a0, splat64(v778 as u64));
															v781 = bic_r(v773, v780);
															v782 = any(&v781);
															if v782 {
																id2aa1989480f0019(cx, fp.wrapping_add(38912), v773, a0, v761);
																v786 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															} else {
																ie5f0a6a442c06732(cx, fp.wrapping_add(38912), v773, v778, v761);
																v790 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															}
														}
														v794 = ld_u32(((fp as u64).wrapping_add(13824).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v795 = bsl_r(v773, v794, v761);
														v796 = bic_r(v773, v753);
														(v760, v761) = (v796, v795);
														continue 'l141;
													} else {
														break 'b156;
													}
												} else {
													break 'b156;
												}
											}
											'b166: {
												v765 = ceq_r(v761, v481);
												v766 = and_r(v754, v765);
												v767 = any(&v766);
												if v767 {
													v798 = bsl_r(v766, v488, v761);
													(v807, v808, v809, v810, v811, v812) = (v766, v798, splat(v17 as u32), v753, v676, v752);
													'l165: loop {
														'b179: {
															v813 = any(&v807);
															if v813 {
																v820 = cne_r(v808, v481);
																v821 = and_r(v807, v820);
																v822 = any(&v821);
																if v822 {
																	'b185: {
																		v825 = fla((fp as u64).wrapping_add(13824), 80);
																		v826 = fla((fp as u64).wrapping_add(16384), 80);
																		v827 = (l64(a0)[first(&v821) & 7] as u64);
																		v829 = eq64(a0, splat64(v827 as u64));
																		v830 = bic_r(v821, v829);
																		v831 = any(&v830);
																		if v831 {
																			id2aa1989480f0019(cx, fp.wrapping_add(38912), v821, a0, v808);
																			v835 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		} else {
																			ie5f0a6a442c06732(cx, fp.wrapping_add(38912), v821, v827, v808);
																			v839 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v821, 80);
																	v844 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v845 = bsl_r(v821, v844, v809);
																	v846 = i19b045b2055f7c62(cx, fp.wrapping_add(38912), v821, v825);
																	(v848, v849, v850, v851, v852) = (v821, 0u32, v810, v811, v812);
																	'l189: loop {
																		'b197: {
																			v853 = any(&v848);
																			if v853 {
																				v862 = clt_r(splat(v849 as u32), v846);
																				v863 = and_r(v848, v862);
																				v864 = any(&v863);
																				if v864 {
																					'b203: {
																						v868 = ne64(v634, splat64(0u64 as u64));
																						v869 = and_r(v863, v868);
																						v870 = any(&v869);
																						if v870 {
																							{ let mut b = bits(&v869); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v877 = i32aa930fff269828(cx, fp.wrapping_add(38912), v863, a0, v825, splat(v849 as u32));
																						v878 = ceq_r(v877, splat(4294967295u32 as u32));
																						v880 = orr_r(v878, cge_r(v877, v503));
																						v881 = v880;
																						v882 = bic_r(v863, v881);
																						v883 = any(&v882);
																						if v883 {
																							v885 = if831128beabe879b(cx, fp.wrapping_add(38912), v882, a0, v845, v877);
																							v887 = bsl_r(v882, ceq_r(v885, R([vdupq_n_u32(0); 2])), v880);
																							v890 = v887;
																							break 'b209;
																						} else {
																							v890 = v880;
																							break 'b209;
																						}
																					}
																					'b215: {
																						v891 = v890;
																						v892 = bic_r(v863, v891);
																						v893 = any(&v892);
																						if v893 {
																							v895 = i70cd42f9a2459a08(cx, fp.wrapping_add(38912), v892, a0, a1, v42, v481, v877, v52);
																							v897 = bsl_r(v892, ceq_r(v895, R([vdupq_n_u32(0); 2])), v890);
																							v900 = v897;
																							break 'b215;
																						} else {
																							v900 = v890;
																							break 'b215;
																						}
																					}
																					'b223: {
																						v901 = v900;
																						v902 = bic_r(v863, v901);
																						v903 = any(&v902);
																						if v903 {
																							v905 = i844dd274c26df6fb(cx, fp.wrapping_add(38912), v902, a0, a1, v42, v877, (-1i64 as i32));
																							v907 = bsl_r(v902, ceq_r(v905, R([vdupq_n_u32(0); 2])), v900);
																							v910 = v907;
																							break 'b223;
																						} else {
																							v910 = v900;
																							break 'b223;
																						}
																					}
																					'b231: {
																						v911 = v910;
																						v912 = and_r(v863, v911);
																						v913 = bic_r(v863, v912);
																						v914 = bic_r(v913, v850);
																						v915 = any(&v914);
																						if v915 {
																							'b232: {
																								v917 = i886e042d65886c3e(cx, fp.wrapping_add(38912), v914, a0, a1, v42, a5, v877, v517, v481, a3, a4, v851);
																								v918 = bsl_r(v914, v917, v851);
																								if a2 {
																									v928 = bsl_r(v914, cgt_r(v918, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																									v931 = v928;
																									break 'b232;
																								} else {
																									v931 = splat(if a2 { u32::MAX } else { 0 });
																									break 'b232;
																								}
																							}
																							v932 = v931;
																							v933 = and_r(v914, v932);
																							v934 = bsl_r(v933, v918, v852);
																							v935 = orr_r(v850, v933);
																							(v921, v922, v923) = (v935, v918, v934);
																							break 'b231;
																						} else {
																							(v921, v922, v923) = (v850, v851, v852);
																							break 'b231;
																						}
																					}
																					v924 = bic_r(v863, v921);
																					v925 = any(&v924);
																					if v925 {
																						v937 = v849.wrapping_add(1u32);
																						(v848, v849, v850, v851, v852) = (v924, v937, v921, v922, v923);
																						continue 'l189;
																					} else {
																						(v855, v856, v857) = (v921, v922, v923);
																						break 'b197;
																					}
																				} else {
																					(v855, v856, v857) = (v850, v851, v852);
																					break 'b197;
																				}
																			} else {
																				(v855, v856, v857) = (v850, v851, v852);
																				break 'b197;
																			}
																		}
																		v858 = bic_r(v821, v855);
																		v859 = bsl_r(v858, v845, v808);
																		(v807, v808, v809, v810, v811, v812) = (v858, v859, v845, v855, v856, v857);
																		continue 'l165;
																	}
																} else {
																	break 'b179;
																}
															} else {
																break 'b179;
															}
														}
														v815 = bic_r(v766, v810);
														v816 = bsl_r(v815, v811, v812);
														v817 = orr_r(v810, v815);
														(v801, v802, v803) = (v817, v811, v816);
														break 'b166;
													}
												} else {
													(v801, v802, v803) = (v753, v676, v752);
													break 'b166;
												}
											}
											v804 = bic_r(v754, v801);
											v805 = any(&v804);
											if v805 {
												(v942, v943, v944, v945, v946) = (v804, 0u32, v801, v802, v803);
												'l180: loop {
													'b188: {
														v947 = any(&v942);
														if v947 {
															v956 = clt_r(splat(v943 as u32), v503);
															v957 = and_r(v942, v956);
															v958 = any(&v957);
															if v958 {
																'b194: {
																	v962 = ne64(v634, splat64(0u64 as u64));
																	v963 = and_r(v957, v962);
																	v964 = any(&v963);
																	if v964 {
																		{ let mut b = bits(&v963); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v971 = if831128beabe879b(cx, fp.wrapping_add(38912), v957, a0, v481, splat(v943 as u32));
																	v972 = ceq_r(v971, R([vdupq_n_u32(0); 2]));
																	v973 = v972;
																	v974 = bic_r(v957, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = if831128beabe879b(cx, fp.wrapping_add(38912), v974, a0, v488, splat(v943 as u32));
																		v978 = bsl_r(v974, v977, v972);
																		v981 = v978;
																		break 'b202;
																	} else {
																		v981 = v972;
																		break 'b202;
																	}
																}
																'b208: {
																	v982 = v981;
																	v983 = bic_r(v957, v982);
																	v984 = any(&v983);
																	if v984 {
																		v986 = i70cd42f9a2459a08(cx, fp.wrapping_add(38912), v983, a0, a1, v42, v481, splat(v943 as u32), v52);
																		v988 = bsl_r(v983, ceq_r(v986, R([vdupq_n_u32(0); 2])), v981);
																		v991 = v988;
																		break 'b208;
																	} else {
																		v991 = v981;
																		break 'b208;
																	}
																}
																'b214: {
																	v992 = v991;
																	v993 = bic_r(v957, v992);
																	v994 = any(&v993);
																	if v994 {
																		v996 = i844dd274c26df6fb(cx, fp.wrapping_add(38912), v993, a0, a1, v42, splat(v943 as u32), (-1i64 as i32));
																		v998 = bsl_r(v993, ceq_r(v996, R([vdupq_n_u32(0); 2])), v991);
																		v1001 = v998;
																		break 'b214;
																	} else {
																		v1001 = v991;
																		break 'b214;
																	}
																}
																'b222: {
																	v1002 = v1001;
																	v1003 = and_r(v957, v1002);
																	v1004 = bic_r(v957, v1003);
																	v1005 = bic_r(v1004, v944);
																	v1006 = any(&v1005);
																	if v1006 {
																		'b224: {
																			v1008 = i886e042d65886c3e(cx, fp.wrapping_add(38912), v1005, a0, a1, v42, a5, splat(v943 as u32), v517, v481, a3, a4, v945);
																			v1009 = bsl_r(v1005, v1008, v945);
																			if a2 {
																				v1019 = bsl_r(v1005, cgt_r(v1009, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																				v1022 = v1019;
																				break 'b224;
																			} else {
																				v1022 = splat(if a2 { u32::MAX } else { 0 });
																				break 'b224;
																			}
																		}
																		v1023 = v1022;
																		v1024 = and_r(v1005, v1023);
																		v1025 = bsl_r(v1024, v1009, v946);
																		v1026 = orr_r(v944, v1024);
																		(v1012, v1013, v1014) = (v1026, v1009, v1025);
																		break 'b222;
																	} else {
																		(v1012, v1013, v1014) = (v944, v945, v946);
																		break 'b222;
																	}
																}
																v1015 = bic_r(v957, v1012);
																v1016 = any(&v1015);
																if v1016 {
																	v1028 = v943.wrapping_add(1u32);
																	(v942, v943, v944, v945, v946) = (v1015, v1028, v1012, v1013, v1014);
																	continue 'l180;
																} else {
																	(v949, v950, v951) = (v1012, v1013, v1014);
																	break 'b188;
																}
															} else {
																(v949, v950, v951) = (v944, v945, v946);
																break 'b188;
															}
														} else {
															(v949, v950, v951) = (v944, v945, v946);
															break 'b188;
														}
													}
													v952 = bic_r(v804, v949);
													v953 = bsl_r(v952, v950, v951);
													v72 = v953;
													break 'b8;
												}
											} else {
												v72 = v803;
												break 'b8;
											}
										}
									} else {
										v72 = v752;
										break 'b8;
									}
								} else {
									v72 = v677;
									break 'b8;
								}
							}
						} else {
							v72 = v548;
							break 'b8;
						}
					} else {
						v72 = v468;
						break 'b8;
					}
				} else {
					v72 = v372;
					break 'b8;
				}
			} else {
				v72 = v105;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i703f535d74675634(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = idbaad684e27d9733(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7057b697780ce07c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<4>) {
	let mut v2: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	'b3: {
		v2 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a2.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = fla((fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			id2aa1989480f0019(cx, fp.wrapping_add(18944), v2, a0, v19);
			v28 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			ie5f0a6a442c06732(cx, fp.wrapping_add(18944), v2, v21, v19);
			v32 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = i928e49fcea872428(cx, fp.wrapping_add(18944), v45, v17);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 2]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = i288d90d19481f0ff(cx, fp.wrapping_add(20480), v72, v50, 0u32, sub_r(add_r(v82, v48), v53), splat(1u32 as u32), 0u64);
						v87 = lo::<2, 4>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v73, add_r(v47, v48), v90); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v94 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 7] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						id2aa1989480f0019(cx, fp.wrapping_add(18944), v78, a0, v52);
						v115 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						ie5f0a6a442c06732(cx, fp.wrapping_add(18944), v78, v101, v52);
						v119 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `own_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708319b07785cf7d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u32;
	'b5: {
		v3 = k;
		v15 = 0i32;
		v17 = 0u32;
		v18 = if85742168b6132ac(cx, fp.wrapping_add(15360), v3, a3, a4);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 2]));
		v21 = and_r(v3, v20);
		v22 = bic_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a3, splat64(60u64 as u64));
				v26 = lda_u32(v25, v22);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = bic_r(v22, v28);
				v30 = any(&v29);
				if v30 {
					v35 = lda_u32(v25, v29);
					v36 = i1020574035d2dcf3(cx, fp.wrapping_add(18944), v29, a3, a4, v35);
					v37 = bsl_w(v29, v36, splat64((0i64 as i64) as u64));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v42, v43, v44, v45, v46, v47) = (v22, a1, 0u32, splat(v17 as u32), splat(if false { u32::MAX } else { 0 }), v21);
			'l7: loop {
				'b12: {
					v48 = any(&v42);
					if v48 {
						v55 = cne_r(v43, a2);
						v57 = and_r(v55, cne_r(v43, splat(4294967295u32 as u32)));
						v60 = and_r(v57, splat(if ((v44 < 65u32)) { u32::MAX } else { 0 }));
						v61 = and_r(v42, v60);
						v62 = any(&v61);
						if v62 {
							'b15: {
								v65 = fla((fp as u64).wrapping_add(9728), 80);
								v66 = fla((fp as u64).wrapping_add(12288), 80);
								v67 = (l64(a0)[first(&v61) & 7] as u64);
								v69 = eq64(a0, splat64(v67 as u64));
								v70 = bic_r(v61, v69);
								v71 = any(&v70);
								if v71 {
									id2aa1989480f0019(cx, fp.wrapping_add(15360), v61, a0, v43);
									v75 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24064), &v61, 80);
									break 'b15;
								} else {
									ie5f0a6a442c06732(cx, fp.wrapping_add(15360), v61, v67, v43);
									v79 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24064), &v61, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(12288), &v61, 80);
								v84 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v85 = bsl_r(v61, v84, v45);
								v86 = fla((fp as u64).wrapping_add(15360), 80);
								cpyb((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(9728), &v61, 80);
								v88 = fla((fp as u64).wrapping_add(15424), 80);
								v89 = cne_r(ld_u8(((fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v90 = v89;
								v91 = and_r(v61, v90);
								v92 = bic_r(v61, v90);
								v93 = any(&v91);
								if v93 {
									v95 = i48bedccc0641c023(cx, fp.wrapping_add(21504), v91, v86, a3, a4);
									v97 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v95.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
									v100 = v97;
									break 'b18;
								} else {
									v100 = splat(v15 as u32);
									break 'b18;
								}
							}
							'b21: {
								v101 = any(&v92);
								if v101 {
									v103 = i980a0f99cc74b431(cx, fp.wrapping_add(21504), v92, v86, v40, a4);
									v105 = bsl_r(v92, and_r(v103, splat(1)), v100);
									v108 = v105;
									break 'b21;
								} else {
									v108 = v100;
									break 'b21;
								}
							}
							v110 = cne_r(v108, R([vdupq_n_u32(0); 2]));
							v111 = and_r(v61, v110);
							v112 = bsl_r(v111, splat(if false { u32::MAX } else { 0 }), v46);
							v113 = orr_r(v47, v111);
							v114 = bic_r(v61, v113);
							v115 = bsl_r(v114, v85, v43);
							v116 = any(&v114);
							if v116 {
								v118 = v44.wrapping_add(1u32);
								(v42, v43, v44, v45, v46, v47) = (v114, v115, v118, v85, v112, v113);
								continue 'l7;
							} else {
								(v50, v51) = (v113, v112);
								break 'b12;
							}
						} else {
							(v50, v51) = (v47, v46);
							break 'b12;
						}
					} else {
						(v50, v51) = (v47, v46);
						break 'b12;
					}
				}
				v52 = bic_r(v22, v50);
				v53 = bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
				v33 = v53;
				break 'b5;
			}
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708422408aae6328(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a11 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `member_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708b0a467affd861(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i6275eda2b9a027f2(cx, fp.wrapping_add(3584), v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708fbc1572d69e1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i70abfe8d9069e430(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v146: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v149: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v151: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v125: R<2>;
	let mut v156: u64;
	let mut v203: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v239: u32;
	let mut v322: u64;
	let mut v324: R<2>;
	let mut v191: u32;
	let mut v240: i64;
	let mut v241: u64;
	let mut v245: u8;
	let mut v247: bool;
	let mut v248: i64;
	let mut v250: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: u64;
	let mut v341: R<2>;
	let mut v258: u32;
	let mut v264: u32;
	let mut v262: u32;
	let mut v267: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v281: R<2>;
	let mut v284: u64;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v301: R<2>;
	let mut v304: u64;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: u32;
	v16 = k;
	v20 = R([vdupq_n_u32(0); 2]);
	v38 = i894058f409a83c8f(cx, fp.wrapping_add(5120), v16, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	v48 = ((v44 as u64)).wrapping_add(1u64);
	(v50, v51, v52, v53, v54, v55) = (v16, splat64(0u64 as u64), splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v20, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v50);
			if v56 {
				v71 = lt64(v51, splat64(v48 as u64));
				v72 = and_r(v50, v71);
				v73 = any(&v72);
				if v73 {
					'b11: {
						v78 = add64(splat64(v42 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v79 = { let mut b = bits(&v72); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v72, v81);
						v83 = any(&v82);
						if v83 {
							v87 = { let mut b = bits(&v82); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v88 = bsl_r(v82, v87, v79);
							v90 = ceq_r(v88, splat(0u32 as u32));
							v91 = and_r(v82, v90);
							v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v53);
							v93 = orr_r(v54, v91);
							v94 = bic_r(v82, v93);
							v95 = ceq_r(v88, splat(4294967295u32 as u32));
							v98 = and_r(v95, clt_r(v55, splat(64u32 as u32)));
							v99 = and_r(v94, v98);
							v101 = bsl_r(v99, add_r(v55, splat(1u32 as u32)), v55);
							(v104, v105, v106, v107, v108) = (v93, v99, v88, v101, v92);
							break 'b11;
						} else {
							(v104, v105, v106, v107, v108) = (v54, v20, v79, v55, v53);
							break 'b11;
						}
					}
					'b23: {
						v109 = bic_r(v72, v104);
						v110 = bic_r(v109, v105);
						v111 = any(&v110);
						if v111 {
							'b27: {
								v113 = cne_r(v106, splat(0u32 as u32));
								v115 = and_r(v113, cne_r(v106, splat(4294967295u32 as u32)));
								v116 = v115;
								v117 = and_r(v110, v116);
								v118 = any(&v117);
								if v118 {
									v128 = i96b0a0086b556b65(cx, fp.wrapping_add(5120), v117, a0, sub_r(v106, splat(1u32 as u32)), a1);
									v129 = bsl_r(v117, v128, v115);
									v132 = v129;
									break 'b27;
								} else {
									v132 = v115;
									break 'b27;
								}
							}
							v133 = v132;
							v134 = and_r(v110, v133);
							v135 = orr_r(v104, v134);
							v136 = bic_r(v110, v135);
							v137 = bic_r(v136, v105);
							v140 = bsl_r(v137, and_r(add_r(v52, splat(1u32 as u32)), splat(v44 as u32)), v52);
							v142 = bsl_w(v137, add64(v51, splat64(1u64 as u64)), v51);
							v143 = bsl_r(v137, splat(0u32 as u32), v107);
							(v121, v122, v123, v124) = (v135, v142, v140, v143);
							break 'b23;
						} else {
							(v121, v122, v123, v124) = (v104, v51, v52, v107);
							break 'b23;
						}
					}
					v125 = bic_r(v72, v121);
					(v50, v51, v52, v53, v54, v55) = (v125, v122, v123, v108, v121, v124);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b14: {
			v59 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
			v61 = 4u64.wrapping_mul(((a1 as u64)));
			(((a0.wrapping_add(((v59.wrapping_add(v61) as u64))) as u64)) as *mut u32).write_unaligned((words2(v52)[last(&v16)] as u32));
			v66 = v53;
			v67 = and_r(v16, v66);
			v68 = any(&v67);
			if v68 {
				v146 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
				if v68 {
					if ((0u32 < v146)) {
						v151 = 0u32;
						'l24: loop {
							'b33: {
								v156 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v151)) as u64))) as u64)) as *const u64).read_unaligned();
								if ((v156 == 0u64)) {
									break 'b33;
								} else {
									if v68 {
										v168 = a0.wrapping_add(((v156 as u64)));
										v169 = i682f4450f41c3e7d(cx, fp.wrapping_add(5120), v67, a0, a1, v151);
										v177 = v168.wrapping_add((((((((((((v169 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
										v179 = { let mut b = bits(&v67); let mut o = [0; 8]; if b != 0 { let a = [(v177 as u64); 8]; let xs = words2(splat(a1.wrapping_add(1u32) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										(((a0.wrapping_add(((v156.wrapping_add(4u64.wrapping_mul(v48)).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v61) as u64))) as u64)) as *mut u32).write_unaligned((words2(v179)[last(&v67)] as u32));
										break 'b33;
									} else {
										break 'b33;
									}
								}
							}
							if v68 {
								v191 = v151.wrapping_add(1u32);
								if v68 {
									if ((v191 < v146)) {
										v151 = v191;
										continue 'l24;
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
		v149 = any(&v16);
		if v149 {
			'b32: {
				if ((a2 > (0i64 as i32))) {
					v203 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v149 {
						if ((0u32 < v203)) {
							v239 = 0u32;
							'l42: loop {
								'b50: {
									v240 = i682f4450f41c3e7d(cx, fp.wrapping_add(5120), v16, a0, a1, v239);
									v241 = (v240 as u64);
									v245 = (((a0.wrapping_add(((376u32.wrapping_add(v239) as u64))) as u64)) as *const u8).read_unaligned();
									v247 = (((v245 as u32)) == 1u32);
									v248 = (v241 as i64);
									v250 = (((v248 as u64)) ^ 9223372036854775808u64);
									if v247 {
										v258 = (v250 as u32);
										v264 = v258;
										break 'b50;
									} else {
										v262 = (((((v248 as i32)) as u32)) ^ 2147483648u32);
										v264 = v262;
										break 'b50;
									}
								}
								'b53: {
									if v247 {
										v267 = (v250.wrapping_shr(32u64 as u32) as u32);
										v270 = v267;
										break 'b53;
									} else {
										v270 = 0u32;
										break 'b53;
									}
								}
								'b56: {
									v271 = a0.wrapping_add(776u64);
									v274 = v271.wrapping_add(((16u32.wrapping_mul(v239) as u64)));
									v275 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = [(v274 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v277 = clt_r(splat(v264 as u32), v275);
									v278 = and_r(v16, v277);
									v279 = any(&v278);
									if v279 {
										{ let b = bits(&v278); let xs = words2(splat(v264 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v274 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b59: {
									v284 = v274.wrapping_add(4u64);
									v285 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = [(v284 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v287 = cgt_r(splat(v264 as u32), v285);
									v288 = and_r(v16, v287);
									v289 = any(&v288);
									if v289 {
										{ let b = bits(&v288); let xs = words2(splat(v264 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v284 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b62: {
									v294 = v274.wrapping_add(8u64);
									v295 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = [(v294 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v297 = clt_r(splat(v270 as u32), v295);
									v298 = and_r(v16, v297);
									v299 = any(&v298);
									if v299 {
										{ let b = bits(&v298); let xs = words2(splat(v270 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v294 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b62;
									} else {
										break 'b62;
									}
								}
								'b65: {
									v304 = v274.wrapping_add(12u64);
									v305 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = [(v304 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = cgt_r(splat(v270 as u32), v305);
									v308 = and_r(v16, v307);
									v309 = any(&v308);
									if v309 {
										{ let b = bits(&v308); let xs = words2(splat(v270 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v304 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								if v149 {
									v314 = v239.wrapping_add(1u32);
									if v149 {
										if ((v314 < v203)) {
											v239 = v314;
											continue 'l42;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				} else {
					break 'b32;
				}
			}
			'b43: {
				v207 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v209 = a0.wrapping_add(((v207 as u64)));
				v212 = add64(splat64(v209 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v214 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v209 as u64)); let xs = words2(splat(((a2 as u32)) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v217 = v214;
				v218 = ceq_r(v217, splat((0i64 as i32) as u32));
				v221 = and_r(v218, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v222 = bic_r(v16, v221);
				v223 = bsl_r(v222, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v224 = cne_r(v217, splat((0i64 as i32) as u32));
				v228 = and_r(v224, ceq_r(add_r(v217, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v229 = bic_r(v16, v228);
				v233 = sub_r(v223, bsl_r(v229, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v235 = cne_r(v233, splat((0i64 as i32) as u32));
				v236 = and_r(v16, v235);
				v237 = any(&v236);
				if v237 {
					v322 = a0.wrapping_add(644u64);
					{ let mut b = bits(&v236); if b != 0 { let a = [(v322 as u64); 8]; let xs = words2(v233);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b43;
				} else {
					break 'b43;
				}
			}
			v328 = v38.wrapping_mul(((a2 as u64)));
			v329 = a0.wrapping_add(636u64);
			v330 = (v328 as u32);
			v331 = { let b = bits(&v16); let x = (v330 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v329 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
			v334 = clt_r(add_r(v331, splat(v330 as u32)), v331);
			v335 = bic_r(v16, v334);
			v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
			v337 = a0.wrapping_add(640u64);
			{ let mut b = bits(&v16); if b != 0 { let a = [(v337 as u64); 8]; let xs = words2(add_r(splat(((v328.wrapping_shr(32u64 as u32) as u32)) as u32), v336));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

