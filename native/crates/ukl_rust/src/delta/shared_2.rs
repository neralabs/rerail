//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_next`, called.
#[inline(never)]
pub(super) unsafe fn i03682af15171aed7(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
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
	let mut v50: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v134: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v212: bool;
	let mut v429: R<2>;
	let mut v166: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v242: R<2>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v255: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v297: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v266: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v354: R<2>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v364: R<2>;
	let mut v370: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v415: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v23 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v23 as u32));
			'l3: loop {
				(v47, v48, v49) = (v43, v44, v45);
				'l5: loop {
					'b10: {
						v50 = any(&v47);
						if v50 {
							v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v57 = ceq_r(v56, splat(3u32 as u32));
							v58 = v57;
							v59 = and_r(v47, v58);
							v60 = add64(a0, splat64(328u64 as u64));
							v61 = lda_u32(v60, v59);
							v64 = and_r(v57, cne_r(v61, splat(0u32 as u32)));
							v65 = and_r(v47, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v60, v65);
									v70 = sub_r(v69, splat(1u32 as u32));
									v71 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u32(add64(v71, splat64(44u64 as u64)), v65);
									v74 = add_r(v73, v70);
									v75 = lda_u64(v71, v65);
									v77 = lda_u64(add64(a0, splat64(344u64 as u64)), v65);
									v83 = lda_u32(add64(v75, add64(v77, cat_w(mul_r(splat(4u32 as u32), v70), R([vdupq_n_u32(0); 2])))), v65);
									sta_u32(v60, v65, v83);
									v86 = lda_u32(add64(a0, splat64(304u64 as u64)), v65);
									v87 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v65, a0, v71, v74, v86);
									v88 = cne_r(v87, splat((0i64 as i32) as u32));
									v89 = v88;
									v90 = bic_r(v65, v89);
									v91 = any(&v90);
									if v91 {
										'b20: {
											v94 = fla((cx.fp as u64).wrapping_add(1792), 80);
											cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), l64(v71), &v90, 80);
											v96 = add64(a0, splat64(352u64 as u64));
											v97 = lda_u32(v96, v90);
											v98 = cne_r(v97, splat(4294967295u32 as u32));
											v99 = v98;
											v100 = and_r(v90, v99);
											v101 = any(&v100);
											if v101 {
												v111 = lda_u32(v96, v100);
												v112 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v100, v94, v74, v111);
												v114 = lda_u64(add64(a0, splat64(360u64 as u64)), v100);
												v116 = bsl_r(v100, ge64s(v112, v114), v98);
												v119 = v116;
												break 'b20;
											} else {
												v119 = v98;
												break 'b20;
											}
										}
										v120 = bsl_r(v90, v119, v88);
										v104 = v120;
										break 'b17;
									} else {
										v104 = v88;
										break 'b17;
									}
								}
								'b29: {
									v105 = v104;
									v106 = and_r(v65, v105);
									v107 = bic_r(v65, v106);
									v108 = bic_r(v107, v48);
									v109 = any(&v108);
									if v109 {
										'b35: {
											v123 = lda_u32(add64(a0, splat64(308u64 as u64)), v108);
											v125 = lda_u32(add64(a0, splat64(312u64 as u64)), v108);
											v126 = i904bd2c21bffdc53(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v108, a0, v123, v125, v71, v74);
											v127 = v126;
											v128 = and_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												'b40: {
													v137 = lda_u64(add64(v71, splat64(72u64 as u64)), v128);
													v139 = ne64(v137, splat64(0u64 as u64));
													v140 = and_r(v128, v139);
													v141 = any(&v140);
													if v141 {
														{ let a = l64(add64(v137, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b40;
													} else {
														break 'b40;
													}
												}
												v154 = bsl_r(v128, v74, v49);
												v155 = orr_r(v48, v128);
												(v144, v145) = (v155, v154);
												break 'b35;
											} else {
												(v144, v145) = (v48, v49);
												break 'b35;
											}
										}
										v146 = bic_r(v108, v106);
										v147 = bic_r(v146, v144);
										v148 = any(&v147);
										if v148 {
											v158 = lda_u64(add64(v71, splat64(72u64 as u64)), v147);
											v160 = ne64(v158, splat64(0u64 as u64));
											v161 = and_r(v147, v160);
											v162 = any(&v161);
											if v162 {
												{ let a = l64(add64(v158, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v161); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
												(v132, v133) = (v144, v145);
												break 'b29;
											} else {
												(v132, v133) = (v144, v145);
												break 'b29;
											}
										} else {
											(v132, v133) = (v144, v145);
											break 'b29;
										}
									} else {
										(v132, v133) = (v48, v49);
										break 'b29;
									}
								}
								v134 = bic_r(v65, v132);
								(v47, v48, v49) = (v134, v132, v133);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b19: {
						v52 = bic_r(v43, v48);
						v53 = any(&v52);
						if v53 {
							(v176, v177, v178) = (v52, v48, v49);
							'l18: loop {
								'b32: {
									v179 = any(&v176);
									if v179 {
										v184 = add64(a0, splat64(328u64 as u64));
										v185 = lda_u32(v184, v176);
										v186 = add64(a0, splat64(332u64 as u64));
										v187 = lda_u32(v186, v176);
										v189 = clt_r(v185, v187);
										v190 = and_r(v176, v189);
										v191 = any(&v190);
										if v191 {
											'b43: {
												v194 = add64(a0, splat64(320u64 as u64));
												v195 = lda_u32(v194, v190);
												v197 = ceq_r(v195, splat(1u32 as u32));
												v198 = and_r(v190, v197);
												v199 = bic_r(v190, v197);
												v200 = any(&v198);
												if v200 {
													v204 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
													v206 = lda_u32(add64(a0, splat64(324u64 as u64)), v198);
													v207 = lda_u32(v184, v198);
													v208 = i24d849eb74a6d362(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v198, v204, 0u32, v206, v207);
													v211 = v208;
													break 'b43;
												} else {
													v211 = splat(v23 as u32);
													break 'b43;
												}
											}
											'b52: {
												v212 = any(&v199);
												if v212 {
													'b53: {
														v214 = lda_u32(v194, v199);
														v216 = ceq_r(v214, splat(4u32 as u32));
														v217 = and_r(v199, v216);
														v218 = bic_r(v199, v216);
														v219 = any(&v217);
														if v219 {
															v242 = lda_u32(v184, v217);
															v244 = lda_u64(add64(a0, splat64(184u64 as u64)), v217);
															v246 = lda_u32(add64(a0, splat64(340u64 as u64)), v217);
															v251 = lda_u32(add64(v244, cat_w(add_r(v246, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v217);
															v254 = v251;
															break 'b53;
														} else {
															v254 = splat(v23 as u32);
															break 'b53;
														}
													}
													'b63: {
														v255 = any(&v218);
														if v255 {
															'b65: {
																v257 = lda_u32(v194, v218);
																v259 = ceq_r(v257, splat(5u32 as u32));
																v260 = and_r(v218, v259);
																v261 = bic_r(v218, v259);
																v262 = any(&v260);
																if v262 {
																	v268 = add64(a0, splat64(184u64 as u64));
																	v270 = lda_u32(add64(v268, splat64(44u64 as u64)), v260);
																	v272 = lda_u64(add64(v268, splat64(32u64 as u64)), v260);
																	v274 = lda_u32(add64(a0, splat64(340u64 as u64)), v260);
																	v276 = add64(v272, cat_w(v274, R([vdupq_n_u32(0); 2])));
																	v277 = lda_u32(v184, v260);
																	v278 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v260, v276, v277);
																	v280 = add_r(v270, (lo::<2, 4>(v278)));
																	v283 = v280;
																	break 'b65;
																} else {
																	v283 = splat(v23 as u32);
																	break 'b65;
																}
															}
															v284 = lda_u32(v184, v261);
															v286 = bsl_r(v218, bsl_r(v261, v284, v283), v254);
															v265 = v286;
															break 'b63;
														} else {
															v265 = v254;
															break 'b63;
														}
													}
													v266 = bsl_r(v199, v265, v211);
													v222 = v266;
													break 'b52;
												} else {
													v222 = v211;
													break 'b52;
												}
											}
											'b60: {
												v223 = lda_u32(v184, v190);
												sta_u32(v184, v190, add_r(v223, splat(1u32 as u32)));
												v226 = add64(a0, splat64(184u64 as u64));
												v228 = lda_u32(add64(v226, splat64(44u64 as u64)), v190);
												v229 = clt_r(v222, v228);
												v230 = v229;
												v231 = bic_r(v190, v230);
												v233 = lda_u32(add64(v226, splat64(48u64 as u64)), v231);
												v236 = orr_r(v229, cge_r(v222, v233));
												v237 = and_r(v190, v236);
												v238 = bic_r(v190, v237);
												v239 = bic_r(v238, v177);
												v240 = any(&v239);
												if v240 {
													'b64: {
														v288 = lda_u32(v194, v239);
														v289 = ceq_r(v288, splat(0u32 as u32));
														v290 = v289;
														v291 = and_r(v239, v290);
														v292 = any(&v291);
														if v292 {
															v300 = lda_u32(add64(a0, splat64(336u64 as u64)), v291);
															v301 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v291, a0, v226, v222, v300);
															v303 = bsl_r(v291, cne_r(v301, splat((0i64 as i32) as u32)), v289);
															v306 = v303;
															break 'b64;
														} else {
															v306 = v289;
															break 'b64;
														}
													}
													'b68: {
														v307 = v306;
														v308 = and_r(v239, v307);
														v309 = any(&v308);
														if v309 {
															v311 = lda_u32(v186, v308);
															sta_u32(v184, v308, v311);
															v313 = orr_r(v237, v308);
															v316 = v313;
															break 'b68;
														} else {
															v316 = v237;
															break 'b68;
														}
													}
													v317 = bic_r(v239, v316);
													v318 = bic_r(v317, v177);
													v319 = any(&v318);
													if v319 {
														'b75: {
															v322 = lda_u32(add64(a0, splat64(304u64 as u64)), v318);
															v323 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v318, a0, v226, v222, v322);
															v324 = cne_r(v323, splat((0i64 as i32) as u32));
															v325 = v324;
															v326 = bic_r(v318, v325);
															v327 = any(&v326);
															if v327 {
																'b76: {
																	v330 = fla((cx.fp as u64).wrapping_add(1792), 80);
																	cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), l64(v226), &v326, 80);
																	v332 = add64(a0, splat64(352u64 as u64));
																	v333 = lda_u32(v332, v326);
																	v334 = cne_r(v333, splat(4294967295u32 as u32));
																	v335 = v334;
																	v336 = and_r(v326, v335);
																	v337 = any(&v336);
																	if v337 {
																		v345 = lda_u32(v332, v336);
																		v346 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v336, v330, v222, v345);
																		v348 = lda_u64(add64(a0, splat64(360u64 as u64)), v336);
																		v350 = bsl_r(v336, ge64s(v346, v348), v334);
																		v353 = v350;
																		break 'b76;
																	} else {
																		v353 = v334;
																		break 'b76;
																	}
																}
																v354 = bsl_r(v326, v353, v324);
																v340 = v354;
																break 'b75;
															} else {
																v340 = v324;
																break 'b75;
															}
														}
														'b81: {
															v341 = v340;
															v342 = and_r(v318, v341);
															v343 = any(&v342);
															if v343 {
																'b82: {
																	v357 = lda_u64(add64(v226, splat64(72u64 as u64)), v342);
																	v359 = ne64(v357, splat64(0u64 as u64));
																	v360 = and_r(v342, v359);
																	v361 = any(&v360);
																	if v361 {
																		{ let a = l64(add64(v357, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v360); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																		break 'b82;
																	} else {
																		break 'b82;
																	}
																}
																v373 = orr_r(v316, v342);
																v364 = v373;
																break 'b81;
															} else {
																v364 = v316;
																break 'b81;
															}
														}
														v365 = bic_r(v318, v364);
														v366 = bic_r(v365, v177);
														v367 = any(&v366);
														if v367 {
															'b89: {
																v376 = lda_u32(add64(a0, splat64(308u64 as u64)), v366);
																v378 = lda_u32(add64(a0, splat64(312u64 as u64)), v366);
																v379 = i904bd2c21bffdc53(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v366, a0, v376, v378, v226, v222);
																v380 = v379;
																v381 = and_r(v366, v380);
																v382 = any(&v381);
																if v382 {
																	'b90: {
																		v386 = lda_u64(add64(v226, splat64(72u64 as u64)), v381);
																		v388 = ne64(v386, splat64(0u64 as u64));
																		v389 = and_r(v381, v388);
																		v390 = any(&v389);
																		if v390 {
																			{ let a = l64(add64(v386, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v389); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b90;
																		} else {
																			break 'b90;
																		}
																	}
																	v403 = bsl_r(v381, v222, v178);
																	v404 = orr_r(v177, v381);
																	(v393, v394) = (v404, v403);
																	break 'b89;
																} else {
																	(v393, v394) = (v177, v178);
																	break 'b89;
																}
															}
															v395 = bic_r(v366, v364);
															v396 = bic_r(v395, v393);
															v397 = any(&v396);
															if v397 {
																v407 = lda_u64(add64(v226, splat64(72u64 as u64)), v396);
																v409 = ne64(v407, splat64(0u64 as u64));
																v410 = and_r(v396, v409);
																v411 = any(&v410);
																if v411 {
																	{ let a = l64(add64(v407, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v410); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																	(v295, v296) = (v393, v394);
																	break 'b60;
																} else {
																	(v295, v296) = (v393, v394);
																	break 'b60;
																}
															} else {
																(v295, v296) = (v393, v394);
																break 'b60;
															}
														} else {
															(v295, v296) = (v177, v178);
															break 'b60;
														}
													} else {
														(v295, v296) = (v177, v178);
														break 'b60;
													}
												} else {
													(v295, v296) = (v177, v178);
													break 'b60;
												}
											}
											v297 = bic_r(v190, v295);
											(v176, v177, v178) = (v297, v295, v296);
											continue 'l18;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v181 = bic_r(v52, v177);
								v182 = any(&v181);
								if v182 {
									v418 = add64(a0, splat64(316u64 as u64));
									v419 = lda_u32(v418, v181);
									v421 = ceq_r(v419, splat(4294967295u32 as u32));
									v422 = and_r(v181, v421);
									v423 = bsl_r(v422, splat(4294967295u32 as u32), v178);
									v424 = orr_r(v177, v422);
									v425 = bic_r(v181, v424);
									v426 = any(&v425);
									if v426 {
										v429 = lda_u32(v418, v425);
										i9b259d056da9e3bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v425, a0, v429);
										(v171, v172) = (v424, v423);
										break 'b19;
									} else {
										(v171, v172) = (v424, v423);
										break 'b19;
									}
								} else {
									(v171, v172) = (v177, v178);
									break 'b19;
								}
							}
						} else {
							(v171, v172) = (v48, v49);
							break 'b19;
						}
					}
					v173 = bic_r(v43, v171);
					v174 = any(&v173);
					if v174 {
						(v43, v44, v45) = (v173, v171, v172);
						continue 'l3;
					} else {
						v41 = v172;
						break 'b4;
					}
				}
			}
		} else {
			v39 = i0dfc8e9ee79b6e85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `delta_start`, called.
pub(super) unsafe fn i03fe8f9aae28a9d1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = ic28d6a5481f05899(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn i04086903577342e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `wv_head_key`, called.
pub(super) unsafe fn i0415b29d63593471(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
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
	v18 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i592b86fdda64fc08(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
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

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe fn i04461b1eb67398af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>, a5: u64, a6: u32, a7: u32, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v100: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v178: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v172: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v279: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v426: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v312: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v403: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v440: bool;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v362: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v400: u32;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v1330: R<2>;
	let mut v1331: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v1335: R<2>;
	let mut v1341: R<2>;
	let mut v1347: R<2>;
	let mut v1353: R<2>;
	let mut v1359: R<2>;
	let mut v1365: R<2>;
	let mut v1371: R<2>;
	let mut v1377: R<2>;
	let mut v1381: R<2>;
	let mut v1383: R<2>;
	let mut v1384: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v1389: R<2>;
	let mut v1390: bool;
	let mut v468: R<2>;
	let mut v466: R<2>;
	let mut v461: R<4>;
	let mut v462: bool;
	let mut v1393: R<2>;
	let mut v1399: R<2>;
	let mut v1405: R<2>;
	let mut v1411: R<2>;
	let mut v1417: R<2>;
	let mut v1423: R<2>;
	let mut v1429: R<2>;
	let mut v1435: R<2>;
	let mut v1436: u32;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v1440: bool;
	let mut v474: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v1449: R<2>;
	let mut v1450: R<2>;
	let mut v1451: bool;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v480: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v1455: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1462: bool;
	let mut v1445: R<2>;
	let mut v1446: bool;
	let mut v489: u64;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v534: R<2>;
	let mut v535: u32;
	let mut v536: R<2>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v1465: R<4>;
	let mut v1466: R<4>;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1470: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: bool;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<2>;
	let mut v1559: R<2>;
	let mut v1563: R<2>;
	let mut v1565: R<2>;
	let mut v498: bool;
	let mut v501: R<2>;
	let mut v537: bool;
	let mut v714: R<4>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v1484: R<4>;
	let mut v1485: R<2>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1495: R<2>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1504: R<2>;
	let mut v1505: R<2>;
	let mut v1481: R<2>;
	let mut v1482: bool;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v539: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v1507: R<2>;
	let mut v1508: R<2>;
	let mut v1509: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<2>;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: bool;
	let mut v1554: u32;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v520: u32;
	let mut v521: bool;
	let mut v531: u32;
	let mut v556: u64;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v1522: R<2>;
	let mut v1524: R<2>;
	let mut v1530: R<2>;
	let mut v1536: R<2>;
	let mut v1538: R<4>;
	let mut v1539: R<4>;
	let mut v1544: R<2>;
	let mut v1546: R<4>;
	let mut v1547: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v567: u32;
	let mut v570: bool;
	let mut v747: R<2>;
	let mut v750: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: u32;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v1327: u32;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v772: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v592: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: bool;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v593: R<4>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v788: R<4>;
	let mut v790: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v607: u32;
	let mut v608: R<2>;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v609: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v852: R<2>;
	let mut v611: bool;
	let mut v825: R<4>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v840: u32;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v863: R<2>;
	let mut v864: u32;
	let mut v865: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v866: bool;
	let mut v626: u8;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v887: bool;
	let mut v868: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v637: R<4>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v869: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v958: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v638: R<4>;
	let mut v639: u64;
	let mut v643: R<2>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: bool;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v972: R<2>;
	let mut v1002: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v668: u32;
	let mut v669: bool;
	let mut v678: u32;
	let mut v903: u64;
	let mut v904: u32;
	let mut v906: bool;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: bool;
	let mut v992: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v984: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v909: u32;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v999: R<2>;
	let mut v993: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1080: R<2>;
	let mut v1083: R<2>;
	let mut v1019: R<2>;
	let mut v1025: R<2>;
	let mut v1027: R<4>;
	let mut v1032: R<2>;
	let mut v1038: R<2>;
	let mut v1040: R<4>;
	let mut v1042: R<2>;
	let mut v1048: R<2>;
	let mut v1050: R<4>;
	let mut v1051: R<4>;
	let mut v1056: R<2>;
	let mut v1058: R<4>;
	let mut v1063: R<2>;
	let mut v1182: R<2>;
	let mut v1183: u32;
	let mut v1184: R<2>;
	let mut v676: R<4>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v1000: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1185: bool;
	let mut v922: u32;
	let mut v1089: R<4>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: bool;
	let mut v1098: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: bool;
	let mut v1187: R<2>;
	let mut v1105: R<4>;
	let mut v1106: R<4>;
	let mut v1107: R<2>;
	let mut v1109: R<2>;
	let mut v1112: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v1209: R<4>;
	let mut v1211: R<2>;
	let mut v1212: R<4>;
	let mut v1213: R<4>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1217: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<4>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1226: bool;
	let mut v1190: R<2>;
	let mut v1197: R<2>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: bool;
	let mut v1164: R<2>;
	let mut v1167: R<2>;
	let mut v1229: R<4>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1240: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: bool;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1117: R<4>;
	let mut v1118: R<4>;
	let mut v1119: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: bool;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1291: R<2>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1294: bool;
	let mut v1250: R<2>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1263: R<2>;
	let mut v1269: R<2>;
	let mut v1271: R<4>;
	let mut v1272: R<4>;
	let mut v1277: R<2>;
	let mut v1279: R<4>;
	let mut v1280: R<4>;
	let mut v1285: R<2>;
	let mut v1286: bool;
	let mut v1128: R<2>;
	let mut v1131: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: bool;
	let mut v1298: R<2>;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1304: bool;
	let mut v1324: u32;
	let mut v1141: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1155: R<2>;
	let mut v1158: R<2>;
	let mut v1307: R<2>;
	let mut v1310: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1311: bool;
	let mut v1314: R<2>;
	let mut v1315: R<2>;
	let mut v1318: R<2>;
	let mut v1321: R<2>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = iac44db21dde5e404(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = i4d480f799d07f156(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = i47ea1d40516c4a2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words2(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							'b14: {
								v139 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v140 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
								v141 = bsl_w(v135, v140, v93);
								v142 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v143 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
								v144 = bsl_w(v135, v143, v94);
								v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
								v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v147 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
								v148 = i6753e0c10e1df71f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, splat64(a1 as u64), v147);
								v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
								v151 = and_r(v135, v150);
								v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
								v154 = (a3 > 0u32);
								if v154 {
									v158 = bsl_r(v151, ceq_r(v153, splat(a3 as u32)), splat(if v154 { u32::MAX } else { 0 }));
									v161 = v158;
									break 'b14;
								} else {
									v161 = splat(if v154 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v162 = v161;
							v163 = and_r(v151, v162);
							v164 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v165 = bsl_r(v163, v164, v97);
							v166 = bsl_r(v163, v98, v99);
							v168 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v169 = bic_r(v135, v68);
							v170 = any(&v169);
							if v170 {
								v172 = i36be244e1c77d776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v169, a0, v72, v73, v145, v141, v144);
								{ let i = words2(iota(0)); stj_u32(v169, v172, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v169, v141, v144, v145, v153, v165, v168, v166);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v166, v168, v165);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b15: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v106, ceq_r(splat(a3 as u32), add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i42e799a6fa7da395(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v69, (lo::<2, 4>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v117); stj_u32(v69, (lo::<2, 4>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = lo::<2, 4>(v74);
					{ let i = words2(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					if ((v64 == 4294967295u32)) {
						v178 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v70 {
							v225 = ied1cfa233c6d4684(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v227 = ceq_r(v225, splat(4294967295u32 as u32));
							v228 = bic_r(v69, v227);
							v229 = any(&v228);
							if v229 {
								v232 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v228, a0, v64, v225, 1u32);
								v234 = bsl_r(v228, (lo::<2, 4>(v232)), splat(4294967295u32 as u32));
								v178 = v234;
								break 'b15;
							} else {
								v178 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v178 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					{ let i = words2(v127); stj_u32(v69, v178, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v180); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(20u32 as u32));
					v186 = add64(splat64(a1 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
					v187 = v75;
					v188 = bic_r(v69, v187);
					v189 = v109;
					v190 = bic_r(v188, v189);
					{ let i = words2(v184); stj_u32(v69, bsl_r(v188, bsl_r(v190, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v194 = add_r(a4, splat(24u32 as u32));
					v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 2])));
					v197 = bic_r(v69, v189);
					{ let i = words2(v194); stj_u32(v69, add_r(v104, bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(28u32 as u32));
					v203 = add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v201); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v205); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v209); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v213); stj_u32(v69, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v217 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v217); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v222 = and_r(v69, v189);
					v223 = any(&v222);
					if v223 {
						v237 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v237); stj_u32(v222, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v241); stj_u32(v222, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v245); stj_u32(v222, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v249); stj_u32(v222, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v253); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v257); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v261 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v261); stj_u32(v222, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v274, v275, v276, v277, v278) = (v222, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v279 = any(&v274);
								if v279 {
									v288 = clt_r(splat(v275 as u32), v111);
									v289 = and_r(v274, v288);
									v290 = any(&v289);
									if v290 {
										'b42: {
											v294 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v72, v73, v110, v110, ((v275 as i64)));
											v296 = ceq_r(v294, splat(4294967295u32 as u32));
											v297 = and_r(v289, v296);
											v298 = bsl_r(v297, splat(8u32 as u32), v276);
											v299 = orr_r(v277, v297);
											v300 = bic_r(v289, v299);
											v301 = any(&v300);
											if v301 {
												'b48: {
													v304 = cat_w(v294, R([vdupq_n_u32(0); 2]));
													v305 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v306 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, splat64(a0 as u64), v72, v304, v305);
													v308 = 20u32.wrapping_add(4u32.wrapping_mul(v275));
													v309 = 4u32.wrapping_mul(v308);
													v310 = add_r(a4, splat(v309 as u32));
													v312 = add64(splat64(a1 as u64), cat_w(v310, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v310); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v315 = ceq_r(v306, splat(1u32 as u32));
													v316 = and_r(v300, v315);
													v317 = bic_r(v300, v315);
													v318 = any(&v316);
													if v318 {
														v327 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v328 = i5c04c2a5b4cbcde2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v316, a1, a4, v308, v327);
														v330 = cne_r(v328, splat(4294967295u32 as u32));
														v331 = and_r(v316, v330);
														v332 = bic_r(v316, v330);
														v333 = bsl_r(v331, splat(3u32 as u32), v306);
														v336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v328, splat(1u32 as u32))));
														v339 = ld_u32(base_on(&v331, 0u64.wrapping_add((a1 as u64))), ix_on(v331, v336), 1);
														v340 = bsl_r(v331, v339, splat(0u32 as u32));
														v341 = any(&v332);
														if v341 {
															v362 = bsl_r(v332, splat(((65024u32 | v275.wrapping_shl(16u32 as u32))) as u32), v340);
															(v344, v345) = (v333, v362);
															break 'b48;
														} else {
															(v344, v345) = (v333, v340);
															break 'b48;
														}
													} else {
														(v344, v345) = (v306, splat(0u32 as u32));
														break 'b48;
													}
												}
												v347 = ceq_r(v344, splat(6u32 as u32));
												v348 = and_r(v317, v347);
												v349 = bic_r(v317, v347);
												v350 = bsl_r(v348, splat(6u32 as u32), v298);
												v351 = orr_r(v299, v348);
												v353 = ceq_r(v344, splat(0u32 as u32));
												v354 = and_r(v349, v353);
												v355 = bsl_r(v354, splat(8u32 as u32), v350);
												v356 = orr_r(v351, v354);
												v357 = bic_r(v300, v356);
												v358 = any(&v357);
												if v358 {
													v365 = ceq_r(v344, splat(4u32 as u32));
													v368 = orr_r(v365, ceq_r(v344, splat(5u32 as u32)));
													v369 = and_r(v357, v368);
													v372 = bsl_r(v369, orr_r(v278, splat(1u32.wrapping_shl(v275 as u32) as u32)), v278);
													{ let i = words2(v310); stj_u32(v357, v344, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v375 = 4u32.wrapping_mul(v308.wrapping_add(1u32));
													v376 = add_r(a4, splat(v375 as u32));
													{ let i = words2(v376); stj_u32(v357, v345, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = 4u32.wrapping_mul(v308.wrapping_add(2u32));
													v382 = add_r(a4, splat(v381 as u32));
													v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 2])));
													v385 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v382); stj_u32(v357, (lo::<2, 4>(v385)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v389 = 4u32.wrapping_mul(v308.wrapping_add(3u32));
													v390 = add_r(a4, splat(v389 as u32));
													v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 2])));
													v393 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v390); stj_u32(v357, (lo::<2, 4>(shr64(v393, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v321, v322, v323) = (v356, v355, v372);
													break 'b42;
												} else {
													(v321, v322, v323) = (v356, v355, v278);
													break 'b42;
												}
											} else {
												(v321, v322, v323) = (v299, v298, v278);
												break 'b42;
											}
										}
										v324 = bic_r(v289, v321);
										v325 = any(&v324);
										if v325 {
											v400 = v275.wrapping_add(1u32);
											(v274, v275, v276, v277, v278) = (v324, v400, v322, v321, v323);
											continue 'l24;
										} else {
											(v281, v282, v283) = (v321, v323, v322);
											break 'b32;
										}
									} else {
										(v281, v282, v283) = (v277, v278, v276);
										break 'b32;
									}
								} else {
									(v281, v282, v283) = (v277, v278, v276);
									break 'b32;
								}
							}
							v284 = bic_r(v222, v281);
							v285 = any(&v284);
							if v285 {
								v403 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v403); stj_u32(v284, v282, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v410 = bsl_r(v284, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words2(iota(0)); stj_u32(v284, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v412 = bsl_r(v284, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v267, v268, v269, v270) = (v281, v410, v283, v412);
								break 'b25;
							} else {
								(v267, v268, v269, v270) = (v281, splat(12u32 as u32), v283, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v267, v268, v269, v270) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v271 = bic_r(v69, v267);
				v272 = any(&v271);
				if v272 {
					(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v271, 0u32, splat64(0u64 as u64), v268, v267, v269, splat(v37 as u32), splat(v37 as u32), v270);
					'l33: loop {
						'b45: {
							v426 = any(&v417);
							if v426 {
								v435 = clt_r(splat(v418 as u32), v104);
								v436 = and_r(v417, v435);
								v437 = any(&v436);
								if v437 {
									'b57: {
										v440 = (v418 == 0u32);
										if v440 {
											v444 = bsl_r(v436, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
											v447 = v444;
											break 'b57;
										} else {
											v447 = splat(if v440 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v448 = v447;
										v449 = and_r(v436, v448);
										v450 = bic_r(v436, v448);
										v451 = bsl_r(v449, v103, splat(4294967295u32 as u32));
										v452 = any(&v450);
										if v452 {
											'b68: {
												v454 = (v418 > 0u32);
												if v454 {
													v468 = splat(if v454 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v466 = bsl_r(v450, cne_r(v105, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
													v468 = v466;
													break 'b68;
												}
											}
											v469 = orr_r(v468, v109);
											(v471, v472, v473) = (v450, 0u32, v451);
											'l72: loop {
												'b85: {
													v474 = any(&v471);
													if v474 {
														v480 = clt_r(splat(v472 as u32), v104);
														v484 = and_r(and_r(v480, ceq_r(v473, splat(4294967295u32 as u32))), v469);
														v485 = and_r(v471, v484);
														v486 = any(&v485);
														if v486 {
															'b101: {
																v489 = (v472 as u64);
																v492 = eq64(and_r(shr64(v419, (v489 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v493 = v492;
																v494 = and_r(v485, v493);
																v495 = any(&v494);
																if v495 {
																	'b108: {
																		v498 = (a7 != 4294967295u32);
																		if v498 {
																			v509 = bsl_r(v494, splat(if ((v472 < 64u32)) { u32::MAX } else { 0 }), splat(if v498 { u32::MAX } else { 0 }));
																			v512 = v509;
																			break 'b108;
																		} else {
																			v512 = splat(if v498 { u32::MAX } else { 0 });
																			break 'b108;
																		}
																	}
																	'b127: {
																		v513 = v512;
																		v514 = and_r(v494, v513);
																		v515 = bic_r(v494, v513);
																		v520 = (((base_on(&v514, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v521 = any(&v515);
																		if v521 {
																			v523 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v515, a0, v72, v73, splat(v472 as u32));
																			v524 = bsl_r(v515, v523, splat(v520 as u32));
																			v527 = v524;
																			break 'b127;
																		} else {
																			v527 = splat(v520 as u32);
																			break 'b127;
																		}
																	}
																	v528 = i26d3767df5f8df22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a1, a4, v420, v72, v73, v527, v75, v109, v74);
																	v529 = bsl_r(v494, v528, v492);
																	v501 = v529;
																	break 'b101;
																} else {
																	v501 = v492;
																	break 'b101;
																}
															}
															v502 = v501;
															v503 = and_r(v485, v502);
															v504 = bsl_r(v503, splat(v472 as u32), v473);
															v505 = bic_r(v485, v421);
															v506 = any(&v505);
															if v506 {
																v531 = v472.wrapping_add(1u32);
																(v471, v472, v473) = (v505, v531, v504);
																continue 'l72;
															} else {
																v476 = v504;
																break 'b85;
															}
														} else {
															v476 = v473;
															break 'b85;
														}
													} else {
														v476 = v473;
														break 'b85;
													}
												}
												v477 = bic_r(v450, v421);
												v478 = cne_r(v476, splat(4294967295u32 as u32));
												(v534, v535, v536) = (v477, 0u32, v476);
												'l93: loop {
													'b113: {
														v537 = any(&v534);
														if v537 {
															v548 = clt_r(splat(v535 as u32), v104);
															v551 = and_r(v548, ceq_r(v536, splat(4294967295u32 as u32)));
															v552 = and_r(v534, v551);
															v553 = any(&v552);
															if v553 {
																v556 = (v535 as u64);
																v560 = eq64(and_r(shr64(v419, (v556 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v561 = and_r(v552, v560);
																v562 = bsl_r(v561, splat(v535 as u32), v536);
																v563 = bic_r(v552, v421);
																v564 = any(&v563);
																if v564 {
																	v567 = v535.wrapping_add(1u32);
																	(v534, v535, v536) = (v563, v567, v562);
																	continue 'l93;
																} else {
																	v539 = v562;
																	break 'b113;
																}
															} else {
																v539 = v536;
																break 'b113;
															}
														} else {
															v539 = v536;
															break 'b113;
														}
													}
													v541 = and_r(cne_r(v539, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v544 = and_r(v541, ceq_r(v478, R([vdupq_n_u32(0); 2])));
													v545 = and_r(v477, v544);
													v546 = any(&v545);
													if v546 {
														'b133: {
															v570 = (a7 != 4294967295u32);
															if v570 {
																v574 = bsl_r(v545, clt_r(v539, splat(64u32 as u32)), splat(if v570 { u32::MAX } else { 0 }));
																v577 = v574;
																break 'b133;
															} else {
																v577 = splat(if v570 { u32::MAX } else { 0 });
																break 'b133;
															}
														}
														'b139: {
															v578 = v577;
															v579 = and_r(v545, v578);
															v580 = bic_r(v545, v578);
															v582 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v539));
															v585 = ld_u32(base_on(&v579, 0u64.wrapping_add((a5 as u64))), ix_on(v579, v582), 1);
															v586 = any(&v580);
															if v586 {
																v588 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v580, a0, v72, v73, v539);
																v589 = bsl_r(v580, v588, v585);
																v592 = v589;
																break 'b139;
															} else {
																v592 = v585;
																break 'b139;
															}
														}
														v593 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v545, a0, v62, v592, 4u32);
														v594 = ne64(v593, splat64(v78 as u64));
														v596 = and_r(v594, ne64(v593, splat64(v81 as u64)));
														v599 = and_r(v596, ne64(v593, splat64(v84 as u64)));
														v600 = and_r(v545, v599);
														v601 = any(&v600);
														if v601 {
															v603 = bsl_r(v600, splat(4294967295u32 as u32), v539);
															(v606, v607, v608) = (v600, 0u32, v603);
															'l149: loop {
																v609 = any(&v606);
																if v609 {
																	'b167: {
																		v611 = (v607 < 64u32);
																		if v611 {
																			v615 = bsl_r(v606, ceq_r(v608, splat(4294967295u32 as u32)), splat(if v611 { u32::MAX } else { 0 }));
																			v618 = v615;
																			break 'b167;
																		} else {
																			v618 = splat(if v611 { u32::MAX } else { 0 });
																			break 'b167;
																		}
																	}
																	v619 = v618;
																	v620 = and_r(v606, v619);
																	v621 = any(&v620);
																	if v621 {
																		'b186: {
																			v626 = (((a5.wrapping_add(((a6.wrapping_add(v607) as u64))) as u64)) as *const u8).read_unaligned();
																			v627 = (v626 as u32);
																			v628 = clt_r(splat(v627 as u32), v104);
																			v629 = v628;
																			v630 = and_r(v620, v629);
																			v631 = bic_r(v620, v629);
																			v632 = any(&v630);
																			if v632 {
																				'b192: {
																					if v570 {
																						v657 = bsl_r(v630, splat(if ((v627 < 64u32)) { u32::MAX } else { 0 }), splat(if v570 { u32::MAX } else { 0 }));
																						v660 = v657;
																						break 'b192;
																					} else {
																						v660 = splat(if v570 { u32::MAX } else { 0 });
																						break 'b192;
																					}
																				}
																				'b212: {
																					v661 = v660;
																					v662 = and_r(v630, v661);
																					v663 = bic_r(v630, v661);
																					v668 = (((base_on(&v662, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v627)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v669 = any(&v663);
																					if v669 {
																						v671 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v663, a0, v72, v73, splat(v627 as u32));
																						v672 = bsl_r(v663, v671, splat(v668 as u32));
																						v675 = v672;
																						break 'b212;
																					} else {
																						v675 = splat(v668 as u32);
																						break 'b212;
																					}
																				}
																				v676 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v630, a0, v62, v675, 4u32);
																				v637 = v676;
																				break 'b186;
																			} else {
																				v637 = splat64(v43 as u64);
																				break 'b186;
																			}
																		}
																		v638 = bsl_w(v631, splat64(v78 as u64), v637);
																		v639 = (v626 as u64);
																		v643 = and_r(v628, eq64(and_r(shr64(v419, (v639 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v645 = and_r(v643, ne64(v638, splat64(v78 as u64)));
																		v647 = and_r(v645, ne64(v638, splat64(v81 as u64)));
																		v650 = and_r(v647, ne64(v638, splat64(v84 as u64)));
																		v651 = and_r(v620, v650);
																		v652 = bsl_r(v651, splat(v627 as u32), v608);
																		v653 = bic_r(v620, v421);
																		v654 = any(&v653);
																		if v654 {
																			v678 = v607.wrapping_add(1u32);
																			(v606, v607, v608) = (v653, v678, v652);
																			continue 'l149;
																		} else {
																			v457 = v652;
																			break 'b65;
																		}
																	} else {
																		v457 = v608;
																		break 'b65;
																	}
																} else {
																	v457 = v608;
																	break 'b65;
																}
															}
														} else {
															v457 = v539;
															break 'b65;
														}
													} else {
														v457 = v539;
														break 'b65;
													}
												}
											}
										} else {
											v457 = v451;
											break 'b65;
										}
									}
									'b73: {
										v461 = bsl_w(v436, orr_r(v419, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v457, R([vdupq_n_u32(0); 2]))), splat(63)))), v419);
										v462 = (a7 != 4294967295u32);
										if v462 {
											v682 = bsl_r(v436, clt_r(v457, splat(64u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
											v685 = v682;
											break 'b73;
										} else {
											v685 = splat(if v462 { u32::MAX } else { 0 });
											break 'b73;
										}
									}
									'b86: {
										v686 = v685;
										v687 = and_r(v436, v686);
										v688 = bic_r(v436, v686);
										v690 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v457));
										v693 = ld_u32(base_on(&v687, 0u64.wrapping_add((a5 as u64))), ix_on(v687, v690), 1);
										v694 = any(&v688);
										if v694 {
											v696 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v688, a0, v72, v73, v457);
											v697 = bsl_r(v688, v696, v693);
											v700 = v697;
											break 'b86;
										} else {
											v700 = v693;
											break 'b86;
										}
									}
									'b104: {
										v701 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v702 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v700, 2u32);
										{ let i = words2(iota(0)); stj_u64(v436, v702, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v704 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v700, 3u32);
										v705 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v700, 4u32);
										v706 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v700, 5u32);
										v707 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v708 = i3480571d1c4d59ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v72, v73, v707, v704);
										v710 = eq64(v705, splat64(v84 as u64));
										v711 = and_r(v436, v710);
										v712 = any(&v711);
										if v712 {
											v714 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words2(iota(0)); stj_u32(v711, v420, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v716 = ief6289882fdc9fa4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v711, splat64(a0 as u64), splat64(a1 as u64), a4, v420, v72, v73, v700, v85, v714);
											v718 = cne_r(v716, splat(0u32 as u32));
											v719 = and_r(v711, v718);
											v720 = bsl_r(v719, v716, v422);
											v721 = orr_r(v421, v719);
											v722 = bic_r(v711, v721);
											v723 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v724 = bsl_r(v722, v723, v420);
											(v727, v728, v729, v730) = (v722, v721, v724, v720);
											break 'b104;
										} else {
											(v727, v728, v729, v730) = (v35, v421, v420, v422);
											break 'b104;
										}
									}
									'b126: {
										v731 = bic_r(v436, v727);
										v732 = bic_r(v731, v728);
										v733 = any(&v732);
										if v733 {
											'b130: {
												if v440 {
													v747 = bsl_r(v732, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
													v750 = v747;
													break 'b130;
												} else {
													v750 = splat(if v440 { u32::MAX } else { 0 });
													break 'b130;
												}
											}
											v751 = ceq_r(v105, splat(4294967295u32 as u32));
											v752 = eq64(v705, splat64(v78 as u64));
											v754 = orr_r(v751, v752);
											v755 = bic_r(v732, v754);
											v756 = v750;
											v757 = bic_r(v755, v756);
											v759 = clt_r(v457, v103);
											v760 = bic_r(v757, v759);
											v763 = bsl_r(v755, bsl_r(v757, bsl_r(v760, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v765, v766, v767, v768, v769, v770, v771) = (v732, 0u32, v730, v728, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v423);
											'l134: loop {
												'b142: {
													v772 = any(&v765);
													if v772 {
														v783 = clt_r(splat(v766 as u32), v708);
														v784 = and_r(v765, v783);
														v785 = any(&v784);
														if v785 {
															'b152: {
																v788 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v790 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v784, a0, v72, v73, v788, v704, ((v766 as i64)));
																v792 = ceq_r(v790, splat(4294967295u32 as u32));
																v793 = and_r(v784, v792);
																v794 = bsl_r(v793, splat(8u32 as u32), v767);
																v795 = orr_r(v768, v793);
																v796 = bic_r(v784, v795);
																v797 = any(&v796);
																if v797 {
																	v800 = cat_w(v790, R([vdupq_n_u32(0); 2]));
																	v801 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v802 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v796, splat64(a0 as u64), v72, v800, v801);
																	v804 = ceq_r(v802, splat(0u32 as u32));
																	v805 = and_r(v796, v804);
																	v806 = bsl_r(v805, splat(8u32 as u32), v794);
																	v807 = orr_r(v795, v805);
																	v808 = bic_r(v796, v807);
																	v809 = any(&v808);
																	if v809 {
																		'b164: {
																			v819 = ceq_r(v802, splat(1u32 as u32));
																			v820 = v819;
																			v821 = and_r(v808, v820);
																			v822 = any(&v821);
																			if v822 {
																				v825 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v826 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v821, splat64(a1 as u64), a4, v729, v825);
																				v828 = bsl_r(v821, ceq_r(v826, splat(4294967295u32 as u32)), v819);
																				v831 = v828;
																				break 'b164;
																			} else {
																				v831 = v819;
																				break 'b164;
																			}
																		}
																		v832 = v831;
																		v833 = and_r(v808, v832);
																		v834 = bsl_r(v833, splat(if true { u32::MAX } else { 0 }), v769);
																		v836 = ceq_r(v802, splat(6u32 as u32));
																		v837 = and_r(v808, v836);
																		v838 = bsl_r(v837, splat(if true { u32::MAX } else { 0 }), v770);
																		(v812, v813, v814, v815) = (v807, v806, v834, v838);
																		break 'b152;
																	} else {
																		(v812, v813, v814, v815) = (v807, v806, v769, v770);
																		break 'b152;
																	}
																} else {
																	(v812, v813, v814, v815) = (v795, v794, v769, v770);
																	break 'b152;
																}
															}
															v816 = bic_r(v784, v812);
															v817 = any(&v816);
															if v817 {
																v840 = v766.wrapping_add(1u32);
																(v765, v766, v767, v768, v769, v770, v771) = (v816, v840, v813, v812, v814, v815, v790);
																continue 'l134;
															} else {
																(v774, v775, v776, v777, v778) = (v812, v813, v814, v815, v790);
																break 'b142;
															}
														} else {
															(v774, v775, v776, v777, v778) = (v768, v767, v769, v770, v771);
															break 'b142;
														}
													} else {
														(v774, v775, v776, v777, v778) = (v768, v767, v769, v770, v771);
														break 'b142;
													}
												}
												v779 = bic_r(v732, v774);
												v780 = any(&v779);
												if v780 {
													'b161: {
														v843 = v752;
														v844 = bic_r(v779, v843);
														v845 = any(&v844);
														if v845 {
															v848 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v844, a1, v706, v708);
															v849 = bsl_r(v844, v848, splat(4294967295u32 as u32));
															v852 = v849;
															break 'b161;
														} else {
															v852 = splat(4294967295u32 as u32);
															break 'b161;
														}
													}
													'b169: {
														v853 = and_r(v779, v843);
														v854 = any(&v853);
														if v854 {
															(v863, v864, v865) = (v853, 0u32, splat(4294967295u32 as u32));
															'l168: loop {
																'b180: {
																	v866 = any(&v863);
																	if v866 {
																		'b187: {
																			v887 = (v864 < 6u32);
																			if v887 {
																				v891 = bsl_r(v863, ceq_r(v865, splat(4294967295u32 as u32)), splat(if v887 { u32::MAX } else { 0 }));
																				v894 = v891;
																				break 'b187;
																			} else {
																				v894 = splat(if v887 { u32::MAX } else { 0 });
																				break 'b187;
																			}
																		}
																		v895 = v894;
																		v896 = and_r(v863, v895);
																		v897 = any(&v896);
																		if v897 {
																			'b213: {
																				v903 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v864))) as u64)));
																				v904 = (((v903 as u64)) as *const u32).read_unaligned();
																				v906 = (((v904 as i64)) != (0i64 as i64));
																				if v906 {
																					v909 = (((v903 as u64)) as *const u32).read_unaligned();
																					v912 = bsl_r(v896, eq64(splat64(((v909 as i64)) as u64), v706), splat(if v906 { u32::MAX } else { 0 }));
																					v915 = v912;
																					break 'b213;
																				} else {
																					v915 = splat(if v906 { u32::MAX } else { 0 });
																					break 'b213;
																				}
																			}
																			v916 = v915;
																			v917 = and_r(v896, v916);
																			v918 = bsl_r(v917, splat(v864 as u32), v865);
																			v919 = bic_r(v896, v774);
																			v920 = any(&v919);
																			if v920 {
																				v922 = v864.wrapping_add(1u32);
																				(v863, v864, v865) = (v919, v922, v918);
																				continue 'l168;
																			} else {
																				v868 = v918;
																				break 'b180;
																			}
																		} else {
																			v868 = v865;
																			break 'b180;
																		}
																	} else {
																		v868 = v865;
																		break 'b180;
																	}
																}
																v869 = bic_r(v853, v774);
																v871 = ceq_r(v868, splat(4294967295u32 as u32));
																v872 = and_r(v869, v871);
																v873 = bsl_r(v872, splat(7u32 as u32), v775);
																v874 = orr_r(v774, v872);
																v875 = bic_r(v869, v727);
																v876 = bic_r(v875, v874);
																v878 = orr_r(v776, v777);
																v879 = and_r(v876, v878);
																v880 = bsl_r(v879, splat(5u32 as u32), v873);
																v881 = orr_r(v874, v879);
																v882 = bic_r(v876, v727);
																v883 = bic_r(v882, v881);
																v884 = bsl_r(v883, splat(5u32 as u32), v778);
																v885 = bsl_r(v883, v868, v424);
																(v858, v859, v860, v861) = (v880, v881, v884, v885);
																break 'b169;
															}
														} else {
															(v858, v859, v860, v861) = (v775, v774, v778, v424);
															break 'b169;
														}
													}
													'b183: {
														if v845 {
															v926 = eq64(v705, splat64(v81 as u64));
															v927 = and_r(v844, v926);
															v928 = bic_r(v844, v926);
															v931 = and_r(ceq_r(v750, R([vdupq_n_u32(0); 2])), v776);
															v932 = and_r(v927, v931);
															v933 = bsl_r(v932, splat(4u32 as u32), v858);
															v934 = orr_r(v859, v932);
															v935 = bic_r(v927, v727);
															v936 = bic_r(v935, v934);
															v937 = bic_r(v936, v756);
															v939 = bsl_r(v936, bsl_r(v937, splat(4u32 as u32), splat(1u32 as u32)), v860);
															v941 = ceq_r(v852, splat(4294967295u32 as u32));
															v942 = bic_r(v936, v941);
															v944 = bsl_r(v936, bsl_r(v942, v852, splat(255u32 as u32)), v861);
															v945 = bsl_r(v936, splat(1u32 as u32), splat(0u32 as u32));
															v946 = any(&v928);
															if v946 {
																'b199: {
																	v958 = and_r(v777, v106);
																	v961 = orr_r(v776, and_r(v958, ceq_r(v109, R([vdupq_n_u32(0); 2]))));
																	v962 = v961;
																	v963 = bic_r(v928, v962);
																	v964 = any(&v963);
																	if v964 {
																		'b208: {
																			v967 = v106;
																			v968 = and_r(v963, v967);
																			v969 = any(&v968);
																			if v969 {
																				'b214: {
																					v986 = eq64(v706, v74);
																					v987 = v986;
																					v988 = bic_r(v968, v987);
																					v989 = any(&v988);
																					if v989 {
																						v995 = iaffda75f34593dfa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v988, a0, v706);
																						v996 = bsl_r(v988, v995, v986);
																						v999 = v996;
																						break 'b214;
																					} else {
																						v999 = v986;
																						break 'b214;
																					}
																				}
																				v1000 = bsl_r(v968, v999, v106);
																				v992 = v1000;
																				break 'b208;
																			} else {
																				v992 = v106;
																				break 'b208;
																			}
																		}
																		v993 = bsl_r(v963, v992, v961);
																		v972 = v993;
																		break 'b199;
																	} else {
																		v972 = v961;
																		break 'b199;
																	}
																}
																v975 = orr_r(v750, and_r(v972, v425));
																v976 = bic_r(v928, v975);
																v977 = v972;
																v978 = bic_r(v976, v977);
																v981 = bsl_r(v928, bsl_r(v976, bsl_r(v978, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v939);
																v982 = bic_r(v928, v941);
																v984 = bsl_r(v928, bsl_r(v982, v852, splat(255u32 as u32)), v944);
																(v949, v950, v951, v952, v953) = (v934, v981, v984, v945, v933);
																break 'b183;
															} else {
																(v949, v950, v951, v952, v953) = (v934, v939, v944, v945, v933);
																break 'b183;
															}
														} else {
															(v949, v950, v951, v952, v953) = (v859, v860, v861, splat(0u32 as u32), v858);
															break 'b183;
														}
													}
													v954 = bic_r(v779, v727);
													v955 = bic_r(v954, v949);
													v956 = any(&v955);
													if v956 {
														'b211: {
															v1002 = ceq_r(v950, splat(1u32 as u32));
															v1005 = orr_r(v1002, ceq_r(v950, splat(2u32 as u32)));
															v1006 = and_r(v955, v1005);
															v1007 = any(&v1006);
															if v1007 {
																'b215: {
																	v1011 = ceq_r(v852, splat(4294967295u32 as u32));
																	v1012 = bic_r(v1006, v1011);
																	v1013 = any(&v1012);
																	if v1013 {
																		v1069 = ceq_r(v852, splat(2u32 as u32));
																		v1070 = bic_r(v1012, v1069);
																		v1072 = ceq_r(v852, splat(3u32 as u32));
																		v1073 = bic_r(v1070, v1072);
																		v1075 = ceq_r(v852, splat(6u32 as u32));
																		v1076 = bic_r(v1073, v1075);
																		v1080 = bsl_r(v1012, bsl_r(v1070, bsl_r(v1073, bsl_r(v1076, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1083 = v1080;
																		break 'b215;
																	} else {
																		v1083 = splat(4294967295u32 as u32);
																		break 'b215;
																	}
																}
																'b225: {
																	v1085 = cne_r(v1083, splat(4294967295u32 as u32));
																	v1086 = and_r(v1006, v1085);
																	v1087 = any(&v1086);
																	if v1087 {
																		'b229: {
																			v1089 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1091 = i9cf921746b60fa3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1086, a0, v72, v73, v1089, v704, cat_w(v1083, R([vdupq_n_u32(0); 2])));
																			v1092 = cne_r(v1091, splat(4294967295u32 as u32));
																			v1093 = v1092;
																			v1094 = and_r(v1086, v1093);
																			v1095 = any(&v1094);
																			if v1095 {
																				v1105 = cat_w(v1091, R([vdupq_n_u32(0); 2]));
																				v1106 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1107 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1094, splat64(a0 as u64), v72, v1105, v1106);
																				v1109 = bsl_r(v1094, ceq_r(v1107, splat(1u32 as u32)), v1092);
																				v1112 = v1109;
																				break 'b229;
																			} else {
																				v1112 = v1092;
																				break 'b229;
																			}
																		}
																		v1113 = v1112;
																		v1114 = and_r(v1086, v1113);
																		v1115 = any(&v1114);
																		if v1115 {
																			v1117 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1118 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1119 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1114, splat64(a1 as u64), a4, v729, v1118);
																			v1121 = cne_r(v1119, splat(4294967295u32 as u32));
																			v1122 = and_r(v1114, v1121);
																			v1123 = any(&v1122);
																			if v1123 {
																				'b250: {
																					v1128 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1119, splat(1u32 as u32))));
																					v1131 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1122, v1128), 1);
																					v1133 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1131.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1134 = clt_r(v1133, splat(6u32 as u32));
																					v1135 = v1134;
																					v1136 = and_r(v1122, v1135);
																					v1137 = any(&v1136);
																					if v1137 {
																						v1141 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1131.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1143 = ceq_r(v1133, splat(2u32 as u32));
																						v1144 = bic_r(v1136, v1143);
																						v1146 = ceq_r(v1133, splat(3u32 as u32));
																						v1147 = bic_r(v1144, v1146);
																						v1149 = ceq_r(v1133, splat(6u32 as u32));
																						v1150 = bic_r(v1147, v1149);
																						v1155 = bsl_r(v1136, ceq_r(v1141, bsl_r(v1144, bsl_r(v1147, bsl_r(v1150, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1134);
																						v1158 = v1155;
																						break 'b250;
																					} else {
																						v1158 = v1134;
																						break 'b250;
																					}
																				}
																				v1159 = v1158;
																				v1160 = and_r(v1122, v1159);
																				v1161 = bsl_r(v1160, v1131, splat(4294967295u32 as u32));
																				v1098 = v1161;
																				break 'b225;
																			} else {
																				v1098 = splat(4294967295u32 as u32);
																				break 'b225;
																			}
																		} else {
																			v1098 = splat(4294967295u32 as u32);
																			break 'b225;
																		}
																	} else {
																		v1098 = splat(4294967295u32 as u32);
																		break 'b225;
																	}
																}
																'b236: {
																	v1100 = cne_r(v1098, splat(4294967295u32 as u32));
																	v1101 = and_r(v1006, v1100);
																	v1102 = bic_r(v1006, v1100);
																	v1103 = any(&v1101);
																	if v1103 {
																		v1164 = bsl_r(v1101, and_r(v1098, splat(255u32 as u32)), splat(255u32 as u32));
																		v1167 = v1164;
																		break 'b236;
																	} else {
																		v1167 = splat(255u32 as u32);
																		break 'b236;
																	}
																}
																v1172 = orr_r(ceq_r(and_r(v75, ceq_r(v852, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v750);
																v1173 = and_r(v1102, v1172);
																v1174 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1175 = bsl_r(v1173, v1174, splat(4294967295u32 as u32));
																v1176 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1177 = bsl_r(v1173, v1176, v1167);
																v1178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stj_u32(v1173, add_r(v1178, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v1016, v1017) = (v1175, v1177);
																break 'b211;
															} else {
																(v1016, v1017) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b211;
															}
														}
														v1019 = add_r(a4, mul_r(splat(4u32 as u32), v729));
														{ let i = words2(v1019); stj_u32(v955, v950, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1025 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(1u32 as u32))));
														v1027 = add64(splat64(a1 as u64), cat_w(v1025, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1025); stj_u32(v955, (lo::<2, 4>(v706)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1032 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(2u32 as u32))));
														{ let i = words2(v1032); stj_u32(v955, v708, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1038 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(3u32 as u32))));
														v1040 = add64(splat64(a1 as u64), cat_w(v1038, R([vdupq_n_u32(0); 2])));
														v1042 = orr_r(v951, R(core::array::from_fn(|r| vshlq_u32(v763.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v1038); stj_u32(v955, orr_r(v1042, R(core::array::from_fn(|r| vshlq_u32(v952.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1048 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(4u32 as u32))));
														v1050 = add64(splat64(a1 as u64), cat_w(v1048, R([vdupq_n_u32(0); 2])));
														v1051 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words2(v1048); stj_u32(v955, (lo::<2, 4>(v1051)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1056 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(5u32 as u32))));
														v1058 = add64(splat64(a1 as u64), cat_w(v1056, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1056); stj_u32(v955, (lo::<2, 4>(v704)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1063 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(6u32 as u32))));
														{ let i = words2(v1063); stj_u32(v955, v1016, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1182, v1183, v1184) = (v955, 0u32, splat(0u32 as u32));
														'l216: loop {
															'b228: {
																v1185 = any(&v1182);
																if v1185 {
																	v1204 = clt_r(splat(v1183 as u32), v708);
																	v1205 = and_r(v1182, v1204);
																	v1206 = any(&v1205);
																	if v1206 {
																		'b239: {
																			v1209 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1211 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, a0, v72, v73, v1209, v704, ((v1183 as i64)));
																			v1212 = cat_w(v1211, R([vdupq_n_u32(0); 2]));
																			v1213 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1214 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, splat64(a0 as u64), v72, v1212, v1213);
																			v1215 = add_r(v729, splat(8u32 as u32));
																			v1217 = add_r(v1215, splat(4u32.wrapping_mul(v1183) as u32));
																			v1219 = add_r(a4, mul_r(splat(4u32 as u32), v1217));
																			v1221 = add64(splat64(a1 as u64), cat_w(v1219, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1219); stj_u32(v1205, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1224 = ceq_r(v1214, splat(1u32 as u32));
																			v1225 = and_r(v1205, v1224);
																			v1226 = any(&v1225);
																			if v1226 {
																				v1229 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1230 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1225, splat64(a1 as u64), a4, v1217, v1229);
																				v1231 = cne_r(v1230, splat(4294967295u32 as u32));
																				v1234 = and_r(v1231, cge_r(v1230, v729));
																				v1235 = and_r(v1225, v1234);
																				v1236 = bic_r(v1225, v1234);
																				v1237 = bsl_r(v1235, splat(3u32 as u32), v1214);
																				v1240 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32))));
																				v1242 = add64(splat64(a1 as u64), cat_w(v1240, R([vdupq_n_u32(0); 2])));
																				v1243 = ld_u32(base_on(&v1235, 0u64.wrapping_add((a1 as u64))), ix_on(v1235, v1240), 1);
																				v1244 = bsl_r(v1235, v1243, splat(0u32 as u32));
																				v1245 = any(&v1236);
																				if v1245 {
																					v1288 = v1231;
																					v1289 = and_r(v1236, v1288);
																					v1290 = bic_r(v1236, v1288);
																					v1291 = bsl_r(v1289, splat(2u32 as u32), v1237);
																					v1292 = ld_u32(base_on(&v1289, 0u64.wrapping_add((a1 as u64))), ix_on(v1289, v1240), 1);
																					v1293 = bsl_r(v1289, v1292, v1244);
																					v1294 = any(&v1290);
																					if v1294 {
																						'b251: {
																							v1298 = and_r(v75, cne_r(v852, splat(4294967295u32 as u32)));
																							v1301 = and_r(v1298, splat(if ((v1183 == 0u32)) { u32::MAX } else { 0 }));
																							v1302 = and_r(v1290, v1301);
																							v1303 = bic_r(v1290, v1301);
																							v1304 = any(&v1302);
																							if v1304 {
																								v1307 = bsl_r(v1302, splat(65535u32 as u32), v1293);
																								v1310 = v1307;
																								break 'b251;
																							} else {
																								v1310 = v1293;
																								break 'b251;
																							}
																						}
																						v1311 = any(&v1303);
																						if v1311 {
																							v1314 = ceq_r(v852, splat(4294967295u32 as u32));
																							v1315 = bic_r(v1303, v1314);
																							v1318 = orr_r(v1017, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1315, v852, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1321 = bsl_r(v1303, orr_r(v1318, splat(v1183.wrapping_shl(16u32 as u32) as u32)), v1310);
																							(v1248, v1249) = (v1291, v1321);
																							break 'b239;
																						} else {
																							(v1248, v1249) = (v1291, v1310);
																							break 'b239;
																						}
																					} else {
																						(v1248, v1249) = (v1291, v1293);
																						break 'b239;
																					}
																				} else {
																					(v1248, v1249) = (v1237, v1244);
																					break 'b239;
																				}
																			} else {
																				(v1248, v1249) = (v1214, splat(0u32 as u32));
																				break 'b239;
																			}
																		}
																		v1250 = ceq_r(v1248, splat(2u32 as u32));
																		v1252 = orr_r(v1250, ceq_r(v1248, splat(4u32 as u32)));
																		v1255 = orr_r(v1252, ceq_r(v1248, splat(5u32 as u32)));
																		v1256 = and_r(v1205, v1255);
																		v1259 = bsl_r(v1256, orr_r(v1184, splat(1u32.wrapping_shl(v1183 as u32) as u32)), v1184);
																		{ let i = words2(v1219); stj_u32(v1205, v1248, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1263 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(1u32 as u32))));
																		{ let i = words2(v1263); stj_u32(v1205, v1249, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1269 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(2u32 as u32))));
																		v1271 = add64(splat64(a1 as u64), cat_w(v1269, R([vdupq_n_u32(0); 2])));
																		v1272 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1269); stj_u32(v1205, (lo::<2, 4>(v1272)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1277 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(3u32 as u32))));
																		v1279 = add64(splat64(a1 as u64), cat_w(v1277, R([vdupq_n_u32(0); 2])));
																		v1280 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1277); stj_u32(v1205, (lo::<2, 4>(shr64(v1280, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1285 = bic_r(v1205, v949);
																		v1286 = any(&v1285);
																		if v1286 {
																			v1324 = v1183.wrapping_add(1u32);
																			(v1182, v1183, v1184) = (v1285, v1324, v1259);
																			continue 'l216;
																		} else {
																			v1187 = v1259;
																			break 'b228;
																		}
																	} else {
																		v1187 = v1184;
																		break 'b228;
																	}
																} else {
																	v1187 = v1184;
																	break 'b228;
																}
															}
															v1190 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(7u32 as u32))));
															{ let i = words2(v1190); stj_u32(v955, v1187, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1197 = bsl_r(v955, add_r(v729, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v708))), v729);
															v1199 = ne64(v705, splat64(v78 as u64));
															v1200 = and_r(v955, v1199);
															v1201 = bsl_r(v1200, splat(if false { u32::MAX } else { 0 }), v425);
															(v737, v738, v739, v740, v741, v742) = (v949, v1197, v953, v950, v951, v1201);
															break 'b126;
														}
													} else {
														(v737, v738, v739, v740, v741, v742) = (v949, v729, v953, v950, v951, v425);
														break 'b126;
													}
												} else {
													(v737, v738, v739, v740, v741, v742) = (v774, v729, v775, v778, v424, v425);
													break 'b126;
												}
											}
										} else {
											(v737, v738, v739, v740, v741, v742) = (v728, v729, v730, v423, v424, v425);
											break 'b126;
										}
									}
									v743 = bic_r(v436, v737);
									v744 = any(&v743);
									if v744 {
										v1327 = v418.wrapping_add(1u32);
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v743, v1327, v461, v738, v737, v739, v740, v741, v742);
										continue 'l33;
									} else {
										(v428, v429, v430) = (v737, v738, v739);
										break 'b45;
									}
								} else {
									(v428, v429, v430) = (v421, v420, v422);
									break 'b45;
								}
							} else {
								(v428, v429, v430) = (v421, v420, v422);
								break 'b45;
							}
						}
						v431 = bic_r(v271, v428);
						v432 = any(&v431);
						if v432 {
							'b62: {
								v1330 = and_r(v431, v189);
								v1331 = any(&v1330);
								if v1331 {
									v1335 = add_r(a4, mul_r(splat(4u32 as u32), v429));
									{ let i = words2(v1335); stj_u32(v1330, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1341 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
									{ let i = words2(v1341); stj_u32(v1330, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1347 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
									{ let i = words2(v1347); stj_u32(v1330, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
									{ let i = words2(v1353); stj_u32(v1330, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1359 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
									{ let i = words2(v1359); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1365 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
									{ let i = words2(v1365); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1371 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
									{ let i = words2(v1371); stj_u32(v1330, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1377 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
									{ let i = words2(v1377); stj_u32(v1330, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1381 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
									{ let i = words2(v201); stj_u32(v1330, v1381, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1383 = bsl_r(v1330, splat(0u32 as u32), v430);
									v1384 = orr_r(v428, v1330);
									(v1387, v1388) = (v1384, v1383);
									break 'b62;
								} else {
									(v1387, v1388) = (v428, v430);
									break 'b62;
								}
							}
							v1389 = bic_r(v431, v1387);
							v1390 = any(&v1389);
							if v1390 {
								v1393 = add_r(a4, mul_r(splat(4u32 as u32), v429));
								{ let i = words2(v1393); stj_u32(v1389, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1399 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
								{ let i = words2(v1399); stj_u32(v1389, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1405 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								{ let i = words2(v1405); stj_u32(v1389, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1411 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								{ let i = words2(v1411); stj_u32(v1389, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1417 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
								{ let i = words2(v1417); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1423 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
								{ let i = words2(v1423); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1429 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
								{ let i = words2(v1429); stj_u32(v1389, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1435, v1436, v1437, v1438, v1439) = (v1389, 0u32, v1388, v1387, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1440 = any(&v1435);
										if v1440 {
											v1449 = clt_r(splat(v1436 as u32), v111);
											v1450 = and_r(v1435, v1449);
											v1451 = any(&v1450);
											if v1451 {
												'b98: {
													v1455 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1450, a0, v72, v73, v110, v110, ((v1436 as i64)));
													v1457 = ceq_r(v1455, splat(4294967295u32 as u32));
													v1458 = and_r(v1450, v1457);
													v1459 = bsl_r(v1458, splat(8u32 as u32), v1437);
													v1460 = orr_r(v1438, v1458);
													v1461 = bic_r(v1450, v1460);
													v1462 = any(&v1461);
													if v1462 {
														'b105: {
															v1465 = cat_w(v1455, R([vdupq_n_u32(0); 2]));
															v1466 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1467 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1461, splat64(a0 as u64), v72, v1465, v1466);
															v1468 = add_r(v429, splat(8u32 as u32));
															v1470 = add_r(v1468, splat(4u32.wrapping_mul(v1436) as u32));
															v1472 = ceq_r(v1467, splat(1u32 as u32));
															v1473 = and_r(v1461, v1472);
															v1474 = bic_r(v1461, v1472);
															v1475 = any(&v1473);
															if v1475 {
																v1484 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1485 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1473, splat64(a1 as u64), a4, v429, v1484);
																v1487 = ceq_r(v1485, splat(4294967295u32 as u32));
																v1488 = and_r(v1473, v1487);
																v1489 = bsl_r(v1488, splat(6u32 as u32), v1459);
																v1490 = orr_r(v1460, v1488);
																v1491 = bic_r(v1473, v1490);
																v1492 = bsl_r(v1491, splat(2u32 as u32), v1467);
																v1495 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1485, splat(1u32 as u32))));
																v1498 = ld_u32(base_on(&v1491, 0u64.wrapping_add((a1 as u64))), ix_on(v1491, v1495), 1);
																v1499 = bsl_r(v1491, v1498, splat(0u32 as u32));
																(v1502, v1503, v1504, v1505) = (v1492, v1489, v1490, v1499);
																break 'b105;
															} else {
																(v1502, v1503, v1504, v1505) = (v1467, v1459, v1460, splat(0u32 as u32));
																break 'b105;
															}
														}
														v1507 = ceq_r(v1502, splat(6u32 as u32));
														v1508 = and_r(v1474, v1507);
														v1509 = bic_r(v1474, v1507);
														v1510 = bsl_r(v1508, splat(6u32 as u32), v1503);
														v1511 = orr_r(v1504, v1508);
														v1513 = ceq_r(v1502, splat(0u32 as u32));
														v1514 = and_r(v1509, v1513);
														v1515 = bsl_r(v1514, splat(8u32 as u32), v1510);
														v1516 = orr_r(v1511, v1514);
														v1517 = bic_r(v1461, v1516);
														v1518 = any(&v1517);
														if v1518 {
															v1522 = bsl_r(v1517, orr_r(v1439, splat(1u32.wrapping_shl(v1436 as u32) as u32)), v1439);
															v1524 = add_r(a4, mul_r(splat(4u32 as u32), v1470));
															{ let i = words2(v1524); stj_u32(v1517, v1502, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1530 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(1u32 as u32))));
															{ let i = words2(v1530); stj_u32(v1517, v1505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1536 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(2u32 as u32))));
															v1538 = add64(splat64(a1 as u64), cat_w(v1536, R([vdupq_n_u32(0); 2])));
															v1539 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1536); stj_u32(v1517, (lo::<2, 4>(v1539)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1544 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1470, splat(3u32 as u32))));
															v1546 = add64(splat64(a1 as u64), cat_w(v1544, R([vdupq_n_u32(0); 2])));
															v1547 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1544); stj_u32(v1517, (lo::<2, 4>(shr64(v1547, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1478, v1479, v1480) = (v1516, v1515, v1522);
															break 'b98;
														} else {
															(v1478, v1479, v1480) = (v1516, v1515, v1439);
															break 'b98;
														}
													} else {
														(v1478, v1479, v1480) = (v1460, v1459, v1439);
														break 'b98;
													}
												}
												v1481 = bic_r(v1450, v1478);
												v1482 = any(&v1481);
												if v1482 {
													v1554 = v1436.wrapping_add(1u32);
													(v1435, v1436, v1437, v1438, v1439) = (v1481, v1554, v1479, v1478, v1480);
													continue 'l71;
												} else {
													(v1442, v1443, v1444) = (v1478, v1480, v1479);
													break 'b82;
												}
											} else {
												(v1442, v1443, v1444) = (v1438, v1439, v1437);
												break 'b82;
											}
										} else {
											(v1442, v1443, v1444) = (v1438, v1439, v1437);
											break 'b82;
										}
									}
									v1445 = bic_r(v1389, v1442);
									v1446 = any(&v1445);
									if v1446 {
										v1559 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
										{ let i = words2(v1559); stj_u32(v1445, v1443, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1563 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										{ let i = words2(v201); stj_u32(v1445, v1563, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1565 = bsl_r(v1445, splat(0u32 as u32), v1444);
										v90 = v1565;
										break 'b4;
									} else {
										v90 = v1444;
										break 'b4;
									}
								}
							} else {
								v90 = v1388;
								break 'b4;
							}
						} else {
							v90 = v430;
							break 'b4;
						}
					}
				} else {
					v90 = v269;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

