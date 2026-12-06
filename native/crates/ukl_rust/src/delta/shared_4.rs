//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ic_get`, called.
pub(super) unsafe fn i102706658f4672bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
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
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: R<4>;
	let mut v155: u64;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: R<4>;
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
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: i64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<4>;
	let mut v177: R<4>;
	let mut v179: i64;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v263: R<4>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<4>;
	let mut v374: u64;
	let mut v377: u64;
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
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v406: u64;
	let mut v409: u64;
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
					v44 = i92a4f27f5081c6ee(cx, fp.wrapping_add(4096), v17, a0);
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
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i3832e1b2727276f1(cx, fp.wrapping_add(4096), v103, a0, v108);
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
							v94 = i92a4f27f5081c6ee(cx, fp.wrapping_add(4096), v17, a0);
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
									v155 = i92a4f27f5081c6ee(cx, fp.wrapping_add(4096), v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 2]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = lo::<2, 4>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<2, 4>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<2, 4>(cat_w(v191, R([vdupq_n_u32(0); 2]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v173 = shl64(mul64(v169, splat64(v165.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v177 = add64(splat64(v36 as u64), add64(v173, shr64(v168, (16u64 as u32) % 64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = add64(v177, splat64(v179 as u64));
						v182 = add64(v180, v160);
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i939c1f570e50e2ba(cx, fp.wrapping_add(4096), v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 2]));
								v228 = mul64(v227, splat64(v220 as u64));
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = lo::<2, 4>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<2, 4>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<2, 4>(cat_w(v244, R([vdupq_n_u32(0); 2]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v240 as u64));
								v261 = (v34 as u64);
								v263 = add64(splat64(v225 as u64), mul64(v227, splat64(v261 as u64)));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v340 = (!0u64);
										v274 = v340;
										break 'b50;
									} else {
										v343 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v343;
										break 'b50;
									}
								}
							}
							v276 = lo::<2, 4>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<2, 4>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<2, 4>(cat_w(v278, R([vdupq_n_u32(0); 2]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<2, 4>(and_r(v294, splat64(127u64 as u64)));
							v297 = i92a4f27f5081c6ee(cx, fp.wrapping_add(4096), v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 2]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<2, 4>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<2, 4>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ldg_u64_o((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ldg_u64_o((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<2, 4>(cat_w(v318, R([vdupq_n_u32(0); 2]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 2]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i92a4f27f5081c6ee(cx, fp.wrapping_add(4096), v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v233 = (v34 as u64);
								v234 = mul64(v232, splat64(v233 as u64));
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = lo::<2, 4>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<2, 4>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ldg_u64_o((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ldg_u64_o((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<2, 4>(cat_w(v352, R([vdupq_n_u32(0); 2]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v348 as u64));
								v369 = i939c1f570e50e2ba(cx, fp.wrapping_add(4096), v17, a0);
								v370 = (v32 as u64);
								v371 = mul64(v368, splat64(v370 as u64));
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = lo::<2, 4>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<2, 4>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ldg_u64_o((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ldg_u64_o((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<2, 4>(cat_w(v386, R([vdupq_n_u32(0); 2]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v382 as u64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `probe_order`, called.
pub(super) unsafe fn i10705e7a18c3f002(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v96: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v168: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v177: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v120: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v197: R<4>;
	let mut v201: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v317: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v163: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v213: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v341: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v258: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v245: R<2>;
	let mut v266: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v284: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<2, 4>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32_o(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32_o(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v45 = add64(a0, splat64(336u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v51 = lda_u32_o(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 2]))), v6);
		sta_u32(v45, v6, (lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v67 = lda_u32_o(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 2]))), v59);
			v71 = lo::<2, 4>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 2]))), v100);
								v109 = i9c4d0ffc9cdf5aaa(cx, fp.wrapping_add(4608), v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v143);
									v152 = i9c4d0ffc9cdf5aaa(cx, fp.wrapping_add(4608), v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32_o(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(300u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i9c4d0ffc9cdf5aaa(cx, fp.wrapping_add(4608), v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v183 = lda_u32_o(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 2]))), v91);
				v187 = lo::<2, 4>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<2, 4>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 2]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = i2b719cf8d669c1aa(cx, fp.wrapping_add(4608), v228, a0, v208, v77);
										v234 = bsl_r(v228, ceq_r(v232, splat((0i64 as i32) as u32)), v226);
										v237 = v234;
										break 'b55;
									} else {
										v237 = v226;
										break 'b55;
									}
								}
								v238 = v237;
								v239 = and_r(v217, v238);
								v240 = bsl_r(v239, v208, v209);
								v241 = orr_r(v210, v239);
								v242 = bic_r(v217, v241);
								v243 = any(&v242);
								if v243 {
									v245 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v242, v245, v240, v241);
									continue 'l33;
								} else {
									v213 = v240;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v249 = clt_r(v213, v74);
							v250 = and_r(v91, v249);
							v251 = any(&v250);
							if v251 {
								v254 = add_r(v213, splat(1u32 as u32));
								v255 = bsl_r(v250, v254, v213);
								(v264, v265) = (v250, v255);
								'l61: loop {
									'b69: {
										v266 = any(&v264);
										if v266 {
											v268 = clt_r(v265, v74);
											v269 = v268;
											v270 = and_r(v264, v269);
											v274 = lda_u8(add64(v29, cat_w(add_r(v187, v265), R([vdupq_n_u32(0); 2]))), v270);
											v278 = and_r(v268, ceq_r(v274, v189));
											v279 = and_r(v264, v278);
											v280 = any(&v279);
											if v280 {
												v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
												(v264, v265) = (v279, v284);
												continue 'l61;
											} else {
												(v287, v288) = (v250, v265);
												break 'b69;
											}
										} else {
											(v287, v288) = (v250, v265);
											break 'b69;
										}
									}
									'l69: loop {
										v289 = any(&v287);
										if v289 {
											'b74: {
												v291 = cgt_r(v288, v254);
												v292 = v291;
												v293 = and_r(v287, v292);
												v294 = any(&v293);
												if v294 {
													v298 = i2b719cf8d669c1aa(cx, fp.wrapping_add(4608), v293, a0, sub_r(v288, splat(1u32 as u32)), v77);
													v300 = bsl_r(v293, cne_r(v298, splat((0i64 as i32) as u32)), v291);
													v303 = v300;
													break 'b74;
												} else {
													v303 = v291;
													break 'b74;
												}
											}
											v304 = v303;
											v305 = and_r(v287, v304);
											v306 = any(&v305);
											if v306 {
												v309 = bsl_r(v305, sub_r(v288, splat(1u32 as u32)), v288);
												(v287, v288) = (v305, v309);
												continue 'l69;
											} else {
												v258 = v288;
												break 'b62;
											}
										} else {
											v258 = v288;
											break 'b62;
										}
									}
								}
							} else {
								v258 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(324u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v258);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v314, v315, v316) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v317 = any(&v314);
				if v317 {
					v320 = clt_r(v315, v316);
					v321 = and_r(v314, v320);
					v322 = any(&v321);
					if v322 {
						v326 = R(core::array::from_fn(|r| vshlq_u32(add_r(v315, v316).0[r], vdupq_n_s32(-1))));
						v327 = lda_u32(v86, v321);
						v328 = i2b719cf8d669c1aa(cx, fp.wrapping_add(4608), v321, a0, v326, v327);
						v330 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v331 = and_r(v321, v330);
						v332 = bic_r(v321, v330);
						v334 = bsl_r(v331, add_r(v326, splat(1u32 as u32)), v315);
						v335 = bsl_r(v332, v326, v316);
						v336 = bic_r(v321, v168);
						(v314, v315, v316) = (v336, v334, v335);
						continue 'l29;
					} else {
						(v339, v340) = (v169, v315);
						break 'b42;
					}
				} else {
					(v339, v340) = (v169, v315);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v341 = any(&v339);
					if v341 {
						'b58: {
							v348 = clt_r(v340, v39);
							v349 = v348;
							v350 = and_r(v339, v349);
							v351 = any(&v350);
							if v351 {
								v354 = lda_u32(v86, v350);
								v355 = i2b719cf8d669c1aa(cx, fp.wrapping_add(4608), v350, a0, v340, v354);
								v357 = bsl_r(v350, ceq_r(v355, splat((0i64 as i32) as u32)), v348);
								v360 = v357;
								break 'b58;
							} else {
								v360 = v348;
								break 'b58;
							}
						}
						v361 = v360;
						v362 = and_r(v339, v361);
						v363 = any(&v362);
						if v363 {
							v366 = bsl_r(v362, add_r(v340, splat(1u32 as u32)), v340);
							v367 = bic_r(v362, v168);
							(v339, v340) = (v367, v366);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(324u64 as u64)), v169, v315);
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v340);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wave_join_count_items`'s chunk of every lane.
pub(super) unsafe fn i1074344dce86a2fb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i1a15156574140367(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_head_key`, called.
pub(super) unsafe fn i10a8df861475813c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	v0 = k;
	v15 = add_r(a8, splat(8u32 as u32));
	v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i57b350bb7b68c33a(cx, fp.wrapping_add(10240), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `merge_sort_inner`, called.
pub(super) unsafe fn i1117276320b58e53(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(38400), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i8cf16ad617cd3884(cx, fp.wrapping_add(38400), v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i17089158143bacd6(cx, fp.wrapping_add(38400), v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(26624);
				i4eeece30cb59cf33(cx, fp.wrapping_add(38400), v99, v50, v64, v67, false);
				v105 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v105 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				v109 = (((v103.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifa2d98e645295ed8(cx, fp.wrapping_add(38400), v99, v50, v111);
				v113 = (fp as u64).wrapping_add(35328);
				i38ca121796d51ba9(cx, fp.wrapping_add(38400), v99, v112, v109);
				v115 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				v118 = (((v113.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v120 = (((v113.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = ifa2d98e645295ed8(cx, fp.wrapping_add(38400), v99, v50, v121);
				v123 = ib3796b66c82e56e5(cx, fp.wrapping_add(38400), v99, v102, v109, v90);
				v125 = add_r(splat(v120 as u32), mul_r(splat(4u32 as u32), v123));
				stg_u32_o((0u64.wrapping_add((v118 as u64))) as *mut u8, v125, 1, v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_col`, called.
pub(super) unsafe fn i1121da89c1736f62(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `kill_place`, called.
pub(super) unsafe fn i113f5c2f86328d62(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v96: R<2>;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v86 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v76);
											v87 = id65d5dc64c3672e6(cx, fp.wrapping_add(5120), v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v96 = add_r(v32, a4);
						(v31, v32, v33, v34) = (v41, v96, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `clif_f17_end_stated`, called.
#[inline]
pub(super) unsafe fn i1158be1d08b325a5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ie4dcf4a30fae3f86(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = ife2fa52978f74383(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `rr_leaf`, called.
pub(super) unsafe fn i11635316cedf9e76(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i749b41b4df626a5a(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i233dc785b255407d(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn i119face288597b43(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ia6925ca7e24fb8db(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_claimant`, called.
pub(super) unsafe fn i11a0f90dfbdacd33(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: u32, a10: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = ib36c9a0261610eca(cx, fp.wrapping_add(10752), v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = iff39866c657b96e9(cx, fp.wrapping_add(10752), v44, a1, v54, a9);
			v56 = ie64a223f941578a7(cx, fp.wrapping_add(10752), v44, a1, a4, a6, a8, a9, a10);
			v57 = i2c1ec047912399c8(cx, fp.wrapping_add(10752), v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ldg_u32_o(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `seq_line`, called.
pub(super) unsafe fn i11c55cdf47edbd41(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v29 = add64(a0, splat64(68u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = clt_r(a1, v30);
		v33 = bic_r(v2, v32);
		v34 = lda_u32(v29, v33);
		v35 = add64(a0, splat64(80u64 as u64));
		v36 = lda_u32(v35, v33);
		v39 = clt_r(a1, add_r(v34, v36));
		v40 = bic_r(v33, v39);
		v42 = bsl_r(v33, bsl_r(v40, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v43 = lda_u32(v29, v2);
		v45 = clt_r(a1, v43);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v29, v46);
			v50 = lda_u32(v35, v46);
			v53 = clt_r(a1, add_r(v49, v50));
			v54 = and_r(v46, v53);
			v55 = bic_r(v46, v53);
			v56 = lda_u32(v29, v54);
			v57 = sub_r(a1, v56);
			v58 = lda_u32(v29, v55);
			v59 = sub_r(a1, v58);
			v60 = lda_u32(v35, v55);
			v63 = bsl_r(v46, bsl_r(v55, sub_r(v59, v60), v57), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = add64(a0, splat64(72u64 as u64));
		v68 = lda_u32(v67, v2);
		v70 = ceq_r(v68, splat(2u32 as u32));
		v71 = bic_r(v2, v70);
		v73 = bsl_r(v71, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
		v74 = lda_u32(v67, v2);
		v76 = ceq_r(v74, splat(2u32 as u32));
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v76);
		v79 = any(&v77);
		if v79 {
			v82 = lda_u32(add64(a0, splat64(64u64 as u64)), v77);
			v83 = sub_r(v82, v73);
			v85 = clt_r(splat(4096u32 as u32), v83);
			v86 = bic_r(v77, v85);
			v87 = bsl_r(v86, v83, splat(4096u32 as u32));
			v90 = v87;
			break 'b6;
		} else {
			v90 = splat(v9 as u32);
			break 'b6;
		}
	}
	v92 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
	v93 = bsl_r(v78, v92, v90);
	v94 = R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-7))));
	v96 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v98 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v104 = add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(a1, v98), v94), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v105 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v2, v42, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v73, |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v93, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v104, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `sk_decode_in`, called.
pub(super) unsafe fn i1200584feb06d76f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<2>;
	let mut v18: R<2>;
	let mut v24: bool;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v67: u8;
	let mut v59: u64;
	let mut v60: u32;
	let mut v65: u8;
	let mut v76: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v89: u8;
	let mut v81: u64;
	let mut v82: u32;
	let mut v87: u8;
	let mut v90: u32;
	let mut v92: u64;
	let mut v95: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u32;
	let mut v114: u8;
	let mut v106: u64;
	let mut v107: u32;
	let mut v112: u8;
	let mut v116: bool;
	let mut v118: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: i64;
	let mut v147: u32;
	let mut v143: u64;
	let mut v144: bool;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v203: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: i64;
	let mut v164: bool;
	let mut v169: u32;
	let mut v226: u32;
	let mut v300: u64;
	let mut v302: bool;
	let mut v452: u32;
	let mut v454: bool;
	let mut v457: bool;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: i64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v227: u64;
	let mut v220: u64;
	let mut v221: u64;
	let mut v306: bool;
	let mut v307: R<2>;
	let mut v308: u64;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v458: bool;
	let mut v233: u32;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: bool;
	let mut v244: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v309: u64;
	let mut v310: i64;
	let mut v311: u64;
	let mut v313: i64;
	let mut v314: bool;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v385: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v386: u64;
	let mut v352: bool;
	let mut v392: u32;
	let mut v400: u64;
	let mut v401: u64;
	let mut v402: bool;
	let mut v403: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v349: bool;
	let mut v404: u64;
	let mut v405: u64;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v256: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v273: u64;
	let mut v276: u64;
	let mut v277: u64;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v338: u64;
	let mut v286: u64;
	let mut v360: u64;
	let mut v415: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: u64;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v370: u64;
	let mut v438: u64;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v24 = false;
		v41 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v41 as u64) as *mut u8, 0, 24);
		(((v41 as u64)) as *mut u64).write_unaligned(a1);
		v44 = (fp as u64).wrapping_add(1288);
		(((v44 as u64)) as *mut u32).write_unaligned(a2);
		v46 = (fp as u64).wrapping_add(1292);
		(((v46 as u64)) as *mut u32).write_unaligned(a3);
		v48 = (fp as u64).wrapping_add(1296);
		(((v48 as u64)) as *mut u8).write_unaligned((true as u8));
		v50 = v41.wrapping_add(8u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = v41.wrapping_add(12u64);
		v53 = (((v52 as u64)) as *const u32).read_unaligned();
		if ((v51 >= v53)) {
			(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v67 = 0u8;
			break 'b3;
		} else {
			v59 = (((v41 as u64)) as *const u64).read_unaligned();
			v60 = (((v50 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v60.wrapping_add(1u32));
			v65 = (((v59.wrapping_add(((v60 as u64))) as u64)) as *const u8).read_unaligned();
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		if ((((v67 as u32)) != 1u32)) {
			v76 = false;
			break 'b6;
		} else {
			'b9: {
				v72 = (((v50 as u64)) as *const u32).read_unaligned();
				v73 = (((v52 as u64)) as *const u32).read_unaligned();
				if ((v72 >= v73)) {
					(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v89 = 0u8;
					break 'b9;
				} else {
					v81 = (((v41 as u64)) as *const u64).read_unaligned();
					v82 = (((v50 as u64)) as *const u32).read_unaligned();
					(((v50 as u64)) as *mut u32).write_unaligned(v82.wrapping_add(1u32));
					v87 = (((v81.wrapping_add(((v82 as u64))) as u64)) as *const u8).read_unaligned();
					v89 = v87;
					break 'b9;
				}
			}
			v90 = (v89 as u32);
			i76defaeaf439f5f0(cx, fp.wrapping_add(4608), v12, a0);
			v92 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
			(((a0 as u64)) as *mut u64).write_unaligned(v92);
			v95 = 0u32;
			'l10: loop {
				'b13: {
					v96 = a0.wrapping_add(80u64);
					v98 = v96.wrapping_add(((v95 as u64)));
					v99 = (((v50 as u64)) as *const u32).read_unaligned();
					v100 = (((v52 as u64)) as *const u32).read_unaligned();
					if ((v99 >= v100)) {
						(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
						v114 = 0u8;
						break 'b13;
					} else {
						v106 = (((v41 as u64)) as *const u64).read_unaligned();
						v107 = (((v50 as u64)) as *const u32).read_unaligned();
						(((v50 as u64)) as *mut u32).write_unaligned(v107.wrapping_add(1u32));
						v112 = (((v106.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
						v114 = v112;
						break 'b13;
					}
				}
				'b18: {
					(((v98 as u64)) as *mut u8).write_unaligned(v114);
					v116 = any(&v12);
					if v116 {
						v118 = v95.wrapping_add(1u32);
						if v116 {
							if ((v118 < 256u32)) {
								v95 = v118;
								continue 'l10;
							} else {
								v126 = 0u32;
								break 'b18;
							}
						} else {
							v126 = 0u32;
							break 'b18;
						}
					} else {
						v126 = 0u32;
						break 'b18;
					}
				}
				'l18: loop {
					'b25: {
						v127 = a0.wrapping_add(336u64);
						v130 = v127.wrapping_add((((v126 as u64)).wrapping_mul(4u64)));
						v131 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
						v133 = (((v131 as u64)) as u64);
						v135 = (v133.wrapping_shr(1u64 as u32) as i64);
						(((v130 as u64)) as *mut i32).write_unaligned(((((v135 ^ (((((v133 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v116 {
							v147 = v126.wrapping_add(1u32);
							if v116 {
								if ((v147 < 256u32)) {
									v126 = v147;
									continue 'l18;
								} else {
									break 'b25;
								}
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v143 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
					v144 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v144)) {
						v76 = false;
						break 'b6;
					} else {
						'b36: {
							if ((v90 == 0u32)) {
								if ((v143 > 64u64)) {
									(v162, v163) = (v18, false);
									break 'b36;
								} else {
									if ((0u64 < v143)) {
										v169 = 0u32;
										'l45: loop {
											v170 = a0.wrapping_add(1360u64);
											v173 = v170.wrapping_add((((v169 as u64)).wrapping_mul(16u64)));
											v174 = v173.wrapping_add(0u64);
											v175 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
											v177 = (((v175 as u64)) as u64);
											v179 = (v177.wrapping_shr(1u64 as u32) as i64);
											(((v174 as u64)) as *mut i64).write_unaligned(((v179 ^ (((((v177 & 1u64)) as i64)).wrapping_neg()))));
											v185 = v173.wrapping_add(8u64);
											v186 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
											(((v185 as u64)) as *mut i64).write_unaligned(((v186 as i64)));
											v189 = a0.wrapping_add(16u64);
											v190 = v169.wrapping_add(1u32);
											v191 = (v190 as u64);
											(((v189 as u64)) as *mut u64).write_unaligned(v191);
											if v116 {
												if v116 {
													if ((v191 < v143)) {
														v169 = v190;
														continue 'l45;
													} else {
														(v162, v163) = (v12, v24);
														break 'b36;
													}
												} else {
													(v162, v163) = (v12, v24);
													break 'b36;
												}
											} else {
												(v162, v163) = (v12, v24);
												break 'b36;
											}
										}
									} else {
										(v162, v163) = (v12, v24);
										break 'b36;
									}
								}
							} else {
								if ((v90 == 1u32)) {
									'b47: {
										v203 = a0.wrapping_add(24u64);
										v204 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
										v206 = (((v204 as u64)) as u64);
										v208 = (v206.wrapping_shr(1u64 as u32) as i64);
										(((v203 as u64)) as *mut i64).write_unaligned(((v208 ^ (((((v206 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v226 = 0u32;
											'l46: loop {
												v227 = a0.wrapping_add(2384u64);
												(((v227.wrapping_add((((v226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v116 {
													v233 = v226.wrapping_add(1u32);
													if v116 {
														if ((v233 < 4096u32)) {
															v226 = v233;
															continue 'l46;
														} else {
															break 'b47;
														}
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											}
										} else {
											break 'b47;
										}
									}
									'b68: {
										v220 = a0.wrapping_add(32u64);
										v221 = a0.wrapping_add(40u64);
										(((v221 as u64)) as *mut u64).write_unaligned(0u64);
										(((v220 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v143)) {
											(v241, v242, v243, v244) = (0u64, 0u64, v24, v18);
											'l67: loop {
												'b114: {
													'b102: {
														'b92: {
															v245 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
															v246 = v241.wrapping_add(v245);
															if ((v242 > 0u64)) {
																if ((v245 == 0u64)) {
																	break 'b102;
																} else {
																	break 'b92;
																}
															} else {
																break 'b92;
															}
														}
														if ((v246 >= 4096u64)) {
															break 'b102;
														} else {
															v266 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
															v267 = a0.wrapping_add(2384u64);
															v270 = v267.wrapping_add((((v246 as u64)).wrapping_mul(4u64)));
															(((v270 as u64)) as *mut u32).write_unaligned(((v266 as u32)));
															v273 = (((v220 as u64)) as *const u64).read_unaligned();
															(((v220 as u64)) as *mut u64).write_unaligned(v273.wrapping_add(1u64));
															v276 = v266.wrapping_mul(v266);
															v277 = (((v221 as u64)) as *const u64).read_unaligned();
															(((v221 as u64)) as *mut u64).write_unaligned(v277.wrapping_add(v276));
															(v281, v282) = (v244, v243);
															break 'b114;
														}
													}
													v256 = orr_r(v244, v12);
													(v281, v282) = (v256, false);
													break 'b114;
												}
												v283 = bic_r(v12, v281);
												v284 = any(&v283);
												if v284 {
													v286 = v242.wrapping_add(1u64);
													if v284 {
														if ((v286 < v143)) {
															(v241, v242, v243, v244) = (v246, v286, v282, v281);
															continue 'l67;
														} else {
															(v249, v250) = (v281, v282);
															break 'b68;
														}
													} else {
														(v249, v250) = (v281, v282);
														break 'b68;
													}
												} else {
													(v249, v250) = (v281, v282);
													break 'b68;
												}
											}
										} else {
											(v249, v250) = (v18, v24);
											break 'b68;
										}
									}
									v251 = bic_r(v12, v249);
									v252 = any(&v251);
									if v252 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v162, v163) = (v251, v250);
										break 'b36;
									} else {
										(v162, v163) = (v251, v250);
										break 'b36;
									}
								} else {
									if ((v90 == 2u32)) {
										'b60: {
											v300 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v41 as u64) as *const u8, (v300 as u64) as *mut u8, 24);
											v302 = (0u64 < v143);
											if v302 {
												(v306, v307, v308) = (v24, v18, 0u64);
												'l59: loop {
													'b83: {
														v309 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
														v310 = (v309 as i64);
														v311 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
														v313 = (((v310 as u64)) as i64);
														v314 = (v313 >= (0i64 as i64));
														if v314 {
															v324 = (((v313 as u64)) < 4294967296u64);
															v327 = v324;
															break 'b83;
														} else {
															v327 = v314;
															break 'b83;
														}
													}
													'b105: {
														if ((!v327)) {
															v330 = orr_r(v307, v12);
															(v333, v334) = (v330, false);
															break 'b105;
														} else {
															(v333, v334) = (v307, v306);
															break 'b105;
														}
													}
													v335 = bic_r(v12, v333);
													v336 = any(&v335);
													if v336 {
														v338 = v308.wrapping_add(1u64);
														if v336 {
															if ((v338 < v143)) {
																(v306, v307, v308) = (v334, v333, v338);
																continue 'l59;
															} else {
																(v316, v317) = (v333, v334);
																break 'b60;
															}
														} else {
															(v316, v317) = (v333, v334);
															break 'b60;
														}
													} else {
														(v316, v317) = (v333, v334);
														break 'b60;
													}
												}
											} else {
												(v316, v317) = (v18, v24);
												break 'b60;
											}
										}
										v318 = bic_r(v12, v316);
										v319 = any(&v318);
										if v319 {
											'b95: {
												if ((v143 > 1024u64)) {
													break 'b95;
												} else {
													v352 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v352)) {
														break 'b95;
													} else {
														if v319 {
															ic23f9168974a717f(cx, fp.wrapping_add(4608), v318, a0);
															if v319 {
																if v302 {
																	v360 = 0u64;
																	'l135: loop {
																		v361 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v318, v300);
																		v362 = (v361 as i64);
																		v363 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v318, v300);
																		i616e7fd8941109c3(cx, fp.wrapping_add(4608), v318, a0, v362, v363);
																		if v319 {
																			v370 = v360.wrapping_add(1u64);
																			if v319 {
																				if ((v370 < v143)) {
																					v360 = v370;
																					continue 'l135;
																				} else {
																					(v162, v163) = (v318, v317);
																					break 'b36;
																				}
																			} else {
																				(v162, v163) = (v318, v317);
																				break 'b36;
																			}
																		} else {
																			(v162, v163) = (v318, v317);
																			break 'b36;
																		}
																	}
																} else {
																	(v162, v163) = (v318, v317);
																	break 'b36;
																}
															} else {
																(v162, v163) = (v318, v317);
																break 'b36;
															}
														} else {
															(v162, v163) = (v318, v317);
															break 'b36;
														}
													}
												}
											}
											v349 = if any(&v318) { false } else { v317 };
											(v162, v163) = (v18, v349);
											break 'b36;
										} else {
											(v162, v163) = (v318, v317);
											break 'b36;
										}
									} else {
										if ((v90 == 3u32)) {
											'b74: {
												if ((!a4)) {
													v385 = 0u32;
													'l73: loop {
														v386 = a0.wrapping_add(51536u64);
														(((v386.wrapping_add((((v385 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v116 {
															v392 = v385.wrapping_add(1u32);
															if v116 {
																if ((v392 < 8192u32)) {
																	v385 = v392;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
												} else {
													break 'b74;
												}
											}
											'b101: {
												if ((0u64 < v143)) {
													(v400, v401, v402, v403) = (0u64, 0u64, v24, v18);
													'l100: loop {
														'b136: {
															'b128: {
																'b121: {
																	v404 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
																	v405 = v400.wrapping_add(v404);
																	if ((v401 > 0u64)) {
																		if ((v404 == 0u64)) {
																			break 'b128;
																		} else {
																			break 'b121;
																		}
																	} else {
																		break 'b121;
																	}
																}
																if ((v405 >= 8192u64)) {
																	break 'b128;
																} else {
																	v425 = a0.wrapping_add(51536u64);
																	v428 = v425.wrapping_add((((v405 as u64)).wrapping_mul(4u64)));
																	v429 = iefa4e64a4661a8c4(cx, fp.wrapping_add(4608), v12, v41);
																	(((v428 as u64)) as *mut u32).write_unaligned(((v429 as u32)));
																	(v433, v434) = (v403, v402);
																	break 'b136;
																}
															}
															v415 = orr_r(v403, v12);
															(v433, v434) = (v415, false);
															break 'b136;
														}
														v435 = bic_r(v12, v433);
														v436 = any(&v435);
														if v436 {
															v438 = v401.wrapping_add(1u64);
															if v436 {
																if ((v438 < v143)) {
																	(v400, v401, v402, v403) = (v405, v438, v434, v433);
																	continue 'l100;
																} else {
																	(v408, v409) = (v433, v434);
																	break 'b101;
																}
															} else {
																(v408, v409) = (v433, v434);
																break 'b101;
															}
														} else {
															(v408, v409) = (v433, v434);
															break 'b101;
														}
													}
												} else {
													(v408, v409) = (v18, v24);
													break 'b101;
												}
											}
											v410 = bic_r(v12, v408);
											v411 = any(&v410);
											if v411 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v162, v163) = (v410, v409);
												break 'b36;
											} else {
												(v162, v163) = (v410, v409);
												break 'b36;
											}
										} else {
											v76 = false;
											break 'b6;
										}
									}
								}
							}
						}
						'b52: {
							v164 = ((((base_on(&v162, (v48 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v164 {
								v452 = (((base_on(&v162, (v44 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = if any(&v162) { ((v452 == a3)) } else { v164 };
								v457 = v454;
								break 'b52;
							} else {
								v457 = v164;
								break 'b52;
							}
						}
						v458 = if any(&v162) { v457 } else { v163 };
						v76 = v458;
						break 'b6;
					}
				}
			}
		}
	}
	return v76;
}

/// `drop_part`, called.
pub(super) unsafe fn i123c214d35b772f5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v236: u64;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v238: u64;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v240: u64;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v242: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v200: R<2>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v204: R<2>;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((fp as u64).wrapping_add(18944), 4);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((fp as u64).wrapping_add(19200), 4);
				ic1959da77e4f6c35(cx, fp.wrapping_add(19968), v3, v27, a2);
				v30 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(23552), &v3, 8);
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((fp as u64).wrapping_add(1536), 4);
				v34 = v25.wrapping_mul(4u64);
				v236 = v34.wrapping_shl(5u64 as u32);
				v35 = add64(v33, splat64(v236 as u64));
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = v36; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v38 = fla((fp as u64).wrapping_add(9984), 4);
				v238 = v34.wrapping_shl(5u64 as u32);
				v39 = add64(v38, splat64(v238 as u64));
				v40 = fla((fp as u64).wrapping_add(19072), 4);
				v41 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = v41; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((fp as u64).wrapping_add(1536), 4);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v240 = v68.wrapping_shl(5u64 as u32);
							v69 = add64(v66, splat64(v240 as u64));
							v70 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
							v71 = fla((fp as u64).wrapping_add(9984), 4);
							v242 = v68.wrapping_shl(5u64 as u32);
							v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v242 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
										v109 = cat_w(v65, R([vdupq_n_u32(0); 2]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v112 = mul64(v109, splat64(4u64 as u64));
										v114 = lda_u32(add64(v66, shl64(v112, (5u64 as u32) % 64)), v95);
										v115 = i59678abce52a59f5(cx, fp.wrapping_add(19968), v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((fp as u64).wrapping_add(1536), 4);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 2]));
					v132 = mul64(v131, splat64(4u64 as u64));
					v133 = add64(v130, shl64(v132, (5u64 as u32) % 64));
					v134 = lda_u32(v133, v86);
					{ let v = add_r(v134, splat(1u32 as u32)); sta_u32(v133, v86, v); }
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 2]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((fp as u64).wrapping_add(19968), 80);
							cpy(at((fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i895ddc96e08d92c1(cx, fp.wrapping_add(23552), v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = i54febef773e65fa0(cx, fp.wrapping_add(19968), v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(a4, v57);
												v224 = i895ddc96e08d92c1(cx, fp.wrapping_add(19968), v219, v138, v134, splat(v201 as u32));
												i97f45c934066092d(cx, fp.wrapping_add(19968), v219, a3, v223, v201, v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v204 = add_r(a4, v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words2(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									iabc340f5e1ba86fc(cx, fp.wrapping_add(21504), v188, a3, v204, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `ch_arity`, called.
pub(super) unsafe fn i125024325e50a005(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(7936), 352);
			v19 = fla((fp as u64).wrapping_add(19200), 352);
			ifc1e2ce416a106ca(cx, fp.wrapping_add(31232), v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19200), &v0, 352);
			v24 = iacfe418d8ab7bde1(cx, fp.wrapping_add(31232), v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i87be165507663301(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((fp as u64).wrapping_add(37632), 80);
							i04505a753b97a641(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), v41);
							v44 = fla((fp as u64).wrapping_add(49664), 80);
							cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i895ddc96e08d92c1(cx, fp.wrapping_add(40960), v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, splat64(a3 as u64));
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i87be165507663301(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i04505a753b97a641(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i895ddc96e08d92c1(cx, fp.wrapping_add(40960), v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, splat64(a4 as u64)), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = iacfe418d8ab7bde1(cx, fp.wrapping_add(31232), v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `runs_set`, called.
pub(super) unsafe fn i12711fad94a952be(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `merge_rowsout_items_inner`, called.
pub(super) unsafe fn i1271fe0bbf39d1c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i594147c01c3e0654(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i12e66de8fbc37819(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v235: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v191: u32;
	let mut v194: u32;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v208: u64;
	let mut v237: u64;
	let mut v210: R<2>;
	let mut v212: u32;
	let mut v219: u32;
	let mut v227: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(23552), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i8cf16ad617cd3884(cx, fp.wrapping_add(23552), v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i17089158143bacd6(cx, fp.wrapping_add(23552), v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v7, v113);
			v115 = bic_r(v7, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v121 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v122 = ifa2d98e645295ed8(cx, fp.wrapping_add(30208), v115, v118, v121);
					v123 = (((v83 as u64)) as *const u64).read_unaligned();
					v125 = v122.wrapping_add(((v123 as u64)));
					v127 = (((v125.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v125.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v127 < v129)) {
						v135 = v127;
						break 'b12;
					} else {
						v135 = v129;
						break 'b12;
					}
				}
				v137 = cge_r(v106, splat(v135 as u32));
				v138 = and_r(v115, v137);
				v139 = orr_r(v114, v138);
				v140 = bic_r(v115, v139);
				v141 = any(&v140);
				if v141 {
					v143 = iafcbdbdc8238b822(cx, fp.wrapping_add(23552), v140, v125, v106, 0u32);
					v145 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(23552), v140, v66, (lo::<2, 4>(v143)));
					v146 = iafcbdbdc8238b822(cx, fp.wrapping_add(23552), v140, v125, v106, 1u32);
					v147 = lo::<2, 4>(v146);
					v148 = iafcbdbdc8238b822(cx, fp.wrapping_add(23552), v140, v125, v106, 2u32);
					v149 = lo::<2, 4>(v148);
					v150 = fla((fp as u64).wrapping_add(20992), 4);
					v235 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v140, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v153 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v155 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v159 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v161 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v163 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v165 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v149, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v172, v173) = (v140, 0u32);
					'l15: loop {
						'b20: {
							v174 = any(&v172);
							if v174 {
								v181 = clt_r(splat(v173 as u32), v169);
								v182 = and_r(v172, v181);
								v183 = any(&v182);
								if v183 {
									i832c783d10839a9d(cx, fp.wrapping_add(23552), v182, v235, v145, v147, v149, v173);
									v187 = bic_r(v182, v139);
									v188 = any(&v187);
									if v188 {
										v191 = v173.wrapping_add(1u32);
										(v172, v173) = (v187, v191);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v177 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v178 = ifa2d98e645295ed8(cx, fp.wrapping_add(23552), v140, v66, v177);
						if v141 {
							v194 = 0u32;
							'l25: loop {
								'b29: {
									if v141 {
										v199 = 0u32;
										'l28: loop {
											v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v106));
											v202 = 4u32.wrapping_mul(v194);
											v204 = add_r(add_r(v201, splat(v202 as u32)), splat(v199 as u32));
											v206 = add64(splat64(v178 as u64), cat_w(v204, R([vdupq_n_u32(0); 2])));
											v208 = ((v194 as u64)).wrapping_mul(4u64);
											v237 = v208.wrapping_shl(5u64 as u32);
											v210 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
											v212 = 24u32.wrapping_sub(8u32.wrapping_mul(v199));
											{ let i = words2(v204); stj_u8(v140, and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((v212 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v141 {
												v219 = v199.wrapping_add(1u32);
												if v141 {
													if ((v219 < 4u32)) {
														v199 = v219;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v141 {
									v227 = v194.wrapping_add(1u32);
									if v141 {
										if ((v227 < 8u32)) {
											v194 = v227;
											continue 'l25;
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
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `own_len`, called.
pub(super) unsafe fn i12fbf48648023c5a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32_o(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i1327e5e82e873c64(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i39f653bc63e2bc7f(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = ib7ac08eed12edcab(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i6026a7805b6d0084(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = i47287d5e119c9376(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `wv_next`, called.
pub(super) unsafe fn i132b29ac8dfb892f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i4b9b73dea821a08a(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `rr_counted`, called.
pub(super) unsafe fn i132cec47eb608cb0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = i04dc46ec79cb4058(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i04dc46ec79cb4058(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i141126fd73716eba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ife55e20b70330f75(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `state_has`, called.
pub(super) unsafe fn i141d56e770b9890a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(13568), 352);
	v7 = fla((fp as u64).wrapping_add(24832), 352);
	i02425879987282d5(cx, fp.wrapping_add(36864), v0, a0, a1, a2, a3);
	v9 = fla((fp as u64).wrapping_add(66048), 352);
	cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(24832), &v0, 352);
	v12 = iacfe418d8ab7bde1(cx, fp.wrapping_add(36864), v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

