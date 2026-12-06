//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie142a0407daa3624(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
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
	let mut v164: u64;
	let mut v165: i64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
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
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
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
					v44 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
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
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = splat64(v77 as u64);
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
									v108 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i732ac21c2b300791(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, splat(a1 as u32));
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
							v94 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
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
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = (a1 as u64);
									v157 = (v32 as u64);
									v158 = v156.wrapping_mul(v157);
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
								v189 = (v158.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v158 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v155.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v155.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = (a1 as u64);
						v165 = (v163 as i64);
						v168 = v164.wrapping_mul(((((v165 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v165.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v160 as i64)));
						v42 = splat64(v182 as u64);
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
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
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b50;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b50;
									}
								}
							}
							'b58: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b58;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b58;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b58;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = splat64(v338 as u64);
							break 'b3;
						} else {
							'b40: {
								v231 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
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
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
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
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = splat64(v404 as u64);
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1467d4ba78b96b0(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie186308231a2f5c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>, a5: u64, a6: u32, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v107: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: i64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v235: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v419: R<1>;
	let mut v420: u32;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v428: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v405: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v442: bool;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v364: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v402: u32;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v1269: R<1>;
	let mut v1270: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: u32;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v1274: R<1>;
	let mut v1280: R<1>;
	let mut v1286: R<1>;
	let mut v1292: R<1>;
	let mut v1298: R<1>;
	let mut v1304: R<1>;
	let mut v1310: R<1>;
	let mut v1316: R<1>;
	let mut v1320: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v456: bool;
	let mut v459: R<1>;
	let mut v1328: R<1>;
	let mut v1329: bool;
	let mut v496: R<1>;
	let mut v494: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v1332: R<1>;
	let mut v1338: R<1>;
	let mut v1344: R<1>;
	let mut v1350: R<1>;
	let mut v1356: R<1>;
	let mut v1362: R<1>;
	let mut v1368: R<1>;
	let mut v1374: R<1>;
	let mut v1375: u32;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: u32;
	let mut v501: R<1>;
	let mut v653: R<2>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v1379: bool;
	let mut v502: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: bool;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1383: R<1>;
	let mut v508: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v504: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1384: R<1>;
	let mut v1385: bool;
	let mut v517: u64;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1409: R<1>;
	let mut v1411: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1414: bool;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1498: R<1>;
	let mut v1502: R<1>;
	let mut v1504: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v544: bool;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v1266: u32;
	let mut v1423: R<2>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1434: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1420: R<1>;
	let mut v1421: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v546: R<1>;
	let mut v711: bool;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: bool;
	let mut v1493: u32;
	let mut v538: u32;
	let mut v563: u64;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1461: R<1>;
	let mut v1463: R<1>;
	let mut v1469: R<1>;
	let mut v1475: R<1>;
	let mut v1477: R<2>;
	let mut v1478: R<2>;
	let mut v1483: R<1>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v574: u32;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v727: R<2>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v592: R<1>;
	let mut v595: R<1>;
	let mut v596: u32;
	let mut v597: R<1>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v598: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v600: bool;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v779: u32;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v802: R<1>;
	let mut v803: u32;
	let mut v804: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v805: bool;
	let mut v615: u8;
	let mut v616: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v826: bool;
	let mut v807: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v897: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v650: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v845: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v931: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v848: u32;
	let mut v851: R<1>;
	let mut v854: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v932: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v958: R<1>;
	let mut v964: R<1>;
	let mut v966: R<2>;
	let mut v971: R<1>;
	let mut v977: R<1>;
	let mut v979: R<2>;
	let mut v981: R<1>;
	let mut v987: R<1>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v995: R<1>;
	let mut v997: R<2>;
	let mut v1002: R<1>;
	let mut v1121: R<1>;
	let mut v1122: u32;
	let mut v1123: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v939: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1124: bool;
	let mut v861: u32;
	let mut v1028: R<2>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1037: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: bool;
	let mut v1126: R<1>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1148: R<2>;
	let mut v1150: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<2>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1165: bool;
	let mut v1129: R<1>;
	let mut v1136: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v1103: R<1>;
	let mut v1106: R<1>;
	let mut v1168: R<2>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<2>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: bool;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1233: bool;
	let mut v1189: R<1>;
	let mut v1191: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1198: R<1>;
	let mut v1202: R<1>;
	let mut v1208: R<1>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1216: R<1>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1224: R<1>;
	let mut v1225: bool;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v1237: R<1>;
	let mut v1240: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: bool;
	let mut v1263: u32;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1094: R<1>;
	let mut v1097: R<1>;
	let mut v1246: R<1>;
	let mut v1249: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1250: bool;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1257: R<1>;
	let mut v1260: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = iaec7ea31e5efd0c7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			v69 = fla((cx.fp as u64).wrapping_add(26880), 80);
			i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v68);
			v71 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v73 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(0u32 as u32));
			v74 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v74);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v77 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(1u32 as u32));
			v78 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v78);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v81 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(2u32 as u32));
			v82 = ie51c6f0a87b37482(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, a1, v73, v77);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v93 = id8db8fa534aa32b6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, true, (0i64 as i64), (0i64 as i64));
			{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = v93; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v65.0[r], v.0[r], o)); } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							'b14: {
								v191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
								v192 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v191);
								v193 = fla((cx.fp as u64).wrapping_add(34560), 80);
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v192);
								v195 = fla((cx.fp as u64).wrapping_add(46592), 80);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
								v197 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v191, splat(2u32 as u32));
								v198 = bsl_w(v187, v197, v100);
								v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
								v200 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v199);
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v200);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
								v203 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v199, splat(3u32 as u32));
								v204 = bsl_w(v187, v203, v101);
								v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
								v206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
								v207 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v60, v206);
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v207);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v187, 80);
								v210 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, v69, v206, splat(4u32 as u32));
								v211 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v187, a1, v210);
								v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
								v214 = and_r(v187, v213);
								v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
								v217 = (a3 > 0u32);
								if v217 {
									v221 = bsl_r(v214, ceq_r(v216, splat(a3 as u32)), splat(if v217 { u32::MAX } else { 0 }));
									v224 = v221;
									break 'b14;
								} else {
									v224 = splat(if v217 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v225 = v224;
							v226 = and_r(v214, v225);
							v227 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v228 = bsl_r(v226, v227, v104);
							v229 = bsl_r(v226, v105, v106);
							v231 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v232 = bic_r(v187, v64);
							v233 = any(&v232);
							if v233 {
								v235 = i8f64f506391cc9ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v232, a0, v73, v77, v205, v198, v204);
								{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = v235; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v232.0[r], v.0[r], o)); } }
								(v99, v100, v101, v102, v103, v104, v105, v106) = (v232, v198, v204, v205, v216, v228, v231, v229);
								continue 'l3;
							} else {
								(v109, v110, v111, v112) = (v216, v229, v231, v228);
								break 'b9;
							}
						} else {
							(v109, v110, v111, v112) = (v103, v106, v105, v104);
							break 'b9;
						}
					} else {
						(v109, v110, v111, v112) = (v103, v106, v105, v104);
						break 'b9;
					}
				}
				'b16: {
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 1]));
					v116 = and_r(v113, ceq_r(splat(a3 as u32), add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = i790383f1a4de0f09(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v119); stj_u32(v65, (lo::<1, 2>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v124); stj_u32(v65, (lo::<1, 2>(v77)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 1])));
					v132 = lo::<1, 2>(v81);
					{ let i = words1(v129); stj_u32(v65, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
					v137 = iff548679effbc243(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73);
					{ let i = words1(v134); stj_u32(v65, v137, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v139 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v139); stj_u32(v65, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					{ let i = words1(v143); stj_u32(v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = bic_r(v65, v148);
					{ let i = words1(v153); stj_u32(v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v164); stj_u32(v65, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v168 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v168); stj_u32(v65, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v172 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v172); stj_u32(v65, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v176); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v65.0[r], v.0[r], o)); } }
					v181 = and_r(v65, v148);
					v182 = any(&v181);
					if v182 {
						v239 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v239); stj_u32(v181, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v243 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v243); stj_u32(v181, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v247 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v247); stj_u32(v181, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v251); stj_u32(v181, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v255); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v259); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v263 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v263); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v276, v277, v278, v279, v280) = (v181, 0u32, splat(0u32 as u32), v64, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v281 = any(&v276);
								if v281 {
									v290 = clt_r(splat(v277 as u32), v118);
									v291 = and_r(v276, v290);
									v292 = any(&v291);
									if v292 {
										'b35: {
											v296 = i812253a32b8c9fea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, a0, v73, v77, v117, v117, ((v277 as i64)));
											v298 = ceq_r(v296, splat(4294967295u32 as u32));
											v299 = and_r(v291, v298);
											v300 = bsl_r(v299, splat(8u32 as u32), v278);
											v301 = orr_r(v279, v299);
											v302 = bic_r(v291, v301);
											v303 = any(&v302);
											if v303 {
												'b41: {
													v306 = cat_w(v296, R([vdupq_n_u32(0); 1]));
													v307 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v308 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v302, splat64(a0 as u64), v73, v306, v307);
													v310 = 20u32.wrapping_add(4u32.wrapping_mul(v277));
													v311 = 4u32.wrapping_mul(v310);
													v312 = add_r(a4, splat(v311 as u32));
													v314 = add64(splat64(a1 as u64), cat_w(v312, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v312); stj_u32(v302, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v317 = ceq_r(v308, splat(1u32 as u32));
													v318 = and_r(v302, v317);
													v319 = bic_r(v302, v317);
													v320 = any(&v318);
													if v320 {
														v329 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v330 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v318, a1, a4, v310, v329);
														v332 = cne_r(v330, splat(4294967295u32 as u32));
														v333 = and_r(v318, v332);
														v334 = bic_r(v318, v332);
														v335 = bsl_r(v333, splat(3u32 as u32), v308);
														v338 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v330, splat(1u32 as u32))));
														v341 = ld_u32(base_on(&v333, 0u64.wrapping_add((a1 as u64))), ix_on(v333, v338), 1);
														v342 = bsl_r(v333, v341, splat(0u32 as u32));
														v343 = any(&v334);
														if v343 {
															v364 = bsl_r(v334, splat(((65024u32 | v277.wrapping_shl(16u32 as u32))) as u32), v342);
															(v346, v347) = (v335, v364);
															break 'b41;
														} else {
															(v346, v347) = (v335, v342);
															break 'b41;
														}
													} else {
														(v346, v347) = (v308, splat(0u32 as u32));
														break 'b41;
													}
												}
												v349 = ceq_r(v346, splat(6u32 as u32));
												v350 = and_r(v319, v349);
												v351 = bic_r(v319, v349);
												v352 = bsl_r(v350, splat(6u32 as u32), v300);
												v353 = orr_r(v301, v350);
												v355 = ceq_r(v346, splat(0u32 as u32));
												v356 = and_r(v351, v355);
												v357 = bsl_r(v356, splat(8u32 as u32), v352);
												v358 = orr_r(v353, v356);
												v359 = bic_r(v302, v358);
												v360 = any(&v359);
												if v360 {
													v367 = ceq_r(v346, splat(4u32 as u32));
													v370 = orr_r(v367, ceq_r(v346, splat(5u32 as u32)));
													v371 = and_r(v359, v370);
													v374 = bsl_r(v371, orr_r(v280, splat(1u32.wrapping_shl(v277 as u32) as u32)), v280);
													{ let i = words1(v312); stj_u32(v359, v346, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v310.wrapping_add(1u32));
													v378 = add_r(a4, splat(v377 as u32));
													{ let i = words1(v378); stj_u32(v359, v347, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v383 = 4u32.wrapping_mul(v310.wrapping_add(2u32));
													v384 = add_r(a4, splat(v383 as u32));
													v386 = add64(splat64(a1 as u64), cat_w(v384, R([vdupq_n_u32(0); 1])));
													v387 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v384); stj_u32(v359, (lo::<1, 2>(v387)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v391 = 4u32.wrapping_mul(v310.wrapping_add(3u32));
													v392 = add_r(a4, splat(v391 as u32));
													v394 = add64(splat64(a1 as u64), cat_w(v392, R([vdupq_n_u32(0); 1])));
													v395 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v392); stj_u32(v359, (lo::<1, 2>(shr64(v395, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v323, v324, v325) = (v358, v357, v374);
													break 'b35;
												} else {
													(v323, v324, v325) = (v358, v357, v280);
													break 'b35;
												}
											} else {
												(v323, v324, v325) = (v301, v300, v280);
												break 'b35;
											}
										}
										v326 = bic_r(v291, v323);
										v327 = any(&v326);
										if v327 {
											v402 = v277.wrapping_add(1u32);
											(v276, v277, v278, v279, v280) = (v326, v402, v324, v323, v325);
											continue 'l15;
										} else {
											(v283, v284, v285) = (v323, v325, v324);
											break 'b25;
										}
									} else {
										(v283, v284, v285) = (v279, v280, v278);
										break 'b25;
									}
								} else {
									(v283, v284, v285) = (v279, v280, v278);
									break 'b25;
								}
							}
							v286 = bic_r(v181, v283);
							v287 = any(&v286);
							if v287 {
								v405 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v405); stj_u32(v286, v284, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v412 = bsl_r(v286, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = splat(1u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v286.0[r], v.0[r], o)); } }
								v414 = bsl_r(v286, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v269, v270, v271, v272) = (v283, v412, v285, v414);
								break 'b16;
							} else {
								(v269, v270, v271, v272) = (v283, splat(12u32 as u32), v285, splat(if true { u32::MAX } else { 0 }));
								break 'b16;
							}
						}
					} else {
						(v269, v270, v271, v272) = (v64, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v273 = bic_r(v65, v269);
				v274 = any(&v273);
				if v274 {
					(v419, v420, v421, v422, v423, v424, v425, v426, v427) = (v273, 0u32, splat64(0u64 as u64), v270, v269, v271, splat(v36 as u32), splat(v36 as u32), v272);
					'l26: loop {
						'b38: {
							v428 = any(&v419);
							if v428 {
								v437 = clt_r(splat(v420 as u32), v111);
								v438 = and_r(v419, v437);
								v439 = any(&v438);
								if v439 {
									'b50: {
										v442 = (v420 == 0u32);
										if v442 {
											v446 = bsl_r(v438, cne_r(v112, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
											v449 = v446;
											break 'b50;
										} else {
											v449 = splat(if v442 { u32::MAX } else { 0 });
											break 'b50;
										}
									}
									'b58: {
										v450 = v449;
										v451 = and_r(v438, v450);
										v452 = bic_r(v438, v450);
										v453 = bsl_r(v451, v110, splat(4294967295u32 as u32));
										v454 = any(&v452);
										if v454 {
											'b61: {
												v456 = (v420 > 0u32);
												if v456 {
													v496 = splat(if v456 { u32::MAX } else { 0 });
													break 'b61;
												} else {
													v494 = bsl_r(v452, cne_r(v112, splat(4294967295u32 as u32)), splat(if v456 { u32::MAX } else { 0 }));
													v496 = v494;
													break 'b61;
												}
											}
											v497 = orr_r(v496, v116);
											(v499, v500, v501) = (v452, 0u32, v453);
											'l65: loop {
												'b78: {
													v502 = any(&v499);
													if v502 {
														v508 = clt_r(splat(v500 as u32), v111);
														v512 = and_r(and_r(v508, ceq_r(v501, splat(4294967295u32 as u32))), v497);
														v513 = and_r(v499, v512);
														v514 = any(&v513);
														if v514 {
															'b95: {
																v517 = (v500 as u64);
																v520 = eq64(and_r(shr64(v421, (v517 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v521 = v520;
																v522 = and_r(v513, v521);
																v523 = any(&v522);
																if v523 {
																	v526 = i011766de5a63bbe7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v522, a0, v73, v77, v500);
																	v527 = ie8555bb693353dde(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v522, splat64(a0 as u64), splat64(a1 as u64), a4, v422, v73, v77, v526, v82, v116, v81);
																	v528 = bsl_r(v522, v527, v520);
																	v531 = v528;
																	break 'b95;
																} else {
																	v531 = v520;
																	break 'b95;
																}
															}
															v532 = v531;
															v533 = and_r(v513, v532);
															v534 = bsl_r(v533, splat(v500 as u32), v501);
															v535 = bic_r(v513, v423);
															v536 = any(&v535);
															if v536 {
																v538 = v500.wrapping_add(1u32);
																(v499, v500, v501) = (v535, v538, v534);
																continue 'l65;
															} else {
																v504 = v534;
																break 'b78;
															}
														} else {
															v504 = v501;
															break 'b78;
														}
													} else {
														v504 = v501;
														break 'b78;
													}
												}
												v505 = bic_r(v452, v423);
												v506 = cne_r(v504, splat(4294967295u32 as u32));
												(v541, v542, v543) = (v505, 0u32, v504);
												'l88: loop {
													'b106: {
														v544 = any(&v541);
														if v544 {
															v555 = clt_r(splat(v542 as u32), v111);
															v558 = and_r(v555, ceq_r(v543, splat(4294967295u32 as u32)));
															v559 = and_r(v541, v558);
															v560 = any(&v559);
															if v560 {
																v563 = (v542 as u64);
																v567 = eq64(and_r(shr64(v421, (v563 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v568 = and_r(v559, v567);
																v569 = bsl_r(v568, splat(v542 as u32), v543);
																v570 = bic_r(v559, v423);
																v571 = any(&v570);
																if v571 {
																	v574 = v542.wrapping_add(1u32);
																	(v541, v542, v543) = (v570, v574, v569);
																	continue 'l88;
																} else {
																	v546 = v569;
																	break 'b106;
																}
															} else {
																v546 = v543;
																break 'b106;
															}
														} else {
															v546 = v543;
															break 'b106;
														}
													}
													v548 = and_r(cne_r(v546, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v551 = and_r(v548, ceq_r(v506, R([vdupq_n_u32(0); 1])));
													v552 = and_r(v505, v551);
													v553 = any(&v552);
													if v553 {
														v577 = ib517a0d96dd1ae91(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v552, a0, v73, v77, v546);
														v578 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v552, a0, v60, v577);
														i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v552, a0, v578);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v552, 80);
														v581 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v552, v69, v577, splat(4u32 as u32));
														v582 = ne64(v581, splat64(v85 as u64));
														v584 = and_r(v582, ne64(v581, splat64(v88 as u64)));
														v587 = and_r(v584, ne64(v581, splat64(v91 as u64)));
														v588 = and_r(v552, v587);
														v589 = any(&v588);
														if v589 {
															v592 = bsl_r(v588, splat(4294967295u32 as u32), v546);
															(v595, v596, v597) = (v588, 0u32, v592);
															'l124: loop {
																v598 = any(&v595);
																if v598 {
																	'b142: {
																		v600 = (v596 < 64u32);
																		if v600 {
																			v604 = bsl_r(v595, ceq_r(v597, splat(4294967295u32 as u32)), splat(if v600 { u32::MAX } else { 0 }));
																			v607 = v604;
																			break 'b142;
																		} else {
																			v607 = splat(if v600 { u32::MAX } else { 0 });
																			break 'b142;
																		}
																	}
																	v608 = v607;
																	v609 = and_r(v595, v608);
																	v610 = any(&v609);
																	if v610 {
																		'b159: {
																			v615 = (((a5.wrapping_add(((a6.wrapping_add(v596) as u64))) as u64)) as *const u8).read_unaligned();
																			v616 = (v615 as u32);
																			v617 = clt_r(splat(v616 as u32), v111);
																			v618 = v617;
																			v619 = and_r(v609, v618);
																			v620 = bic_r(v609, v618);
																			v621 = any(&v619);
																			if v621 {
																				v624 = i011766de5a63bbe7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v619, a0, v73, v77, v616);
																				v625 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v619, a0, v60, v624);
																				i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v619, a0, v625);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v619, 80);
																				v628 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v619, v69, v624, splat(4u32 as u32));
																				v631 = v628;
																				break 'b159;
																			} else {
																				v631 = splat64(v38 as u64);
																				break 'b159;
																			}
																		}
																		v632 = bsl_w(v620, splat64(v85 as u64), v631);
																		v633 = (v615 as u64);
																		v637 = and_r(v617, eq64(and_r(shr64(v421, (v633 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v639 = and_r(v637, ne64(v632, splat64(v85 as u64)));
																		v641 = and_r(v639, ne64(v632, splat64(v88 as u64)));
																		v644 = and_r(v641, ne64(v632, splat64(v91 as u64)));
																		v645 = and_r(v609, v644);
																		v646 = bsl_r(v645, splat(v616 as u32), v597);
																		v647 = bic_r(v609, v423);
																		v648 = any(&v647);
																		if v648 {
																			v650 = v596.wrapping_add(1u32);
																			(v595, v596, v597) = (v647, v650, v646);
																			continue 'l124;
																		} else {
																			v459 = v646;
																			break 'b58;
																		}
																	} else {
																		v459 = v597;
																		break 'b58;
																	}
																} else {
																	v459 = v597;
																	break 'b58;
																}
															}
														} else {
															v459 = v546;
															break 'b58;
														}
													} else {
														v459 = v546;
														break 'b58;
													}
												}
											}
										} else {
											v459 = v453;
											break 'b58;
										}
									}
									'b66: {
										v463 = bsl_w(v438, orr_r(v421, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v459, R([vdupq_n_u32(0); 1]))), splat(63)))), v421);
										v464 = ib517a0d96dd1ae91(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v438, a0, v73, v77, v459);
										v465 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v466 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, a0, v60, v464);
										v467 = fla((cx.fp as u64).wrapping_add(34560), 80);
										i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, a0, v466);
										v469 = fla((cx.fp as u64).wrapping_add(46592), 80);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v438, 80);
										v471 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, v467, v464, splat(2u32 as u32));
										{ let o = ld64n((cx.fp as u64).wrapping_add(13824) as u64); st64n((cx.fp as u64).wrapping_add(13824) as u64, bsl_w(v438, v471, o)); }
										v473 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, a0, v60, v464);
										i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, a0, v473);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v438, 80);
										v476 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v438, v467, v464, splat(3u32 as u32));
										v477 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, a0, v60, v464);
										i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, a0, v477);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v438, 80);
										v480 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, v69, v464, splat(4u32 as u32));
										v481 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, a0, v60, v464);
										i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, a0, v481);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v438, 80);
										v484 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v438, v69, v464, splat(5u32 as u32));
										v485 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v486 = i8d3f90c03f68605d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v438, a0, v73, v77, v485, v476);
										v488 = eq64(v480, splat64(v91 as u64));
										v489 = and_r(v438, v488);
										v490 = any(&v489);
										if v490 {
											v653 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let p = ((cx.fp as u64).wrapping_add(15104)) as *mut u32; let v: R<1> = v422; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v489.0[r], v.0[r], o)); } }
											v655 = i84ebf68035c71307(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v489, splat64(a0 as u64), splat64(a1 as u64), a4, v422, v73, v77, v464, v92, v653);
											v657 = cne_r(v655, splat(0u32 as u32));
											v658 = and_r(v489, v657);
											v659 = bsl_r(v658, v655, v424);
											v660 = orr_r(v423, v658);
											v661 = bic_r(v489, v660);
											v662 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(8 * r))));
											v663 = bsl_r(v661, v662, v422);
											(v666, v667, v668, v669) = (v661, v660, v663, v659);
											break 'b66;
										} else {
											(v666, v667, v668, v669) = (v34, v423, v422, v424);
											break 'b66;
										}
									}
									'b81: {
										v670 = bic_r(v438, v666);
										v671 = bic_r(v670, v667);
										v672 = any(&v671);
										if v672 {
											'b89: {
												if v442 {
													v686 = bsl_r(v671, cne_r(v112, splat(4294967295u32 as u32)), splat(if v442 { u32::MAX } else { 0 }));
													v689 = v686;
													break 'b89;
												} else {
													v689 = splat(if v442 { u32::MAX } else { 0 });
													break 'b89;
												}
											}
											v690 = ceq_r(v112, splat(4294967295u32 as u32));
											v691 = eq64(v480, splat64(v85 as u64));
											v693 = orr_r(v690, v691);
											v694 = bic_r(v671, v693);
											v695 = v689;
											v696 = bic_r(v694, v695);
											v698 = clt_r(v459, v110);
											v699 = bic_r(v696, v698);
											v702 = bsl_r(v694, bsl_r(v696, bsl_r(v699, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v704, v705, v706, v707, v708, v709, v710) = (v671, 0u32, v669, v667, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v425);
											'l98: loop {
												'b117: {
													v711 = any(&v704);
													if v711 {
														v722 = clt_r(splat(v705 as u32), v486);
														v723 = and_r(v704, v722);
														v724 = any(&v723);
														if v724 {
															'b127: {
																v727 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v729 = i83cfc3c59492736e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v723, a0, v73, v77, v727, v476, ((v705 as i64)));
																v731 = ceq_r(v729, splat(4294967295u32 as u32));
																v732 = and_r(v723, v731);
																v733 = bsl_r(v732, splat(8u32 as u32), v706);
																v734 = orr_r(v707, v732);
																v735 = bic_r(v723, v734);
																v736 = any(&v735);
																if v736 {
																	v739 = cat_w(v729, R([vdupq_n_u32(0); 1]));
																	v740 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v741 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v735, splat64(a0 as u64), v73, v739, v740);
																	v743 = ceq_r(v741, splat(0u32 as u32));
																	v744 = and_r(v735, v743);
																	v745 = bsl_r(v744, splat(8u32 as u32), v733);
																	v746 = orr_r(v734, v744);
																	v747 = bic_r(v735, v746);
																	v748 = any(&v747);
																	if v748 {
																		'b139: {
																			v758 = ceq_r(v741, splat(1u32 as u32));
																			v759 = v758;
																			v760 = and_r(v747, v759);
																			v761 = any(&v760);
																			if v761 {
																				v764 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v765 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v760, splat64(a1 as u64), a4, v668, v764);
																				v767 = bsl_r(v760, ceq_r(v765, splat(4294967295u32 as u32)), v758);
																				v770 = v767;
																				break 'b139;
																			} else {
																				v770 = v758;
																				break 'b139;
																			}
																		}
																		v771 = v770;
																		v772 = and_r(v747, v771);
																		v773 = bsl_r(v772, splat(if true { u32::MAX } else { 0 }), v708);
																		v775 = ceq_r(v741, splat(6u32 as u32));
																		v776 = and_r(v747, v775);
																		v777 = bsl_r(v776, splat(if true { u32::MAX } else { 0 }), v709);
																		(v751, v752, v753, v754) = (v746, v745, v773, v777);
																		break 'b127;
																	} else {
																		(v751, v752, v753, v754) = (v746, v745, v708, v709);
																		break 'b127;
																	}
																} else {
																	(v751, v752, v753, v754) = (v734, v733, v708, v709);
																	break 'b127;
																}
															}
															v755 = bic_r(v723, v751);
															v756 = any(&v755);
															if v756 {
																v779 = v705.wrapping_add(1u32);
																(v704, v705, v706, v707, v708, v709, v710) = (v755, v779, v752, v751, v753, v754, v729);
																continue 'l98;
															} else {
																(v713, v714, v715, v716, v717) = (v751, v752, v753, v754, v729);
																break 'b117;
															}
														} else {
															(v713, v714, v715, v716, v717) = (v707, v706, v708, v709, v710);
															break 'b117;
														}
													} else {
														(v713, v714, v715, v716, v717) = (v707, v706, v708, v709, v710);
														break 'b117;
													}
												}
												v718 = bic_r(v671, v713);
												v719 = any(&v718);
												if v719 {
													'b136: {
														v782 = v691;
														v783 = bic_r(v718, v782);
														v784 = any(&v783);
														if v784 {
															v787 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v783, a1, v484, v486);
															v788 = bsl_r(v783, v787, splat(4294967295u32 as u32));
															v791 = v788;
															break 'b136;
														} else {
															v791 = splat(4294967295u32 as u32);
															break 'b136;
														}
													}
													'b144: {
														v792 = and_r(v718, v782);
														v793 = any(&v792);
														if v793 {
															(v802, v803, v804) = (v792, 0u32, splat(4294967295u32 as u32));
															'l143: loop {
																'b155: {
																	v805 = any(&v802);
																	if v805 {
																		'b160: {
																			v826 = (v803 < 6u32);
																			if v826 {
																				v830 = bsl_r(v802, ceq_r(v804, splat(4294967295u32 as u32)), splat(if v826 { u32::MAX } else { 0 }));
																				v833 = v830;
																				break 'b160;
																			} else {
																				v833 = splat(if v826 { u32::MAX } else { 0 });
																				break 'b160;
																			}
																		}
																		v834 = v833;
																		v835 = and_r(v802, v834);
																		v836 = any(&v835);
																		if v836 {
																			'b182: {
																				v842 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v803))) as u64)));
																				v843 = (((v842 as u64)) as *const u32).read_unaligned();
																				v845 = (((v843 as i64)) != (0i64 as i64));
																				if v845 {
																					v848 = (((v842 as u64)) as *const u32).read_unaligned();
																					v851 = bsl_r(v835, eq64(splat64(((v848 as i64)) as u64), v484), splat(if v845 { u32::MAX } else { 0 }));
																					v854 = v851;
																					break 'b182;
																				} else {
																					v854 = splat(if v845 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v855 = v854;
																			v856 = and_r(v835, v855);
																			v857 = bsl_r(v856, splat(v803 as u32), v804);
																			v858 = bic_r(v835, v713);
																			v859 = any(&v858);
																			if v859 {
																				v861 = v803.wrapping_add(1u32);
																				(v802, v803, v804) = (v858, v861, v857);
																				continue 'l143;
																			} else {
																				v807 = v857;
																				break 'b155;
																			}
																		} else {
																			v807 = v804;
																			break 'b155;
																		}
																	} else {
																		v807 = v804;
																		break 'b155;
																	}
																}
																v808 = bic_r(v792, v713);
																v810 = ceq_r(v807, splat(4294967295u32 as u32));
																v811 = and_r(v808, v810);
																v812 = bsl_r(v811, splat(7u32 as u32), v714);
																v813 = orr_r(v713, v811);
																v814 = bic_r(v808, v666);
																v815 = bic_r(v814, v813);
																v817 = orr_r(v715, v716);
																v818 = and_r(v815, v817);
																v819 = bsl_r(v818, splat(5u32 as u32), v812);
																v820 = orr_r(v813, v818);
																v821 = bic_r(v815, v666);
																v822 = bic_r(v821, v820);
																v823 = bsl_r(v822, splat(5u32 as u32), v717);
																v824 = bsl_r(v822, v807, v426);
																(v797, v798, v799, v800) = (v819, v820, v823, v824);
																break 'b144;
															}
														} else {
															(v797, v798, v799, v800) = (v714, v713, v717, v426);
															break 'b144;
														}
													}
													'b158: {
														if v784 {
															v865 = eq64(v480, splat64(v88 as u64));
															v866 = and_r(v783, v865);
															v867 = bic_r(v783, v865);
															v870 = and_r(ceq_r(v689, R([vdupq_n_u32(0); 1])), v715);
															v871 = and_r(v866, v870);
															v872 = bsl_r(v871, splat(4u32 as u32), v797);
															v873 = orr_r(v798, v871);
															v874 = bic_r(v866, v666);
															v875 = bic_r(v874, v873);
															v876 = bic_r(v875, v695);
															v878 = bsl_r(v875, bsl_r(v876, splat(4u32 as u32), splat(1u32 as u32)), v799);
															v880 = ceq_r(v791, splat(4294967295u32 as u32));
															v881 = bic_r(v875, v880);
															v883 = bsl_r(v875, bsl_r(v881, v791, splat(255u32 as u32)), v800);
															v884 = bsl_r(v875, splat(1u32 as u32), splat(0u32 as u32));
															v885 = any(&v867);
															if v885 {
																'b171: {
																	v897 = and_r(v716, v113);
																	v900 = orr_r(v715, and_r(v897, ceq_r(v116, R([vdupq_n_u32(0); 1]))));
																	v901 = v900;
																	v902 = bic_r(v867, v901);
																	v903 = any(&v902);
																	if v903 {
																		'b178: {
																			v906 = v113;
																			v907 = and_r(v902, v906);
																			v908 = any(&v907);
																			if v908 {
																				'b183: {
																					v925 = eq64(v484, v81);
																					v926 = v925;
																					v927 = bic_r(v907, v926);
																					v928 = any(&v927);
																					if v928 {
																						v934 = id26cbded89a3cc7a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v927, splat64(a0 as u64), v484);
																						v935 = bsl_r(v927, v934, v925);
																						v938 = v935;
																						break 'b183;
																					} else {
																						v938 = v925;
																						break 'b183;
																					}
																				}
																				v939 = bsl_r(v907, v938, v113);
																				v931 = v939;
																				break 'b178;
																			} else {
																				v931 = v113;
																				break 'b178;
																			}
																		}
																		v932 = bsl_r(v902, v931, v900);
																		v911 = v932;
																		break 'b171;
																	} else {
																		v911 = v900;
																		break 'b171;
																	}
																}
																v914 = orr_r(v689, and_r(v911, v427));
																v915 = bic_r(v867, v914);
																v916 = v911;
																v917 = bic_r(v915, v916);
																v920 = bsl_r(v867, bsl_r(v915, bsl_r(v917, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v878);
																v921 = bic_r(v867, v880);
																v923 = bsl_r(v867, bsl_r(v921, v791, splat(255u32 as u32)), v883);
																(v888, v889, v890, v891, v892) = (v873, v920, v923, v884, v872);
																break 'b158;
															} else {
																(v888, v889, v890, v891, v892) = (v873, v878, v883, v884, v872);
																break 'b158;
															}
														} else {
															(v888, v889, v890, v891, v892) = (v798, v799, v800, splat(0u32 as u32), v797);
															break 'b158;
														}
													}
													v893 = bic_r(v718, v666);
													v894 = bic_r(v893, v888);
													v895 = any(&v894);
													if v895 {
														'b181: {
															v941 = ceq_r(v889, splat(1u32 as u32));
															v944 = orr_r(v941, ceq_r(v889, splat(2u32 as u32)));
															v945 = and_r(v894, v944);
															v946 = any(&v945);
															if v946 {
																'b184: {
																	v950 = ceq_r(v791, splat(4294967295u32 as u32));
																	v951 = bic_r(v945, v950);
																	v952 = any(&v951);
																	if v952 {
																		v1008 = ceq_r(v791, splat(2u32 as u32));
																		v1009 = bic_r(v951, v1008);
																		v1011 = ceq_r(v791, splat(3u32 as u32));
																		v1012 = bic_r(v1009, v1011);
																		v1014 = ceq_r(v791, splat(6u32 as u32));
																		v1015 = bic_r(v1012, v1014);
																		v1019 = bsl_r(v951, bsl_r(v1009, bsl_r(v1012, bsl_r(v1015, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1022 = v1019;
																		break 'b184;
																	} else {
																		v1022 = splat(4294967295u32 as u32);
																		break 'b184;
																	}
																}
																'b194: {
																	v1024 = cne_r(v1022, splat(4294967295u32 as u32));
																	v1025 = and_r(v945, v1024);
																	v1026 = any(&v1025);
																	if v1026 {
																		'b198: {
																			v1028 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1030 = i3a0743c27d361821(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1025, a0, v73, v77, v1028, v476, cat_w(v1022, R([vdupq_n_u32(0); 1])));
																			v1031 = cne_r(v1030, splat(4294967295u32 as u32));
																			v1032 = v1031;
																			v1033 = and_r(v1025, v1032);
																			v1034 = any(&v1033);
																			if v1034 {
																				v1044 = cat_w(v1030, R([vdupq_n_u32(0); 1]));
																				v1045 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1046 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1033, splat64(a0 as u64), v73, v1044, v1045);
																				v1048 = bsl_r(v1033, ceq_r(v1046, splat(1u32 as u32)), v1031);
																				v1051 = v1048;
																				break 'b198;
																			} else {
																				v1051 = v1031;
																				break 'b198;
																			}
																		}
																		v1052 = v1051;
																		v1053 = and_r(v1025, v1052);
																		v1054 = any(&v1053);
																		if v1054 {
																			v1056 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1057 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1058 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1053, splat64(a1 as u64), a4, v668, v1057);
																			v1060 = cne_r(v1058, splat(4294967295u32 as u32));
																			v1061 = and_r(v1053, v1060);
																			v1062 = any(&v1061);
																			if v1062 {
																				'b219: {
																					v1067 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1058, splat(1u32 as u32))));
																					v1070 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1061, v1067), 1);
																					v1072 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v1070.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1073 = clt_r(v1072, splat(6u32 as u32));
																					v1074 = v1073;
																					v1075 = and_r(v1061, v1074);
																					v1076 = any(&v1075);
																					if v1076 {
																						v1080 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v1070.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1082 = ceq_r(v1072, splat(2u32 as u32));
																						v1083 = bic_r(v1075, v1082);
																						v1085 = ceq_r(v1072, splat(3u32 as u32));
																						v1086 = bic_r(v1083, v1085);
																						v1088 = ceq_r(v1072, splat(6u32 as u32));
																						v1089 = bic_r(v1086, v1088);
																						v1094 = bsl_r(v1075, ceq_r(v1080, bsl_r(v1083, bsl_r(v1086, bsl_r(v1089, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1073);
																						v1097 = v1094;
																						break 'b219;
																					} else {
																						v1097 = v1073;
																						break 'b219;
																					}
																				}
																				v1098 = v1097;
																				v1099 = and_r(v1061, v1098);
																				v1100 = bsl_r(v1099, v1070, splat(4294967295u32 as u32));
																				v1037 = v1100;
																				break 'b194;
																			} else {
																				v1037 = splat(4294967295u32 as u32);
																				break 'b194;
																			}
																		} else {
																			v1037 = splat(4294967295u32 as u32);
																			break 'b194;
																		}
																	} else {
																		v1037 = splat(4294967295u32 as u32);
																		break 'b194;
																	}
																}
																'b205: {
																	v1039 = cne_r(v1037, splat(4294967295u32 as u32));
																	v1040 = and_r(v945, v1039);
																	v1041 = bic_r(v945, v1039);
																	v1042 = any(&v1040);
																	if v1042 {
																		v1103 = bsl_r(v1040, and_r(v1037, splat(255u32 as u32)), splat(255u32 as u32));
																		v1106 = v1103;
																		break 'b205;
																	} else {
																		v1106 = splat(255u32 as u32);
																		break 'b205;
																	}
																}
																v1111 = orr_r(ceq_r(and_r(v82, ceq_r(v791, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v689);
																v1112 = and_r(v1041, v1111);
																v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1114 = bsl_r(v1112, v1113, splat(4294967295u32 as u32));
																v1115 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1116 = bsl_r(v1112, v1115, v1106);
																v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = add_r(v1117, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v1112.0[r], v.0[r], o)); } }
																(v955, v956) = (v1114, v1116);
																break 'b181;
															} else {
																(v955, v956) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b181;
															}
														}
														v958 = add_r(a4, mul_r(splat(4u32 as u32), v668));
														{ let i = words1(v958); stj_u32(v894, v889, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v964 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(1u32 as u32))));
														v966 = add64(splat64(a1 as u64), cat_w(v964, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v964); stj_u32(v894, (lo::<1, 2>(v484)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v971 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(2u32 as u32))));
														{ let i = words1(v971); stj_u32(v894, v486, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v977 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(3u32 as u32))));
														v979 = add64(splat64(a1 as u64), cat_w(v977, R([vdupq_n_u32(0); 1])));
														v981 = orr_r(v890, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v702.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v977); stj_u32(v894, orr_r(v981, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v891.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(4u32 as u32))));
														v989 = add64(splat64(a1 as u64), cat_w(v987, R([vdupq_n_u32(0); 1])));
														v990 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v987); stj_u32(v894, (lo::<1, 2>(v990)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v995 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(5u32 as u32))));
														v997 = add64(splat64(a1 as u64), cat_w(v995, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v995); stj_u32(v894, (lo::<1, 2>(v476)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1002 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(6u32 as u32))));
														{ let i = words1(v1002); stj_u32(v894, v955, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1121, v1122, v1123) = (v894, 0u32, splat(0u32 as u32));
														'l185: loop {
															'b197: {
																v1124 = any(&v1121);
																if v1124 {
																	v1143 = clt_r(splat(v1122 as u32), v486);
																	v1144 = and_r(v1121, v1143);
																	v1145 = any(&v1144);
																	if v1145 {
																		'b208: {
																			v1148 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1150 = i83cfc3c59492736e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1144, a0, v73, v77, v1148, v476, ((v1122 as i64)));
																			v1151 = cat_w(v1150, R([vdupq_n_u32(0); 1]));
																			v1152 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1153 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1144, splat64(a0 as u64), v73, v1151, v1152);
																			v1154 = add_r(v668, splat(8u32 as u32));
																			v1156 = add_r(v1154, splat(4u32.wrapping_mul(v1122) as u32));
																			v1158 = add_r(a4, mul_r(splat(4u32 as u32), v1156));
																			v1160 = add64(splat64(a1 as u64), cat_w(v1158, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1158); stj_u32(v1144, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1163 = ceq_r(v1153, splat(1u32 as u32));
																			v1164 = and_r(v1144, v1163);
																			v1165 = any(&v1164);
																			if v1165 {
																				v1168 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1169 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1164, splat64(a1 as u64), a4, v1156, v1168);
																				v1170 = cne_r(v1169, splat(4294967295u32 as u32));
																				v1173 = and_r(v1170, cge_r(v1169, v668));
																				v1174 = and_r(v1164, v1173);
																				v1175 = bic_r(v1164, v1173);
																				v1176 = bsl_r(v1174, splat(3u32 as u32), v1153);
																				v1179 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1169, splat(1u32 as u32))));
																				v1181 = add64(splat64(a1 as u64), cat_w(v1179, R([vdupq_n_u32(0); 1])));
																				v1182 = ld_u32(base_on(&v1174, 0u64.wrapping_add((a1 as u64))), ix_on(v1174, v1179), 1);
																				v1183 = bsl_r(v1174, v1182, splat(0u32 as u32));
																				v1184 = any(&v1175);
																				if v1184 {
																					v1227 = v1170;
																					v1228 = and_r(v1175, v1227);
																					v1229 = bic_r(v1175, v1227);
																					v1230 = bsl_r(v1228, splat(2u32 as u32), v1176);
																					v1231 = ld_u32(base_on(&v1228, 0u64.wrapping_add((a1 as u64))), ix_on(v1228, v1179), 1);
																					v1232 = bsl_r(v1228, v1231, v1183);
																					v1233 = any(&v1229);
																					if v1233 {
																						'b220: {
																							v1237 = and_r(v82, cne_r(v791, splat(4294967295u32 as u32)));
																							v1240 = and_r(v1237, splat(if ((v1122 == 0u32)) { u32::MAX } else { 0 }));
																							v1241 = and_r(v1229, v1240);
																							v1242 = bic_r(v1229, v1240);
																							v1243 = any(&v1241);
																							if v1243 {
																								v1246 = bsl_r(v1241, splat(65535u32 as u32), v1232);
																								v1249 = v1246;
																								break 'b220;
																							} else {
																								v1249 = v1232;
																								break 'b220;
																							}
																						}
																						v1250 = any(&v1242);
																						if v1250 {
																							v1253 = ceq_r(v791, splat(4294967295u32 as u32));
																							v1254 = bic_r(v1242, v1253);
																							v1257 = orr_r(v956, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(bsl_r(v1254, v791, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1260 = bsl_r(v1242, orr_r(v1257, splat(v1122.wrapping_shl(16u32 as u32) as u32)), v1249);
																							(v1187, v1188) = (v1230, v1260);
																							break 'b208;
																						} else {
																							(v1187, v1188) = (v1230, v1249);
																							break 'b208;
																						}
																					} else {
																						(v1187, v1188) = (v1230, v1232);
																						break 'b208;
																					}
																				} else {
																					(v1187, v1188) = (v1176, v1183);
																					break 'b208;
																				}
																			} else {
																				(v1187, v1188) = (v1153, splat(0u32 as u32));
																				break 'b208;
																			}
																		}
																		v1189 = ceq_r(v1187, splat(2u32 as u32));
																		v1191 = orr_r(v1189, ceq_r(v1187, splat(4u32 as u32)));
																		v1194 = orr_r(v1191, ceq_r(v1187, splat(5u32 as u32)));
																		v1195 = and_r(v1144, v1194);
																		v1198 = bsl_r(v1195, orr_r(v1123, splat(1u32.wrapping_shl(v1122 as u32) as u32)), v1123);
																		{ let i = words1(v1158); stj_u32(v1144, v1187, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1202 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(1u32 as u32))));
																		{ let i = words1(v1202); stj_u32(v1144, v1188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1208 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(2u32 as u32))));
																		v1210 = add64(splat64(a1 as u64), cat_w(v1208, R([vdupq_n_u32(0); 1])));
																		v1211 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1208); stj_u32(v1144, (lo::<1, 2>(v1211)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1216 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1156, splat(3u32 as u32))));
																		v1218 = add64(splat64(a1 as u64), cat_w(v1216, R([vdupq_n_u32(0); 1])));
																		v1219 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1216); stj_u32(v1144, (lo::<1, 2>(shr64(v1219, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1224 = bic_r(v1144, v888);
																		v1225 = any(&v1224);
																		if v1225 {
																			v1263 = v1122.wrapping_add(1u32);
																			(v1121, v1122, v1123) = (v1224, v1263, v1198);
																			continue 'l185;
																		} else {
																			v1126 = v1198;
																			break 'b197;
																		}
																	} else {
																		v1126 = v1123;
																		break 'b197;
																	}
																} else {
																	v1126 = v1123;
																	break 'b197;
																}
															}
															v1129 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v668, splat(7u32 as u32))));
															{ let i = words1(v1129); stj_u32(v894, v1126, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1136 = bsl_r(v894, add_r(v668, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v486))), v668);
															v1138 = ne64(v480, splat64(v85 as u64));
															v1139 = and_r(v894, v1138);
															v1140 = bsl_r(v1139, splat(if false { u32::MAX } else { 0 }), v427);
															(v676, v677, v678, v679, v680, v681) = (v888, v1136, v892, v889, v890, v1140);
															break 'b81;
														}
													} else {
														(v676, v677, v678, v679, v680, v681) = (v888, v668, v892, v889, v890, v427);
														break 'b81;
													}
												} else {
													(v676, v677, v678, v679, v680, v681) = (v713, v668, v714, v717, v426, v427);
													break 'b81;
												}
											}
										} else {
											(v676, v677, v678, v679, v680, v681) = (v667, v668, v669, v425, v426, v427);
											break 'b81;
										}
									}
									v682 = bic_r(v438, v676);
									v683 = any(&v682);
									if v683 {
										v1266 = v420.wrapping_add(1u32);
										(v419, v420, v421, v422, v423, v424, v425, v426, v427) = (v682, v1266, v463, v677, v676, v678, v679, v680, v681);
										continue 'l26;
									} else {
										(v430, v431, v432) = (v676, v677, v678);
										break 'b38;
									}
								} else {
									(v430, v431, v432) = (v423, v422, v424);
									break 'b38;
								}
							} else {
								(v430, v431, v432) = (v423, v422, v424);
								break 'b38;
							}
						}
						v433 = bic_r(v273, v430);
						v434 = any(&v433);
						if v434 {
							'b55: {
								v1269 = and_r(v433, v148);
								v1270 = any(&v1269);
								if v1270 {
									v1274 = add_r(a4, mul_r(splat(4u32 as u32), v431));
									{ let i = words1(v1274); stj_u32(v1269, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
									{ let i = words1(v1280); stj_u32(v1269, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1286 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
									{ let i = words1(v1286); stj_u32(v1269, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1292 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
									{ let i = words1(v1292); stj_u32(v1269, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1298 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
									{ let i = words1(v1298); stj_u32(v1269, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1304 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
									{ let i = words1(v1304); stj_u32(v1269, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1310 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
									{ let i = words1(v1310); stj_u32(v1269, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1316 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
									{ let i = words1(v1316); stj_u32(v1269, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
									{ let i = words1(v160); stj_u32(v1269, v1320, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1322 = bsl_r(v1269, splat(0u32 as u32), v432);
									v1323 = orr_r(v430, v1269);
									(v1326, v1327) = (v1323, v1322);
									break 'b55;
								} else {
									(v1326, v1327) = (v430, v432);
									break 'b55;
								}
							}
							v1328 = bic_r(v433, v1326);
							v1329 = any(&v1328);
							if v1329 {
								v1332 = add_r(a4, mul_r(splat(4u32 as u32), v431));
								{ let i = words1(v1332); stj_u32(v1328, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1338 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(1u32 as u32))));
								{ let i = words1(v1338); stj_u32(v1328, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(2u32 as u32))));
								{ let i = words1(v1344); stj_u32(v1328, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1350 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(3u32 as u32))));
								{ let i = words1(v1350); stj_u32(v1328, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1356 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(4u32 as u32))));
								{ let i = words1(v1356); stj_u32(v1328, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1362 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(5u32 as u32))));
								{ let i = words1(v1362); stj_u32(v1328, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1368 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(6u32 as u32))));
								{ let i = words1(v1368); stj_u32(v1328, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1374, v1375, v1376, v1377, v1378) = (v1328, 0u32, v1327, v1326, splat(0u32 as u32));
								'l64: loop {
									'b75: {
										v1379 = any(&v1374);
										if v1379 {
											v1388 = clt_r(splat(v1375 as u32), v118);
											v1389 = and_r(v1374, v1388);
											v1390 = any(&v1389);
											if v1390 {
												'b94: {
													v1394 = i812253a32b8c9fea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1389, a0, v73, v77, v117, v117, ((v1375 as i64)));
													v1396 = ceq_r(v1394, splat(4294967295u32 as u32));
													v1397 = and_r(v1389, v1396);
													v1398 = bsl_r(v1397, splat(8u32 as u32), v1376);
													v1399 = orr_r(v1377, v1397);
													v1400 = bic_r(v1389, v1399);
													v1401 = any(&v1400);
													if v1401 {
														'b99: {
															v1404 = cat_w(v1394, R([vdupq_n_u32(0); 1]));
															v1405 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1406 = i0811a2edaeb109e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1400, splat64(a0 as u64), v73, v1404, v1405);
															v1407 = add_r(v431, splat(8u32 as u32));
															v1409 = add_r(v1407, splat(4u32.wrapping_mul(v1375) as u32));
															v1411 = ceq_r(v1406, splat(1u32 as u32));
															v1412 = and_r(v1400, v1411);
															v1413 = bic_r(v1400, v1411);
															v1414 = any(&v1412);
															if v1414 {
																v1423 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1424 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1412, splat64(a1 as u64), a4, v431, v1423);
																v1426 = ceq_r(v1424, splat(4294967295u32 as u32));
																v1427 = and_r(v1412, v1426);
																v1428 = bsl_r(v1427, splat(6u32 as u32), v1398);
																v1429 = orr_r(v1399, v1427);
																v1430 = bic_r(v1412, v1429);
																v1431 = bsl_r(v1430, splat(2u32 as u32), v1406);
																v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1424, splat(1u32 as u32))));
																v1437 = ld_u32(base_on(&v1430, 0u64.wrapping_add((a1 as u64))), ix_on(v1430, v1434), 1);
																v1438 = bsl_r(v1430, v1437, splat(0u32 as u32));
																(v1441, v1442, v1443, v1444) = (v1431, v1428, v1429, v1438);
																break 'b99;
															} else {
																(v1441, v1442, v1443, v1444) = (v1406, v1398, v1399, splat(0u32 as u32));
																break 'b99;
															}
														}
														v1446 = ceq_r(v1441, splat(6u32 as u32));
														v1447 = and_r(v1413, v1446);
														v1448 = bic_r(v1413, v1446);
														v1449 = bsl_r(v1447, splat(6u32 as u32), v1442);
														v1450 = orr_r(v1443, v1447);
														v1452 = ceq_r(v1441, splat(0u32 as u32));
														v1453 = and_r(v1448, v1452);
														v1454 = bsl_r(v1453, splat(8u32 as u32), v1449);
														v1455 = orr_r(v1450, v1453);
														v1456 = bic_r(v1400, v1455);
														v1457 = any(&v1456);
														if v1457 {
															v1461 = bsl_r(v1456, orr_r(v1378, splat(1u32.wrapping_shl(v1375 as u32) as u32)), v1378);
															v1463 = add_r(a4, mul_r(splat(4u32 as u32), v1409));
															{ let i = words1(v1463); stj_u32(v1456, v1441, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1469 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(1u32 as u32))));
															{ let i = words1(v1469); stj_u32(v1456, v1444, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1475 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(2u32 as u32))));
															v1477 = add64(splat64(a1 as u64), cat_w(v1475, R([vdupq_n_u32(0); 1])));
															v1478 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1475); stj_u32(v1456, (lo::<1, 2>(v1478)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1483 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1409, splat(3u32 as u32))));
															v1485 = add64(splat64(a1 as u64), cat_w(v1483, R([vdupq_n_u32(0); 1])));
															v1486 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1483); stj_u32(v1456, (lo::<1, 2>(shr64(v1486, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1417, v1418, v1419) = (v1455, v1454, v1461);
															break 'b94;
														} else {
															(v1417, v1418, v1419) = (v1455, v1454, v1378);
															break 'b94;
														}
													} else {
														(v1417, v1418, v1419) = (v1399, v1398, v1378);
														break 'b94;
													}
												}
												v1420 = bic_r(v1389, v1417);
												v1421 = any(&v1420);
												if v1421 {
													v1493 = v1375.wrapping_add(1u32);
													(v1374, v1375, v1376, v1377, v1378) = (v1420, v1493, v1418, v1417, v1419);
													continue 'l64;
												} else {
													(v1381, v1382, v1383) = (v1417, v1419, v1418);
													break 'b75;
												}
											} else {
												(v1381, v1382, v1383) = (v1377, v1378, v1376);
												break 'b75;
											}
										} else {
											(v1381, v1382, v1383) = (v1377, v1378, v1376);
											break 'b75;
										}
									}
									v1384 = bic_r(v1328, v1381);
									v1385 = any(&v1384);
									if v1385 {
										v1498 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v431, splat(7u32 as u32))));
										{ let i = words1(v1498); stj_u32(v1384, v1382, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
										{ let i = words1(v160); stj_u32(v1384, v1502, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1504 = bsl_r(v1384, splat(0u32 as u32), v1383);
										v97 = v1504;
										break 'b4;
									} else {
										v97 = v1383;
										break 'b4;
									}
								}
							} else {
								v97 = v1327;
								break 'b4;
							}
						} else {
							v97 = v432;
							break 'b4;
						}
					}
				} else {
					v97 = v271;
					break 'b4;
				}
			}
		} else {
			v97 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v97;
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25bdbc815e05768(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v10 = fla((cx.fp as u64).wrapping_add(12544), 360);
		v11 = fla((cx.fp as u64).wrapping_add(24064), 248);
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			iaf1118b88bd8c139(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, a0, a2);
			v24 = fla((cx.fp as u64).wrapping_add(61440), 248);
			cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		} else {
			i6310fb1280afbe60(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v1, v12, v16);
			v28 = fla((cx.fp as u64).wrapping_add(61440), 248);
			cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(12544), iota(0), 360), at((cx.fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	cpy(at((cx.fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v34 = fla((cx.fp as u64).wrapping_add(12896), 360);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64).wrapping_add(12896)).wrapping_add(i[j] as u64 * 360)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(32256), 360);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(12544), &v1, 360);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie28e000b26e792db(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<1, 2>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<1, 2>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i02c229267680eb40(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i9caa0b133c736029(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2aa9ca33d3e60be(cx: Cx) {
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
	i3034aed3fb0cf00e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2aaa09841fb0879(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie354262465c08638(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

