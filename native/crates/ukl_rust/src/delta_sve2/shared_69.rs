//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ide01c6871c8c27e8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v9: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v47: R<2>;
	let mut v51: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v128: bool;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v232: bool;
	let mut v156: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v245: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v260: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v183: bool;
	let mut v274: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v276: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v292: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v301: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v311: u32;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v331: bool;
	let mut v407: u32;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v343: R<4>;
	let mut v346: R<2>;
	let mut v354: R<4>;
	let mut v358: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v383: R<2>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	'b4: {
		v9 = k;
		v35 = add64(a0, splat64(352u64 as u64));
		v36 = lda_u32(v35, v9);
		v38 = ceq_r(v36, splat(4294967295u32 as u32));
		v39 = and_r(v9, v38);
		v40 = bic_r(v9, v39);
		v41 = any(&v40);
		if v41 {
			v44 = lda_u32(add64(a0, splat64(304u64 as u64)), v40);
			(v49, v50) = (v40, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v49);
					if v51 {
						'b10: {
							v75 = clt_r(v50, v44);
							v76 = v75;
							v77 = and_r(v49, v76);
							v79 = lda_u32(add64(a1, splat64(56u64 as u64)), v77);
							v81 = and_r(v75, clt_r(v50, v79));
							v82 = v81;
							v83 = and_r(v49, v82);
							v84 = any(&v83);
							if v84 {
								v88 = lda_u64(add64(a1, splat64(24u64 as u64)), v83);
								v91 = lda_u8(add64(v88, cat_w(v50, R([vdupq_n_u32(0); 2]))), v83);
								v92 = v91;
								v94 = lda_u64(add64(a0, splat64(280u64 as u64)), v83);
								v101 = bsl_r(v83, ceq_r(v92, and_r((lo::<2, 4>(shrv64(v94, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v81);
								v104 = v101;
								break 'b10;
							} else {
								v104 = v81;
								break 'b10;
							}
						}
						v105 = v104;
						v106 = and_r(v49, v105);
						v107 = any(&v106);
						if v107 {
							v110 = bsl_r(v106, add_r(v50, splat(1u32 as u32)), v50);
							v111 = bic_r(v106, v39);
							(v49, v50) = (v111, v110);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b16: {
					v53 = ceq_r(v50, v44);
					v54 = v53;
					v55 = and_r(v40, v54);
					v57 = lda_u32(add64(a1, splat64(56u64 as u64)), v55);
					v59 = and_r(v53, clt_r(v44, v57));
					v60 = v59;
					v61 = and_r(v40, v60);
					v63 = lda_u64(add64(a1, splat64(24u64 as u64)), v61);
					v66 = lda_u8_o(add64(v63, cat_w(v44, R([vdupq_n_u32(0); 2]))), v61);
					v67 = v66;
					v68 = lda_u32(v35, v61);
					v71 = and_r(v59, ceq_r(v67, v68));
					v72 = and_r(v40, v71);
					v73 = any(&v72);
					if v73 {
						v115 = lda_u32(add64(a1, splat64(44u64 as u64)), v72);
						v116 = add64(a1, splat64(48u64 as u64));
						v117 = lda_u32(v116, v72);
						(v125, v126, v127) = (v72, v115, v117);
						'l15: loop {
							'b23: {
								v128 = any(&v125);
								if v128 {
									v135 = clt_r(v126, v127);
									v136 = and_r(v125, v135);
									v137 = any(&v136);
									if v137 {
										v141 = R(core::array::from_fn(|r| vshlq_u32(add_r(v126, v127).0[r], vdupq_n_s32(-1))));
										v142 = i9879829e3adc612c(cx, fp.wrapping_add(5632), v136, a0, a1, v141, v44);
										v144 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v145 = and_r(v136, v144);
										v146 = bic_r(v136, v144);
										v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v126);
										v149 = bsl_r(v146, v141, v127);
										v150 = bic_r(v136, v39);
										(v125, v126, v127) = (v150, v148, v149);
										continue 'l15;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
							v130 = bic_r(v72, v39);
							v131 = lda_u32(v116, v130);
							v132 = bsl_r(v130, v131, v127);
							(v153, v154, v155) = (v130, v126, v132);
							'l25: loop {
								'b35: {
									v156 = any(&v153);
									if v156 {
										v162 = clt_r(v154, v155);
										v163 = and_r(v153, v162);
										v164 = any(&v163);
										if v164 {
											v168 = R(core::array::from_fn(|r| vshlq_u32(add_r(v154, v155).0[r], vdupq_n_s32(-1))));
											v169 = i9879829e3adc612c(cx, fp.wrapping_add(5632), v163, a0, a1, v168, v44);
											v171 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v169.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v172 = and_r(v163, v171);
											v173 = bic_r(v163, v171);
											v175 = bsl_r(v172, add_r(v168, splat(1u32 as u32)), v154);
											v176 = bsl_r(v173, v168, v155);
											v177 = bic_r(v163, v39);
											(v153, v154, v155) = (v177, v175, v176);
											continue 'l25;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
								v158 = bsl_r(v130, v126, v154);
								v159 = bsl_r(v130, v154, v155);
								(v180, v181, v182) = (v130, v158, v159);
								'l38: loop {
									'b46: {
										v183 = any(&v180);
										if v183 {
											v197 = clt_r(v181, v182);
											v198 = and_r(v180, v197);
											v199 = any(&v198);
											if v199 {
												v203 = R(core::array::from_fn(|r| vshlq_u32(add_r(v181, v182).0[r], vdupq_n_s32(-1))));
												v204 = lda_u32(v35, v198);
												v205 = i3d8942b4259a74be(cx, fp.wrapping_add(5632), v198, a1, v203, v204);
												v207 = lda_u64(add64(a0, splat64(360u64 as u64)), v198);
												v209 = lt64s(v205, v207);
												v210 = and_r(v198, v209);
												v211 = bic_r(v198, v209);
												v213 = bsl_r(v210, add_r(v203, splat(1u32 as u32)), v181);
												v214 = bsl_r(v211, v203, v182);
												v215 = bic_r(v198, v39);
												(v180, v181, v182) = (v215, v213, v214);
												continue 'l38;
											} else {
												break 'b46;
											}
										} else {
											break 'b46;
										}
									}
									sta_u32(add64(a0, splat64(320u64 as u64)), v130, splat(0u32 as u32));
									sta_u32(add64(a0, splat64(336u64 as u64)), v130, v44);
									sta_u32(add64(a0, splat64(328u64 as u64)), v130, v126);
									sta_u32(add64(a0, splat64(332u64 as u64)), v130, v181);
									v193 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									v194 = orr_r(v39, v130);
									(v120, v121) = (v194, v193);
									break 'b16;
								}
							}
						}
					} else {
						(v120, v121) = (v39, splat(if false { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v122 = bic_r(v40, v120);
				v123 = any(&v122);
				if v123 {
					v219 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v122), R([vdupq_n_u32(0); 2]));
					v220 = v219;
					v221 = bic_r(v122, v220);
					v222 = lda_u64(a1, v221);
					v224 = lda_u32_o(add64(v222, splat64(36u64 as u64)), v221);
					v225 = bsl_r(v221, v224, splat(0u32 as u32));
					(v228, v229, v230, v231) = (v122, 0u32, v120, v121);
					'l24: loop {
						'b32: {
							v232 = any(&v228);
							if v232 {
								v240 = clt_r(splat(v229 as u32), v225);
								v241 = and_r(v228, v240);
								v242 = any(&v241);
								if v242 {
									'b39: {
										v245 = ic20a5ce629f1123d(cx, fp.wrapping_add(5632), v241, a1, v229);
										v247 = lda_u32(add64(v245, splat64(4u64 as u64)), v241);
										v248 = ceq_r(v247, splat(2u32 as u32));
										v249 = v248;
										v250 = and_r(v241, v249);
										v252 = lda_u32(add64(v245, splat64(0u64 as u64)), v250);
										v254 = and_r(v248, cgt_r(v252, v44));
										v255 = v254;
										v256 = and_r(v241, v255);
										v257 = any(&v256);
										if v257 {
											v260 = add64(v245, splat64(8u64 as u64));
											v264 = lda_u16(add64(v260, cat_w(mul_r(splat(2u32 as u32), v44), R([vdupq_n_u32(0); 2]))), v256);
											v265 = v264;
											v266 = lda_u32(v35, v256);
											v268 = bsl_r(v256, ceq_r(v265, v266), v254);
											(v271, v272, v273) = (v241, 0u32, v268);
											break 'b39;
										} else {
											(v271, v272, v273) = (v241, 0u32, v254);
											break 'b39;
										}
									}
									'l39: loop {
										'b49: {
											v274 = any(&v271);
											if v274 {
												v287 = and_r(clt_r(splat(v272 as u32), v44), v273);
												v288 = and_r(v271, v287);
												v289 = any(&v288);
												if v289 {
													v292 = add64(v245, splat64(8u64 as u64));
													v296 = lda_u16(add64(v292, splat64(((2u32.wrapping_mul(v272) as u64)) as u64)), v288);
													v297 = v296;
													v299 = lda_u64(add64(a0, splat64(280u64 as u64)), v288);
													v301 = (4u32.wrapping_mul(v272) as u64);
													v306 = bsl_r(v288, ceq_r(v297, and_r((lo::<2, 4>(shr64(v299, (v301 as u32) % 64))), splat(15u32 as u32))), v273);
													v307 = bic_r(v288, v230);
													v308 = any(&v307);
													if v308 {
														v311 = v272.wrapping_add(1u32);
														(v271, v272, v273) = (v307, v311, v306);
														continue 'l39;
													} else {
														v276 = v306;
														break 'b49;
													}
												} else {
													v276 = v273;
													break 'b49;
												}
											} else {
												v276 = v273;
												break 'b49;
											}
										}
										'b56: {
											v277 = bic_r(v241, v230);
											v279 = ceq_r(v276, R([vdupq_n_u32(0); 2]));
											v280 = and_r(v277, v279);
											v281 = bic_r(v277, v280);
											v282 = bic_r(v281, v230);
											v283 = any(&v282);
											if v283 {
												'b57: {
													sta_u32(add64(a0, splat64(320u64 as u64)), v282, splat(4u32 as u32));
													v317 = cne_r(v44, splat(0u32 as u32));
													v318 = and_r(v282, v317);
													v319 = bic_r(v282, v317);
													v320 = any(&v318);
													if v320 {
														id0746e5bd08ef531(cx, fp.wrapping_add(5632), v318, a0, v245);
														break 'b57;
													} else {
														break 'b57;
													}
												}
												'b62: {
													v331 = any(&v319);
													if v331 {
														v333 = lda_u64(a1, v319);
														v334 = v245;
														v336 = sub64(v334, v333);
														v338 = lo::<2, 4>(({ let w0 = l64(v336); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
														v339 = add64(a0, splat64(340u64 as u64));
														v340 = add_r(v338, splat(40u32 as u32));
														v343 = cat_w(and_r(v340, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
														v346 = lda_u32(add64(v333, cat_w(v340, R([vdupq_n_u32(0); 2]))), v319);
														sta_u32(v339, v319, (lo::<2, 4>(add64(v343, mul64(sx64(v346), splat64((4i64 as i64) as u64))))));
														sta_u32(add64(a0, splat64(328u64 as u64)), v319, splat(0u32 as u32));
														v354 = add64(a0, splat64(332u64 as u64));
														v358 = lda_u32(add64(v333, cat_w(add_r(v340, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v319);
														sta_u32(v354, v319, v358);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v363 = lda_u32(add64(a0, splat64(328u64 as u64)), v282);
												v364 = add64(a0, splat64(332u64 as u64));
												v365 = lda_u32(v364, v282);
												(v367, v368, v369) = (v282, v363, v365);
												'l63: loop {
													'b68: {
														v370 = any(&v367);
														if v370 {
															v377 = clt_r(v368, v369);
															v378 = and_r(v367, v377);
															v379 = any(&v378);
															if v379 {
																v383 = R(core::array::from_fn(|r| vshlq_u32(add_r(v368, v369).0[r], vdupq_n_s32(-1))));
																v385 = lda_u64(add64(a0, splat64(184u64 as u64)), v378);
																v387 = lda_u32(add64(a0, splat64(340u64 as u64)), v378);
																v392 = lda_u32(add64(v385, cat_w(add_r(v387, mul_r(splat(4u32 as u32), v383)), R([vdupq_n_u32(0); 2]))), v378);
																v393 = lda_u32(v35, v378);
																v394 = i3d8942b4259a74be(cx, fp.wrapping_add(5632), v378, a1, v392, v393);
																v396 = lda_u64(add64(a0, splat64(360u64 as u64)), v378);
																v398 = lt64s(v394, v396);
																v399 = and_r(v378, v398);
																v400 = bic_r(v378, v398);
																v402 = bsl_r(v399, add_r(v383, splat(1u32 as u32)), v368);
																v403 = bsl_r(v400, v383, v369);
																v404 = bic_r(v378, v230);
																(v367, v368, v369) = (v404, v402, v403);
																continue 'l63;
															} else {
																break 'b68;
															}
														} else {
															break 'b68;
														}
													}
													sta_u32(v364, v282, v368);
													v373 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v231);
													v374 = orr_r(v230, v282);
													(v323, v324) = (v374, v373);
													break 'b56;
												}
											} else {
												(v323, v324) = (v230, v231);
												break 'b56;
											}
										}
										v325 = bic_r(v241, v323);
										v326 = any(&v325);
										if v326 {
											v407 = v229.wrapping_add(1u32);
											(v228, v229, v230, v231) = (v325, v407, v323, v324);
											continue 'l24;
										} else {
											(v234, v235) = (v323, v324);
											break 'b32;
										}
									}
								} else {
									(v234, v235) = (v230, v231);
									break 'b32;
								}
							} else {
								(v234, v235) = (v230, v231);
								break 'b32;
							}
						}
						v236 = bic_r(v122, v234);
						v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v235);
						v47 = v237;
						break 'b4;
					}
				} else {
					v47 = v121;
					break 'b4;
				}
			}
		} else {
			v47 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v47;
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ide1e472f5237fdd0(cx: Cx) {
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
	i20a716074738fd50(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ide1fcc83f1618589(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v38: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v39: u32;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(v17 as u32), v11, v20); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v51 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r])));
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r])));
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words2(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wv_xemit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ide5dc4b12b2f223c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(a6, a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i5414abffecf4b728(cx, fp.wrapping_add(11264), v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `k0_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idec09aa70d097b86(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v21: R<4>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64_o(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32_o(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 2]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = i71022c63cae7c2f9(cx, fp.wrapping_add(0), v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idefb14262d873651(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(24576), v7);
	v56 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(24576), v7, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(24576), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				v105 = (fp as u64).wrapping_add(19968);
				v107 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v102, v53, v107);
				v110 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v70 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(21760);
				i2eaf1d84988a9335(cx, fp.wrapping_add(24576), v102, v67, v108, 0u64, 2u32, v110, v111, 0u64);
				v114 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v114 as u64) as *const u8, (v105 as u64) as *mut u8, 56);
				v117 = i36f0026d67cac834(cx, fp.wrapping_add(24576), v102, v105, v93);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v120 = and_r(v102, v119);
				v121 = orr_r(v101, v120);
				v122 = bic_r(v102, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v122, v53, v127);
					v130 = { let b = bits(&v122); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v130));
					stg_u32_o((0u64.wrapping_add((v128 as u64))) as *mut u8, v132, 1, v122, v93);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_open_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idf0429e0fdb68437(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v122: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<4>;
	let mut v234: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(77312), v7);
	v59 = (fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(77312), v7, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(77312), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words2(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((fp as u64).wrapping_add(20992), 216);
				v126 = fla((fp as u64).wrapping_add(27904), 216);
				ifdc679a1fedadb90(cx, fp.wrapping_add(77312), v7, v56, v70, v73, true);
				v128 = fla((fp as u64).wrapping_add(97280), 216);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(97280), &v7, 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(97280), &v7, 216);
				v132 = ld_u64(((fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = if4d177b29973b08b(cx, fp.wrapping_add(77312), v7, v56, v137);
				v139 = fla((fp as u64).wrapping_add(36864), 4);
				i22d96c7c8f2830dc(cx, fp.wrapping_add(77312), v7, v138, v134);
				v141 = fla((fp as u64).wrapping_add(80384), 64);
				cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(80384), &v7, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = if4d177b29973b08b(cx, fp.wrapping_add(77312), v7, v56, v144);
				i7163cfe91e274d92(cx, fp.wrapping_add(77312), v7, v135, a30, a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v7, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v7, v163);
			v165 = bic_r(v7, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = if4d177b29973b08b(cx, fp.wrapping_add(77312), v165, v56, v169);
				v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = i1a5a4f341866adb9(cx, fp.wrapping_add(77312), v165, v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v165); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = if4d177b29973b08b(cx, fp.wrapping_add(77312), v165, v56, v188);
							v190 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32_o(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((fp as u64).wrapping_add(42496), 4);
							i144163cf7ba8b1da(cx, fp.wrapping_add(77312), v165, splat64(v189 as u64), v125, v194);
							v197 = fla((fp as u64).wrapping_add(103424), 104);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(103424), &v165, 104);
							i404e32063786fa6d(cx, fp.wrapping_add(77312), v165, v125, v135, v145, v186, 3u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((fp as u64).wrapping_add(45824), 480);
								i218b1653e2413697(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
								v216 = fla((fp as u64).wrapping_add(114688), 480);
								cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(114688), &v165, 480);
								i0adbb9407f1d1350(cx, fp.wrapping_add(77312), v165, v145, v214, v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((fp as u64).wrapping_add(61184), 480);
							i218b1653e2413697(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
							v234 = fla((fp as u64).wrapping_add(114688), 480);
							cpyb((fp as u64).wrapping_add(61184), (fp as u64).wrapping_add(114688), &v165, 480);
							i371effa0cb4b84d5(cx, fp.wrapping_add(77312), v165, v125, v145, v232, v81);
							return ;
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
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idf4bcfb4962d0926(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i9c5f41e028bc8e44(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idf6b46c197672b7a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				ifdc679a1fedadb90(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 4);
				i22d96c7c8f2830dc(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 4);
				i144163cf7ba8b1da(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				i0d3f2633aadbbd6c(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				ie26feef16818866e(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rr_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idf86de7802441dcb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i28ff15ad8fc19f1a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i5833c4089d8c4b1b(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `po_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idf9a3479dc56d800(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<4>;
	let mut v241: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v236: u64;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v237: u64;
	let mut v106: R<4>;
	let mut v238: u64;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v239: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v243: u64;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v217: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v34 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v35 = fla((fp as u64).wrapping_add(9472), 4);
		v241 = (fp as u64).wrapping_add(9472);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v41 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v43 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v45 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v47 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v49 = idd16f8cef9955fdd(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v50 = fla((fp as u64).wrapping_add(11264), 4);
		v236 = (fp as u64).wrapping_add(11264);
		v51 = i75f1b8b47e084adc(cx, fp.wrapping_add(15872), v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v236);
		v52 = v27.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v54), 1);
		v58 = ceq_r(v57, v51);
		v59 = v27.wrapping_add(936u32);
		v61 = add_r(splat(v59 as u32), mul_r(splat(8u32 as u32), a2));
		v64 = ldg_u64_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v61), 1);
		v65 = if3d497b524d8adc4(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i85dc1e1cba8d6b77(cx, fp.wrapping_add(25600), v68, a0, v32, v34, a2);
			v72 = i544d88d7863fb3a1(cx, fp.wrapping_add(25600), v68, a0, v30, v71, 4u32);
			v73 = id200bbf21e97bf08(cx, fp.wrapping_add(15872), v68, v28, v72);
			v74 = bsl_r(v68, v73, v66);
			v77 = v74;
			break 'b3;
		} else {
			v77 = v66;
			break 'b3;
		}
	}
	'b6: {
		v78 = v77;
		v79 = and_r(v2, v78);
		v80 = any(&v79);
		if v80 {
			{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v83 = v58;
			v84 = and_r(v79, v83);
			v85 = bic_r(v79, v83);
			v87 = lt64(v64, splat64(65536u64 as u64));
			v88 = bic_r(v84, v87);
			{ let v: R<4> = bsl_w(v85, splat64(65536u64 as u64), bsl_w(v88, splat64(65536u64 as u64), v64)); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v85, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v95 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			{ let v: R<4> = v95; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v79, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v97 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v79, 48);
			v101 = v79;
			break 'b6;
		} else {
			v101 = v14;
			break 'b6;
		}
	}
	v102 = bic_r(v2, v101);
	v103 = any(&v102);
	if v103 {
		'b11: {
			v105 = fla((fp as u64).wrapping_add(12544), 4);
			v237 = (fp as u64).wrapping_add(12544);
			v106 = fla((fp as u64).wrapping_add(12800), 4);
			v238 = (fp as u64).wrapping_add(12800);
			v107 = iadb5b535ca76e927(cx, fp.wrapping_add(15872), v102, splat64(a0 as u64), splat64(a1 as u64), a2, v237, v238);
			v108 = ceq_r(v107, splat(4294967295u32 as u32));
			v109 = v108;
			v110 = and_r(v102, v109);
			v111 = any(&v110);
			if v111 {
				v114 = i85dc1e1cba8d6b77(cx, fp.wrapping_add(25600), v110, a0, v32, v34, a2);
				v115 = i544d88d7863fb3a1(cx, fp.wrapping_add(25600), v110, a0, v30, v114, 5u32);
				v116 = idd16f8cef9955fdd(cx, fp.wrapping_add(15872), v110, a0, a1, a2);
				v117 = i5b99a8197d686f2a(cx, fp.wrapping_add(15872), v110, v28, v115, v116);
				v119 = bsl_r(v110, cne_r(v117, splat(4294967295u32 as u32)), v108);
				v122 = v119;
				break 'b11;
			} else {
				v122 = v108;
				break 'b11;
			}
		}
		v123 = v122;
		v124 = and_r(v102, v123);
		v125 = fla((fp as u64).wrapping_add(14336), 4);
		cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v124, 48);
		v127 = orr_r(v101, v124);
		v128 = bic_r(v102, v127);
		v129 = any(&v128);
		if v129 {
			'b18: {
				v131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v133 = cne_r(v131, splat(4294967295u32 as u32));
				v134 = and_r(v128, v133);
				v135 = bic_r(v128, v133);
				v136 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v137 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r))));
				v138 = bsl_r(v135, v137, v136);
				v139 = fla((fp as u64).wrapping_add(11520), 4);
				v239 = (fp as u64).wrapping_add(11520);
				v140 = i4c90cef3ae5853dc(cx, fp.wrapping_add(15872), v128, v49, v51, v239);
				{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v142 = i97e7e263c62f53c3(cx, fp.wrapping_add(15872), v128, a0, v138, 0u64, 0u32);
				{ let v: R<4> = v142; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v144 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
				v145 = add64(v35, splat64(1024u64 as u64));
				v146 = if2493b2dc9286473(cx, fp.wrapping_add(15872), v128, splat64(a0 as u64), v138, v140, v144, v241.wrapping_add(1024u64));
				{ let v: R<4> = v146; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v148 = if3d497b524d8adc4(cx, fp.wrapping_add(15872), v128, a0, a1, a2);
				v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
				v151 = and_r(v128, v150);
				v152 = any(&v151);
				if v152 {
					'b19: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v157 = v58;
						v158 = and_r(v151, v157);
						v159 = any(&v158);
						if v159 {
							v167 = lt64(v64, splat64(65536u64 as u64));
							v168 = bic_r(v158, v167);
							{ let v: R<4> = bsl_w(v168, splat64(65536u64 as u64), v64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v158, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v158, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v158, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v174 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = orr_r(v174, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v177 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					{ let v: R<4> = v177; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v151, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v151, 48);
					v180 = orr_r(v127, v151);
					v162 = v180;
					break 'b18;
				} else {
					v162 = v127;
					break 'b18;
				}
			}
			v163 = bic_r(v128, v162);
			v164 = any(&v163);
			if v164 {
				'b26: {
					v182 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v183 = fla((fp as u64).wrapping_add(13568), 4);
					v243 = (fp as u64).wrapping_add(13568);
					v184 = if438cc0cf09d1372(cx, fp.wrapping_add(15872), v163, splat64(a0 as u64), splat64(a1 as u64), a2, v138, v51, v182, v243);
					v185 = v58;
					v186 = bic_r(v163, v185);
					{ let v: R<4> = bsl_w(v186, v184, v64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v189 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = bsl_r(v186, v189, splat(7u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v192 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = and_r(v163, v194);
					v196 = any(&v195);
					if v196 {
						'b27: {
							v199 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v201 = lt64(splat64(65536u64 as u64), v199);
							v202 = and_r(v195, v201);
							v203 = any(&v202);
							if v203 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v202, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v202, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v217 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
						{ let v = orr_r(v217, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v206 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					{ let v: R<4> = v206; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v208 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
					v210 = cne_r(v208, splat(0u32 as u32));
					v211 = bic_r(v163, v210);
					v212 = any(&v211);
					if v212 {
						v221 = i8de417065e03a6e2(cx, fp.wrapping_add(15872), v211, a0, a1, a2, a3, v184);
						v222 = bsl_w(v211, v221, splat64(18446744073709551615u64 as u64));
						v225 = v222;
						break 'b30;
					} else {
						v225 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v227 = ne64(v225, splat64(18446744073709551615u64 as u64));
					v228 = and_r(v163, v227);
					v229 = any(&v228);
					if v229 {
						{ let v: R<4> = v225; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v228, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v228, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v163, 48);
				return ;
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

/// `enc_join`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idfab4989c613a1a5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: i64;
	let mut v66: i64;
	let mut v67: i64;
	let mut v68: bool;
	let mut v75: i64;
	let mut v76: i64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v80: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v81: bool;
	let mut v87: u32;
	let mut v187: i64;
	let mut v185: i64;
	let mut v90: i64;
	let mut v94: i64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: i64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: i64;
	let mut v122: u32;
	let mut v135: i64;
	let mut v194: i64;
	let mut v191: i64;
	let mut v192: i64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: i64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v252: u64;
	let mut v140: i64;
	let mut v256: u32;
	let mut v145: i64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v166: u64;
	let mut v172: bool;
	let mut v170: bool;
	let mut v173: bool;
	let mut v175: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v43 = (fp as u64).wrapping_add(13056);
		v44 = v43.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (fp as u64).wrapping_add(22016);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (fp as u64).wrapping_add(15872);
		core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v43.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v42);
		v57 = (fp as u64).wrapping_add(16384);
		core::ptr::copy((v46 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		if ((0u32 < v37)) {
			(v62, v63, v64, v65, v66, v67, v68) = (0u32, 0u64, 0u32, (9223372036854775807i64 as i64), v42, v42, false);
			'l3: loop {
				'b9: {
					v70 = v39.wrapping_add(v62.wrapping_mul(v41));
					v72 = v37.wrapping_sub(v62.wrapping_mul(128u32));
					if ((128u32 < v72)) {
						v87 = 128u32;
						break 'b9;
					} else {
						v87 = v72;
						break 'b9;
					}
				}
				'b15: {
					v90 = (((v35.wrapping_add(((v70 as u64))) as u64)) as *const i64).read_unaligned();
					v94 = (((v35.wrapping_add(((v70.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v95 = (fp as u64).wrapping_add(18432);
					v99 = (((v35.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v99);
					v101 = (fp as u64).wrapping_add(18440);
					v105 = (((v35.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v101 as u64)) as *mut i64).write_unaligned(v105);
					v107 = (fp as u64).wrapping_add(18944);
					v111 = (((v35.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v107 as u64)) as *mut u64).write_unaligned(v111);
					v113 = (fp as u64).wrapping_add(18952);
					v117 = (((v35.wrapping_add(((v70.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v113 as u64)) as *mut i64).write_unaligned(v117);
					v122 = (((v35.wrapping_add(((v70.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v35.wrapping_add(((v70.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v63);
					(((v35.wrapping_add(((v70.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v64);
					if ((v90 < v65)) {
						v135 = v90;
						break 'b15;
					} else {
						v135 = v65;
						break 'b15;
					}
				}
				'b21: {
					if ((v94 > v66)) {
						v140 = v94;
						break 'b21;
					} else {
						v140 = v66;
						break 'b21;
					}
				}
				'b25: {
					if ((v90 > v67)) {
						v145 = v90;
						break 'b25;
					} else {
						v145 = v67;
						break 'b25;
					}
				}
				'b28: {
					v146 = (fp as u64).wrapping_add(19712);
					i194fcb1f32cf322e(cx, fp.wrapping_add(21504), v4, v44, v95);
					v148 = (fp as u64).wrapping_add(23040);
					core::ptr::copy((v148 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
					v151 = (fp as u64).wrapping_add(20224);
					i92f57e1c3acc69bc(cx, fp.wrapping_add(21504), v4, v54, v107);
					core::ptr::copy((v148 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
					v156 = v64.wrapping_add(((v122 & 65535u32)));
					v157 = (v87 as u64);
					v158 = (v94 as u64);
					v161 = (v158.wrapping_sub(((v90 as u64))).leading_zeros() as u64);
					v166 = v63.wrapping_add(v157.wrapping_mul(((64u32.wrapping_sub(((v161 as u32))) as u64))));
					if v68 {
						v172 = v68;
						break 'b28;
					} else {
						v170 = (v122.wrapping_shr(16u32 as u32) != 0u32);
						v172 = v170;
						break 'b28;
					}
				}
				v173 = any(&v4);
				if v173 {
					v175 = v62.wrapping_add(1u32);
					if v173 {
						if ((v175.wrapping_mul(128u32) < v37)) {
							(v62, v63, v64, v65, v66, v67, v68) = (v175, v166, v156, v135, v140, v145, v172);
							continue 'l3;
						} else {
							(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
							break 'b4;
						}
					} else {
						(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
						break 'b4;
					}
				} else {
					(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
					break 'b4;
				}
			}
		} else {
			(v75, v76, v77, v78, v79, v80) = ((9223372036854775807i64 as i64), v42, 0u64, 0u32, v42, false);
			break 'b4;
		}
	}
	'b10: {
		v81 = (v37 == 0u32);
		if v81 {
			v187 = (0i64 as i64);
			break 'b10;
		} else {
			v185 = id4f7dd89a030f3ac(cx, fp.wrapping_add(21504), v4, a0, a1, 0u32);
			v187 = v185;
			break 'b10;
		}
	}
	'b16: {
		if v81 {
			v194 = (0i64 as i64);
			break 'b16;
		} else {
			v191 = id4f7dd89a030f3ac(cx, fp.wrapping_add(21504), v4, a0, a1, v37.wrapping_sub(1u32));
			v192 = i71a2f09cd6224164(cx, fp.wrapping_add(21504), v4, v187, v191, v37);
			v194 = v192;
			break 'b16;
		}
	}
	'b22: {
		(((v35.wrapping_add(((a2 as u64))) as u64)) as *mut i64).write_unaligned(v75);
		(((v35.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned(v76);
		v204 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v205 = (fp as u64).wrapping_add(13096);
		v206 = (((v205 as u64)) as *const u64).read_unaligned();
		(((v204 as u64)) as *mut u64).write_unaligned(v206);
		v210 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v211 = (fp as u64).wrapping_add(13104);
		v212 = (((v211 as u64)) as *const i64).read_unaligned();
		(((v210 as u64)) as *mut i64).write_unaligned(v212);
		v216 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v217 = (fp as u64).wrapping_add(13112);
		v218 = (((v217 as u64)) as *const u64).read_unaligned();
		(((v216 as u64)) as *mut u64).write_unaligned(v218);
		v222 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v223 = (fp as u64).wrapping_add(13120);
		v224 = (((v223 as u64)) as *const i64).read_unaligned();
		(((v222 as u64)) as *mut i64).write_unaligned(v224);
		(((v35.wrapping_add(((a2.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v77);
		(((v35.wrapping_add(((a2.wrapping_add(56u32) as u64))) as u64)) as *mut u32).write_unaligned(v78);
		(((v35.wrapping_add(((a2.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((v35.wrapping_add(((a2.wrapping_add(64u32) as u64))) as u64)) as *mut i64).write_unaligned(v79);
		(((v35.wrapping_add(((a2.wrapping_add(72u32) as u64))) as u64)) as *mut i64).write_unaligned(v187);
		(((v35.wrapping_add(((a2.wrapping_add(80u32) as u64))) as u64)) as *mut i64).write_unaligned(v194);
		v252 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v80 {
			v256 = 1u32;
			break 'b22;
		} else {
			v256 = 0u32;
			break 'b22;
		}
	}
	(((v252 as u64)) as *mut u32).write_unaligned(v256);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idff79ddd1ba51e40(cx: Cx) {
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
	i90ab3ed38c85f415(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie010716d181991fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie01290aedc1bc234(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: bool, a5: u64, a6: u32, a7: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v59: R<2>;
	let mut v50: R<4>;
	let mut v191: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v126: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v28 = a0.wrapping_add(200u64);
		v29 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
		v31 = (fp as u64).wrapping_add(13876);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 2u32);
		if v33 {
			v35 = (fp as u64).wrapping_add(13868);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 1u32);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v33;
			break 'b3;
		}
	}
	'b6: {
		if v40 {
			v42 = (fp as u64).wrapping_add(13864);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 != 0u32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v59 = splat(a7 as u32);
			break 'b9;
		} else {
			v50 = fla((fp as u64).wrapping_add(10752), 4);
			v191 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v52 = iea3af47ddc8fe696(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, a3, v191);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v61 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v28 as u64) as *const u8, (v61 as u64) as *mut u8, 56);
				v63 = (((v61 as u64)) as *const u64).read_unaligned();
				v64 = (fp as u64).wrapping_add(19488);
				v65 = (((v64 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(v65 as u32), a3);
				v70 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v63 as u64))) as *const u32, v66.0[r], v56.0[r])));
				v71 = i936ffcc34030fcc5(cx, fp.wrapping_add(22016), v56, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v56);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = ia238f23fa9a9e89a(cx, fp.wrapping_add(13824), v56, a0);
				v78 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v56, v52), 1);
				(v81, v82, v83, v84, v85) = (v56, v78, v55, splat(a7 as u32), splat(a7 as u32));
				'l12: loop {
					'b17: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b22: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i5c38e55be604cd09(cx, fp.wrapping_add(13824), v96, splat64(a0 as u64), a1, a2, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										if ((v75 != 0u64)) {
											{ let b = bits(&v103); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v75.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v111 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v112 = mul_r(splat(4u32 as u32), v100);
									v117 = lda_u32(add64(v71, add64(v111, cat_w(v112, R([vdupq_n_u32(0); 2])))), v96);
									v119 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v120 = and_r(v96, v119);
									v121 = bic_r(v96, v120);
									v122 = bic_r(v121, v83);
									v123 = any(&v122);
									if v123 {
										'b28: {
											core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
											v130 = (((v31 as u64)) as *const u32).read_unaligned();
											v131 = (v130 == 4u32);
											if v131 {
												v140 = (fp as u64).wrapping_add(13868);
												v141 = (((v140 as u64)) as *const u32).read_unaligned();
												v143 = bsl_r(v122, splat(if ((v141 == 1u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
												v146 = v143;
												break 'b28;
											} else {
												v146 = splat(if v131 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v147 = v146;
											v148 = and_r(v122, v147);
											v149 = any(&v148);
											if v149 {
												v151 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v148, v71, v100, v74);
												v154 = bsl_r(v148, lt64s(splat64(((v27 as i64)) as u64), v151), v146);
												v157 = v154;
												break 'b33;
											} else {
												v157 = v146;
												break 'b33;
											}
										}
										v158 = v157;
										v159 = and_r(v122, v158);
										v160 = orr_r(v120, v159);
										v161 = bic_r(v122, v160);
										v162 = bic_r(v161, v83);
										v163 = any(&v162);
										if v163 {
											v165 = i893cde479a5d8e4e(cx, fp.wrapping_add(13824), v162, splat64(a0 as u64), a1, a2, v71, v100);
											v167 = ceq_r(v165, R([vdupq_n_u32(0); 2]));
											v168 = and_r(v162, v167);
											v169 = orr_r(v160, v168);
											v170 = bic_r(v162, v169);
											v171 = bic_r(v170, v83);
											v172 = any(&v171);
											if v172 {
												v176 = i295545b170191ff7(cx, fp.wrapping_add(13824), v171, a0, a1, a2, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v84);
												v177 = bsl_r(v171, v176, v84);
												if a4 {
													v180 = bsl_r(v171, v176, v85);
													v181 = orr_r(v83, v171);
													(v134, v135, v136) = (v181, v177, v180);
													break 'b27;
												} else {
													(v134, v135, v136) = (v83, v177, v85);
													break 'b27;
												}
											} else {
												(v134, v135, v136) = (v83, v84, v85);
												break 'b27;
											}
										} else {
											(v134, v135, v136) = (v83, v84, v85);
											break 'b27;
										}
									} else {
										(v134, v135, v136) = (v83, v84, v85);
										break 'b27;
									}
								}
								v137 = bic_r(v96, v134);
								v138 = any(&v137);
								if v138 {
									v184 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
									v185 = add_r(v184, v112);
									v188 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v137, v185), 1);
									(v81, v82, v83, v84, v85) = (v137, v188, v134, v135, v136);
									continue 'l12;
								} else {
									(v88, v89, v90) = (v134, v135, v136);
									break 'b17;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b17;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b17;
						}
					}
					v91 = bic_r(v56, v88);
					v92 = bsl_r(v91, v89, v90);
					v59 = v92;
					break 'b9;
				}
			} else {
				v59 = splat(a7 as u32);
				break 'b9;
			}
		}
	}
	return v59;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie02ddf6a12165c65(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie03f46af605f54e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v7 = i4dab4afe488b8c27(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `ch_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie07d41ed182892cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 368);
			v22 = fla((fp as u64).wrapping_add(39680), 368);
			v23 = (fp as u64).wrapping_add(51456);
			i1d50410f4f32d4e1(cx, fp.wrapping_add(75264), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(93184);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v25 as u64); 8], &v1, 368);
			v28 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(63488), 4);
			v38 = fla((fp as u64).wrapping_add(19968), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v1, 368);
			v41 = i90fd02198b238dcc(cx, fp.wrapping_add(32768), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ifbc6126f5f295dec(cx, fp.wrapping_add(32768), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, splat64(a3 as u64));
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ifbc6126f5f295dec(cx, fp.wrapping_add(32768), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, splat64(a4 as u64)), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = ifbc6126f5f295dec(cx, fp.wrapping_add(32768), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, splat64(a5 as u64)), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = ifbc6126f5f295dec(cx, fp.wrapping_add(32768), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<2, 4>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i90fd02198b238dcc(cx, fp.wrapping_add(32768), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie07dbe6bfedb9d25(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i48b44bc176be3924(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `sk_few_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie091a0380b82f806(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<2> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v72: R<2>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

