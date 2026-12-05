//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_next`, called.
pub(super) unsafe fn i41b3b71b08bdd25e(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v160: bool;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v115: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v132: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v193: bool;
	let mut v393: R<2>;
	let mut v147: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v223: R<2>;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v204: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v236: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v278: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v253: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v247: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v350: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v379: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			(v41, v42, v43) = (v2, v4, splat(v20 as u32));
			'l3: loop {
				(v45, v46, v47) = (v41, v42, v43);
				'l5: loop {
					'b10: {
						v48 = any(&v45);
						if v48 {
							v54 = lda_u32(add64(a0, splat64(320u64 as u64)), v45);
							v55 = ceq_r(v54, splat(3u32 as u32));
							v56 = v55;
							v57 = and_r(v45, v56);
							v58 = add64(a0, splat64(328u64 as u64));
							v59 = lda_u32(v58, v57);
							v62 = and_r(v55, cne_r(v59, splat(0u32 as u32)));
							v63 = and_r(v45, v62);
							v64 = any(&v63);
							if v64 {
								'b15: {
									v67 = lda_u32(v58, v63);
									v68 = sub_r(v67, splat(1u32 as u32));
									v69 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u32(add64(v69, splat64(44u64 as u64)), v63);
									v72 = add_r(v71, v68);
									v73 = lda_u64(v69, v63);
									v75 = lda_u64(add64(a0, splat64(344u64 as u64)), v63);
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 2])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = i06826691a225498a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
										v93 = bsl_r(v88, v92, v86);
										v96 = v93;
										break 'b15;
									} else {
										v96 = v86;
										break 'b15;
									}
								}
								'b26: {
									v97 = v96;
									v98 = and_r(v63, v97);
									v99 = bic_r(v63, v98);
									v100 = bic_r(v99, v46);
									v101 = any(&v100);
									if v101 {
										'b32: {
											v104 = lda_u32(add64(a0, splat64(308u64 as u64)), v100);
											v106 = lda_u32(add64(a0, splat64(312u64 as u64)), v100);
											v107 = i61b3b8fe66304199(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
											v108 = v107;
											v109 = and_r(v100, v108);
											v110 = any(&v109);
											if v110 {
												'b37: {
													v118 = lda_u64(add64(v69, splat64(72u64 as u64)), v109);
													v120 = ne64(v118, splat64(0u64 as u64));
													v121 = and_r(v109, v120);
													v122 = any(&v121);
													if v122 {
														{ let a = l64(add64(v118, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v121); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b37;
													} else {
														break 'b37;
													}
												}
												v135 = bsl_r(v109, v72, v47);
												v136 = orr_r(v46, v109);
												(v125, v126) = (v136, v135);
												break 'b32;
											} else {
												(v125, v126) = (v46, v47);
												break 'b32;
											}
										}
										v127 = bic_r(v100, v98);
										v128 = bic_r(v127, v125);
										v129 = any(&v128);
										if v129 {
											v139 = lda_u64(add64(v69, splat64(72u64 as u64)), v128);
											v141 = ne64(v139, splat64(0u64 as u64));
											v142 = and_r(v128, v141);
											v143 = any(&v142);
											if v143 {
												{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v142); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
												(v113, v114) = (v125, v126);
												break 'b26;
											} else {
												(v113, v114) = (v125, v126);
												break 'b26;
											}
										} else {
											(v113, v114) = (v125, v126);
											break 'b26;
										}
									} else {
										(v113, v114) = (v46, v47);
										break 'b26;
									}
								}
								v115 = bic_r(v63, v113);
								(v45, v46, v47) = (v115, v113, v114);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v50 = bic_r(v41, v46);
						v51 = any(&v50);
						if v51 {
							(v157, v158, v159) = (v50, v46, v47);
							'l16: loop {
								'b29: {
									v160 = any(&v157);
									if v160 {
										v165 = add64(a0, splat64(328u64 as u64));
										v166 = lda_u32(v165, v157);
										v167 = add64(a0, splat64(332u64 as u64));
										v168 = lda_u32(v167, v157);
										v170 = clt_r(v166, v168);
										v171 = and_r(v157, v170);
										v172 = any(&v171);
										if v172 {
											'b40: {
												v175 = add64(a0, splat64(320u64 as u64));
												v176 = lda_u32(v175, v171);
												v178 = ceq_r(v176, splat(1u32 as u32));
												v179 = and_r(v171, v178);
												v180 = bic_r(v171, v178);
												v181 = any(&v179);
												if v181 {
													v185 = lda_u64(add64(a0, splat64(184u64 as u64)), v179);
													v187 = lda_u32(add64(a0, splat64(324u64 as u64)), v179);
													v188 = lda_u32(v165, v179);
													v189 = i24d849eb74a6d362(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
													v192 = v189;
													break 'b40;
												} else {
													v192 = splat(v20 as u32);
													break 'b40;
												}
											}
											'b49: {
												v193 = any(&v180);
												if v193 {
													'b50: {
														v195 = lda_u32(v175, v180);
														v197 = ceq_r(v195, splat(4u32 as u32));
														v198 = and_r(v180, v197);
														v199 = bic_r(v180, v197);
														v200 = any(&v198);
														if v200 {
															v223 = lda_u32(v165, v198);
															v225 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
															v227 = lda_u32(add64(a0, splat64(340u64 as u64)), v198);
															v232 = lda_u32(add64(v225, cat_w(add_r(v227, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 2]))), v198);
															v235 = v232;
															break 'b50;
														} else {
															v235 = splat(v20 as u32);
															break 'b50;
														}
													}
													'b60: {
														v236 = any(&v199);
														if v236 {
															'b62: {
																v238 = lda_u32(v175, v199);
																v240 = ceq_r(v238, splat(5u32 as u32));
																v241 = and_r(v199, v240);
																v242 = bic_r(v199, v240);
																v243 = any(&v241);
																if v243 {
																	v249 = add64(a0, splat64(184u64 as u64));
																	v251 = lda_u32(add64(v249, splat64(44u64 as u64)), v241);
																	v253 = lda_u64(add64(v249, splat64(32u64 as u64)), v241);
																	v255 = lda_u32(add64(a0, splat64(340u64 as u64)), v241);
																	v257 = add64(v253, cat_w(v255, R([vdupq_n_u32(0); 2])));
																	v258 = lda_u32(v165, v241);
																	v259 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
																	v261 = add_r(v251, (lo::<2, 4>(v259)));
																	v264 = v261;
																	break 'b62;
																} else {
																	v264 = splat(v20 as u32);
																	break 'b62;
																}
															}
															v265 = lda_u32(v165, v242);
															v267 = bsl_r(v199, bsl_r(v242, v265, v264), v235);
															v246 = v267;
															break 'b60;
														} else {
															v246 = v235;
															break 'b60;
														}
													}
													v247 = bsl_r(v180, v246, v192);
													v203 = v247;
													break 'b49;
												} else {
													v203 = v192;
													break 'b49;
												}
											}
											'b57: {
												v204 = lda_u32(v165, v171);
												sta_u32(v165, v171, add_r(v204, splat(1u32 as u32)));
												v207 = add64(a0, splat64(184u64 as u64));
												v209 = lda_u32(add64(v207, splat64(44u64 as u64)), v171);
												v210 = clt_r(v203, v209);
												v211 = v210;
												v212 = bic_r(v171, v211);
												v214 = lda_u32(add64(v207, splat64(48u64 as u64)), v212);
												v217 = orr_r(v210, cge_r(v203, v214));
												v218 = and_r(v171, v217);
												v219 = bic_r(v171, v218);
												v220 = bic_r(v219, v158);
												v221 = any(&v220);
												if v221 {
													'b61: {
														v269 = lda_u32(v175, v220);
														v270 = ceq_r(v269, splat(0u32 as u32));
														v271 = v270;
														v272 = and_r(v220, v271);
														v273 = any(&v272);
														if v273 {
															v281 = lda_u32(add64(a0, splat64(336u64 as u64)), v272);
															v282 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
															v284 = bsl_r(v272, cne_r(v282, splat((0i64 as i32) as u32)), v270);
															v287 = v284;
															break 'b61;
														} else {
															v287 = v270;
															break 'b61;
														}
													}
													'b65: {
														v288 = v287;
														v289 = and_r(v220, v288);
														v290 = any(&v289);
														if v290 {
															v292 = lda_u32(v167, v289);
															sta_u32(v165, v289, v292);
															v294 = orr_r(v218, v289);
															v297 = v294;
															break 'b65;
														} else {
															v297 = v218;
															break 'b65;
														}
													}
													v298 = bic_r(v220, v297);
													v299 = bic_r(v298, v158);
													v300 = any(&v299);
													if v300 {
														'b70: {
															v303 = lda_u32(add64(a0, splat64(304u64 as u64)), v299);
															v304 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = i06826691a225498a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
																v312 = bsl_r(v307, v311, v305);
																v315 = v312;
																break 'b70;
															} else {
																v315 = v305;
																break 'b70;
															}
														}
														'b75: {
															v316 = v315;
															v317 = and_r(v299, v316);
															v318 = any(&v317);
															if v318 {
																'b76: {
																	v321 = lda_u64(add64(v207, splat64(72u64 as u64)), v317);
																	v323 = ne64(v321, splat64(0u64 as u64));
																	v324 = and_r(v317, v323);
																	v325 = any(&v324);
																	if v325 {
																		{ let a = l64(add64(v321, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v324); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																		break 'b76;
																	} else {
																		break 'b76;
																	}
																}
																v337 = orr_r(v297, v317);
																v328 = v337;
																break 'b75;
															} else {
																v328 = v297;
																break 'b75;
															}
														}
														v329 = bic_r(v299, v328);
														v330 = bic_r(v329, v158);
														v331 = any(&v330);
														if v331 {
															'b83: {
																v340 = lda_u32(add64(a0, splat64(308u64 as u64)), v330);
																v342 = lda_u32(add64(a0, splat64(312u64 as u64)), v330);
																v343 = i61b3b8fe66304199(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
																v344 = v343;
																v345 = and_r(v330, v344);
																v346 = any(&v345);
																if v346 {
																	'b84: {
																		v350 = lda_u64(add64(v207, splat64(72u64 as u64)), v345);
																		v352 = ne64(v350, splat64(0u64 as u64));
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			{ let a = l64(add64(v350, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v353); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b84;
																		} else {
																			break 'b84;
																		}
																	}
																	v367 = bsl_r(v345, v203, v159);
																	v368 = orr_r(v158, v345);
																	(v357, v358) = (v368, v367);
																	break 'b83;
																} else {
																	(v357, v358) = (v158, v159);
																	break 'b83;
																}
															}
															v359 = bic_r(v330, v328);
															v360 = bic_r(v359, v357);
															v361 = any(&v360);
															if v361 {
																v371 = lda_u64(add64(v207, splat64(72u64 as u64)), v360);
																v373 = ne64(v371, splat64(0u64 as u64));
																v374 = and_r(v360, v373);
																v375 = any(&v374);
																if v375 {
																	{ let a = l64(add64(v371, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																	(v276, v277) = (v357, v358);
																	break 'b57;
																} else {
																	(v276, v277) = (v357, v358);
																	break 'b57;
																}
															} else {
																(v276, v277) = (v357, v358);
																break 'b57;
															}
														} else {
															(v276, v277) = (v158, v159);
															break 'b57;
														}
													} else {
														(v276, v277) = (v158, v159);
														break 'b57;
													}
												} else {
													(v276, v277) = (v158, v159);
													break 'b57;
												}
											}
											v278 = bic_r(v171, v276);
											(v157, v158, v159) = (v278, v276, v277);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v162 = bic_r(v50, v158);
								v163 = any(&v162);
								if v163 {
									v382 = add64(a0, splat64(316u64 as u64));
									v383 = lda_u32(v382, v162);
									v385 = ceq_r(v383, splat(4294967295u32 as u32));
									v386 = and_r(v162, v385);
									v387 = bsl_r(v386, splat(4294967295u32 as u32), v159);
									v388 = orr_r(v158, v386);
									v389 = bic_r(v162, v388);
									v390 = any(&v389);
									if v390 {
										v393 = lda_u32(v382, v389);
										i66680b6951670dfb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
										(v152, v153) = (v388, v387);
										break 'b17;
									} else {
										(v152, v153) = (v388, v387);
										break 'b17;
									}
								} else {
									(v152, v153) = (v158, v159);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v46, v47);
							break 'b17;
						}
					}
					v154 = bic_r(v41, v152);
					v155 = any(&v154);
					if v155 {
						(v41, v42, v43) = (v154, v152, v153);
						continue 'l3;
					} else {
						v39 = v153;
						break 'b4;
					}
				}
			}
		} else {
			v37 = i56492465e2f5d7e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn i41bdbc225e67b02c(cx: Cx) {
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
	id29dba2a45348079(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences`'s chunk of every lane.
pub(super) unsafe fn i41e1db119e22283b(cx: Cx) {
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
	i53e24a42ee46d129(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `room_of_room_of_inner`, called.
pub(super) unsafe fn i422fa9955fd1c7d6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<2>;
	let mut v132: R<4>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v178: u32;
	let mut v175: R<2>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v196: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words2(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 36);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words2(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								ib4dad7ec84f54620(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v161, v120, (lo::<2, 4>(v169)), v132);
								if v162 {
									v175 = bsl_r(v161, add_r(v152, splat(a31 as u32)), v152);
									(v151, v152) = (v161, v175);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v178 = 0u32;
					'l30: loop {
						'b33: {
							v180 = ((v178 as u64)).wrapping_mul(4u64);
							v182 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v180 as u64))) as *const u8, iota(0), 36);
							v183 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v182, a30, a31, a27);
							if v79 {
								v189 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v178)) as u64)));
								v190 = (v183 as u64);
								(((v189 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v196 = v178.wrapping_add(1u32);
							if v137 {
								if ((v196 < 9u32)) {
									v178 = v196;
									continue 'l30;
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
		}
	}
}

/// `ch_lower_fn`, called.
pub(super) unsafe fn i4277a007b73f2a87(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<4>, a8: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v157: R<4>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v177: R<4>;
	let mut v184: R<4>;
	let mut v191: R<4>;
	let mut v197: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v395: R<2>;
	let mut v399: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v387: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v390: R<2>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v36 = i2872d1cc411a3188(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v37 = ifdff96bbf95e8300(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v39 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v40 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v39, a6);
		v41 = fla((cx.fp as u64).wrapping_add(22272), 80);
		v42 = (l64(a0)[first(&v3) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v40);
			v49 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		} else {
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v56 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v41, a6, splat(5u32 as u32));
		v57 = i5acb94d43e0f6c9a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a4, a5, v36, v37);
		v58 = fla((cx.fp as u64).wrapping_add(10496), 4);
		{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(9984), 4);
		v61 = fla((cx.fp as u64).wrapping_add(10240), 4);
		v62 = i82de433511a21116(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, v57, v60, v61);
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v63);
		v66 = any(&v64);
		if v66 {
			v68 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9984)) as *const u32).add(4 * r))));
			v69 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(4 * r))));
			v70 = i21129b34d75fd5ef(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v64, a1, v56, v57, v68, v69, v58);
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(v17 as u32);
			break 'b6;
		}
	}
	'b9: {
		v74 = bsl_r(v65, splat(4294967295u32 as u32), v73);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v3, v76);
		v78 = any(&v77);
		if v78 {
			v81 = ceq_r(v57, splat(0u32 as u32));
			v82 = bic_r(v77, v81);
			v85 = ic1e1934a226d2230(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v77, a1, v56, bsl_r(v82, sub_r(v57, splat(1u32 as u32)), splat(0u32 as u32)));
			v87 = ceq_r(v85, splat(4294967295u32 as u32));
			v88 = bic_r(v77, v87);
			v89 = bsl_r(v88, splat(11u32 as u32), splat(10u32 as u32));
			(v92, v93) = (v77, v89);
			break 'b9;
		} else {
			(v92, v93) = (v15, splat(v17 as u32));
			break 'b9;
		}
	}
	'b14: {
		v94 = bic_r(v3, v92);
		v95 = any(&v94);
		if v95 {
			'b15: {
				v97 = sub_r(v57, splat(1u32 as u32));
				v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(4 * r))));
				v99 = i432610781694a20e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v94, a1, v98);
				v100 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(4 * r))));
				v106 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v100)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v94);
				v107 = and_r(v106, splat(255u32 as u32));
				v109 = cne_r(v74, splat(0u32 as u32));
				v110 = and_r(v94, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(4 * r))));
					v117 = add_r(splat(1u32 as u32), v74);
					v119 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v116));
					v124 = lda_u32(add64(a1, cat_w(add_r(v119, mul_r(splat(4u32 as u32), v117)), R([vdupq_n_u32(0); 2]))), v110);
					v127 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v107);
					v130 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v97);
					v132 = bsl_r(v110, R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v134 = and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v137 = and_r(v99, clt_r(v134, splat(2u32 as u32)));
					v138 = bic_r(v110, v137);
					v141 = bsl_r(v110, bsl_r(v138, v134, sub_r(splat(1u32 as u32), v134)), v97);
					(v144, v145, v146, v147) = (v130, v127, v132, v141);
					break 'b15;
				} else {
					(v144, v145, v146, v147) = (v97, v107, splat(528u32 as u32), v97);
					break 'b15;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v94, splat(9u32 as u32));
			v157 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v157, v94, (lo::<2, 4>(v56)));
			v164 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v165 = add_r(v144, splat(1u32 as u32));
			sta_u32(v164, v94, v165);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v94, v145);
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v177, v94, (lo::<2, 4>(v36)));
			v184 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v184, v94, (lo::<2, 4>(v37)));
			v191 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v191, v94, splat(4294967295u32 as u32));
			v197 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v197, v94, splat(0u32 as u32));
			(v200, v201, v202, v203, v204, v205) = (v94, splat(0u32 as u32), splat(4294967295u32 as u32), v93, v92, splat(0u32 as u32));
			'l16: loop {
				'b21: {
					v206 = any(&v200);
					if v206 {
						v216 = cle_r(v201, v144);
						v217 = and_r(v200, v216);
						v218 = any(&v217);
						if v218 {
							'b28: {
								v221 = add_r(a3, splat(8u32 as u32));
								v222 = mul_r(splat(4u32 as u32), v201);
								v223 = add_r(v221, v222);
								v227 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 2])));
								sta_u32(v227, v217, splat(0u32 as u32));
								v230 = ceq_r(v201, v144);
								v231 = bic_r(v217, v230);
								v234 = bsl_r(v231, and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v222.0[r], vdupq_n_u32(31))))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v235 = fla((cx.fp as u64).wrapping_add(14336), 8);
								{ let i = words2(iota(0)); stj_u64(v217, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v238 = cne_r(v234, splat(15u32 as u32));
								v239 = and_r(v217, v238);
								v240 = any(&v239);
								if v240 {
									'b31: {
										v243 = bic_r(v239, v230);
										v244 = any(&v243);
										if v244 {
											'b34: {
												v255 = ceq_r(v234, splat(14u32 as u32));
												v256 = bic_r(v243, v255);
												v257 = any(&v256);
												if v257 {
													v269 = and_r(v99, clt_r(v234, splat(2u32 as u32)));
													v270 = bic_r(v256, v269);
													v273 = bsl_r(v256, bsl_r(v270, v234, sub_r(splat(1u32 as u32), v234)), v97);
													v276 = v273;
													break 'b34;
												} else {
													v276 = v97;
													break 'b34;
												}
											}
											v277 = bsl_r(v243, v276, v147);
											v260 = v277;
											break 'b31;
										} else {
											v260 = v147;
											break 'b31;
										}
									}
									'b40: {
										v261 = i042cfd801ed907c7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v239, a0, a1, a4, a5, a6, v260);
										v263 = ceq_r(v261, splat(4294967295u32 as u32));
										v264 = bic_r(v239, v263);
										v265 = any(&v264);
										if v265 {
											v280 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v264, a0, a4, cat_w(v261, R([vdupq_n_u32(0); 2])), v235);
											v281 = bsl_r(v264, v280, splat(0u32 as u32));
											v284 = v281;
											break 'b40;
										} else {
											v284 = splat(0u32 as u32);
											break 'b40;
										}
									}
									v285 = bsl_r(v239, v284, splat(7u32 as u32));
									v286 = and_r(v239, v263);
									{ let i = words2(iota(0)); stj_u64(v286, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v247 = v285;
									break 'b28;
								} else {
									v247 = splat(7u32 as u32);
									break 'b28;
								}
							}
							'b39: {
								v249 = ceq_r(v247, splat(1u32 as u32));
								v250 = and_r(v217, v249);
								v251 = bic_r(v217, v249);
								v252 = any(&v250);
								if v252 {
									v289 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v290 = idafc5fc779f64b11(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v250, a1, a2, v223, v289);
									v292 = cne_r(v290, splat(4294967295u32 as u32));
									v293 = and_r(v250, v292);
									v294 = bic_r(v250, v292);
									v295 = bsl_r(v293, splat(2u32 as u32), v247);
									v301 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v293);
									v302 = bsl_r(v293, v301, splat(0u32 as u32));
									v303 = any(&v294);
									if v303 {
										'b45: {
											v328 = and_r(v294, v230);
											v329 = bic_r(v294, v230);
											v330 = any(&v328);
											if v330 {
												v333 = lda_u32(a7, v328);
												v334 = bsl_r(v328, v333, v202);
												v335 = lda_u32(a7, v328);
												sta_u32(a7, v328, add_r(v335, splat(1u32 as u32)));
												v340 = bsl_r(v328, orr_r(orr_r(v334, splat(64768u32 as u32)), splat(0u32 as u32)), v302);
												(v343, v344) = (v340, v334);
												break 'b45;
											} else {
												(v343, v344) = (v302, v202);
												break 'b45;
											}
										}
										v345 = bsl_r(v329, splat(11u32 as u32), v203);
										v346 = orr_r(v204, v329);
										(v306, v307, v308, v309, v310) = (v295, v345, v346, v343, v344);
										break 'b39;
									} else {
										(v306, v307, v308, v309, v310) = (v295, v203, v204, v302, v202);
										break 'b39;
									}
								} else {
									(v306, v307, v308, v309, v310) = (v247, v203, v204, splat(0u32 as u32), v202);
									break 'b39;
								}
							}
							'b46: {
								v312 = ceq_r(v306, splat(6u32 as u32));
								v313 = and_r(v251, v312);
								v314 = bic_r(v251, v312);
								v316 = cne_r(v201, v144);
								v317 = and_r(v313, v316);
								v318 = bsl_r(v317, splat(11u32 as u32), v307);
								v319 = orr_r(v308, v317);
								v321 = ceq_r(v306, splat(0u32 as u32));
								v322 = and_r(v314, v321);
								v323 = bsl_r(v322, splat(8u32 as u32), v318);
								v324 = orr_r(v319, v322);
								v325 = bic_r(v217, v324);
								v326 = any(&v325);
								if v326 {
									v348 = ceq_r(v306, splat(2u32 as u32));
									v350 = orr_r(v348, ceq_r(v306, splat(4u32 as u32)));
									v352 = orr_r(v350, ceq_r(v306, splat(5u32 as u32)));
									v355 = orr_r(v352, ceq_r(v306, splat(7u32 as u32)));
									v356 = and_r(v325, v355);
									v359 = bsl_r(v356, orr_r(v205, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v201.0[r], vdupq_n_u32(31))))))), v205);
									sta_u32(v227, v325, v306);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v325, v309);
									v371 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v372 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v371, v325, (lo::<2, 4>(v372)));
									v379 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v380 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v379, v325, (lo::<2, 4>(shr64(v380, (32u64 as u32) % 64))));
									v387 = v359;
									break 'b46;
								} else {
									v387 = v205;
									break 'b46;
								}
							}
							if v326 {
								v390 = bsl_r(v325, add_r(v201, splat(1u32 as u32)), v201);
								(v200, v201, v202, v203, v204, v205) = (v325, v390, v310, v323, v324, v387);
								continue 'l16;
							} else {
								(v208, v209, v210, v211) = (v324, v310, v387, v323);
								break 'b21;
							}
						} else {
							(v208, v209, v210, v211) = (v204, v202, v205, v203);
							break 'b21;
						}
					} else {
						(v208, v209, v210, v211) = (v204, v202, v205, v203);
						break 'b21;
					}
				}
				v212 = bic_r(v94, v208);
				v213 = any(&v212);
				if v213 {
					sta_u32(v191, v212, v209);
					sta_u32(v197, v212, v210);
					v395 = add_r(a3, splat(8u32 as u32));
					sta_u32(a8, v212, add_r(v395, mul_r(splat(4u32 as u32), v165)));
					v399 = bsl_r(v212, splat(0u32 as u32), v211);
					v114 = v399;
					break 'b14;
				} else {
					v114 = v211;
					break 'b14;
				}
			}
		} else {
			v114 = v93;
			break 'b14;
		}
	}
	return v114;
}

/// `cand_key`, called.
pub(super) unsafe fn i42801e24e56ad514(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = ic40c79dcff96c636(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i928d4b062c8e7dec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `plan_order_patterns`'s chunk of every lane.
pub(super) unsafe fn i42dd2a348339a01f(cx: Cx) {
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
	icda8b51a60ef2b16(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xfits`, called.
pub(super) unsafe fn i4308f7c2d2be04e6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			(v30, v31, v32, v33) = (v2, splat(0u32 as u32), splat(if v18 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v34 = any(&v30);
					if v34 {
						v41 = add64(a0, splat64(176u64 as u64));
						v42 = lda_u64(v41, v30);
						v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
						v48 = clt_r(v31, v46);
						v49 = and_r(v30, v48);
						v50 = any(&v49);
						if v50 {
							'b12: {
								v56 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v31))));
								v57 = lda_u64(v41, v49);
								v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 2]))), v49);
								v62 = ceq_r(v60, splat(3u32 as u32));
								v63 = and_r(v49, v62);
								v64 = bic_r(v49, v62);
								v65 = any(&v63);
								if v65 {
									v68 = add64(a0, splat64(184u64 as u64));
									v69 = lda_u64(v68, v63);
									v70 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v63, a0, v69, a2, a3, a4, v31);
									v71 = lda_u64(v68, v63);
									v72 = lda_u64(v41, v63);
									v76 = lda_u32(add64(v72, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
									v79 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v63, a0, v71, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v81 = ne64(v70, v79);
									v82 = and_r(v63, v81);
									v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v32);
									v84 = orr_r(v33, v82);
									(v87, v88) = (v83, v84);
									break 'b12;
								} else {
									(v87, v88) = (v32, v33);
									break 'b12;
								}
							}
							'b17: {
								v89 = any(&v64);
								if v89 {
									'b18: {
										v91 = (words2(v31)[first(&v64) & 7] as u32);
										v92 = i7c719e0bde3411e5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v64, a0, a1, v91);
										v93 = v92;
										v94 = and_r(v64, v93);
										v95 = any(&v94);
										if v95 {
											v104 = lda_u64(add64(a0, splat64(184u64 as u64)), v94);
											v105 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v94, a0, v104, a2, a3, a4, v31);
											v106 = (words2(v31)[first(&v94) & 7] as u32);
											v107 = ib642e54db1a03125(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v94, a0, a1, v106);
											v109 = bsl_r(v94, ne64(v105, v107), v92);
											v112 = v109;
											break 'b18;
										} else {
											v112 = v92;
											break 'b18;
										}
									}
									v113 = v112;
									v114 = and_r(v64, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v87);
									v116 = orr_r(v88, v114);
									(v98, v99) = (v116, v115);
									break 'b17;
								} else {
									(v98, v99) = (v88, v87);
									break 'b17;
								}
							}
							v100 = bic_r(v49, v98);
							v101 = any(&v100);
							if v101 {
								v119 = bsl_r(v100, add_r(v31, splat(1u32 as u32)), v31);
								(v30, v31, v32, v33) = (v100, v119, v99, v98);
								continue 'l3;
							} else {
								(v36, v37) = (v98, v99);
								break 'b9;
							}
						} else {
							(v36, v37) = (v33, v32);
							break 'b9;
						}
					} else {
						(v36, v37) = (v33, v32);
						break 'b9;
					}
				}
				v38 = bic_r(v2, v36);
				v39 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
				v28 = v39;
				break 'b4;
			}
		} else {
			v26 = if7f4d4cc136aa9a1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, a2, a3, a4);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `ch_fn_swap`, called.
