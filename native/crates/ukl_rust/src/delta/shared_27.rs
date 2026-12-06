//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ic_get`, called.
pub(super) unsafe fn i575b67babbdc3088(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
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
	let mut v102: R<2>;
	let mut v103: R<2>;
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
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = ib25f13895849d26e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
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
							v94 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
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
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
								v214 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
								v297 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
								v231 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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
								v369 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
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

/// `merge_digests_inner`, called.
pub(super) unsafe fn i575c3659caa62a00(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i1e0aa53d8eb2326b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `plan_order_order`'s chunk of every lane.
pub(super) unsafe fn i5770e9aae3c53f66(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i8ceb646ceddf93d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_next`, called.
pub(super) unsafe fn i57b1956a00cd4f86(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v175: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 2]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 2]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 2]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 2]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32)))));
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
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
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 2]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words2(v136)[first(&v139) & 7] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = id25f7efc25ebad03(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = iebc01e41d9d9f186(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `probe_none`, called.
pub(super) unsafe fn i57dd984754dfcd06(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `consolidate_digests_items`'s chunk of every lane.
pub(super) unsafe fn i58133bb52dc861dd(cx: Cx) {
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
	iae9cbab4107d277d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_sketch_items`'s chunk of every lane.
pub(super) unsafe fn i58134d9fc0396db8(cx: Cx) {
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
	i10da2df5ae43eb32(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_index_one`, called.
pub(super) unsafe fn i584233b67fc90e6a(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `runs_claim`, called.
pub(super) unsafe fn i58460acb6f53e4a7(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words2(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `wv_xfits`, called.
#[inline(never)]
pub(super) unsafe fn i58c4d58b566f4837(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v50 = lda_u32(add64(v47, cat_w(v46, R([vdupq_n_u32(0); 2]))), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = add64(a0, splat64(184u64 as u64));
							v59 = lda_u64(v58, v53);
							v60 = i7f89e27cea7c110f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v59, a2, a3, a4, splat(v21 as u32));
							v61 = lda_u64(v58, v53);
							v62 = lda_u64(v31, v53);
							v66 = lda_u32(add64(v62, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v69 = i7f89e27cea7c110f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v61, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v71 = ne64(v60, v69);
							v72 = and_r(v53, v71);
							v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v22);
							v74 = orr_r(v23, v72);
							(v77, v78) = (v73, v74);
							break 'b9;
						} else {
							(v77, v78) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v79 = any(&v54);
						if v79 {
							'b15: {
								v81 = i705900e70e0bf373(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, a1, v21);
								v82 = v81;
								v83 = and_r(v54, v82);
								v84 = any(&v83);
								if v84 {
									v93 = lda_u64(add64(a0, splat64(184u64 as u64)), v83);
									v94 = i7f89e27cea7c110f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, v93, a2, a3, a4, splat(v21 as u32));
									v95 = if62c6cf6674e77e2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, a1, v21);
									v97 = bsl_r(v83, ne64(v94, v95), v81);
									v100 = v97;
									break 'b15;
								} else {
									v100 = v81;
									break 'b15;
								}
							}
							v101 = v100;
							v102 = and_r(v54, v101);
							v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v77);
							v104 = orr_r(v78, v102);
							(v87, v88) = (v104, v103);
							break 'b14;
						} else {
							(v87, v88) = (v78, v77);
							break 'b14;
						}
					}
					v89 = bic_r(v39, v87);
					v90 = any(&v89);
					if v90 {
						v106 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v89, v106, v88, v87);
						continue 'l1;
					} else {
						(v26, v27) = (v87, v88);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `text_hex`, called.
pub(super) unsafe fn i590363a5beddabe4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `wv_head_col`, called.
pub(super) unsafe fn i592b86fdda64fc08(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v20: i64;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v141: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	'b5: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = add64(a6, splat64(324u64 as u64));
		v25 = lda_u32(v24, v2);
		v32 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v25, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
		v34 = lda_u32(add64(a1, splat64(488u64 as u64)), v2);
		v39 = lda_u32(add64(a1, cat_w(add_r(v34, mul_r(splat(4u32 as u32), v32)), R([vdupq_n_u32(0); 2]))), v2);
		v43 = lda_u32(add64(a1, cat_w(add_r(v39, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = and_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				v49 = fla((cx.fp as u64).wrapping_add(39168), 288);
				v50 = (l64(a0)[first(&v46) & 7] as u64);
				v52 = eq64(a0, splat64(v50 as u64));
				v53 = bic_r(v46, v52);
				v54 = (l64(a1)[first(&v46) & 7] as u64);
				v56 = eq64(a1, splat64(v54 as u64));
				v57 = bic_r(v46, v56);
				v58 = orr_r(v53, v57);
				v59 = (l64(a4)[first(&v46) & 7] as u64);
				v61 = eq64(a4, splat64(v59 as u64));
				v62 = bic_r(v46, v61);
				v63 = orr_r(v58, v62);
				v64 = (l64(a6)[first(&v46) & 7] as u64);
				v66 = eq64(a6, splat64(v64 as u64));
				v67 = bic_r(v46, v66);
				v68 = orr_r(v63, v67);
				v69 = (l64(a5)[first(&v46) & 7] as u64);
				v71 = eq64(a5, splat64(v69 as u64));
				v72 = bic_r(v46, v71);
				v73 = orr_r(v68, v72);
				v74 = any(&v73);
				if v74 {
					ifebcd17740a6679d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v46, a0, a1, a4, a6, a7, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v83 = fla((cx.fp as u64).wrapping_add(77312), 288);
					cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(77312), &v46, 288);
					break 'b6;
				} else {
					i077aa540b2fc7548(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v46, v50, v54, v59, v64, a7, v69, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v87 = fla((cx.fp as u64).wrapping_add(77312), 288);
					cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(77312), &v46, 288);
					break 'b6;
				}
			}
			v90 = fla((cx.fp as u64).wrapping_add(48640), 288);
			cpyb((cx.fp as u64).wrapping_add(48640), (cx.fp as u64).wrapping_add(39168), &v46, 288);
			v92 = fla((cx.fp as u64).wrapping_add(9472), 288);
			cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(48640), &v46, 288);
			v98 = i192557683c2da12f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v46, v92, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v77, v78) = (v46, v98);
			break 'b5;
		} else {
			(v77, v78) = (v14, splat64(v20 as u64));
			break 'b5;
		}
	}
	'b11: {
		v79 = bic_r(v2, v77);
		v80 = any(&v79);
		if v80 {
			'b12: {
				v100 = lda_u32(v24, v79);
				v107 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v100, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v79);
				v108 = fla((cx.fp as u64).wrapping_add(18944), 176);
				v110 = lda_u64(add64(a5, splat64(24u64 as u64)), v79);
				v111 = fla((cx.fp as u64).wrapping_add(24576), 176);
				v112 = (l64(a0)[first(&v79) & 7] as u64);
				v114 = eq64(a0, splat64(v112 as u64));
				v115 = bic_r(v79, v114);
				v116 = (l64(a2)[first(&v79) & 7] as u64);
				v118 = eq64(a2, splat64(v116 as u64));
				v119 = bic_r(v79, v118);
				v120 = orr_r(v115, v119);
				v121 = (l64(a3)[first(&v79) & 7] as u64);
				v123 = eq64(a3, splat64(v121 as u64));
				v124 = bic_r(v79, v123);
				v125 = orr_r(v120, v124);
				v126 = (l64(v110)[first(&v79) & 7] as u64);
				v128 = eq64(v110, splat64(v126 as u64));
				v129 = bic_r(v79, v128);
				v130 = orr_r(v125, v129);
				v131 = any(&v130);
				if v131 {
					i3027e52e97b95271(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v79, a0, a2, v107, a3, v110);
					v137 = fla((cx.fp as u64).wrapping_add(48640), 176);
					cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(48640), &v79, 176);
					break 'b12;
				} else {
					ic3243eda5d55bf12(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v79, splat64(v112 as u64), v116, v107, v121, v126);
					v141 = fla((cx.fp as u64).wrapping_add(48640), 176);
					cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(48640), &v79, 176);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(24576), &v79, 176);
			v151 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v107), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v79);
			v152 = v151;
			v157 = i12a2869bfd9a81eb(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v79, a1, v108, v152, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v158 = bsl_w(v79, v157, v78);
			v134 = v158;
			break 'b11;
		} else {
			v134 = v78;
			break 'b11;
		}
	}
	return v134;
}

/// `change_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i594eb127ddbdc209(cx: Cx) {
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
	idffb8adbe9d1b9c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_joins`, called.
pub(super) unsafe fn i597bb819f9935ba5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v3 = k;
		v10 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v11 = i328b9f4eb8e9a50a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, a1, a2);
		v12 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, v10, v11, splat(4u32 as u32));
		v13 = lda_u64(a1, v3);
		v15 = lda_u32(add64(v13, splat64(436u64 as u64)), v3);
		v17 = ne64(v12, cat_w(v15, R([vdupq_n_u32(0); 2])));
		v18 = v17;
		v19 = and_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a1, v19);
			v24 = lda_u32(add64(v22, splat64(432u64 as u64)), v19);
			v27 = bsl_r(v19, ne64(v12, cat_w(v24, R([vdupq_n_u32(0); 2]))), v17);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	'b6: {
		v31 = v30;
		v32 = and_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v35 = lda_u64(a1, v32);
			v37 = lda_u32(add64(v35, splat64(440u64 as u64)), v32);
			v40 = bsl_r(v32, ne64(v12, cat_w(v37, R([vdupq_n_u32(0); 2]))), v30);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v30;
			break 'b6;
		}
	}
	return v43;
}

/// `atoms_find`, called.
pub(super) unsafe fn i59a9b8b573961733(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 2]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<2, 4>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 2]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i64907fb48f2f6475(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `sort_items`, called.
pub(super) unsafe fn i59adccc6d5db5772(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i11b3c5963b0fec0d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn i5a5aedbc341d6088(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ie0b978f4df4a174c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses_items`'s chunk of every lane.
pub(super) unsafe fn i5a63e12564e960ee(cx: Cx) {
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
	iade91b893d3b85d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn i5a6d410ff3d20d93(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `sk_register`, called.
pub(super) unsafe fn i5aa7d5763d849935(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `part_at`, called.
pub(super) unsafe fn i5ac39dfeba88f07c(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((cx.fp as u64).wrapping_add(3072), 24);
	{ let i = words2(iota(0)); stj_u32(v0, v22, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v42, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	return ;
}

/// `merge_place_inner`, called.
pub(super) unsafe fn i5afabaf2df9815ad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v65, v68, false);
			v123 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v130);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v131, v127);
			v134 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v137);
			i2b0b1f1005c12afa(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `wave_filter_count_inner`, called.
pub(super) unsafe fn i5b12f9c908bc732e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i10baac677206cb9f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i5d179ba5043623ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 5u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_flips`, called.
#[inline(never)]
pub(super) unsafe fn i5b4abe55dfa25525(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = idc67718757ac9482(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = idc67718757ac9482(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, splat(a3 as u32)), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn i5bdd40b54b2554cc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v202: u32;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v333: u64;
	let mut v334: R<4>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<2>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v225 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
								v235 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										i3cdab1a9587760f9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 2]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
												return ;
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

