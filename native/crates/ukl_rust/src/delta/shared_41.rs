//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_next`, called.
pub(super) unsafe fn i6f4c20fe2b76527c(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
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
		v30 = (l64(a0)[first(&v2)] as u64);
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
									v85 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = i68060ab3a2e285c1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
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
											v107 = i911f5e14c652a231(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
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
													v189 = i040184fdfe0521db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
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
																	v259 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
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
															v282 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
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
															v304 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = i68060ab3a2e285c1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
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
																v343 = i911f5e14c652a231(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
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
										if9c16f596b65371c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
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
			v37 = i4cb2000dadb73856(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `claim`, called.
pub(super) unsafe fn i6f6e77cf99b2c312(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `probe_val`, called.
pub(super) unsafe fn i6fa7e84a90514410(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `phase_seal`, called.
pub(super) unsafe fn i6fe49bed0c79708a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v21: u32;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: u64;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v85: u64;
	let mut v87: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: u64;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v128: u64;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v137: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v158: u64;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	v15 = k;
	v21 = 0u32;
	v25 = 0u64;
	v29 = (l64(a0)[first(&v15)] as u64);
	v31 = eq64(a0, splat64(v29 as u64));
	v32 = bic_r(v15, v31);
	v33 = (l64(a1)[first(&v15)] as u64);
	v35 = eq64(a1, splat64(v33 as u64));
	v36 = bic_r(v15, v35);
	v37 = orr_r(v32, v36);
	v38 = any(&v37);
	if v38 {
		'b7: {
			v40 = lda_u64(a1, v15);
			v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v15);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v15, v44);
			v46 = any(&v45);
			if v46 {
				'b8: {
					v50 = fla(cx.fp as u64 + 10240, 248);
					v51 = (l64(a0)[first(&v45)] as u64);
					v53 = eq64(a0, splat64(v51 as u64));
					v54 = bic_r(v45, v53);
					v55 = any(&v54);
					if v55 {
						ia868294bbf9e0502(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, splat64(a2 as u64));
						v63 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					} else {
						i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v51, a2);
						v67 = fla(cx.fp as u64 + 36352, 248);
						cpy(at((cx.fp as u64 + 10240), iota(0), 248), at((cx.fp as u64 + 36352), iota(0), 248), &v45, 248);
						break 'b8;
					}
				}
				'b15: {
					v70 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, v50);
					v71 = bsl_r(v45, v70, splat(0u32 as u32));
					v73 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
					v79 = (((a2.wrapping_add(((((((v73 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v80 = bsl_r(v45, splat(v79 as u32), splat(0u32 as u32));
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v71)[last(&v45)] as u32));
					(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned((words2(v80)[last(&v45)] as u32));
					v85 = a2.wrapping_add(368u64);
					v87 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v93 = (((a2.wrapping_add(((((((v87 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v93);
					v95 = a2.wrapping_add(376u64);
					v96 = lda_u64(a1, v45);
					v98 = lda_u64(add64(v96, splat64(40u64 as u64)), v45);
					(((v95 as u64)) as *mut u64).write_unaligned((l64(v98)[last(&v45)] as u64));
					v100 = a2.wrapping_add(384u64);
					v101 = lda_u64(a1, v45);
					v103 = lda_u64(add64(v101, splat64(40u64 as u64)), v45);
					v104 = add64(a0, splat64(208u64 as u64));
					v105 = lda_u32(v104, v45);
					v107 = cne_r(v105, splat(4294967295u32 as u32));
					v108 = and_r(v45, v107);
					v109 = bic_r(v45, v107);
					v110 = any(&v108);
					if v110 {
						v112 = lda_u32(v104, v108);
						v113 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v108, a0, v112);
						v115 = lda_u64(add64(v113, splat64(384u64 as u64)), v108);
						v118 = v115;
						break 'b15;
					} else {
						v118 = splat64(v25 as u64);
						break 'b15;
					}
				}
				(((v100 as u64)) as *mut u64).write_unaligned((l64(add64(v103, bsl_w(v109, splat64(0u64 as u64), v118)))[last(&v45)] as u64));
				(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
				(v58, v59) = (v71, v80);
				break 'b7;
			} else {
				(v58, v59) = (splat(0u32 as u32), splat(0u32 as u32));
				break 'b7;
			}
		}
		if ((a3 == 0u64)) {
			return ;
		} else {
			'b16: {
				(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
				v128 = a3.wrapping_add(328u64);
				(((v128 as u64)) as *mut u64).write_unaligned((l64(cat_w(v42, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
				v131 = a3.wrapping_add(336u64);
				v132 = lda_u64(a1, v15);
				v134 = lda_u32(add64(v132, splat64(0u64 as u64)), v15);
				(((v131 as u64)) as *mut u64).write_unaligned((l64(cat_w(v134, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
				v137 = a3.wrapping_add(344u64);
				(((v137 as u64)) as *mut u64).write_unaligned((l64(cat_w(v58, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
				v140 = a3.wrapping_add(352u64);
				(((v140 as u64)) as *mut u64).write_unaligned((l64(cat_w(v59, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
				v143 = a3.wrapping_add(360u64);
				v144 = bic_r(v15, v44);
				if v46 {
					v147 = lda_u32(add64(a0, splat64(208u64 as u64)), v45);
					v148 = add_r(v58, v59);
					v149 = (words2(v147)[first(&v45)] as u32);
					v150 = (words2(v148)[first(&v45)] as u32);
					v151 = ia6a33c1a13e05ce3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, a0, v149, v150);
					v154 = v151;
					break 'b16;
				} else {
					v154 = splat(v21 as u32);
					break 'b16;
				}
			}
			(((v143 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v144, splat(0u32 as u32), v154), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v158 = a3.wrapping_add(368u64);
			v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
			v162 = lda_u32(add64(v160, splat64(336u64 as u64)), v15);
			v164 = lda_u32(add64(v160, splat64(332u64 as u64)), v15);
			v166 = clt_r(v162, v164);
			v167 = bic_r(v15, v166);
			(((v158 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v167, v164, v162), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			return ;
		}
	} else {
		i13231af79231a2d4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, v29, v33, a2, a3);
		return ;
	}
}

/// `order_passes_items`'s chunk of every lane.
pub(super) unsafe fn i6fefd78500143ea3(cx: Cx) {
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
	i858e42e37eaae60a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_items_inner`, called.
pub(super) unsafe fn i702acf80966a54a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ib7a655649a6d2460(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_n`, called.
pub(super) unsafe fn i709cdd60967fdc7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v40 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v3);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla(cx.fp as u64 + 26112, 216);
			cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v45, 216);
			v50 = fla(cx.fp as u64 + 26296, 216);
			v51 = ld_u64(((cx.fp as u64 + 26296)) as *const u8, iota(0), 216);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v45);
			v54 = bsl_r(v45, v53, splat(0u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `merge_pscan_items_inner`, called.
pub(super) unsafe fn i70a049965c05620d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i35eb563c27710db3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i70cc2e3396a3f65e(cx: Cx) {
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
	i9d233660f8cb46b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn i7111bc3ca17ba82e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v137 = a2.wrapping_add(((v81.wrapping_mul(v47) as u64)));
								v138 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v140 = fla(cx.fp as u64 + 28672, 176);
								cpy(at((cx.fp as u64 + 28672), iota(0), 176), at((cx.fp as u64 + 20480), iota(0), 176), &v111, 176);
								v142 = (((v137 as u64)) as *const u64).read_unaligned();
								v144 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v111, v140, splat(((v142 as u32)) as u32));
								v146 = lda_u64(add64(v144, splat64(328u64 as u64)), v111);
								v147 = lo::<2, 4>(v146);
								v150 = v147;
								break 'b25;
							} else {
								v150 = splat(v42 as u32);
								break 'b25;
							}
						}
						v152 = (words2(bsl_r(v133, splat(0u32 as u32), v150))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v152);
						if v58 {
							v155 = v81.wrapping_add(1u32);
							if v58 {
								if ((v155 < v45)) {
									v81 = v155;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