pub(super) unsafe fn i432610781694a20e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ibe9038b81949422f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `rl_find`, called.
pub(super) unsafe fn i434e77a1a391f423(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (v1, 0u32, v10, v6);
					'l6: loop {
						'b10: {
							v31 = (((base_on(&v21, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = if any(&v21) { v22 } else { v23 };
								v42 = orr_r(v24, v21);
								(v45, v46) = (v42, v41);
								break 'b10;
							} else {
								(v45, v46) = (v24, v23);
								break 'b10;
							}
						}
						v47 = bic_r(v21, v45);
						v48 = any(&v47);
						if v48 {
							v51 = if any(&v47) { v22.wrapping_add(1u32) } else { v22 };
							if v48 {
								v54 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v51 < v54)) {
									(v21, v22, v23, v24) = (v47, v51, v46, v45);
									continue 'l6;
								} else {
									(v34, v35) = (v45, v46);
									break 'b7;
								}
							} else {
								(v34, v35) = (v45, v46);
								break 'b7;
							}
						} else {
							(v34, v35) = (v45, v46);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v6, v10);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `merge_seal`'s chunk of every lane.
pub(super) unsafe fn i4385fddd8e880345(cx: Cx) {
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
	i4997dbbc731c8470(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_sample`, called.
pub(super) unsafe fn i439b1f43e191ceca(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: u64;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: i64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v73: u64;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: bool;
	let mut v103: u32;
	let mut v206: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v110: u32;
	let mut v113: i64;
	let mut v117: i64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: i64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: i64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v156: i64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: i64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v175: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v188: u64;
	let mut v189: u64;
	let mut v193: u32;
	let mut v196: u32;
	let mut v201: u32;
	'b4: {
		v2 = k;
		v27 = a0.wrapping_add(248u64);
		v28 = (((v27 as u64)) as *const u64).read_unaligned();
		v29 = (cx.fp as u64).wrapping_add(12800);
		v30 = (cx.fp as u64).wrapping_add(15616);
		i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v28, a4);
		v32 = (cx.fp as u64).wrapping_add(29696);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 88);
		core::ptr::copy((v30 as u64) as *const u8, (v29 as u64) as *mut u8, 88);
		(((v29 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v36 = (cx.fp as u64).wrapping_add(12808);
		v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v36 as u64)) as *mut i64).write_unaligned(v37);
		v39 = (cx.fp as u64).wrapping_add(12816);
		v40 = (((v36 as u64)) as *const i64).read_unaligned();
		(((v39 as u64)) as *mut i64).write_unaligned(v40);
		v42 = v29.wrapping_add(40u64);
		v43 = (cx.fp as u64).wrapping_add(26112);
		(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v46 = (cx.fp as u64).wrapping_add(26120);
		(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v48 = (cx.fp as u64).wrapping_add(26624);
		core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v50 = (cx.fp as u64).wrapping_add(18432);
		core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		core::ptr::copy((v50 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
		v53 = v29.wrapping_add(56u64);
		(((v43 as u64)) as *mut u64).write_unaligned(0u64);
		(((v46 as u64)) as *mut i64).write_unaligned(v37);
		core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v57 = (cx.fp as u64).wrapping_add(18944);
		core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v60 = (cx.fp as u64).wrapping_add(12872);
		(((v60 as u64)) as *mut u64).write_unaligned(0u64);
		v62 = (cx.fp as u64).wrapping_add(12880);
		(((v62 as u64)) as *mut u32).write_unaligned(0u32);
		v64 = (cx.fp as u64).wrapping_add(12884);
		v65 = if627d1aab616d47f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		(((v64 as u64)) as *mut u32).write_unaligned(v65);
		if ((0u32 < a3)) {
			v69 = 0u32;
			'l3: loop {
				'b9: {
					v70 = v69.checked_div(128u32).unwrap_or(0);
					v71 = any(&v2);
					if v71 {
						'b10: {
							v96 = v70.wrapping_mul(128u32);
							v97 = v69.wrapping_add(256u32);
							v98 = (v97 < a3);
							if v98 {
								v103 = v97;
								break 'b10;
							} else {
								v103 = a3;
								break 'b10;
							}
						}
						if ((v96 < v103)) {
							v79 = v70;
							'l17: loop {
								'b22: {
									v80 = (cx.fp as u64).wrapping_add(26112);
									core::ptr::copy((v27 as u64) as *const u8, (v80 as u64) as *mut u8, 104);
									v82 = (cx.fp as u64).wrapping_add(26148);
									v83 = (((v82 as u64)) as *const u32).read_unaligned();
									v84 = (cx.fp as u64).wrapping_add(26200);
									v85 = (((v84 as u64)) as *const u32).read_unaligned();
									v91 = v83.wrapping_add(a1.wrapping_mul(v85).wrapping_add(v79).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v93 = a3.wrapping_sub(v79.wrapping_mul(128u32));
									if ((128u32 < v93)) {
										v110 = 128u32;
										break 'b22;
									} else {
										v110 = v93;
										break 'b22;
									}
								}
								v113 = (((v28.wrapping_add(((v91 as u64))) as u64)) as *const i64).read_unaligned();
								v117 = (((v28.wrapping_add(((v91.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v118 = (cx.fp as u64).wrapping_add(20992);
								v122 = (((v28.wrapping_add(((v91.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v118 as u64)) as *mut u64).write_unaligned(v122);
								v124 = (cx.fp as u64).wrapping_add(21000);
								v128 = (((v28.wrapping_add(((v91.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v124 as u64)) as *mut i64).write_unaligned(v128);
								v130 = (cx.fp as u64).wrapping_add(21504);
								v134 = (((v28.wrapping_add(((v91.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (cx.fp as u64).wrapping_add(21512);
								v140 = (((v28.wrapping_add(((v91.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (((v29 as u64)) as *const i64).read_unaligned();
								v144 = splat(if ((v113 < v142)) { u32::MAX } else { 0 });
								v145 = bic_r(v2, v144);
								v146 = (((base_on(&v145, (v29 as u64)) as u64)) as *const i64).read_unaligned();
								(((v29 as u64)) as *mut i64).write_unaligned((if any(&v145) { v146 } else { v113 }));
								v149 = (((v36 as u64)) as *const i64).read_unaligned();
								v151 = splat(if ((v117 > v149)) { u32::MAX } else { 0 });
								v152 = bic_r(v2, v151);
								v153 = (((base_on(&v152, (v36 as u64)) as u64)) as *const i64).read_unaligned();
								(((v36 as u64)) as *mut i64).write_unaligned((if any(&v152) { v153 } else { v117 }));
								v156 = (((v39 as u64)) as *const i64).read_unaligned();
								v158 = splat(if ((v113 > v156)) { u32::MAX } else { 0 });
								v159 = bic_r(v2, v158);
								v160 = (((base_on(&v159, (v39 as u64)) as u64)) as *const i64).read_unaligned();
								(((v39 as u64)) as *mut i64).write_unaligned((if any(&v159) { v160 } else { v113 }));
								v163 = (cx.fp as u64).wrapping_add(22016);
								if57421571a470243(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v42, v118);
								v165 = (cx.fp as u64).wrapping_add(27648);
								core::ptr::copy((v165 as u64) as *const u8, (v163 as u64) as *mut u8, 16);
								core::ptr::copy((v163 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
								v168 = (cx.fp as u64).wrapping_add(22528);
								i974c0c5897beef13(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v53, v130);
								core::ptr::copy((v165 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
								core::ptr::copy((v168 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
								v175 = (((v28.wrapping_add(((v91.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v176 = (v175 & 65535u32);
								v177 = (((v62 as u64)) as *const u32).read_unaligned();
								(((v62 as u64)) as *mut u32).write_unaligned(v177.wrapping_add(v176));
								v180 = (v110 as u64);
								v181 = (v117 as u64);
								v184 = (v181.wrapping_sub(((v113 as u64))).leading_zeros() as u64);
								v188 = v180.wrapping_mul(((64u32.wrapping_sub(((v184 as u32))) as u64)));
								v189 = (((v60 as u64)) as *const u64).read_unaligned();
								(((v60 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(v188));
								if v71 {
									v193 = v79.wrapping_add(1u32);
									if v71 {
										'b29: {
											v196 = v193.wrapping_mul(128u32);
											if v98 {
												v201 = v97;
												break 'b29;
											} else {
												v201 = a3;
												break 'b29;
											}
										}
										if ((v196 < v201)) {
											v79 = v193;
											continue 'l17;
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
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				if v71 {
					v206 = v69.wrapping_add(2048u32);
					if v71 {
						if ((v206 < a3)) {
							v69 = v206;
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
	v73 = (cx.fp as u64).wrapping_add(23040);
	core::ptr::copy((v29 as u64) as *const u8, (v73 as u64) as *mut u8, 88);
	return ;
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `state_end`, called.
pub(super) unsafe fn i43ae2ce8a0ee6715(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v16: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla((cx.fp as u64).wrapping_add(5888), 80);
			i55fc0f37df2d9e81(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `merge_digests_inner`, called.
pub(super) unsafe fn i43b4c79bb93bab0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i09ced909a92dcd74(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v121, v127, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `sk_log2_q30`, called.
pub(super) unsafe fn i43b5140931deb7d4(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `merge_enc_items_n`, called.
pub(super) unsafe fn i43e30e8fc5c539c2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v11 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v25);
	v27 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
	v31 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v35 = lda_u32(add64(v33, splat64(4u64 as u64)), v2);
	v36 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v30 as u64), v8, v35);
	v38 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
	v46 = cne_r(v44, splat(0u32 as u32));
	v47 = bic_r(v2, v46);
	v48 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v50 = fla((cx.fp as u64).wrapping_add(25688), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
	return bsl_r(v47, mul_r(v49, v51), splat(0u32 as u32));
}

/// `phase_bloom_clear`, called.
pub(super) unsafe fn i43eef8486c76a98b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = i044b132291514ddf(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

