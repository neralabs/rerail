//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_next`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i287fc33d2de4e71c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v21: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v185: bool;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v117: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v223: bool;
	let mut v423: R<4>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v157: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v253: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v234: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v266: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v172: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v308: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v277: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v394: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v409: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v21 as u32));
			'l3: loop {
				(v47, v48, v49, v50) = (v43, v4, v44, v45);
				'l5: loop {
					'b10: {
						v51 = any(&v47);
						if v51 {
							v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v58 = ceq_r(v57, splat(3u32 as u32));
							v59 = v58;
							v60 = and_r(v47, v59);
							v61 = add64(a0, splat64(328u64 as u64));
							v62 = lda_u32(v61, v60);
							v65 = and_r(v58, cne_r(v62, splat(0u32 as u32)));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								'b15: {
									v70 = add64(a0, splat64(332u64 as u64));
									v71 = lda_u32(v70, v66);
									v73 = ceq_r(v71, splat(0u32 as u32));
									v74 = and_r(v66, v73);
									v75 = any(&v74);
									if v75 {
										sta_u32(v61, v74, splat(0u32 as u32));
										v79 = orr_r(v48, v74);
										v82 = v79;
										break 'b15;
									} else {
										v82 = v48;
										break 'b15;
									}
								}
								'b26: {
									v83 = bic_r(v66, v82);
									v84 = bic_r(v83, v49);
									v85 = any(&v84);
									if v85 {
										'b30: {
											v87 = lda_u32(v70, v84);
											sta_u32(v70, v84, sub_r(v87, splat(1u32 as u32)));
											v90 = lda_u32(v61, v84);
											v91 = sub_r(v90, splat(1u32 as u32));
											v92 = add64(a0, splat64(184u64 as u64));
											v94 = lda_u32(add64(v92, splat64(44u64 as u64)), v84);
											v95 = add_r(v94, v91);
											v96 = lda_u64(v92, v84);
											v98 = lda_u64(add64(a0, splat64(352u64 as u64)), v84);
											v104 = lda_u32(add64(v96, add64(v98, mul64(splat64(4u64 as u64), cat_w(v91, R([vdupq_n_u32(0); 2]))))), v84);
											sta_u32(v61, v84, v104);
											v107 = lda_u32(add64(a0, splat64(304u64 as u64)), v84);
											v108 = ib340574ab32ddcd3(cx, fp.wrapping_add(1536), v84[0], v84[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v95[0], v95[1], v107[0], v107[1]);
											v109 = cne_r(v108, splat((0i64 as i32) as u32));
											v110 = v109;
											v111 = bic_r(v84, v110);
											v112 = any(&v111);
											if v112 {
												v119 = i57049c821f5d1a01(cx, fp.wrapping_add(1536), v111[0], v111[1], a0[0], a0[1], a0[2], a0[3], v92[0], v92[1], v92[2], v92[3], v95[0], v95[1]);
												v120 = bsl_r(v111, v119, v109);
												v123 = v120;
												break 'b30;
											} else {
												v123 = v109;
												break 'b30;
											}
										}
										v124 = v123;
										v125 = and_r(v84, v124);
										v126 = bic_r(v84, v82);
										v127 = bic_r(v126, v125);
										v128 = bic_r(v127, v49);
										v129 = any(&v128);
										if v129 {
											'b48: {
												v132 = lda_u32(add64(a0, splat64(308u64 as u64)), v128);
												v134 = lda_u32(add64(a0, splat64(312u64 as u64)), v128);
												v135 = ibb292b4e1f840f3c(cx, fp.wrapping_add(1536), v128[0], v128[1], a0[0], a0[1], a0[2], a0[3], v132[0], v132[1], v134[0], v134[1], v92[0], v92[1], v92[2], v92[3], v95[0], v95[1]);
												v136 = v135;
												v137 = and_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													'b53: {
														v142 = lda_u64(add64(v92, splat64(72u64 as u64)), v137);
														v144 = ne64(v142, splat64(0u64 as u64));
														v145 = and_r(v137, v144);
														v146 = any(&v145);
														if v146 {
															{ let mut b = bits(&v145); if b != 0 { let a = l64(add64(v142, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															break 'b53;
														} else {
															break 'b53;
														}
													}
													v160 = bsl_r(v137, v95, v50);
													v161 = orr_r(v49, v137);
													(v149, v150) = (v161, v160);
													break 'b48;
												} else {
													(v149, v150) = (v49, v50);
													break 'b48;
												}
											}
											v151 = bic_r(v128, v82);
											v152 = bic_r(v151, v125);
											v153 = bic_r(v152, v149);
											v154 = any(&v153);
											if v154 {
												v164 = lda_u64(add64(v92, splat64(72u64 as u64)), v153);
												v166 = ne64(v164, splat64(0u64 as u64));
												v167 = and_r(v153, v166);
												v168 = any(&v167);
												if v168 {
													{ let mut b = bits(&v167); if b != 0 { let a = l64(add64(v164, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													(v115, v116) = (v149, v150);
													break 'b26;
												} else {
													(v115, v116) = (v149, v150);
													break 'b26;
												}
											} else {
												(v115, v116) = (v149, v150);
												break 'b26;
											}
										} else {
											(v115, v116) = (v49, v50);
											break 'b26;
										}
									} else {
										(v115, v116) = (v49, v50);
										break 'b26;
									}
								}
								v117 = bic_r(v83, v115);
								(v47, v48, v49, v50) = (v117, v82, v115, v116);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v53 = bic_r(v43, v49);
						v54 = any(&v53);
						if v54 {
							(v182, v183, v184) = (v53, v49, v50);
							'l16: loop {
								'b29: {
									v185 = any(&v182);
									if v185 {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v182);
										v192 = cne_r(v191, splat(3u32 as u32));
										v193 = v192;
										v194 = and_r(v182, v193);
										v195 = add64(a0, splat64(328u64 as u64));
										v196 = lda_u32(v195, v194);
										v197 = add64(a0, splat64(332u64 as u64));
										v198 = lda_u32(v197, v194);
										v201 = and_r(v192, clt_r(v196, v198));
										v202 = and_r(v182, v201);
										v203 = any(&v202);
										if v203 {
											'b37: {
												v206 = lda_u32(v190, v202);
												v208 = ceq_r(v206, splat(1u32 as u32));
												v209 = and_r(v202, v208);
												v210 = bic_r(v202, v208);
												v211 = any(&v209);
												if v211 {
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v209);
													v217 = lda_u32(add64(a0, splat64(324u64 as u64)), v209);
													v218 = lda_u32(v195, v209);
													v219 = iaeede52f6f082738(cx, fp.wrapping_add(1536), v209[0], v209[1], v215[0], v215[1], v215[2], v215[3], 0u32, v217[0], v217[1], v218[0], v218[1]);
													v222 = v219;
													break 'b37;
												} else {
													v222 = splat(v21 as u32);
													break 'b37;
												}
											}
											'b51: {
												v223 = any(&v210);
												if v223 {
													'b56: {
														v225 = lda_u32(v190, v210);
														v227 = ceq_r(v225, splat(4u32 as u32));
														v228 = and_r(v210, v227);
														v229 = bic_r(v210, v227);
														v230 = any(&v228);
														if v230 {
															v253 = lda_u32(v195, v228);
															v255 = lda_u64(add64(a0, splat64(184u64 as u64)), v228);
															v257 = lda_u32(add64(a0, splat64(340u64 as u64)), v228);
															v262 = lda_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v253)), R([vdupq_n_u32(0); 2]))), v228);
															v265 = v262;
															break 'b56;
														} else {
															v265 = splat(v21 as u32);
															break 'b56;
														}
													}
													'b70: {
														v266 = any(&v229);
														if v266 {
															'b72: {
																v268 = lda_u32(v190, v229);
																v270 = ceq_r(v268, splat(5u32 as u32));
																v271 = and_r(v229, v270);
																v272 = bic_r(v229, v270);
																v273 = any(&v271);
																if v273 {
																	v279 = add64(a0, splat64(184u64 as u64));
																	v281 = lda_u32(add64(v279, splat64(44u64 as u64)), v271);
																	v283 = lda_u64(add64(v279, splat64(32u64 as u64)), v271);
																	v285 = lda_u32(add64(a0, splat64(340u64 as u64)), v271);
																	v287 = add64(v283, cat_w(v285, R([vdupq_n_u32(0); 2])));
																	v288 = lda_u32(v195, v271);
																	v289 = i90fb35fa7aeb0594(cx, fp.wrapping_add(1536), v271[0], v271[1], v287[0], v287[1], v287[2], v287[3], v288[0], v288[1]);
																	v291 = add_r(v281, (lo::<2, 4>(v289)));
																	v294 = v291;
																	break 'b72;
																} else {
																	v294 = splat(v21 as u32);
																	break 'b72;
																}
															}
															v295 = lda_u32(v195, v272);
															v297 = bsl_r(v229, bsl_r(v272, v295, v294), v265);
															v276 = v297;
															break 'b70;
														} else {
															v276 = v265;
															break 'b70;
														}
													}
													v277 = bsl_r(v210, v276, v222);
													v233 = v277;
													break 'b51;
												} else {
													v233 = v222;
													break 'b51;
												}
											}
											'b67: {
												v234 = lda_u32(v195, v202);
												sta_u32(v195, v202, add_r(v234, splat(1u32 as u32)));
												v237 = add64(a0, splat64(184u64 as u64));
												v239 = lda_u32(add64(v237, splat64(44u64 as u64)), v202);
												v240 = clt_r(v233, v239);
												v241 = v240;
												v242 = bic_r(v202, v241);
												v244 = lda_u32(add64(v237, splat64(48u64 as u64)), v242);
												v247 = orr_r(v240, cge_r(v233, v244));
												v248 = and_r(v202, v247);
												v249 = bic_r(v202, v248);
												v250 = bic_r(v249, v183);
												v251 = any(&v250);
												if v251 {
													'b71: {
														v299 = lda_u32(v190, v250);
														v300 = ceq_r(v299, splat(0u32 as u32));
														v301 = v300;
														v302 = and_r(v250, v301);
														v303 = any(&v302);
														if v303 {
															v311 = lda_u32(add64(a0, splat64(336u64 as u64)), v302);
															v312 = ib340574ab32ddcd3(cx, fp.wrapping_add(1536), v302[0], v302[1], a0[0], a0[1], a0[2], a0[3], v237[0], v237[1], v237[2], v237[3], v233[0], v233[1], v311[0], v311[1]);
															v314 = bsl_r(v302, cne_r(v312, splat((0i64 as i32) as u32)), v300);
															v317 = v314;
															break 'b71;
														} else {
															v317 = v300;
															break 'b71;
														}
													}
													'b75: {
														v318 = v317;
														v319 = and_r(v250, v318);
														v320 = any(&v319);
														if v320 {
															v322 = lda_u32(v197, v319);
															sta_u32(v195, v319, v322);
															v324 = orr_r(v248, v319);
															v327 = v324;
															break 'b75;
														} else {
															v327 = v248;
															break 'b75;
														}
													}
													v328 = bic_r(v250, v327);
													v329 = bic_r(v328, v183);
													v330 = any(&v329);
													if v330 {
														'b80: {
															v333 = lda_u32(add64(a0, splat64(304u64 as u64)), v329);
															v334 = ib340574ab32ddcd3(cx, fp.wrapping_add(1536), v329[0], v329[1], a0[0], a0[1], a0[2], a0[3], v237[0], v237[1], v237[2], v237[3], v233[0], v233[1], v333[0], v333[1]);
															v335 = cne_r(v334, splat((0i64 as i32) as u32));
															v336 = v335;
															v337 = bic_r(v329, v336);
															v338 = any(&v337);
															if v338 {
																v341 = i57049c821f5d1a01(cx, fp.wrapping_add(1536), v337[0], v337[1], a0[0], a0[1], a0[2], a0[3], v237[0], v237[1], v237[2], v237[3], v233[0], v233[1]);
																v342 = bsl_r(v337, v341, v335);
																v345 = v342;
																break 'b80;
															} else {
																v345 = v335;
																break 'b80;
															}
														}
														'b85: {
															v346 = v345;
															v347 = and_r(v329, v346);
															v348 = any(&v347);
															if v348 {
																'b86: {
																	v351 = lda_u64(add64(v237, splat64(72u64 as u64)), v347);
																	v353 = ne64(v351, splat64(0u64 as u64));
																	v354 = and_r(v347, v353);
																	v355 = any(&v354);
																	if v355 {
																		{ let mut b = bits(&v354); if b != 0 { let a = l64(add64(v351, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b86;
																	} else {
																		break 'b86;
																	}
																}
																v367 = orr_r(v327, v347);
																v358 = v367;
																break 'b85;
															} else {
																v358 = v327;
																break 'b85;
															}
														}
														v359 = bic_r(v329, v358);
														v360 = bic_r(v359, v183);
														v361 = any(&v360);
														if v361 {
															'b93: {
																v370 = lda_u32(add64(a0, splat64(308u64 as u64)), v360);
																v372 = lda_u32(add64(a0, splat64(312u64 as u64)), v360);
																v373 = ibb292b4e1f840f3c(cx, fp.wrapping_add(1536), v360[0], v360[1], a0[0], a0[1], a0[2], a0[3], v370[0], v370[1], v372[0], v372[1], v237[0], v237[1], v237[2], v237[3], v233[0], v233[1]);
																v374 = v373;
																v375 = and_r(v360, v374);
																v376 = any(&v375);
																if v376 {
																	'b94: {
																		v380 = lda_u64(add64(v237, splat64(72u64 as u64)), v375);
																		v382 = ne64(v380, splat64(0u64 as u64));
																		v383 = and_r(v375, v382);
																		v384 = any(&v383);
																		if v384 {
																			{ let mut b = bits(&v383); if b != 0 { let a = l64(add64(v380, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b94;
																		} else {
																			break 'b94;
																		}
																	}
																	v397 = bsl_r(v375, v233, v184);
																	v398 = orr_r(v183, v375);
																	(v387, v388) = (v398, v397);
																	break 'b93;
																} else {
																	(v387, v388) = (v183, v184);
																	break 'b93;
																}
															}
															v389 = bic_r(v360, v358);
															v390 = bic_r(v389, v387);
															v391 = any(&v390);
															if v391 {
																v401 = lda_u64(add64(v237, splat64(72u64 as u64)), v390);
																v403 = ne64(v401, splat64(0u64 as u64));
																v404 = and_r(v390, v403);
																v405 = any(&v404);
																if v405 {
																	{ let mut b = bits(&v404); if b != 0 { let a = l64(add64(v401, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v306, v307) = (v387, v388);
																	break 'b67;
																} else {
																	(v306, v307) = (v387, v388);
																	break 'b67;
																}
															} else {
																(v306, v307) = (v387, v388);
																break 'b67;
															}
														} else {
															(v306, v307) = (v183, v184);
															break 'b67;
														}
													} else {
														(v306, v307) = (v183, v184);
														break 'b67;
													}
												} else {
													(v306, v307) = (v183, v184);
													break 'b67;
												}
											}
											v308 = bic_r(v202, v306);
											(v182, v183, v184) = (v308, v306, v307);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v187 = bic_r(v53, v183);
								v188 = any(&v187);
								if v188 {
									v412 = add64(a0, splat64(316u64 as u64));
									v413 = lda_u32(v412, v187);
									v415 = ceq_r(v413, splat(4294967295u32 as u32));
									v416 = and_r(v187, v415);
									v417 = bsl_r(v416, splat(4294967295u32 as u32), v184);
									v418 = orr_r(v183, v416);
									v419 = bic_r(v187, v418);
									v420 = any(&v419);
									if v420 {
										'b52: {
											v423 = add64(a0, splat64(344u64 as u64));
											v424 = lda_u32(v423, v419);
											v426 = ceq_r(v424, splat(0u32 as u32));
											v427 = and_r(v419, v426);
											v428 = any(&v427);
											if v428 {
												sta_u32(v412, v427, splat(4294967295u32 as u32));
												v432 = bsl_r(v427, splat(4294967295u32 as u32), v417);
												v433 = orr_r(v418, v427);
												(v436, v437) = (v433, v432);
												break 'b52;
											} else {
												(v436, v437) = (v418, v417);
												break 'b52;
											}
										}
										v438 = bic_r(v419, v436);
										v439 = any(&v438);
										if v439 {
											v441 = lda_u32(v423, v438);
											sta_u32(v423, v438, sub_r(v441, splat(1u32 as u32)));
											v444 = lda_u32(v412, v438);
											ie0184819e1b0c616(cx, fp.wrapping_add(1536), v438[0], v438[1], a0[0], a0[1], a0[2], a0[3], v444[0], v444[1]);
											(v177, v178) = (v436, v437);
											break 'b17;
										} else {
											(v177, v178) = (v436, v437);
											break 'b17;
										}
									} else {
										(v177, v178) = (v418, v417);
										break 'b17;
									}
								} else {
									(v177, v178) = (v183, v184);
									break 'b17;
								}
							}
						} else {
							(v177, v178) = (v49, v50);
							break 'b17;
						}
					}
					v179 = bic_r(v43, v177);
					v180 = any(&v179);
					if v180 {
						(v43, v44, v45) = (v179, v177, v178);
						continue 'l3;
					} else {
						v41 = v178;
						break 'b4;
					}
				}
			}
		} else {
			v39 = i39f4c8b7f3a1f98f(cx, fp.wrapping_add(0), v2[0], v2[1], v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `doc_of`, called.
pub(super) unsafe extern "C" fn i288cb12c7893724d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<4>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = ifb64803d849ff25c(cx, fp.wrapping_add(19456), v3[0], v3[1], a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(19456), v3[0], v3[1], a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = ifb64803d849ff25c(cx, fp.wrapping_add(19456), v3[0], v3[1], a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = ifb64803d849ff25c(cx, fp.wrapping_add(19456), v3[0], v3[1], a0, v26);
	v28 = fla((fp as u64).wrapping_add(7168), 184);
	v29 = (fp as u64).wrapping_add(7168);
	v30 = (fp as u64).wrapping_add(27136);
	i6130d4987383928b(cx, fp.wrapping_add(19456), v3[0], v3[1], v13, v14, v17, v19, v21, v24, v27, v29.wrapping_sub(v30));
	v33 = fla((fp as u64).wrapping_add(13312), 184);
	cpyb((fp as u64).wrapping_add(13312).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(7168), &v3, 184);
	return ;
}

/// `enc_for_reads`, called.
pub(super) unsafe extern "C" fn i28991b7c80668d97(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v22: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v35: u64;
	'b5: {
		v1 = k;
		v8 = (fp as u64).wrapping_add(3072);
		i1ed856e1af4fbd6f(cx, fp.wrapping_add(17408), v1[0], v1[1], a0, 32u32, v8);
		v10 = i34e18368437e55cc(cx, fp.wrapping_add(17408), v1[0], v1[1], v8);
		if ((v10 >= 2u64)) {
			if ((((a1 as u64)) <= v10)) {
				v17 = (fp as u64).wrapping_add(11264);
				v18 = (fp as u64).wrapping_add(30720);
				i69304ed566cc7ce1(cx, fp.wrapping_add(17408), v1[0], v1[1], v8, a1, v17.wrapping_sub(v18));
				v22 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v22 == 5u32)) {
					v34 = (fp as u64).wrapping_add(15360);
					v35 = a2.wrapping_add(v34);
					core::ptr::copy((v17 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
					return ;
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
	v26 = (fp as u64).wrapping_add(11264);
	v27 = (fp as u64).wrapping_add(30208);
	idc971186a84c3b67(cx, fp.wrapping_add(17408), v1[0], v1[1], v8, v26.wrapping_sub(v27));
	v30 = (fp as u64).wrapping_add(15360);
	v31 = a2.wrapping_add(v30);
	core::ptr::copy((v26 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	return ;
}

/// `row_before`, called.
pub(super) unsafe extern "C" fn i2944739c8a72e94f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(splat(v29 as u32), v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, splat64(((v29 as u64)) as u64)), v43);
							v52 = v51;
							v53 = ief75dd37d7f8eca2(cx, fp.wrapping_add(7168), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1]);
							v54 = ief75dd37d7f8eca2(cx, fp.wrapping_add(7168), v43[0], v43[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], v52[0], v52[1]);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v29.wrapping_add(1u32);
								(v28, v29, v30, v31) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = ib380bf1d4d8bdd1c(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1], v16, a3[0], a3[1]);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i295c02ac955b880b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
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
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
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
					v110 = { let c0: R<2> = add_r(v101, splat(40u32 as u32)); i01cb46412d3f191d(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, c0[0], c0[1], v108[0], v108[1], a3[0], a3[1]) };
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i19a1a1ee4ec9dbc9(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v31[0], v31[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe extern "C" fn i296004aae099bc73(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((v8 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn i297c9713b0e809bc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v34: R<2>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v172: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v221: R<2>;
	let mut v242: u32;
	let mut v213: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v244: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v250: bool;
	let mut v230: bool;
	let mut v231: R<2>;
	let mut v234: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u32;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v303: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v305: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: bool;
	let mut v290: u32;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v390: u32;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v392: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v295: u32;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v413: u32;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v444: u32;
	let mut v447: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v343: u64;
	let mut v344: u32;
	let mut v423: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v490: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v349: u32;
	let mut v350: bool;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v492: bool;
	let mut v665: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v639: u32;
	let mut v685: u32;
	let mut v688: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v1092: u64;
	let mut v1093: R<2>;
	let mut v1120: u64;
	let mut v1125: u64;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v753: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v512: u32;
	let mut v513: u32;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v755: bool;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v1084: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v538: bool;
	let mut v758: R<2>;
	let mut v759: u32;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v773: u32;
	let mut v778: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: u32;
	let mut v382: u32;
	let mut v631: u32;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v812: bool;
	let mut v595: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v607: u32;
	let mut v608: bool;
	let mut v611: R<2>;
	let mut v565: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<2>;
	let mut v821: u32;
	let mut v822: R<2>;
	let mut v628: R<2>;
	let mut v618: u64;
	let mut v622: u32;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v570: R<2>;
	let mut v1076: u32;
	let mut v823: bool;
	let mut v629: R<2>;
	let mut v575: R<2>;
	let mut v851: bool;
	let mut v825: R<2>;
	let mut v580: R<2>;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v826: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v840: u64;
	let mut v841: u32;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v847: u32;
	let mut v849: R<2>;
	let mut v585: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v905: bool;
	let mut v908: R<2>;
	let mut v910: R<2>;
	let mut v915: bool;
	let mut v871: u32;
	let mut v878: R<2>;
	let mut v1042: R<2>;
	let mut v917: u64;
	let mut v919: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: bool;
	let mut v930: R<2>;
	let mut v875: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v1030: R<2>;
	let mut v1031: u32;
	let mut v947: R<2>;
	let mut v937: u64;
	let mut v941: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v882: u32;
	let mut v1032: R<2>;
	let mut v1035: R<2>;
	let mut v1040: R<2>;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v959: R<2>;
	let mut v1050: u32;
	let mut v960: bool;
	let mut v1058: R<2>;
	let mut v1060: R<4>;
	let mut v1061: R<2>;
	let mut v1071: bool;
	let mut v965: R<2>;
	let mut v967: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	v34 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(66560);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(49664), v34[0], v34[1], v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v34) & 7] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = i21caf6f2fed31640(cx, fp.wrapping_add(49664), v34[0], v34[1], a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i7ae4700ab417ae6a(cx, fp.wrapping_add(49664), v34[0], v34[1], v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v96) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v125 = v124.wrapping_add(360u64);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v34, v146);
			v148 = bic_r(v34, v147);
			v149 = any(&v148);
			if v149 {
				'b14: {
					v151 = (fp as u64).wrapping_add(26880);
					v152 = (fp as u64).wrapping_add(64512);
					icf5939ff06101305(cx, fp.wrapping_add(49664), v148[0], v148[1], v98, v116, v151.wrapping_sub(v152));
					v155 = fla((fp as u64).wrapping_add(26880), 216);
					v156 = (l64(v155)[first(&v148) & 7] as u64);
					core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 216);
					v159 = (((v151.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v161 = (((v113.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v162 = ifb64803d849ff25c(cx, fp.wrapping_add(49664), v148[0], v148[1], v98, v161);
					v163 = id5e0ce1f36411396(cx, fp.wrapping_add(49664), v148[0], v148[1], v98, v116);
					v165 = (((v162.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v166 = v162.wrapping_add(536u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					if v149 {
						if ((0u32 < v163)) {
							v170 = 0u32;
							'l15: loop {
								'b25: {
									v172 = 2560u32.wrapping_add(24u32.wrapping_mul(v170));
									v175 = (((v162.wrapping_add(((v172 as u64))) as u64)) as *const u32).read_unaligned();
									v179 = (((v162.wrapping_add(((v172.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v183 = (((v162.wrapping_add(((v172.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v183 == 0u32)) {
										if ((v179 > 0u32)) {
											v213 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v175)) as u64))) as u64)) as *const u32).read_unaligned();
											v217 = (((v162.wrapping_add(((v213.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v218 = (v217 != 0u32);
											if v218 {
												v230 = ie743a79a1ae80d14(cx, fp.wrapping_add(49664), v148[0], v148[1], v162, v213);
												v231 = bsl_r(v148, splat(if v230 { u32::MAX } else { 0 }), splat(if v218 { u32::MAX } else { 0 }));
												v221 = v231;
												break 'b25;
											} else {
												v221 = splat(if v218 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v221 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v224 = v162.wrapping_add(((v172.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v148, v225);
								(((v224 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[last(&v148)] as u32));
								if v149 {
									v234 = v170.wrapping_add(1u32);
									if v149 {
										if ((v234 < v163)) {
											v170 = v234;
											continue 'l15;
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
				}
				'b22: {
					v186 = v162.wrapping_add(524u64);
					v187 = (((v186 as u64)) as *const u32).read_unaligned();
					v188 = v187.wrapping_add(7u32);
					v191 = ((v188 & ((!7u32)))).wrapping_add(0u32);
					v192 = (fp as u64).wrapping_add(39168);
					v193 = (fp as u64).wrapping_add(52736);
					if21be5ba3a4de538(cx, fp.wrapping_add(49664), v148[0], v148[1], v162, v163, v165, v191, v192.wrapping_sub(v193));
					v196 = fla((fp as u64).wrapping_add(39168), 24);
					v197 = (l64(v196)[first(&v148) & 7] as u64);
					core::ptr::copy((v197 as u64) as *const u8, (v192 as u64) as *mut u8, 24);
					ia0d64db89cf22606(cx, fp.wrapping_add(49664), v148[0], v148[1], v192);
					if v149 {
						if ((0u32 < v163)) {
							v242 = 0u32;
							'l26: loop {
								'b40: {
									v244 = 2560u32.wrapping_add(24u32.wrapping_mul(v242));
									v247 = v162.wrapping_add(((v244.wrapping_add(8u32) as u64)));
									v248 = (((v247 as u64)) as *const u32).read_unaligned();
									v250 = (((v248 & 1u32)) != 0u32);
									if v250 {
										v260 = v162.wrapping_add(((v244 as u64)));
										v261 = (((v260 as u64)) as *const u32).read_unaligned();
										v266 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
										v270 = (((v162.wrapping_add(((v266.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v271 = (((v260 as u64)) as *const u32).read_unaligned();
										v276 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v271)) as u64))) as u64)) as *const u32).read_unaligned();
										v280 = (((v162.wrapping_add(((v276.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v281 = ie722624b134eb4dd(cx, fp.wrapping_add(49664), v148[0], v148[1], v192, v270, v280, true);
										v282 = bsl_r(v148, v281, splat(if v250 { u32::MAX } else { 0 }));
										v285 = v282;
										break 'b40;
									} else {
										v285 = splat(if v250 { u32::MAX } else { 0 });
										break 'b40;
									}
								}
								'b53: {
									v286 = v285;
									v287 = and_r(v148, v286);
									v288 = any(&v287);
									if v288 {
										v290 = (((v247 as u64)) as *const u32).read_unaligned();
										(((v247 as u64)) as *mut u32).write_unaligned(((v290 | 2u32)));
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v149 {
									v295 = v242.wrapping_add(1u32);
									if v149 {
										if ((v295 < v163)) {
											v242 = v295;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v149 {
						if ((0u32 < v163)) {
							v303 = 0u32;
							'l41: loop {
								'b54: {
									v305 = 2560u32.wrapping_add(24u32.wrapping_mul(v303));
									v308 = v162.wrapping_add(((v305.wrapping_add(12u32) as u64)));
									v309 = (((v308 as u64)) as *const u32).read_unaligned();
									v310 = (v309 == 0u32);
									if v310 {
										v322 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v324 = bsl_r(v148, splat(if ((v322 > 0u32)) { u32::MAX } else { 0 }), splat(if v310 { u32::MAX } else { 0 }));
										v327 = v324;
										break 'b54;
									} else {
										v327 = splat(if v310 { u32::MAX } else { 0 });
										break 'b54;
									}
								}
								'b69: {
									v328 = v327;
									v329 = and_r(v148, v328);
									v330 = any(&v329);
									if v330 {
										v332 = ib877f28c07c262b6(cx, fp.wrapping_add(49664), v329[0], v329[1], v192, v303);
										v333 = bsl_r(v329, v332, v327);
										v336 = v333;
										break 'b69;
									} else {
										v336 = v327;
										break 'b69;
									}
								}
								'b86: {
									v337 = v336;
									v338 = and_r(v148, v337);
									v339 = any(&v338);
									if v339 {
										v343 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										(((v343 as u64)) as *mut u32).write_unaligned(((v344 | 8u32)));
										break 'b86;
									} else {
										break 'b86;
									}
								}
								'b106: {
									v349 = (((v308 as u64)) as *const u32).read_unaligned();
									v350 = (v349 == 0u32);
									if v350 {
										v355 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v357 = bsl_r(v148, splat(if ((v355 > 0u32)) { u32::MAX } else { 0 }), splat(if v350 { u32::MAX } else { 0 }));
										v360 = v357;
										break 'b106;
									} else {
										v360 = splat(if v350 { u32::MAX } else { 0 });
										break 'b106;
									}
								}
								'b124: {
									v361 = v360;
									v362 = and_r(v148, v361);
									v363 = any(&v362);
									if v363 {
										v365 = i4c528f7585e9e51e(cx, fp.wrapping_add(49664), v362[0], v362[1], v192, v303);
										v366 = bsl_r(v362, v365, v360);
										v369 = v366;
										break 'b124;
									} else {
										v369 = v360;
										break 'b124;
									}
								}
								'b142: {
									v370 = v369;
									v371 = and_r(v148, v370);
									v372 = any(&v371);
									if v372 {
										v376 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v377 = (((v376 as u64)) as *const u32).read_unaligned();
										(((v376 as u64)) as *mut u32).write_unaligned(((v377 | 16u32)));
										break 'b142;
									} else {
										break 'b142;
									}
								}
								if v149 {
									v382 = v303.wrapping_add(1u32);
									if v149 {
										if ((v382 < v163)) {
											v303 = v382;
											continue 'l41;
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
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b52: {
					if v149 {
						if ((0u32 < v163)) {
							v390 = 0u32;
							'l55: loop {
								'b70: {
									v392 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v395 = v162.wrapping_add(((v392.wrapping_add(8u32) as u64)));
									v396 = (((v395 as u64)) as *const u32).read_unaligned();
									if ((((v396 & 8u32)) != 0u32)) {
										(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b70;
									} else {
										v413 = (((v395 as u64)) as *const u32).read_unaligned();
										if ((((v413 & 16u32)) != 0u32)) {
											(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b70;
										} else {
											break 'b70;
										}
									}
								}
								if v149 {
									v423 = v390.wrapping_add(1u32);
									if v149 {
										if ((v423 < v163)) {
											v390 = v423;
											continue 'l55;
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
						} else {
							break 'b52;
						}
					} else {
						break 'b52;
					}
				}
				'b66: {
					ia0d64db89cf22606(cx, fp.wrapping_add(49664), v148[0], v148[1], v192);
					if v149 {
						if ((0u32 < v163)) {
							(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l73: loop {
								'b89: {
									v444 = 2560u32.wrapping_add(24u32.wrapping_mul(v432));
									v447 = (((base_on(&v431, (v162.wrapping_add(((v444 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v451 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v455 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v455 != 0u32)) {
										(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
										break 'b89;
									} else {
										v490 = any(&v431);
										if v490 {
											v492 = ia1332f6b9a4053bf(cx, fp.wrapping_add(49664), v431[0], v431[1], v192, v432);
											if v490 {
												if ((0u32 < v451)) {
													(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v431, 0u32, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													'l119: loop {
														'b143: {
															'b137: {
																v512 = (((base_on(&v495, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v447.wrapping_add(v496))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v513 = if436c06092e23b54(cx, fp.wrapping_add(49664), v495[0], v495[1], v162, v512);
																if v492 {
																	if ((v513 == 3u32)) {
																		(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																		break 'b143;
																	} else {
																		break 'b137;
																	}
																} else {
																	break 'b137;
																}
															}
															v538 = any(&v495);
															if v538 {
																'b161: {
																	if ((v513 == 0u32)) {
																		v544 = bsl_r(v495, add_r(v497, splat(1u32 as u32)), v497);
																		(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v544, v498, v499, v500, v501, v502, v503, v504, v505);
																		break 'b161;
																	} else {
																		if ((v513 == 1u32)) {
																			v560 = bsl_r(v495, add_r(v498, splat(1u32 as u32)), v498);
																			(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v560, v499, v500, v501, v502, v503, v504, v505);
																			break 'b161;
																		} else {
																			if ((v513 == 2u32)) {
																				v565 = bsl_r(v495, add_r(v499, splat(1u32 as u32)), v499);
																				(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v565, v500, v501, v502, v503, v504, v505);
																				break 'b161;
																			} else {
																				if ((v513 == 3u32)) {
																					v570 = bsl_r(v495, add_r(v500, splat(1u32 as u32)), v500);
																					(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v570, v501, v502, v503, v504, v505);
																					break 'b161;
																				} else {
																					if ((v513 == 4u32)) {
																						v575 = bsl_r(v495, add_r(v501, splat(1u32 as u32)), v501);
																						(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v575, v502, v503, v504, v505);
																						break 'b161;
																					} else {
																						if ((v513 == 5u32)) {
																							v580 = bsl_r(v495, add_r(v502, splat(1u32 as u32)), v502);
																							(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v580, v503, v504, v505);
																							break 'b161;
																						} else {
																							if ((v513 == 6u32)) {
																								v585 = bsl_r(v495, add_r(v503, splat(1u32 as u32)), v503);
																								(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v585, v504, v505);
																								break 'b161;
																							} else {
																								if ((v513 == 7u32)) {
																									v590 = bsl_r(v495, add_r(v504, splat(1u32 as u32)), v504);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v590, v505);
																									break 'b161;
																								} else {
																									v593 = bsl_r(v495, add_r(v505, splat(1u32 as u32)), v505);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v504, v593);
																									break 'b161;
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b180: {
																	v557 = (v513 == 2u32);
																	if v557 {
																		'b186: {
																			v595 = (fp as u64).wrapping_add(49664);
																			core::ptr::copy((v192 as u64) as *const u8, (v595 as u64) as *mut u8, 24);
																			v597 = v512.wrapping_add(48u32);
																			v598 = (((v595 as u64)) as *const u64).read_unaligned();
																			v602 = (((v598.wrapping_add(((v597.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v603 = (((v595 as u64)) as *const u64).read_unaligned();
																			v607 = (((v603.wrapping_add(((v512.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v608 = (v602 == v607);
																			if v608 {
																				v628 = splat(if v608 { u32::MAX } else { 0 });
																				break 'b186;
																			} else {
																				v618 = (((v595 as u64)) as *const u64).read_unaligned();
																				v622 = (((v618.wrapping_add(((v597.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v625 = ie722624b134eb4dd(cx, fp.wrapping_add(52224), v495[0], v495[1], v595, v602, v607, ((((v622 & 255u32)) == 255u32)));
																				v626 = bsl_r(v495, v625, splat(if v608 { u32::MAX } else { 0 }));
																				v628 = v626;
																				break 'b186;
																			}
																		}
																		v629 = bsl_r(v495, v628, splat(if v557 { u32::MAX } else { 0 }));
																		v611 = v629;
																		break 'b180;
																	} else {
																		v611 = splat(if v557 { u32::MAX } else { 0 });
																		break 'b180;
																	}
																}
																v612 = v611;
																v613 = and_r(v495, v612);
																v615 = bsl_r(v613, add_r(v506, splat(1u32 as u32)), v506);
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v548, v549, v550, v551, v552, v553, v554, v555, v556, v615);
																break 'b143;
															} else {
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																break 'b143;
															}
														}
														v530 = bic_r(v495, v147);
														v531 = any(&v530);
														if v531 {
															v631 = v496.wrapping_add(1u32);
															if v531 {
																if ((v631 < v451)) {
																	(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v530, v631, v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	continue 'l119;
																} else {
																	(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	break 'b89;
																}
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																break 'b89;
															}
														} else {
															(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
															break 'b89;
														}
													}
												} else {
													(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													break 'b89;
												}
											} else {
												(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
												break 'b89;
											}
										} else {
											(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											break 'b89;
										}
									}
								}
								v486 = bic_r(v431, v147);
								v487 = any(&v486);
								if v487 {
									v639 = v432.wrapping_add(1u32);
									if v487 {
										if ((v639 < v163)) {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v486, v639, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485);
											continue 'l73;
										} else {
											(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
											break 'b66;
										}
									} else {
										(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
										break 'b66;
									}
								} else {
									(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
									break 'b66;
								}
							}
						} else {
							(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b66;
						}
					} else {
						(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b66;
					}
				}
				v468 = bic_r(v148, v147);
				v469 = any(&v468);
				if v469 {
					'b94: {
						v648 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v458));
						v650 = add_r(v648, mul_r(splat(4u32 as u32), v459));
						v652 = add_r(v650, mul_r(splat(4u32 as u32), v460));
						v654 = add_r(v652, mul_r(splat(4u32 as u32), v461));
						v656 = add_r(v654, mul_r(splat(4u32 as u32), v462));
						v658 = add_r(v656, mul_r(splat(4u32 as u32), v463));
						v660 = add_r(v658, mul_r(splat(4u32 as u32), v464));
						v662 = add_r(v660, mul_r(splat(4u32 as u32), v465));
						if v469 {
							if ((0u32 < v163)) {
								(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v468, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v466, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l103: loop {
									'b120: {
										v685 = 2560u32.wrapping_add(24u32.wrapping_mul(v666));
										v688 = (((base_on(&v665, (v162.wrapping_add(((v685 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v692 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v696 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v696 != 0u32)) {
											v735 = bsl_r(v665, add_r(v667, splat(1u32 as u32)), v667);
											v736 = i0540529eedcabecc(cx, fp.wrapping_add(49664), v665[0], v665[1], v98, v159, v666, 0u32);
											v737 = lo::<2, 4>(v736);
											v738 = i0540529eedcabecc(cx, fp.wrapping_add(49664), v665[0], v665[1], v98, v159, v666, 1u32);
											v739 = lo::<2, 4>(v738);
											v740 = ceq_r(v668, splat(0u32 as u32));
											v742 = orr_r(v740, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v737.0[r]), vreinterpretq_s32_u32(v669.0[r])); r += 1; } R(_o) }));
											v743 = ceq_r(v737, v669);
											v747 = orr_r(v742, and_r(v743, clt_r(v739, v670)));
											v748 = and_r(v665, v747);
											v749 = bsl_r(v748, v737, v669);
											v750 = bsl_r(v748, v739, v670);
											v751 = bsl_r(v748, splat(v696 as u32), v668);
											(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v735, v751, v749, v750, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
											break 'b120;
										} else {
											v753 = any(&v665);
											if v753 {
												v755 = ia1332f6b9a4053bf(cx, fp.wrapping_add(49664), v665[0], v665[1], v192, v666);
												if v753 {
													if ((0u32 < v692)) {
														(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v665, 0u32, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														'l148: loop {
															'b175: {
																'b166: {
																	v773 = v688.wrapping_add(v759);
																	v778 = (((base_on(&v758, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v773)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v782 = (((base_on(&v758, (v162.wrapping_add(((v778.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v783 = v778.wrapping_add(48u32);
																	v784 = if436c06092e23b54(cx, fp.wrapping_add(49664), v758[0], v758[1], v162, v778);
																	if v755 {
																		if ((v784 == 3u32)) {
																			(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																			break 'b175;
																		} else {
																			break 'b166;
																		}
																	} else {
																		break 'b166;
																	}
																}
																v812 = any(&v758);
																if v812 {
																	v815 = (v778.wrapping_add(8u32) as u64);
																	v817 = (((v162.wrapping_add(v815) as u64)) as *const u32).read_unaligned();
																	(v820, v821, v822) = (v758, 0u32, splat(4294967295u32 as u32));
																	'l185: loop {
																		'b199: {
																			v823 = any(&v820);
																			if v823 {
																				'b202: {
																					v851 = (v821 < 8u32);
																					if v851 {
																						v855 = bsl_r(v820, ceq_r(v822, splat(4294967295u32 as u32)), splat(if v851 { u32::MAX } else { 0 }));
																						v858 = v855;
																						break 'b202;
																					} else {
																						v858 = splat(if v851 { u32::MAX } else { 0 });
																						break 'b202;
																					}
																				}
																				v859 = v858;
																				v860 = and_r(v820, v859);
																				v861 = any(&v860);
																				if v861 {
																					'b220: {
																						if ((v817 != 0u32)) {
																							v871 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v821))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v871 == v817)) {
																								v875 = bsl_r(v860, splat(v821 as u32), v822);
																								v878 = v875;
																								break 'b220;
																							} else {
																								v878 = v822;
																								break 'b220;
																							}
																						} else {
																							v878 = v822;
																							break 'b220;
																						}
																					}
																					v879 = bic_r(v860, v147);
																					v880 = any(&v879);
																					if v880 {
																						v882 = v821.wrapping_add(1u32);
																						(v820, v821, v822) = (v879, v882, v878);
																						continue 'l185;
																					} else {
																						v825 = v878;
																						break 'b199;
																					}
																				} else {
																					v825 = v822;
																					break 'b199;
																				}
																			} else {
																				v825 = v822;
																				break 'b199;
																			}
																		}
																		'b209: {
																			v826 = bic_r(v758, v147);
																			if any(&v826) { (((v162.wrapping_add(((v778.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v825)[last(&v826)] as u32)); }
																			v831 = ceq_r(v825, splat(4294967295u32 as u32));
																			v832 = (v784 == 0u32);
																			v834 = and_r(v831, splat(if v832 { u32::MAX } else { 0 }));
																			v835 = and_r(v826, v834);
																			v837 = bsl_r(v835, add_r(v760, splat(1u32 as u32)), v760);
																			v840 = v162.wrapping_add(((v778.wrapping_add(28u32) as u64)));
																			v841 = (((base_on(&v826, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v843 = cgt_r(splat(v841 as u32), v761);
																			v844 = and_r(v826, v843);
																			v845 = (((base_on(&v844, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v846 = bsl_r(v844, splat(v845 as u32), v761);
																			v847 = i845122a0d6174191(cx, fp.wrapping_add(49664), v826[0], v826[1], v162, v778);
																			v849 = bsl_r(v826, add_r(v762, splat(v847 as u32)), v762);
																			if v832 {
																				v886 = bsl_r(v826, add_r(v763, splat(1u32 as u32)), v763);
																				v888 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v763));
																				{ let i = words2(v888); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v886, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																				break 'b209;
																			} else {
																				if ((v784 == 1u32)) {
																					v908 = bsl_r(v826, add_r(v764, splat(1u32 as u32)), v764);
																					v910 = add_r(v648, mul_r(splat(4u32 as u32), v764));
																					{ let i = words2(v910); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v908, v765, v766, v767, v768, v769, v770, v771, v772);
																					break 'b209;
																				} else {
																					'b226: {
																						v915 = (v784 == 2u32);
																						if v915 {
																							'b232: {
																								v917 = (fp as u64).wrapping_add(49664);
																								if any(&v826) { core::ptr::copy((v192 as u64) as *const u8, (v917 as u64) as *mut u8, 24); }
																								v919 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v923 = (((base_on(&v826, (v919.wrapping_add(((v783.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v924 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v926 = (((base_on(&v826, (v924.wrapping_add(v815) as u64)) as u64)) as *const u32).read_unaligned();
																								v927 = (v923 == v926);
																								if v927 {
																									v947 = splat(if v927 { u32::MAX } else { 0 });
																									break 'b232;
																								} else {
																									v937 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																									v941 = (((base_on(&v826, (v937.wrapping_add(((v783.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v944 = ie722624b134eb4dd(cx, fp.wrapping_add(52224), v826[0], v826[1], v917, v923, v926, ((((v941 & 255u32)) == 255u32)));
																									v945 = bsl_r(v826, v944, splat(if v927 { u32::MAX } else { 0 }));
																									v947 = v945;
																									break 'b232;
																								}
																							}
																							v948 = bsl_r(v826, v947, splat(if v915 { u32::MAX } else { 0 }));
																							v930 = v948;
																							break 'b226;
																						} else {
																							v930 = splat(if v915 { u32::MAX } else { 0 });
																							break 'b226;
																						}
																					}
																					'b240: {
																						v931 = v930;
																						v932 = and_r(v826, v931);
																						v933 = bic_r(v826, v931);
																						v934 = any(&v932);
																						if v934 {
																							v951 = bsl_r(v932, add_r(v765, splat(1u32 as u32)), v765);
																							v953 = add_r(v650, mul_r(splat(4u32 as u32), v765));
																							{ let i = words2(v953); stj_u32(v932, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v959 = v951;
																							break 'b240;
																						} else {
																							v959 = v765;
																							break 'b240;
																						}
																					}
																					v960 = any(&v933);
																					if v960 {
																						if v915 {
																							v965 = bsl_r(v933, add_r(v766, splat(1u32 as u32)), v766);
																							v967 = add_r(v650, mul_r(splat(4u32 as u32), v766));
																							{ let i = words2(v967); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v965, v767, v768, v769, v770, v771, v772);
																							break 'b209;
																						} else {
																							if ((v784 == 3u32)) {
																								v975 = bsl_r(v933, add_r(v767, splat(1u32 as u32)), v767);
																								v977 = add_r(v652, mul_r(splat(4u32 as u32), v767));
																								{ let i = words2(v977); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v975, v768, v769, v770, v771, v772);
																								break 'b209;
																							} else {
																								if ((v784 == 4u32)) {
																									v985 = bsl_r(v933, add_r(v768, splat(1u32 as u32)), v768);
																									v987 = add_r(v654, mul_r(splat(4u32 as u32), v768));
																									{ let i = words2(v987); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v985, v769, v770, v771, v772);
																									break 'b209;
																								} else {
																									if ((v784 == 5u32)) {
																										v995 = bsl_r(v933, add_r(v769, splat(1u32 as u32)), v769);
																										v997 = add_r(v656, mul_r(splat(4u32 as u32), v769));
																										{ let i = words2(v997); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v995, v770, v771, v772);
																										break 'b209;
																									} else {
																										if ((v784 == 6u32)) {
																											v1005 = bsl_r(v933, add_r(v770, splat(1u32 as u32)), v770);
																											v1007 = add_r(v658, mul_r(splat(4u32 as u32), v770));
																											{ let i = words2(v1007); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v1005, v771, v772);
																											break 'b209;
																										} else {
																											if ((v784 == 7u32)) {
																												v1015 = bsl_r(v933, add_r(v771, splat(1u32 as u32)), v771);
																												v1017 = add_r(v660, mul_r(splat(4u32 as u32), v771));
																												{ let i = words2(v1017); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v1015, v772);
																												break 'b209;
																											} else {
																												v1023 = bsl_r(v933, add_r(v772, splat(1u32 as u32)), v772);
																												v1025 = add_r(v662, mul_r(splat(4u32 as u32), v772));
																												{ let i = words2(v1025); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v1023);
																												break 'b209;
																											}
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v772);
																						break 'b209;
																					}
																				}
																			}
																		}
																		'b223: {
																			v905 = any(&v826);
																			if v905 {
																				if ((0u32 < v782)) {
																					(v1030, v1031) = (splat(v783 as u32), 0u32);
																					'l229: loop {
																						v1032 = add_r(v1030, splat(8u32 as u32));
																						v1035 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v826, v1032), 1);
																						v1040 = bsl_r(v826, add_r(v1030, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1035)))), v1030);
																						if v905 {
																							v1050 = v1031.wrapping_add(1u32);
																							if v905 {
																								if ((v1050 < v782)) {
																									(v1030, v1031) = (v1040, v1050);
																									continue 'l229;
																								} else {
																									v1042 = v1040;
																									break 'b223;
																								}
																							} else {
																								v1042 = v1040;
																								break 'b223;
																							}
																						} else {
																							v1042 = v1040;
																							break 'b223;
																						}
																					}
																				} else {
																					v1042 = splat(v783 as u32);
																					break 'b223;
																				}
																			} else {
																				v1042 = splat(v783 as u32);
																				break 'b223;
																			}
																		}
																		'b243: {
																			'b239: {
																				if ((v784 < 4u32)) {
																					if v755 {
																						break 'b243;
																					} else {
																						break 'b239;
																					}
																				} else {
																					break 'b239;
																				}
																			}
																			if ((v784 >= 4u32)) {
																				v1071 = i043bf9b0dd7d9011(cx, fp.wrapping_add(49664), v826[0], v826[1], v162, v778);
																				if v1071 {
																					break 'b243;
																				} else {
																					(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																					break 'b175;
																				}
																			} else {
																				(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																				break 'b175;
																			}
																		}
																		v1058 = add_r(v1042, splat(12u32 as u32));
																		v1060 = add64(splat64(v162 as u64), cat_w(v1058, R([vdupq_n_u32(0); 2])));
																		v1061 = ld_u32(base_on(&v826, 0u64.wrapping_add((v162 as u64))), ix_on(v826, v1058), 1);
																		{ let i = words2(v1058); stj_u32(v826, orr_r(v1061, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																		break 'b175;
																	}
																} else {
																	(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																	break 'b175;
																}
															}
															v804 = bic_r(v758, v147);
															v805 = any(&v804);
															if v805 {
																v1076 = v759.wrapping_add(1u32);
																if v805 {
																	if ((v1076 < v692)) {
																		(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v804, v1076, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		continue 'l148;
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		break 'b120;
																	}
																} else {
																	(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																	break 'b120;
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																break 'b120;
															}
														}
													} else {
														(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														break 'b120;
													}
												} else {
													(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
													break 'b120;
												}
											} else {
												(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
												break 'b120;
											}
										}
									}
									v731 = bic_r(v665, v147);
									v732 = any(&v731);
									if v732 {
										v1084 = v666.wrapping_add(1u32);
										if v732 {
											if ((v1084 < v163)) {
												(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v731, v1084, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730);
												continue 'l103;
											} else {
												(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
												break 'b94;
											}
										} else {
											(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
											break 'b94;
										}
									} else {
										(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
										break 'b94;
									}
								}
							} else {
								(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b94;
							}
						} else {
							(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b94;
						}
					}
					v706 = bic_r(v468, v147);
					v707 = any(&v706);
					if v707 {
						'b123: {
							v1092 = v162.wrapping_add(508u64);
							v1093 = i35873d17618abf43(cx, fp.wrapping_add(49664), v706[0], v706[1], v162, v163, true, v192);
							(((v1092 as u64)) as *mut u32).write_unaligned((words2(v1093)[last(&v706)] as u32));
							(((v162.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v699)[last(&v706)] as u32));
							(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v700)[last(&v706)] as u32));
							(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v458)[last(&v706)] as u32));
							(((v166 as u64)) as *mut u32).write_unaligned(v167);
							(((v162.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v459)[last(&v706)] as u32));
							(((v162.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v648)[last(&v706)] as u32));
							(((v162.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v460)[last(&v706)] as u32));
							(((v162.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v650)[last(&v706)] as u32));
							(((v162.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v461)[last(&v706)] as u32));
							(((v162.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v652)[last(&v706)] as u32));
							(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v701)[last(&v706)] as u32));
							(((v162.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v466)[last(&v706)] as u32));
							(((v162.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v702)[last(&v706)] as u32));
							v1120 = v162.wrapping_add(576u64);
							(((v1120 as u64)) as *mut u32).write_unaligned((words2(add_r(v462, v463))[last(&v706)] as u32));
							(((v162.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v654)[last(&v706)] as u32));
							v1125 = v162.wrapping_add(592u64);
							(((v1125 as u64)) as *mut u32).write_unaligned((words2(add_r(v464, v465))[last(&v706)] as u32));
							(((v162.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v658)[last(&v706)] as u32));
							(((v162.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned((words2(v467)[last(&v706)] as u32));
							(((v162.wrapping_add(604u64) as u64)) as *mut u32).write_unaligned((words2(v662)[last(&v706)] as u32));
							v1135 = cne_r(v703, splat(0u32 as u32));
							v1136 = and_r(v706, v1135);
							v1137 = any(&v1136);
							if v1137 {
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v703)[last(&v1136)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v704)[last(&v1136)] as i32));
								(((v162.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v705)[last(&v1136)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1148 = v124.wrapping_add(412u64);
						v1149 = (((v186 as u64)) as *const u32).read_unaligned();
						(((v1148 as u64)) as *mut u32).write_unaligned(v1149.wrapping_sub(320u32));
						v1153 = cne_r(v699, splat(0u32 as u32));
						v1154 = and_r(v706, v1153);
						v1155 = any(&v1154);
						if v1155 {
							(((v125 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v703))[last(&v1154)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn i2981b90a5f8a48c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v16 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v18 = ceq_r(v16, splat(17u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if28607b2cf76a841(cx, fp.wrapping_add(3072), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v27 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v19);
			v29 = clt_r(v22, v27);
			v30 = bic_r(v19, v29);
			v31 = bsl_r(v30, v27, v22);
			(v34, v35) = (v19, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat(v11 as u32));
			break 'b3;
		}
	}
	'b6: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			v39 = ibc6358218f7b3ee4(cx, fp.wrapping_add(3072), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v44 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v36);
			v46 = clt_r(v39, v44);
			v47 = bic_r(v36, v46);
			v49 = bsl_r(v36, bsl_r(v47, v44, v39), v35);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v35;
			break 'b6;
		}
	}
	return v52;
}

/// `ord_a1`, called.
pub(super) unsafe extern "C" fn i29a55562084e16d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `ix_entry`, called.
pub(super) unsafe extern "C" fn i29cf13b7318e6cb5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `ch_fn_entries`, called.
pub(super) unsafe extern "C" fn i29e4f18552079297(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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
	v13 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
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

/// `wave_join_write`'s chunk of every lane.
pub(super) unsafe fn i29e67893ba28083c(cx: Cx) {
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
	i545af44730748a61(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `phase_pscan`, called.
pub(super) unsafe extern "C" fn i2a26dd88bc564153(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v26: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v113: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v102: u32;
	v3 = k;
	v13 = 0u32;
	v17 = lda_u64(a0, v3);
	v19 = lda_u32_o(add64(v17, splat64(0u64 as u64)), v3);
	(v21, v22, v23) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v34 = clt_r(splat(v22 as u32), v19);
				v35 = and_r(v21, v34);
				v36 = any(&v35);
				if v36 {
					'b11: {
						v39 = add_r(splat(v22 as u32), a2);
						v41 = clt_r(v39, v19);
						v42 = and_r(v35, v41);
						v43 = bic_r(v35, v41);
						v44 = any(&v42);
						if v44 {
							v47 = lda_u64(a0, v42);
							v49 = lda_u32(add64(a0, splat64(52u64 as u64)), v42);
							v54 = lda_u32(add64(v47, cat_w(add_r(v49, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v42);
							v57 = v54;
							break 'b11;
						} else {
							v57 = splat(v13 as u32);
							break 'b11;
						}
					}
					'b16: {
						v58 = bsl_r(v43, splat(0u32 as u32), v57);
						v59 = (fp as u64).wrapping_add(4608);
						v60 = (fp as u64).wrapping_add(8704);
						i7f14204c8602f79f(cx, fp.wrapping_add(5632), v35[0], v35[1], v58[0], v58[1], a2[0], a2[1], a3, a4, v59.wrapping_sub(v60));
						if v44 {
							'b17: {
								v65 = cne_r(v58, splat(0u32 as u32));
								v66 = and_r(v42, v65);
								v67 = any(&v66);
								if v67 {
									v75 = lda_u64(a0, v66);
									v77 = lda_u32(add64(a0, splat64(56u64 as u64)), v66);
									v78 = fla((fp as u64).wrapping_add(4608), 8);
									v79 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v23, v79))), R([vdupq_n_u32(0); 2]))), v66, v39);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v88 = lda_u64(a0, v42);
							v90 = lda_u32(add64(a0, splat64(24u64 as u64)), v42);
							v94 = add64(v88, cat_w(add_r(v90, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2])));
							v95 = fla((fp as u64).wrapping_add(4608), 8);
							v96 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v94, v42, sub_r(add_r(add_r(v23, v96), v58), splat(1u32 as u32)));
							break 'b16;
						} else {
							break 'b16;
						}
					}
					v70 = fla((fp as u64).wrapping_add(4612), 8);
					v71 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v73 = bsl_r(v35, add_r(v23, v71), v23);
					if v36 {
						v102 = v22.wrapping_add(a3);
						(v21, v22, v23) = (v35, v102, v73);
						continue 'l1;
					} else {
						v26 = v73;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		v28 = cne_r(a2, splat(0u32 as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			v105 = lda_u64(a0, v30);
			v107 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
			sta_u32_o(add64(v105, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 2]))), v30, v19);
			v113 = lda_u64(a0, v30);
			sta_u32_o(add64(v113, splat64(20u64 as u64)), v30, v26);
			v117 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v118 = (v117 as u32);
			v119 = (words2(v26)[first(&v30) & 7] as u32);
			v120 = i17bc000bf1744d71(cx, fp.wrapping_add(5632), v30[0], v30[1], a1, a5, 1u32, v118, v119);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_again_inner`, called.
pub(super) unsafe extern "C" fn i2a3d6a23e26be1b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v95[0], v95[1], v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = id996edf2a66cee62(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i914a4b7d661d31a4(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v112[0], v112[1], v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

