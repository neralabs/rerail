//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if899aef3f6f337a6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v19: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v128: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v159: bool;
	let mut v191: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v203: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v260: R<4>;
	let mut v242: bool;
	let mut v251: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v335: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v358: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v348: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v551: R<4>;
	let mut v554: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<2, 4>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<2, 4>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<2, 4>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<2, 4>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<2, 4>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<2, 4>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 2]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<2, 4>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<2, 4>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<2, 4>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<2, 4>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<2, 4>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<2, 4>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 2]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<2, 4>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<2, 4>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<2, 4>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<2, 4>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<2, 4>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<2, 4>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 2]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 2]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<2, 4>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<2, 4>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<2, 4>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<2, 4>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<2, 4>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<2, 4>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<2, 4>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<2, 4>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<2, 4>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8e6ef70e83e77c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v174: R<4>;
	let mut v178: R<4>;
	let mut v170: u32;
	let mut v182: u32;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v186: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
									cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla((cx.fp as u64).wrapping_add(27904), 216);
									v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
									i96f23cd4db2f8843(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 7] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										id67d94a687c7c233(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
								v168 = v184;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
						if v62 {
							v186 = v85.wrapping_add(1u32);
							if v62 {
								if ((v186 < v47)) {
									v85 = v186;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8fed270a270e67e(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `xt_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9071b68e2322566(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	v0 = k;
	v9 = fla((cx.fp as u64).wrapping_add(8448), 288);
	idd3b71953ca87462(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v0, a0, a1, a2, a3, a4, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	v11 = fla((cx.fp as u64).wrapping_add(46592), 288);
	cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(46592), &v0, 288);
	v13 = fla((cx.fp as u64).wrapping_add(17920), 288);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(8448), &v0, 288);
	return ;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if913f95411b31b2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39936), 216);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(7424), &v36, 216);
			v41 = fla((cx.fp as u64).wrapping_add(40120), 216);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(40120)) as *const u8, iota(0), 216);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25600), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32512), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `pl_kf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if92e68e1312952a9(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8368);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8372);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8376);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8380);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8384);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8388);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8392);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8396);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8400);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(15360);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `po_estimate`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9cdd8aef04f37f6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v39: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v164: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v155: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v166: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v167: R<4>;
	let mut v115: bool;
	let mut v189: R<4>;
	let mut v190: u32;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v207: R<2>;
	let mut v143: bool;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = id7658dbb468f4c00(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
		(((a6 as u64)) as *mut u32).write_unaligned(3u32);
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(v42, v22);
						v57 = and_r(v54, clt_r(v42, splat(16u32 as u32)));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v42.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla((cx.fp as u64).wrapping_add(11776), 8);
										v73 = (words2(v42)[first(&v68) & 7] as u32);
										v74 = i4b0f843a8a70106b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), splat64(a1 as u64), a2, v73, v72);
										v75 = fla((cx.fp as u64).wrapping_add(13056), 24);
										ia0709ce7e42d05a6(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), a3, v73, v75);
										v77 = ceq_r(v74, splat(4u32 as u32));
										v79 = orr_r(v77, ceq_r(v74, splat(5u32 as u32)));
										v80 = v79;
										v81 = and_r(v68, v80);
										v82 = any(&v81);
										if v82 {
											v93 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
											v94 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v95 = (words2(v42)[first(&v81) & 7] as u32);
											v96 = i6fb9b7b3cb28af4e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v81, splat64(a0 as u64), a3, v95, v93, v94);
											v97 = bsl_r(v81, v96, v79);
											v100 = v97;
											break 'b21;
										} else {
											v100 = v79;
											break 'b21;
										}
									}
									'b31: {
										v101 = v100;
										v102 = and_r(v68, v101);
										v103 = bic_r(v68, v101);
										v104 = any(&v102);
										if v104 {
											v106 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v107 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
											v108 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, v107, 65536u64);
											v109 = bsl_w(v102, v108, v43);
											v110 = bsl_r(v102, splat(1u32 as u32), v44);
											(v113, v114) = (v109, v110);
											break 'b31;
										} else {
											(v113, v114) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v115 = any(&v103);
										if v115 {
											'b42: {
												v117 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v119 = eq64(v117, splat64(0u64 as u64));
												v120 = and_r(v103, v119);
												v121 = bic_r(v103, v119);
												v122 = any(&v120);
												if v122 {
													v136 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, a5, 65536u64);
													v137 = bsl_w(v120, v136, v113);
													v138 = bsl_r(v120, splat(4u32 as u32), v114);
													(v141, v142) = (v137, v138);
													break 'b42;
												} else {
													(v141, v142) = (v113, v114);
													break 'b42;
												}
											}
											v143 = any(&v121);
											if v143 {
												v145 = fla((cx.fp as u64).wrapping_add(13072), 24);
												v146 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
												v147 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v121, v146, 65536u64);
												v148 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v150 = bsl_w(v121, bsl_w(v121, { let w0 = l64(v147); let w1 = l64(v148); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v141);
												v151 = bsl_r(v121, splat(2u32 as u32), v142);
												(v125, v126) = (v150, v151);
												break 'b39;
											} else {
												(v125, v126) = (v141, v142);
												break 'b39;
											}
										} else {
											(v125, v126) = (v113, v114);
											break 'b39;
										}
									}
									v127 = ceq_r(v45, splat(4294967295u32 as u32));
									v130 = orr_r(v127, lt64(v125, v46));
									v131 = and_r(v68, v130);
									v132 = bsl_w(v131, v125, v46);
									v133 = bsl_r(v131, v126, v47);
									v134 = bsl_r(v131, v42, v45);
									(v85, v86, v87, v88, v89) = (v125, v126, v134, v132, v133);
									break 'b19;
								} else {
									(v85, v86, v87, v88, v89) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v90 = bic_r(v58, v32);
							v91 = any(&v90);
							if v91 {
								v155 = bsl_r(v90, add_r(v42, splat(1u32 as u32)), v42);
								(v41, v42, v43, v44, v45, v46, v47) = (v90, v155, v85, v86, v87, v88, v89);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v88, v89, v87);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					(((a6 as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v34)] as u32));
					(v161, v162, v163) = (v34, splat(0u32 as u32), v50);
					'l20: loop {
						'b30: {
							v164 = any(&v161);
							if v164 {
								v169 = clt_r(v162, v22);
								v172 = and_r(v169, clt_r(v162, splat(16u32 as u32)));
								v173 = and_r(v161, v172);
								v174 = any(&v173);
								if v174 {
									'b36: {
										v179 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v162.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v182 = orr_r(v179, ceq_r(v162, v52));
										v183 = and_r(v173, v182);
										v184 = bic_r(v173, v183);
										v185 = bic_r(v184, v32);
										v186 = any(&v185);
										if v186 {
											v189 = fla((cx.fp as u64).wrapping_add(11776), 24);
											v190 = (words2(v162)[first(&v185) & 7] as u32);
											ia0709ce7e42d05a6(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, splat64(a0 as u64), a3, v190, v189);
											v192 = fla((cx.fp as u64).wrapping_add(11784), 24);
											v193 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
											v195 = lt64(splat64(1u64 as u64), v193);
											v196 = bic_r(v185, v195);
											v197 = bsl_w(v196, splat64(1u64 as u64), v193);
											v199 = bsl_w(v185, bsl_w(v185, { let w0 = l64(v163); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v163);
											v202 = v199;
											break 'b36;
										} else {
											v202 = v163;
											break 'b36;
										}
									}
									v203 = bic_r(v173, v32);
									v204 = any(&v203);
									if v204 {
										v207 = bsl_r(v203, add_r(v162, splat(1u32 as u32)), v162);
										(v161, v162, v163) = (v203, v207, v202);
										continue 'l20;
									} else {
										v166 = v202;
										break 'b30;
									}
								} else {
									v166 = v163;
									break 'b30;
								}
							} else {
								v166 = v163;
								break 'b30;
							}
						}
						v167 = bsl_w(v34, v166, v33);
						v39 = v167;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9e3d14b3ef43be9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v98: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v117: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v146: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v187: R<2>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i93f156121de181a3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i55de504194fcacb0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v73, a3, v30, v62, 1u32);
							v79 = lo::<2, 4>(v77);
							v80 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, a1, a2, v79);
							v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, a1, v80);
							v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v73, 80);
							v85 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, v81, v79, splat(a5 as u32));
							v89 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v73, 0u64, 0u32, v85);
							v90 = a0.wrapping_add(336u64);
							v92 = v89;
							v95 = lo::<2, 4>(and_r(shr64(v92, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v98 = add64(splat64(v90 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v101 = eq64(and_r(v92, splat64(1u64 as u64)), splat64(0u64 as u64));
							v102 = bic_r(v73, v101);
							{ let a = at(0u64.wrapping_add((v90 as u64)), v95, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v102, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v107 = a0.wrapping_add(51536u64);
							v109 = lo::<2, 4>(shr64(v92, (56u64 as u32) % 64));
							v111 = orr_r(shl64(v92, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v114, v115, v116) = (v73, v111, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v117 = any(&v114);
									if v117 {
										v134 = eq64(and_r(v115, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v135 = and_r(v114, v134);
										v136 = any(&v135);
										if v136 {
											v140 = bsl_w(v135, shl64(v115, (1u64 as u32) % 64), v115);
											v142 = bsl_r(v135, add_r(v116, splat(1u32 as u32)), v116);
											(v114, v115, v116) = (v135, v140, v142);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v119 = add_r(v116, splat(1u32 as u32));
								v120 = mul_r(v109, splat(32u32 as u32));
								v122 = clt_r(v119, splat(32u32 as u32));
								v123 = bic_r(v73, v122);
								if5e4ef31b4b76b4e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v73, add64(splat64(v107 as u64), mul64(cat_w(sub_r(add_r(v120, bsl_r(v123, splat(32u32 as u32), v119)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v74 {
									v146 = bsl_r(v73, add_r(v62, splat(a7 as u32)), v62);
									(v61, v62) = (v73, v146);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v160, v161) = (v8, a6);
						'l30: loop {
							v162 = any(&v160);
							if v162 {
								v165 = clt_r(v161, splat(256u32 as u32));
								v166 = and_r(v160, v165);
								v167 = any(&v166);
								if v167 {
									'b38: {
										v170 = a0.wrapping_add(80u64);
										v172 = add64(splat64(v170 as u64), cat_w(v161, R([vdupq_n_u32(0); 2])));
										v173 = ld_u8((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v166, v161), 1);
										v176 = cle_r(v173, splat(32u32 as u32));
										v177 = and_r(v166, v176);
										v178 = any(&v177);
										if v178 {
											v181 = if13ca24621aa79fd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v177, a0, v161);
											{ let i = words2(v161); stj_u8(v177, v181, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v167 {
										v187 = bsl_r(v166, add_r(v161, splat(a7 as u32)), v161);
										(v160, v161) = (v166, v187);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9f2f83ff68867b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, false);
		v14 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25600), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32512), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa01d6ea1434876d(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i126db3c1ed43f34a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa53989b21418ac2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa7a2ae7aa6aeee7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `enc_word`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifabe3cb1b6613f46(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v221: bool;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v223: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v181: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v302: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v265: R<4>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v314: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v278: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v701: R<4>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v714: R<2>;
	let mut v715: R<4>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v316: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v506: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v515: R<4>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v726: R<4>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v732: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<4>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v350: bool;
	let mut v537: bool;
	let mut v516: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v744: bool;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v352: R<4>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v746: R<4>;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v801: R<2>;
	let mut v802: R<4>;
	let mut v804: R<4>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v558: R<4>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v573: R<4>;
	let mut v581: R<4>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v597: R<4>;
	let mut v598: R<4>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v758: R<4>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v765: R<4>;
	let mut v767: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v780: R<4>;
	let mut v788: R<4>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v747: R<2>;
	let mut v748: R<4>;
	let mut v749: R<2>;
	let mut v816: bool;
	let mut v384: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v410: R<4>;
	let mut v587: R<2>;
	let mut v604: R<2>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v794: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v818: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v619: bool;
	let mut v828: R<4>;
	let mut v829: R<4>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v819: R<4>;
	let mut v820: R<2>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v490: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v621: R<4>;
	let mut v835: bool;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v644: R<4>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v649: R<2>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v656: R<4>;
	let mut v659: R<4>;
	let mut v660: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v673: R<4>;
	let mut v681: R<4>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v444: bool;
	let mut v687: R<2>;
	let mut v873: R<2>;
	let mut v877: R<4>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v837: R<2>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v842: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v855: R<4>;
	let mut v863: R<4>;
	let mut v864: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v890: R<2>;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v472: R<4>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v486: R<2>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v153, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v153))), R([vdupq_n_u32(0); 2]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v181 = bsl_r(v177, add_r(v107, splat(1u32 as u32)), v107);
									(v106, v107, v108) = (v177, v181, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v185 = ceq_r(v41, splat(2u32 as u32));
				v186 = and_r(v87, v185);
				v187 = any(&v186);
				if v187 {
					v193 = ceq_r(a4, splat(0u32 as u32));
					v194 = bic_r(v186, v193);
					v195 = bsl_r(v194, v53, v45);
					v197 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v198 = cat_w(v195, R([vdupq_n_u32(0); 2]));
					v200 = lo::<2, 4>(bsl_w(v186, { let w0 = l64(v197); let w1 = l64(v198); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v201 = add64(v197, splat64(63u64 as u64));
					v203 = add64(bsl_w(v186, { let w0 = l64(v201); let w1 = l64(v198); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v206 = lt64(v203, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v207 = bic_r(v186, v206);
					v209 = bsl_r(v207, v57, (lo::<2, 4>(v203)));
					(v218, v219, v220) = (v186, v200, v85);
					'l17: loop {
						'b28: {
							v221 = any(&v218);
							if v221 {
								v229 = clt_r(v219, v209);
								v230 = and_r(v218, v229);
								v231 = any(&v230);
								if v231 {
									'b38: {
										v234 = i4b1721f913acbd59(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v230, a0, a3, v219);
										v235 = and_r(v230, v193);
										v236 = bic_r(v230, v193);
										v237 = any(&v235);
										if v237 {
											v240 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, a0, a3, v234);
											v241 = v240;
											v243 = sub64(v241, v61);
											v246 = v243;
											break 'b38;
										} else {
											v246 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v248 = bsl_w(v236, cat_w(v234, R([vdupq_n_u32(0); 2])), v246);
									v250 = mul64(cat_w(v219, R([vdupq_n_u32(0); 2])), v198);
									v252 = ge64(v250, add64(v197, splat64(64u64 as u64)));
									v256 = orr_r(v252, ge64(v197, add64(v250, v198)));
									v257 = and_r(v230, v256);
									v258 = bic_r(v230, v257);
									v260 = ge64(v250, v197);
									v261 = bic_r(v258, v260);
									v265 = shlv64(v248, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v250, v197))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v273 = bsl_w(v230, orr_r(v220, bsl_w(v258, bsl_w(v261, shrv64(v248, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v197, v250))), R([vdupq_n_u32(0); 2]))), splat(63))), v265), splat64(0u64 as u64))), v220);
									v274 = bic_r(v230, v84);
									v275 = any(&v274);
									if v275 {
										v278 = bsl_r(v274, add_r(v219, splat(1u32 as u32)), v219);
										(v218, v219, v220) = (v274, v278, v273);
										continue 'l17;
									} else {
										v223 = v273;
										break 'b28;
									}
								} else {
									v223 = v220;
									break 'b28;
								}
							} else {
								v223 = v220;
								break 'b28;
							}
						}
						v224 = bic_r(v186, v84);
						v225 = bsl_w(v224, v223, v86);
						v226 = orr_r(v84, v224);
						(v212, v213, v214) = (v226, v223, v225);
						break 'b18;
					}
				} else {
					(v212, v213, v214) = (v84, v85, v86);
					break 'b18;
				}
			}
			v215 = bic_r(v87, v212);
			v216 = any(&v215);
			if v216 {
				'b37: {
					v282 = ceq_r(v41, splat(4u32 as u32));
					v283 = and_r(v215, v282);
					v284 = any(&v283);
					if v284 {
						'b40: {
							v288 = lda_u64(add64(a0, splat64(248u64 as u64)), v283);
							v290 = ceq_r(a4, splat(0u32 as u32));
							v291 = and_r(v283, v290);
							v292 = any(&v291);
							if v292 {
								v302 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v311, v312, v313) = (v291, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v314 = any(&v311);
										if v314 {
											v320 = cgt_r(sub_r(v312, v313), splat(1u32 as u32));
											v321 = and_r(v311, v320);
											v322 = any(&v321);
											if v322 {
												v326 = R(core::array::from_fn(|r| vshlq_u32(add_r(v313, v312).0[r], vdupq_n_s32(-1))));
												v328 = lda_u32(add64(a3, splat64(24u64 as u64)), v321);
												v330 = lda_u32(add64(a3, splat64(28u64 as u64)), v321);
												v336 = lda_u64(add64(v288, cat_w(add_r(add_r(v328, mul_r(v326, v330)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v321);
												v338 = ge64(v302, v336);
												v339 = and_r(v321, v338);
												v340 = bic_r(v321, v338);
												v341 = bsl_r(v339, v326, v313);
												v342 = bsl_r(v340, v326, v312);
												v343 = bic_r(v321, v212);
												(v311, v312, v313) = (v343, v342, v341);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v316 = bic_r(v291, v212);
									(v346, v347, v348, v349) = (v316, v313, v24, v213);
									'l59: loop {
										'b76: {
											v350 = any(&v346);
											if v350 {
												v357 = clt_r(v347, v57);
												v358 = and_r(v346, v357);
												v359 = any(&v358);
												if v359 {
													'b96: {
														v363 = lda_u32(add64(a3, splat64(24u64 as u64)), v358);
														v365 = lda_u32(add64(a3, splat64(28u64 as u64)), v358);
														v367 = add_r(v363, mul_r(v347, v365));
														v371 = lda_u64(add64(v288, cat_w(add_r(v367, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v358);
														v372 = add64(v302, splat64(64u64 as u64));
														v374 = ge64(v371, v372);
														v375 = and_r(v358, v374);
														v376 = orr_r(v348, v375);
														v377 = bic_r(v358, v376);
														v378 = bic_r(v377, v212);
														v379 = any(&v378);
														if v379 {
															v384 = lda_u64(add64(v288, cat_w(v367, R([vdupq_n_u32(0); 2]))), v378);
															v388 = lda_u64(add64(v288, cat_w(add_r(v367, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v378);
															v389 = v388;
															v390 = v384;
															v391 = sub64(v389, v390);
															v392 = { let w0 = l64(v391); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v394 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v392)));
															v395 = mul_r(v347, splat(128u32 as u32));
															v396 = sub_r(v49, v395);
															v398 = clt_r(splat(128u32 as u32), v396);
															v399 = bic_r(v378, v398);
															v400 = bsl_r(v399, v396, splat(128u32 as u32));
															v402 = ceq_r(v394, splat(0u32 as u32));
															v403 = and_r(v378, v402);
															v404 = bic_r(v378, v376);
															v405 = bic_r(v404, v403);
															v406 = bic_r(v405, v212);
															v407 = any(&v406);
															if v407 {
																'b108: {
																	v413 = ge64(v371, v302);
																	v414 = bic_r(v406, v413);
																	v415 = any(&v414);
																	if v415 {
																		v418 = sub64(v302, v371);
																		v419 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																		v422 = bsl_r(v414, (lo::<2, 4>(bsl_w(v414, { let w0 = l64(v418); let w1 = l64(v419); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v425 = v422;
																		break 'b108;
																	} else {
																		v425 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v426 = add64(v302, splat64(63u64 as u64));
																v427 = sub64(v426, v371);
																v428 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																v431 = add_r((lo::<2, 4>(bsl_w(v406, { let w0 = l64(v427); let w1 = l64(v428); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v433 = clt_r(v400, v431);
																v434 = bic_r(v406, v433);
																v435 = bsl_r(v434, v431, v400);
																v437 = lt64(v426, v371);
																v438 = and_r(v406, v437);
																v439 = bsl_r(v438, splat(0u32 as u32), v435);
																(v441, v442, v443) = (v406, v425, v349);
																'l114: loop {
																	v444 = any(&v441);
																	if v444 {
																		v447 = clt_r(v442, v439);
																		v448 = and_r(v441, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v448, a0, a3, add_r(v395, v442));
																			v455 = sub64(v453, v390);
																			v458 = add64(v371, mul64(cat_w(v442, R([vdupq_n_u32(0); 2])), v428));
																			v459 = ge64(v458, v372);
																			v463 = orr_r(v459, ge64(v302, add64(v458, v428)));
																			v464 = and_r(v448, v463);
																			v465 = bic_r(v448, v464);
																			v467 = ge64(v458, v302);
																			v468 = bic_r(v465, v467);
																			v472 = shlv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v458, v302))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v480 = bsl_w(v448, orr_r(v443, bsl_w(v465, bsl_w(v468, shrv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v302, v458))), R([vdupq_n_u32(0); 2]))), splat(63))), v472), splat64(0u64 as u64))), v443);
																			v481 = bic_r(v448, v212);
																			v482 = any(&v481);
																			if v482 {
																				v486 = bsl_r(v481, add_r(v442, splat(1u32 as u32)), v442);
																				(v441, v442, v443) = (v481, v486, v480);
																				continue 'l114;
																			} else {
																				v410 = v480;
																				break 'b96;
																			}
																		} else {
																			v410 = v443;
																			break 'b96;
																		}
																	} else {
																		v410 = v443;
																		break 'b96;
																	}
																}
															} else {
																v410 = v349;
																break 'b96;
															}
														} else {
															v410 = v349;
															break 'b96;
														}
													}
													if v379 {
														v490 = bsl_r(v378, add_r(v347, splat(1u32 as u32)), v347);
														(v346, v347, v348, v349) = (v378, v490, v376, v410);
														continue 'l59;
													} else {
														v352 = v410;
														break 'b76;
													}
												} else {
													v352 = v349;
													break 'b76;
												}
											} else {
												v352 = v349;
												break 'b76;
											}
										}
										v353 = bsl_w(v316, v352, v214);
										v354 = orr_r(v212, v316);
										(v305, v306, v307) = (v354, v352, v353);
										break 'b40;
									}
								}
							} else {
								(v305, v306, v307) = (v212, v213, v214);
								break 'b40;
							}
						}
						v308 = bic_r(v283, v305);
						v309 = any(&v308);
						if v309 {
							'b61: {
								v494 = cgt_r(v45, splat(0u32 as u32));
								v495 = and_r(v308, v494);
								v496 = any(&v495);
								if v496 {
									v500 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v501 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v503 = lo::<2, 4>(bsl_w(v495, { let w0 = l64(v500); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v504 = add64(v500, splat64(63u64 as u64));
									v506 = add64(bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v509 = lt64(v506, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v510 = bic_r(v495, v509);
									v512 = bsl_r(v510, v57, (lo::<2, 4>(v506)));
									(v534, v535, v536) = (v495, v503, v306);
									'l60: loop {
										v537 = any(&v534);
										if v537 {
											v540 = clt_r(v535, v512);
											v541 = and_r(v534, v540);
											v542 = any(&v541);
											if v542 {
												v546 = mul64(cat_w(v535, R([vdupq_n_u32(0); 2])), v501);
												v548 = lda_u32(add64(a3, splat64(24u64 as u64)), v541);
												v550 = lda_u32(add64(a3, splat64(28u64 as u64)), v541);
												v555 = lda_u64(add64(v288, cat_w(add_r(v548, mul_r(v535, v550)), R([vdupq_n_u32(0); 2]))), v541);
												v556 = v555;
												v558 = sub64(v556, v61);
												v560 = ge64(v546, add64(v500, splat64(64u64 as u64)));
												v564 = orr_r(v560, ge64(v500, add64(v546, v501)));
												v565 = and_r(v541, v564);
												v566 = bic_r(v541, v565);
												v568 = ge64(v546, v500);
												v569 = bic_r(v566, v568);
												v573 = shlv64(v558, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v546, v500))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v581 = bsl_w(v541, orr_r(v536, bsl_w(v566, bsl_w(v569, shrv64(v558, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v500, v546))), R([vdupq_n_u32(0); 2]))), splat(63))), v573), splat64(0u64 as u64))), v536);
												v582 = bic_r(v541, v305);
												v583 = any(&v582);
												if v583 {
													v587 = bsl_r(v582, add_r(v535, splat(1u32 as u32)), v535);
													(v534, v535, v536) = (v582, v587, v581);
													continue 'l60;
												} else {
													v515 = v581;
													break 'b61;
												}
											} else {
												v515 = v536;
												break 'b61;
											}
										} else {
											v515 = v536;
											break 'b61;
										}
									}
								} else {
									v515 = v306;
									break 'b61;
								}
							}
							v516 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v522 = mul64(add64(shr64(add64(mul64(v516, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v524 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v525 = add64(v524, splat64(64u64 as u64));
							v527 = ge64(v522, v525);
							v528 = and_r(v308, v527);
							v529 = bsl_w(v528, v515, v307);
							v530 = orr_r(v305, v528);
							v531 = bic_r(v308, v530);
							v532 = any(&v531);
							if v532 {
								'b89: {
									v591 = lt64(v522, v524);
									v592 = and_r(v531, v591);
									v593 = bic_r(v531, v591);
									v594 = any(&v592);
									if v594 {
										v597 = sub64(v524, v522);
										v598 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v600 = lo::<2, 4>(bsl_w(v592, { let w0 = l64(v597); let w1 = l64(v598); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v603 = v600;
										break 'b89;
									} else {
										v603 = splat(v28 as u32);
										break 'b89;
									}
								}
								v604 = bsl_r(v593, splat(0u32 as u32), v603);
								v606 = sub64(add64(v524, splat64(63u64 as u64)), v522);
								v607 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v610 = add_r((lo::<2, 4>(bsl_w(v531, { let w0 = l64(v606); let w1 = l64(v607); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v612 = clt_r(v57, v610);
								v613 = bic_r(v531, v612);
								v614 = bsl_r(v613, v610, v57);
								(v616, v617, v618) = (v531, v604, v515);
								'l97: loop {
									'b111: {
										v619 = any(&v616);
										if v619 {
											v626 = clt_r(v617, v614);
											v627 = and_r(v616, v626);
											v628 = any(&v627);
											if v628 {
												v632 = lda_u32(add64(a3, splat64(24u64 as u64)), v627);
												v634 = lda_u32(add64(a3, splat64(28u64 as u64)), v627);
												v636 = add_r(v632, mul_r(v617, v634));
												v640 = lda_u64(add64(v288, cat_w(add_r(v636, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v627);
												v641 = v640;
												v644 = lda_u64(add64(v288, cat_w(v636, R([vdupq_n_u32(0); 2]))), v627);
												v646 = sub64(v641, v644);
												v647 = { let w0 = l64(v646); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v649 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v647)));
												v653 = lda_u64(add64(v288, cat_w(add_r(v636, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v627);
												v654 = shl64(v653, (7u64 as u32) % 64);
												v656 = orr_r(v654, cat_w(v649, R([vdupq_n_u32(0); 2])));
												v659 = add64(v522, mul64(cat_w(v617, R([vdupq_n_u32(0); 2])), v607));
												v660 = ge64(v659, v525);
												v664 = orr_r(v660, ge64(v524, add64(v659, v607)));
												v665 = and_r(v627, v664);
												v666 = bic_r(v627, v665);
												v668 = ge64(v659, v524);
												v669 = bic_r(v666, v668);
												v673 = shlv64(v656, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v659, v524))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v681 = bsl_w(v627, orr_r(v618, bsl_w(v666, bsl_w(v669, shrv64(v656, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v524, v659))), R([vdupq_n_u32(0); 2]))), splat(63))), v673), splat64(0u64 as u64))), v618);
												v682 = bic_r(v627, v530);
												v683 = any(&v682);
												if v683 {
													v687 = bsl_r(v682, add_r(v617, splat(1u32 as u32)), v617);
													(v616, v617, v618) = (v682, v687, v681);
													continue 'l97;
												} else {
													v621 = v681;
													break 'b111;
												}
											} else {
												v621 = v618;
												break 'b111;
											}
										} else {
											v621 = v618;
											break 'b111;
										}
									}
									v622 = bsl_w(v531, v621, v529);
									v623 = orr_r(v530, v531);
									(v295, v296, v297) = (v623, v621, v622);
									break 'b37;
								}
							} else {
								(v295, v296, v297) = (v530, v515, v529);
								break 'b37;
							}
						} else {
							(v295, v296, v297) = (v305, v306, v307);
							break 'b37;
						}
					} else {
						(v295, v296, v297) = (v212, v213, v214);
						break 'b37;
					}
				}
				v298 = bic_r(v215, v295);
				v299 = any(&v298);
				if v299 {
					'b58: {
						v691 = ceq_r(v41, splat(5u32 as u32));
						v692 = and_r(v298, v691);
						v693 = any(&v692);
						if v693 {
							'b63: {
								v697 = lda_u64(add64(a0, splat64(248u64 as u64)), v692);
								v699 = lda_u32(add64(a0, splat64(304u64 as u64)), v692);
								v701 = add64(v697, cat_w(v699, R([vdupq_n_u32(0); 2])));
								v702 = mul_r(splat(8u32 as u32), a5);
								v704 = lda_u32(add64(a0, splat64(312u64 as u64)), v692);
								v707 = add64(v701, cat_w(mul_r(v702, v704), R([vdupq_n_u32(0); 2])));
								v709 = ceq_r(a4, splat(1u32 as u32));
								v710 = and_r(v692, v709);
								v711 = any(&v710);
								if v711 {
									v720 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v721 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v723 = lo::<2, 4>(bsl_w(v710, { let w0 = l64(v720); let w1 = l64(v721); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v724 = add64(v720, splat64(63u64 as u64));
									v726 = add64(bsl_w(v710, { let w0 = l64(v724); let w1 = l64(v721); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v729 = lt64(v726, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v730 = bic_r(v710, v729);
									v732 = bsl_r(v730, v57, (lo::<2, 4>(v726)));
									(v741, v742, v743) = (v710, v723, v296);
									'l62: loop {
										'b83: {
											v744 = any(&v741);
											if v744 {
												v752 = clt_r(v742, v732);
												v753 = and_r(v741, v752);
												v754 = any(&v753);
												if v754 {
													v758 = mul64(cat_w(v742, R([vdupq_n_u32(0); 2])), v721);
													v762 = lda_u64(add64(v707, cat_w(mul_r(splat(8u32 as u32), v742), R([vdupq_n_u32(0); 2]))), v753);
													v763 = v762;
													v765 = sub64(v763, v61);
													v767 = ge64(v758, add64(v720, splat64(64u64 as u64)));
													v771 = orr_r(v767, ge64(v720, add64(v758, v721)));
													v772 = and_r(v753, v771);
													v773 = bic_r(v753, v772);
													v775 = ge64(v758, v720);
													v776 = bic_r(v773, v775);
													v780 = shlv64(v765, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v758, v720))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v788 = bsl_w(v753, orr_r(v743, bsl_w(v773, bsl_w(v776, shrv64(v765, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v720, v758))), R([vdupq_n_u32(0); 2]))), splat(63))), v780), splat64(0u64 as u64))), v743);
													v789 = bic_r(v753, v295);
													v790 = any(&v789);
													if v790 {
														v794 = bsl_r(v789, add_r(v742, splat(1u32 as u32)), v742);
														(v741, v742, v743) = (v789, v794, v788);
														continue 'l62;
													} else {
														v746 = v788;
														break 'b83;
													}
												} else {
													v746 = v743;
													break 'b83;
												}
											} else {
												v746 = v743;
												break 'b83;
											}
										}
										v747 = bic_r(v710, v295);
										v748 = bsl_w(v747, v746, v297);
										v749 = orr_r(v295, v747);
										(v735, v736, v737) = (v749, v746, v748);
										break 'b63;
									}
								} else {
									(v735, v736, v737) = (v295, v296, v297);
									break 'b63;
								}
							}
							v738 = bic_r(v692, v735);
							v739 = any(&v738);
							if v739 {
								v798 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v799 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v801 = lo::<2, 4>(bsl_w(v738, { let w0 = l64(v798); let w1 = l64(v799); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v802 = add64(v798, splat64(63u64 as u64));
								v804 = add64(bsl_w(v738, { let w0 = l64(v802); let w1 = l64(v799); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v807 = lt64(v804, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v808 = bic_r(v738, v807);
								v810 = bsl_r(v808, v49, (lo::<2, 4>(v804)));
								(v813, v814, v815) = (v738, v801, v736);
								'l84: loop {
									'b100: {
										v816 = any(&v813);
										if v816 {
											v823 = clt_r(v814, v810);
											v824 = and_r(v813, v823);
											v825 = any(&v824);
											if v825 {
												v828 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v824, a0, a3, v814);
												v829 = v828;
												(v832, v833, v834) = (v824, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v835 = any(&v832);
														if v835 {
															v867 = clt_r(v833, v834);
															v868 = and_r(v832, v867);
															v869 = any(&v868);
															if v869 {
																v873 = R(core::array::from_fn(|r| vshlq_u32(add_r(v833, v834).0[r], vdupq_n_s32(-1))));
																v877 = lda_u64(add64(v707, cat_w(mul_r(splat(8u32 as u32), v873), R([vdupq_n_u32(0); 2]))), v868);
																v880 = lt64s(v877, v829);
																v881 = and_r(v868, v880);
																v882 = bic_r(v868, v880);
																v884 = bsl_r(v881, add_r(v873, splat(1u32 as u32)), v833);
																v885 = bsl_r(v882, v873, v834);
																v886 = bic_r(v868, v735);
																(v832, v833, v834) = (v886, v884, v885);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v837 = bic_r(v824, v735);
													v839 = mul64(cat_w(v814, R([vdupq_n_u32(0); 2])), v799);
													v840 = cat_w(v833, R([vdupq_n_u32(0); 2]));
													v842 = ge64(v839, add64(v798, splat64(64u64 as u64)));
													v846 = orr_r(v842, ge64(v798, add64(v839, v799)));
													v847 = and_r(v837, v846);
													v848 = bic_r(v837, v847);
													v850 = ge64(v839, v798);
													v851 = bic_r(v848, v850);
													v855 = shlv64(v840, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v839, v798))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v863 = bsl_w(v837, orr_r(v815, bsl_w(v848, bsl_w(v851, shrv64(v840, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v798, v839))), R([vdupq_n_u32(0); 2]))), splat(63))), v855), splat64(0u64 as u64))), v815);
													v864 = any(&v837);
													if v864 {
														v890 = bsl_r(v837, add_r(v814, splat(1u32 as u32)), v814);
														(v813, v814, v815) = (v837, v890, v863);
														continue 'l84;
													} else {
														v818 = v863;
														break 'b100;
													}
												}
											} else {
												v818 = v815;
												break 'b100;
											}
										} else {
											v818 = v815;
											break 'b100;
										}
									}
									v819 = bsl_w(v738, v818, v737);
									v820 = orr_r(v735, v738);
									(v714, v715) = (v820, v819);
									break 'b58;
								}
							} else {
								(v714, v715) = (v735, v737);
								break 'b58;
							}
						} else {
							(v714, v715) = (v295, v297);
							break 'b58;
						}
					}
					v716 = bic_r(v298, v714);
					v717 = bsl_w(v716, splat64(0u64 as u64), v715);
					v190 = v717;
					break 'b13;
				} else {
					v190 = v297;
					break 'b13;
				}
			} else {
				v190 = v214;
				break 'b13;
			}
		} else {
			v190 = v86;
			break 'b13;
		}
	}
	return v190;
}

/// `enc_stats`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifabff182bd2b9972(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v17: i64;
	let mut v19: u64;
	let mut v23: i64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: i64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v67: u64;
	let mut v71: i64;
	let mut v73: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v83: i64;
	let mut v85: u64;
	v0 = k;
	v14 = (cx.fp as u64).wrapping_add(512);
	v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	(((v14 as u64)) as *mut i64).write_unaligned(v17);
	v19 = (cx.fp as u64).wrapping_add(520);
	v23 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v19 as u64)) as *mut i64).write_unaligned(v23);
	v25 = (cx.fp as u64).wrapping_add(552);
	v29 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v25 as u64)) as *mut u64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(560);
	v35 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v31 as u64)) as *mut i64).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(568);
	v41 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v37 as u64)) as *mut u64).write_unaligned(v41);
	v43 = (cx.fp as u64).wrapping_add(576);
	v47 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v43 as u64)) as *mut i64).write_unaligned(v47);
	v49 = (cx.fp as u64).wrapping_add(584);
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v49 as u64)) as *mut u64).write_unaligned(v53);
	v55 = (cx.fp as u64).wrapping_add(592);
	v59 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v55 as u64)) as *mut u32).write_unaligned(v59);
	v61 = (cx.fp as u64).wrapping_add(596);
	v65 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v61 as u64)) as *mut u32).write_unaligned(v65);
	v67 = (cx.fp as u64).wrapping_add(528);
	v71 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v67 as u64)) as *mut i64).write_unaligned(v71);
	v73 = (cx.fp as u64).wrapping_add(536);
	v77 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v73 as u64)) as *mut i64).write_unaligned(v77);
	v79 = (cx.fp as u64).wrapping_add(544);
	v83 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(v83);
	v85 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((v14 as u64) as *const u8, (v85 as u64) as *mut u8, 88);
	return ;
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifac5907edb0434ed(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i61bdc9e976fea7e2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = ie98139255aa24b0c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i8f481e04425c9c26(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifadd7b84a7a7633c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifae950b6d9cc7755(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v70: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(v24, v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, cat_w(add_r(v45, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v65, v70, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i8c0f67c0abaff1f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

