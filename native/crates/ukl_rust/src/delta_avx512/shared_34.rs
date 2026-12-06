//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7317a5c2170617c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v77: R<2>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: R<2>;
	let mut v155: u64;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: u64;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: i64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v177: R<2>;
	let mut v179: i64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<2>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<2>;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v143: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v404: R<2>;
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
					v44 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
				v57 = lo::<1, 2>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<1, 2>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<1, 2>(cat_w(v59, R([vdupq_n_u32(0); 1]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v55 as u64)));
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
									v109 = ibdd7b27288710bd8(cx, fp.wrapping_add(4096), v103, a0, v108);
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
							v94 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 1]));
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
						v123 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<1, 2>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<1, 2>(cat_w(v125, R([vdupq_n_u32(0); 1]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v121 as u64)));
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
									v155 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
								v189 = lo::<1, 2>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<1, 2>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<1, 2>(cat_w(v191, R([vdupq_n_u32(0); 1]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
								v214 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 1]));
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
								v242 = lo::<1, 2>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<1, 2>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<1, 2>(cat_w(v244, R([vdupq_n_u32(0); 1]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v240 as u64));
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
							v276 = lo::<1, 2>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<1, 2>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ldg_u64_o((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<1, 2>(cat_w(v278, R([vdupq_n_u32(0); 1]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<1, 2>(and_r(v294, splat64(127u64 as u64)));
							v297 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 1]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<1, 2>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<1, 2>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ldg_u64_o((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ldg_u64_o((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<1, 2>(cat_w(v318, R([vdupq_n_u32(0); 1]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 1]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
								v350 = lo::<1, 2>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<1, 2>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ldg_u64_o((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ldg_u64_o((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<1, 2>(cat_w(v352, R([vdupq_n_u32(0); 1]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v348 as u64));
								v369 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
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
							v384 = lo::<1, 2>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<1, 2>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ldg_u64_o((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ldg_u64_o((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<1, 2>(cat_w(v386, R([vdupq_n_u32(0); 1]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v382 as u64)));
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

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7329c55a9b1a4379(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i735cdcd04bb635a8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ic086693179f2f1dc(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i5ee2fbd7ef71db6b(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i115dc7103b45ad1a(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				i2437f0c67274872d(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				if5e9e35a36d7240a(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i1b4ce1d1879975b8(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `made_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73623b5fb4edc367(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v28 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i737cf8d330d85fba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	v0 = k;
	v5 = i26f021085be8040f(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	i5276a6ec48bf910f(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = fla((fp as u64).wrapping_add(6400), 80);
	v11 = (l64(v10)[first(&v0) & 15] as u64);
	core::ptr::copy((v11 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v13 = i164d48d81e67a87d(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v13;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i739bcc51bf7f2e50(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ea6b43352549c9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	id7017c57b58014c1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73fba38d70caf1b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `rel_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i741a2964961435cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i6a89911faf4b158a(cx, fp.wrapping_add(4096), v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = ib9aa7da900cbe92e(cx, fp.wrapping_add(4096), v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
					} else {
						break 'b19;
					}
				}
				'b27: {
					i40bde13271f4a668(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ie050417742eee10c(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i6a89911faf4b158a(cx, fp.wrapping_add(4096), v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								i40bde13271f4a668(cx, fp.wrapping_add(4096), v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74414c8436892eae(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v384: bool;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v492: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v407: R<1>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v518: u64;
	let mut v519: u64;
	let mut v493: R<2>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v419: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: u64;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v231: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v552: u64;
	let mut v553: u64;
	let mut v557: u64;
	let mut v558: u64;
	let mut v621: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v440: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v632: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v570: bool;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v633: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v255: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v648: u64;
	let mut v649: u64;
	let mut v662: bool;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v683: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v314: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v745: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v618: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v707: R<1>;
	let mut v760: R<2>;
	let mut v761: u64;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v768: u64;
	let mut v769: u64;
	let mut v773: u64;
	let mut v774: u64;
	let mut v783: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v798: bool;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v923: R<1>;
	let mut v924: u32;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v728: R<1>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: u64;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v928: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v824: u64;
	let mut v825: u64;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: u32;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v840: bool;
	let mut v949: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v861: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v967: R<1>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v872: R<1>;
	let mut v874: R<1>;
	let mut v877: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1003: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v918: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = ic9a7e615e60473cf(cx, fp.wrapping_add(37376), v3, v33, v39);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
						v80 = ief779b75defab8c5(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = ic3d4ab2f8bf1ab61(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = ibc5bf1670527cc64(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, splat64(a4 as u64), a5, splat(0u32 as u32));
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 15] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												v173 = (fp as u64).wrapping_add(43264);
												v174 = (fp as u64).wrapping_add(55296);
												icc402c2985a8e6cf(cx, fp.wrapping_add(46592), v147, a0, v129, v173.wrapping_sub(v174));
												break 'b45;
											} else {
												v178 = (fp as u64).wrapping_add(43264);
												v179 = (fp as u64).wrapping_add(55296);
												i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v147, v166, v129, v178.wrapping_sub(v179));
												break 'b45;
											}
										}
										v184 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v185 = bsl_r(v147, v184, splat(0u32 as u32));
										v151 = v185;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = ic3d4ab2f8bf1ab61(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v187 = lda_u64(v67, v162);
									v188 = lda_u64(v67, v162);
									v190 = lda_u32_o(add64(v188, splat64(324u64 as u64)), v162);
									v197 = lda_u32_o(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v162);
									v200 = bsl_r(v162, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v160);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v160;
									break 'b46;
								}
							}
							'b58: {
								v204 = fla((fp as u64).wrapping_add(12544), 368);
								v205 = fla((fp as u64).wrapping_add(24320), 368);
								v206 = (l64(a0)[first(&v136) & 15] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v136, v208);
								v210 = any(&v209);
								if v210 {
									v212 = (fp as u64).wrapping_add(24320);
									v213 = (fp as u64).wrapping_add(72192);
									ia68335d390027fbe(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80, v212.wrapping_sub(v213));
									break 'b58;
								} else {
									v217 = (fp as u64).wrapping_add(24320);
									v218 = (fp as u64).wrapping_add(72192);
									id20bf6306b7b4077(cx, fp.wrapping_add(37376), v136, v206, a1, a2, v40, v80, v217.wrapping_sub(v218));
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							ia58b524e4b8d518a(cx, fp.wrapping_add(37376), v136, a0, a1, v204, v40, v154);
							v224 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v136, v204);
							(v226, v227, v228, v229, v230) = (v136, v224, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v231 = any(&v226);
									if v231 {
										v240 = cne_r(v227, splat(4294967295u32 as u32));
										v241 = and_r(v226, v240);
										v242 = any(&v241);
										if v242 {
											'b97: {
												v245 = and_r(v241, v140);
												v246 = any(&v245);
												if v246 {
													'b106: {
														v249 = cge_r(v227, v152);
														v250 = v249;
														v251 = bic_r(v245, v250);
														v252 = any(&v251);
														if v252 {
															v262 = i355e62bf5b3e8412(cx, fp.wrapping_add(37376), v251, a0, v129, v227);
															v264 = bsl_r(v251, ceq_r(v262, R([vdupq_n_u32(0); 1])), v249);
															v267 = v264;
															break 'b106;
														} else {
															v267 = v249;
															break 'b106;
														}
													}
													v268 = bsl_r(v245, v267, v121);
													v255 = v268;
													break 'b97;
												} else {
													v255 = v121;
													break 'b97;
												}
											}
											'b117: {
												v256 = v255;
												v257 = and_r(v241, v256);
												v258 = bic_r(v241, v257);
												v259 = bic_r(v258, v228);
												v260 = any(&v259);
												if v260 {
													v270 = ib7ad9f574307fc4a(cx, fp.wrapping_add(37376), v259, a0, a1, a2, v40, v80, v227);
													v272 = ceq_r(v270, R([vdupq_n_u32(0); 1]));
													v273 = and_r(v259, v272);
													v274 = orr_r(v257, v273);
													v275 = bic_r(v259, v274);
													v276 = bic_r(v275, v228);
													v277 = any(&v276);
													if v277 {
														'b132: {
															v286 = cne_r(v154, splat(4294967295u32 as u32));
															v287 = v286;
															v288 = and_r(v276, v287);
															v289 = any(&v288);
															if v289 {
																v292 = lda_u64(v32, v288);
																v293 = i6009ad5bd278832d(cx, fp.wrapping_add(37376), v288, a0, v292, v82, v40, v154, v80, v227, v203);
																v295 = bsl_r(v288, ceq_r(v293, R([vdupq_n_u32(0); 1])), v286);
																v298 = v295;
																break 'b132;
															} else {
																v298 = v286;
																break 'b132;
															}
														}
														v299 = v298;
														v300 = and_r(v276, v299);
														v301 = orr_r(v274, v300);
														v302 = bic_r(v276, v301);
														v303 = bic_r(v302, v228);
														v304 = any(&v303);
														if v304 {
															v306 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v303, a0, a1, a2, v227, splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v229);
															v307 = bsl_r(v303, v306, v229);
															if a3 {
																v310 = bsl_r(v303, v306, v230);
																v311 = orr_r(v228, v303);
																(v280, v281, v282) = (v311, v307, v310);
																break 'b117;
															} else {
																(v280, v281, v282) = (v228, v307, v230);
																break 'b117;
															}
														} else {
															(v280, v281, v282) = (v228, v229, v230);
															break 'b117;
														}
													} else {
														(v280, v281, v282) = (v228, v229, v230);
														break 'b117;
													}
												} else {
													(v280, v281, v282) = (v228, v229, v230);
													break 'b117;
												}
											}
											v283 = bic_r(v241, v280);
											v284 = any(&v283);
											if v284 {
												v314 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v283, v204);
												(v226, v227, v228, v229, v230) = (v283, v314, v280, v281, v282);
												continue 'l64;
											} else {
												(v233, v234, v235) = (v280, v281, v282);
												break 'b81;
											}
										} else {
											(v233, v234, v235) = (v228, v229, v230);
											break 'b81;
										}
									} else {
										(v233, v234, v235) = (v228, v229, v230);
										break 'b81;
									}
								}
								v236 = bic_r(v136, v233);
								v237 = any(&v236);
								if v237 {
									'b109: {
										v318 = cne_r(v154, splat(4294967295u32 as u32));
										v319 = and_r(v236, v318);
										v320 = bic_r(v236, v318);
										v321 = any(&v319);
										if v321 {
											v324 = ibc5bf1670527cc64(cx, fp.wrapping_add(37376), v319, a0, a1, a2, v154, a3, splat64(a4 as u64), a5, v234);
											v327 = v324;
											break 'b109;
										} else {
											v327 = splat(v15 as u32);
											break 'b109;
										}
									}
									v329 = bsl_r(v236, bsl_r(v320, v234, v327), v235);
									v330 = orr_r(v233, v236);
									(v90, v91, v92) = (v330, v329, v234);
									break 'b8;
								} else {
									(v90, v91, v92) = (v233, v235, v234);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v332 = lda_u64(v32, v93);
					v333 = add64(a0, splat64(200u64 as u64));
					v334 = ie6ad16e2a9370452(cx, fp.wrapping_add(37376), v93, v332, v333, v40);
					v336 = cne_r(v334, splat(4294967295u32 as u32));
					v337 = and_r(v93, v336);
					v338 = any(&v337);
					if v338 {
						v341 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v337, 56);
						v343 = fla((fp as u64).wrapping_add(37384), 56);
						v344 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v349 = lda_u32_o(add64(v344, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v334)), R([vdupq_n_u32(0); 1]))), v337);
						v350 = id439dbef266a290f(cx, fp.wrapping_add(37376), v337, v333, v334);
						v352 = cge_r(v349, v350);
						v353 = and_r(v337, v352);
						v354 = bsl_r(v353, splat(0u32 as u32), v91);
						v355 = orr_r(v90, v353);
						v356 = bic_r(v337, v355);
						v357 = any(&v356);
						if v357 {
							v366 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v333), &v356, 56);
							v368 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v369 = fla((fp as u64).wrapping_add(43040), 56);
							v370 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v375 = lda_u32_o(add64(v368, mul64(cat_w(add_r(v370, v334), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v356);
							v376 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(45568), v356, a0, v375);
							(v379, v380, v381, v382, v383) = (v356, v349, v355, v92, v354);
							'l26: loop {
								'b42: {
									v384 = any(&v379);
									if v384 {
										v394 = clt_r(v380, v350);
										v395 = and_r(v379, v394);
										v396 = any(&v395);
										if v396 {
											'b54: {
												v399 = i01e04e347b5ca260(cx, fp.wrapping_add(37376), v395, a0);
												v401 = ne64(v399, splat64(0u64 as u64));
												v402 = and_r(v395, v401);
												v403 = any(&v402);
												if v403 {
													{ let a = l64(add64(v399, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v402); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v410 = i1ec232f3b9dd5265(cx, fp.wrapping_add(37376), v395, a0, a1, a2, v376, v380);
												v412 = ceq_r(v410, R([vdupq_n_u32(0); 1]));
												v413 = and_r(v395, v412);
												v414 = bic_r(v395, v413);
												v415 = bic_r(v414, v381);
												v416 = any(&v415);
												if v416 {
													v419 = lda_u64(add64(v376, splat64(600u64 as u64)), v415);
													v425 = lda_u32(add64(v376, add64(v419, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 1])))), v415);
													v426 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v415, a0, a1, a2, v380, v425, splat64(a4 as u64), a5, v382);
													v427 = bsl_r(v415, v426, v382);
													if a3 {
														v436 = bsl_r(v415, v426, v383);
														v437 = orr_r(v381, v415);
														(v430, v431, v432) = (v437, v427, v436);
														break 'b67;
													} else {
														(v430, v431, v432) = (v381, v427, v383);
														break 'b67;
													}
												} else {
													(v430, v431, v432) = (v381, v382, v383);
													break 'b67;
												}
											}
											v433 = bic_r(v395, v430);
											v434 = any(&v433);
											if v434 {
												v440 = add_r(v380, splat(1u32 as u32));
												(v379, v380, v381, v382, v383) = (v433, v440, v430, v431, v432);
												continue 'l26;
											} else {
												(v386, v387, v388) = (v430, v431, v432);
												break 'b42;
											}
										} else {
											(v386, v387, v388) = (v381, v382, v383);
											break 'b42;
										}
									} else {
										(v386, v387, v388) = (v381, v382, v383);
										break 'b42;
									}
								}
								v389 = bic_r(v356, v386);
								v390 = bsl_r(v389, v387, v388);
								v391 = orr_r(v386, v389);
								(v360, v361, v362) = (v391, v390, v387);
								break 'b23;
							}
						} else {
							(v360, v361, v362) = (v355, v354, v92);
							break 'b23;
						}
					} else {
						(v360, v361, v362) = (v90, v91, v92);
						break 'b23;
					}
				}
				v363 = bic_r(v93, v360);
				v364 = any(&v363);
				if v364 {
					v443 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v363, 56);
					v445 = fla((fp as u64).wrapping_add(37416), 56);
					v446 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v447 = cle_r(v446, splat(1u32 as u32));
					v448 = v447;
					v449 = bic_r(v363, v448);
					v450 = fla((fp as u64).wrapping_add(37420), 56);
					v451 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v455 = ceq_r(orr_r(v447, ceq_r(v451, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v456 = and_r(v363, v455);
					v457 = bsl_r(v456, splat(0u32 as u32), v361);
					v458 = orr_r(v360, v456);
					v459 = bic_r(v363, v458);
					v460 = any(&v459);
					if v460 {
						'b51: {
							v463 = lda_u64(v32, v459);
							v464 = mul_r(splat(8u32 as u32), v40);
							v470 = lda_u32_o(add64(v463, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v459);
							v471 = lda_u64(v32, v459);
							v477 = lda_u32_o(add64(v471, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v459);
							v478 = ceq_r(v470, splat(4294967295u32 as u32));
							v479 = v478;
							v480 = bic_r(v459, v479);
							v481 = any(&v480);
							if v481 {
								'b55: {
									v484 = fla((fp as u64).wrapping_add(43264), 80);
									v485 = (l64(a0)[first(&v480) & 15] as u64);
									v487 = eq64(a0, splat64(v485 as u64));
									v488 = bic_r(v480, v487);
									v489 = any(&v488);
									if v489 {
										v513 = (fp as u64).wrapping_add(43264);
										v514 = (fp as u64).wrapping_add(55296);
										icc402c2985a8e6cf(cx, fp.wrapping_add(46592), v480, a0, v470, v513.wrapping_sub(v514));
										break 'b55;
									} else {
										v518 = (fp as u64).wrapping_add(43264);
										v519 = (fp as u64).wrapping_add(55296);
										i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v480, v485, v470, v518.wrapping_sub(v519));
										break 'b55;
									}
								}
								v524 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v525 = bsl_r(v480, v524, splat(0u32 as u32));
								v492 = v525;
								break 'b51;
							} else {
								v492 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v493 = lda_u64(v34, v459);
							v495 = lda_u32_o(add64(v493, v49), v459);
							v499 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v495.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v500 = bic_r(v459, v499);
							v502 = bsl_r(v500, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v503 = ic2cdfaae46583bc4(cx, fp.wrapping_add(37376), v459, a0, a1);
							v504 = v502;
							v505 = i90682a10e8767c99(cx, fp.wrapping_add(37376), v459, v333, v504, v503);
							v506 = sub_r(R([vdupq_n_u32(0); 1]), v504);
							v507 = i90682a10e8767c99(cx, fp.wrapping_add(37376), v459, v333, v506, v503);
							v509 = ceq_r(v477, splat(4294967295u32 as u32));
							v510 = and_r(v459, v509);
							v511 = any(&v510);
							if v511 {
								v529 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 1])));
								v530 = and_r(v510, v529);
								v531 = bsl_r(v530, splat(0u32 as u32), v457);
								v532 = orr_r(v458, v530);
								v533 = bic_r(v510, v532);
								v534 = any(&v533);
								if v534 {
									'b76: {
										v543 = fla((fp as u64).wrapping_add(12800), 368);
										v544 = fla((fp as u64).wrapping_add(24576), 368);
										v545 = (l64(a0)[first(&v533) & 15] as u64);
										v547 = eq64(a0, splat64(v545 as u64));
										v548 = bic_r(v533, v547);
										v549 = any(&v548);
										if v549 {
											v552 = (fp as u64).wrapping_add(24576);
											v553 = (fp as u64).wrapping_add(55296);
											i3b611f36f0ac92ab(cx, fp.wrapping_add(37376), v533, a0, v470, v552.wrapping_sub(v553));
											break 'b76;
										} else {
											v557 = (fp as u64).wrapping_add(24576);
											v558 = (fp as u64).wrapping_add(55296);
											i71e49366a8f72fa2(cx, fp.wrapping_add(37376), v533, v545, v470, v557.wrapping_sub(v558));
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v533, 368);
									v563 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v533, v543);
									(v565, v566, v567, v568, v569) = (v533, v563, v532, v362, v531);
									'l82: loop {
										'b102: {
											v570 = any(&v565);
											if v570 {
												v580 = cne_r(v566, splat(4294967295u32 as u32));
												v581 = and_r(v565, v580);
												v582 = any(&v581);
												if v582 {
													'b118: {
														v585 = ib7ad9f574307fc4a(cx, fp.wrapping_add(37376), v581, a0, a1, a2, v40, v470, v566);
														v586 = ceq_r(v585, R([vdupq_n_u32(0); 1]));
														v587 = v586;
														v588 = bic_r(v581, v587);
														v589 = any(&v588);
														if v589 {
															v592 = ia0ed49d0fcc441dc(cx, fp.wrapping_add(37376), v588, a0, a1, a2, v40, v566, (-1i64 as i32));
															v594 = bsl_r(v588, ceq_r(v592, R([vdupq_n_u32(0); 1])), v586);
															v597 = v594;
															break 'b118;
														} else {
															v597 = v586;
															break 'b118;
														}
													}
													'b135: {
														v598 = v597;
														v599 = and_r(v581, v598);
														v600 = bic_r(v581, v599);
														v601 = bic_r(v600, v567);
														v602 = any(&v601);
														if v602 {
															v604 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v566, v506, splat64(a4 as u64), a5, v568);
															v605 = bsl_r(v601, v604, v568);
															if a3 {
																v614 = bsl_r(v601, v604, v569);
																v615 = orr_r(v567, v601);
																(v608, v609, v610) = (v615, v605, v614);
																break 'b135;
															} else {
																(v608, v609, v610) = (v567, v605, v569);
																break 'b135;
															}
														} else {
															(v608, v609, v610) = (v567, v568, v569);
															break 'b135;
														}
													}
													v611 = bic_r(v581, v608);
													v612 = any(&v611);
													if v612 {
														v618 = i6762f5695dc5b91b(cx, fp.wrapping_add(37376), v611, v543);
														(v565, v566, v567, v568, v569) = (v611, v618, v608, v609, v610);
														continue 'l82;
													} else {
														(v572, v573, v574) = (v608, v609, v610);
														break 'b102;
													}
												} else {
													(v572, v573, v574) = (v567, v568, v569);
													break 'b102;
												}
											} else {
												(v572, v573, v574) = (v567, v568, v569);
												break 'b102;
											}
										}
										v575 = bic_r(v533, v572);
										v576 = bsl_r(v575, v573, v574);
										v577 = orr_r(v572, v575);
										(v537, v538, v539) = (v577, v573, v576);
										break 'b63;
									}
								} else {
									(v537, v538, v539) = (v532, v362, v531);
									break 'b63;
								}
							} else {
								(v537, v538, v539) = (v458, v362, v457);
								break 'b63;
							}
						}
						v540 = bic_r(v459, v537);
						v541 = any(&v540);
						if v541 {
							'b85: {
								v621 = i01e04e347b5ca260(cx, fp.wrapping_add(37376), v540, a0);
								v622 = v505;
								v623 = and_r(v540, v622);
								v624 = bic_r(v540, v622);
								v625 = any(&v623);
								if v625 {
									v628 = bic_r(v623, v509);
									v629 = any(&v628);
									if v629 {
										'b103: {
											v635 = fla((fp as u64).wrapping_add(43264), 80);
											v636 = (l64(a0)[first(&v628) & 15] as u64);
											v638 = eq64(a0, splat64(v636 as u64));
											v639 = bic_r(v628, v638);
											v640 = any(&v639);
											if v640 {
												v643 = (fp as u64).wrapping_add(43264);
												v644 = (fp as u64).wrapping_add(55296);
												icc402c2985a8e6cf(cx, fp.wrapping_add(46592), v628, a0, v477, v643.wrapping_sub(v644));
												break 'b103;
											} else {
												v648 = (fp as u64).wrapping_add(43264);
												v649 = (fp as u64).wrapping_add(55296);
												i93a0aee9a71cb20b(cx, fp.wrapping_add(46592), v628, v636, v477, v648.wrapping_sub(v649));
												break 'b103;
											}
										}
										v654 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v655 = bsl_r(v628, v654, splat(0u32 as u32));
										v632 = v655;
										break 'b85;
									} else {
										v632 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v632 = splat(v15 as u32);
									break 'b85;
								}
							}
							v633 = bsl_r(v624, v492, v632);
							(v657, v658, v659, v660, v661) = (v540, v492, v537, v538, v539);
							'l94: loop {
								'b114: {
									v662 = any(&v657);
									if v662 {
										v671 = clt_r(v658, v633);
										v672 = and_r(v657, v671);
										v673 = any(&v672);
										if v673 {
											'b129: {
												v677 = ne64(v621, splat64(0u64 as u64));
												v678 = and_r(v672, v677);
												v679 = any(&v678);
												if v679 {
													{ let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v678); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v686 = i355e62bf5b3e8412(cx, fp.wrapping_add(37376), v672, a0, v477, v658);
												v687 = ceq_r(v686, R([vdupq_n_u32(0); 1]));
												v688 = v687;
												v689 = bic_r(v672, v688);
												v690 = any(&v689);
												if v690 {
													v692 = ib7ad9f574307fc4a(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v477, v658);
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 1])), v687);
													v697 = v694;
													break 'b143;
												} else {
													v697 = v687;
													break 'b143;
												}
											}
											'b153: {
												v698 = v697;
												v699 = bic_r(v672, v698);
												v700 = any(&v699);
												if v700 {
													v702 = ia0ed49d0fcc441dc(cx, fp.wrapping_add(37376), v699, a0, a1, a2, v40, v658, (1i64 as i32));
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 1])), v697);
													v707 = v704;
													break 'b153;
												} else {
													v707 = v697;
													break 'b153;
												}
											}
											'b165: {
												v708 = v707;
												v709 = and_r(v672, v708);
												v710 = bic_r(v672, v709);
												v711 = bic_r(v710, v659);
												v712 = any(&v711);
												if v712 {
													v714 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v711, a0, a1, a2, v658, v504, splat64(a4 as u64), a5, v660);
													v715 = bsl_r(v711, v714, v660);
													if a3 {
														v724 = bsl_r(v711, v714, v661);
														v725 = orr_r(v659, v711);
														(v718, v719, v720) = (v725, v715, v724);
														break 'b165;
													} else {
														(v718, v719, v720) = (v659, v715, v661);
														break 'b165;
													}
												} else {
													(v718, v719, v720) = (v659, v660, v661);
													break 'b165;
												}
											}
											v721 = bic_r(v672, v718);
											v722 = any(&v721);
											if v722 {
												v728 = add_r(v658, splat(1u32 as u32));
												(v657, v658, v659, v660, v661) = (v721, v728, v718, v719, v720);
												continue 'l94;
											} else {
												(v664, v665, v666) = (v718, v719, v720);
												break 'b114;
											}
										} else {
											(v664, v665, v666) = (v659, v660, v661);
											break 'b114;
										}
									} else {
										(v664, v665, v666) = (v659, v660, v661);
										break 'b114;
									}
								}
								v667 = bic_r(v540, v664);
								v668 = any(&v667);
								if v668 {
									v733 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 1])));
									v734 = and_r(v667, v733);
									v735 = bsl_r(v734, v665, v666);
									v736 = orr_r(v664, v734);
									v737 = bic_r(v667, v736);
									v738 = any(&v737);
									if v738 {
										(v743, v744) = (v737, v477);
										'l138: loop {
											'b152: {
												v745 = any(&v743);
												if v745 {
													v752 = cne_r(v744, splat(4294967295u32 as u32));
													v755 = and_r(v752, cne_r(v744, v470));
													v756 = and_r(v743, v755);
													v757 = any(&v756);
													if v757 {
														'b160: {
															v760 = fla((fp as u64).wrapping_add(13312), 80);
															v761 = (l64(a0)[first(&v756) & 15] as u64);
															v763 = eq64(a0, splat64(v761 as u64));
															v764 = bic_r(v756, v763);
															v765 = any(&v764);
															if v765 {
																v768 = (fp as u64).wrapping_add(13312);
																v769 = (fp as u64).wrapping_add(46080);
																icc402c2985a8e6cf(cx, fp.wrapping_add(37376), v756, a0, v744, v768.wrapping_sub(v769));
																break 'b160;
															} else {
																v773 = (fp as u64).wrapping_add(13312);
																v774 = (fp as u64).wrapping_add(46080);
																i93a0aee9a71cb20b(cx, fp.wrapping_add(37376), v756, v761, v744, v773.wrapping_sub(v774));
																break 'b160;
															}
														}
														v779 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v780 = bsl_r(v756, v779, v744);
														v781 = bic_r(v756, v736);
														(v743, v744) = (v781, v780);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v748 = ceq_r(v744, v470);
												v749 = and_r(v737, v748);
												v750 = any(&v749);
												if v750 {
													v783 = bsl_r(v749, v477, v744);
													(v792, v793, v794, v795, v796, v797) = (v749, v783, splat(v15 as u32), v736, v665, v735);
													'l161: loop {
														'b174: {
															v798 = any(&v792);
															if v798 {
																v805 = cne_r(v793, v470);
																v806 = and_r(v792, v805);
																v807 = any(&v806);
																if v807 {
																	'b180: {
																		v810 = fla((fp as u64).wrapping_add(13312), 80);
																		v811 = fla((fp as u64).wrapping_add(15872), 80);
																		v812 = (l64(a0)[first(&v806) & 15] as u64);
																		v814 = eq64(a0, splat64(v812 as u64));
																		v815 = bic_r(v806, v814);
																		v816 = any(&v815);
																		if v816 {
																			v819 = (fp as u64).wrapping_add(15872);
																			v820 = (fp as u64).wrapping_add(46080);
																			icc402c2985a8e6cf(cx, fp.wrapping_add(37376), v806, a0, v793, v819.wrapping_sub(v820));
																			break 'b180;
																		} else {
																			v824 = (fp as u64).wrapping_add(15872);
																			v825 = (fp as u64).wrapping_add(46080);
																			i93a0aee9a71cb20b(cx, fp.wrapping_add(37376), v806, v812, v793, v824.wrapping_sub(v825));
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v806, 80);
																	v831 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v832 = bsl_r(v806, v831, v794);
																	v833 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(37376), v806, v810);
																	(v835, v836, v837, v838, v839) = (v806, 0u32, v795, v796, v797);
																	'l184: loop {
																		'b192: {
																			v840 = any(&v835);
																			if v840 {
																				v849 = clt_r(splat(v836 as u32), v833);
																				v850 = and_r(v835, v849);
																				v851 = any(&v850);
																				if v851 {
																					'b198: {
																						v855 = ne64(v621, splat64(0u64 as u64));
																						v856 = and_r(v850, v855);
																						v857 = any(&v856);
																						if v857 {
																							{ let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v856); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v864 = ic347e9b566a33743(cx, fp.wrapping_add(37376), v850, a0, v810, splat(v836 as u32));
																						v865 = ceq_r(v864, splat(4294967295u32 as u32));
																						v867 = orr_r(v865, cge_r(v864, v492));
																						v868 = v867;
																						v869 = bic_r(v850, v868);
																						v870 = any(&v869);
																						if v870 {
																							v872 = i355e62bf5b3e8412(cx, fp.wrapping_add(37376), v869, a0, v832, v864);
																							v874 = bsl_r(v869, ceq_r(v872, R([vdupq_n_u32(0); 1])), v867);
																							v877 = v874;
																							break 'b204;
																						} else {
																							v877 = v867;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v878 = v877;
																						v879 = bic_r(v850, v878);
																						v880 = any(&v879);
																						if v880 {
																							v882 = ib7ad9f574307fc4a(cx, fp.wrapping_add(37376), v879, a0, a1, a2, v40, v470, v864);
																							v884 = bsl_r(v879, ceq_r(v882, R([vdupq_n_u32(0); 1])), v877);
																							v887 = v884;
																							break 'b210;
																						} else {
																							v887 = v877;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v888 = v887;
																						v889 = bic_r(v850, v888);
																						v890 = any(&v889);
																						if v890 {
																							v892 = ia0ed49d0fcc441dc(cx, fp.wrapping_add(37376), v889, a0, a1, a2, v40, v864, (-1i64 as i32));
																							v894 = bsl_r(v889, ceq_r(v892, R([vdupq_n_u32(0); 1])), v887);
																							v897 = v894;
																							break 'b218;
																						} else {
																							v897 = v887;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v898 = v897;
																						v899 = and_r(v850, v898);
																						v900 = bic_r(v850, v899);
																						v901 = bic_r(v900, v837);
																						v902 = any(&v901);
																						if v902 {
																							v904 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v901, a0, a1, a2, v864, v506, splat64(a4 as u64), a5, v838);
																							v905 = bsl_r(v901, v904, v838);
																							if a3 {
																								v914 = bsl_r(v901, v904, v839);
																								v915 = orr_r(v837, v901);
																								(v908, v909, v910) = (v915, v905, v914);
																								break 'b225;
																							} else {
																								(v908, v909, v910) = (v837, v905, v839);
																								break 'b225;
																							}
																						} else {
																							(v908, v909, v910) = (v837, v838, v839);
																							break 'b225;
																						}
																					}
																					v911 = bic_r(v850, v908);
																					v912 = any(&v911);
																					if v912 {
																						v918 = v836.wrapping_add(1u32);
																						(v835, v836, v837, v838, v839) = (v911, v918, v908, v909, v910);
																						continue 'l184;
																					} else {
																						(v842, v843, v844) = (v908, v909, v910);
																						break 'b192;
																					}
																				} else {
																					(v842, v843, v844) = (v837, v838, v839);
																					break 'b192;
																				}
																			} else {
																				(v842, v843, v844) = (v837, v838, v839);
																				break 'b192;
																			}
																		}
																		v845 = bic_r(v806, v842);
																		v846 = bsl_r(v845, v832, v793);
																		(v792, v793, v794, v795, v796, v797) = (v845, v846, v832, v842, v843, v844);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v800 = bic_r(v749, v795);
														v801 = bsl_r(v800, v796, v797);
														v802 = orr_r(v795, v800);
														(v786, v787, v788) = (v802, v796, v801);
														break 'b162;
													}
												} else {
													(v786, v787, v788) = (v736, v665, v735);
													break 'b162;
												}
											}
											v789 = bic_r(v737, v786);
											v790 = any(&v789);
											if v790 {
												(v923, v924, v925, v926, v927) = (v789, 0u32, v786, v787, v788);
												'l175: loop {
													'b183: {
														v928 = any(&v923);
														if v928 {
															v937 = clt_r(splat(v924 as u32), v492);
															v938 = and_r(v923, v937);
															v939 = any(&v938);
															if v939 {
																'b189: {
																	v943 = ne64(v621, splat64(0u64 as u64));
																	v944 = and_r(v938, v943);
																	v945 = any(&v944);
																	if v945 {
																		{ let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v944); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v952 = i355e62bf5b3e8412(cx, fp.wrapping_add(37376), v938, a0, v470, splat(v924 as u32));
																	v953 = ceq_r(v952, R([vdupq_n_u32(0); 1]));
																	v954 = v953;
																	v955 = bic_r(v938, v954);
																	v956 = any(&v955);
																	if v956 {
																		v958 = i355e62bf5b3e8412(cx, fp.wrapping_add(37376), v955, a0, v477, splat(v924 as u32));
																		v959 = bsl_r(v955, v958, v953);
																		v962 = v959;
																		break 'b197;
																	} else {
																		v962 = v953;
																		break 'b197;
																	}
																}
																'b203: {
																	v963 = v962;
																	v964 = bic_r(v938, v963);
																	v965 = any(&v964);
																	if v965 {
																		v967 = ib7ad9f574307fc4a(cx, fp.wrapping_add(37376), v964, a0, a1, a2, v40, v470, splat(v924 as u32));
																		v969 = bsl_r(v964, ceq_r(v967, R([vdupq_n_u32(0); 1])), v962);
																		v972 = v969;
																		break 'b203;
																	} else {
																		v972 = v962;
																		break 'b203;
																	}
																}
																'b209: {
																	v973 = v972;
																	v974 = bic_r(v938, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = ia0ed49d0fcc441dc(cx, fp.wrapping_add(37376), v974, a0, a1, a2, v40, splat(v924 as u32), (-1i64 as i32));
																		v979 = bsl_r(v974, ceq_r(v977, R([vdupq_n_u32(0); 1])), v972);
																		v982 = v979;
																		break 'b209;
																	} else {
																		v982 = v972;
																		break 'b209;
																	}
																}
																'b217: {
																	v983 = v982;
																	v984 = and_r(v938, v983);
																	v985 = bic_r(v938, v984);
																	v986 = bic_r(v985, v925);
																	v987 = any(&v986);
																	if v987 {
																		v989 = i2b470ac46bf1c59f(cx, fp.wrapping_add(37376), v986, a0, a1, a2, splat(v924 as u32), v506, splat64(a4 as u64), a5, v926);
																		v990 = bsl_r(v986, v989, v926);
																		if a3 {
																			v999 = bsl_r(v986, v989, v927);
																			v1000 = orr_r(v925, v986);
																			(v993, v994, v995) = (v1000, v990, v999);
																			break 'b217;
																		} else {
																			(v993, v994, v995) = (v925, v990, v927);
																			break 'b217;
																		}
																	} else {
																		(v993, v994, v995) = (v925, v926, v927);
																		break 'b217;
																	}
																}
																v996 = bic_r(v938, v993);
																v997 = any(&v996);
																if v997 {
																	v1003 = v924.wrapping_add(1u32);
																	(v923, v924, v925, v926, v927) = (v996, v1003, v993, v994, v995);
																	continue 'l175;
																} else {
																	(v930, v931, v932) = (v993, v994, v995);
																	break 'b183;
																}
															} else {
																(v930, v931, v932) = (v925, v926, v927);
																break 'b183;
															}
														} else {
															(v930, v931, v932) = (v925, v926, v927);
															break 'b183;
														}
													}
													v933 = bic_r(v789, v930);
													v934 = bsl_r(v933, v931, v932);
													v60 = v934;
													break 'b5;
												}
											} else {
												v60 = v788;
												break 'b5;
											}
										}
									} else {
										v60 = v735;
										break 'b5;
									}
								} else {
									v60 = v666;
									break 'b5;
								}
							}
						} else {
							v60 = v539;
							break 'b5;
						}
					} else {
						v60 = v457;
						break 'b5;
					}
				} else {
					v60 = v361;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74a95210fcc6d268(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ia3fe40ef400abc38(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74abcfb82f3d8407(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ifc51fee8fee337db(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i3ac9682f227bf7b3(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = i3ac9682f227bf7b3(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							stj_u64(v46, v57, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v54 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 32);
				v68 = fla((fp as u64).wrapping_add(8192), 12);
				v69 = i20ce9e1ca822a382(cx, fp.wrapping_add(9216), v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v89 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8196), 12);
					v91 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i4c3fd195447885db(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74e80b18739a0709(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ie82a3e759c5320c3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

