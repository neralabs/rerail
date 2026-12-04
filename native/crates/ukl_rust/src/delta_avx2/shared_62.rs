//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0935d2230b8273f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v160: bool;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v115: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v132: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v193: bool;
	let mut v393: R<1>;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v223: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v278: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v247: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v379: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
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
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 1])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = id1dd0df613587eeb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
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
											v107 = i216721c8296e93f3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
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
														{ let a = l64(add64(v118, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v121); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
												{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v142); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
													v189 = i131407c22659f3bd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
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
															v232 = lda_u32(add64(v225, cat_w(add_r(v227, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v198);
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
																	v257 = add64(v253, cat_w(v255, R([vdupq_n_u32(0); 1])));
																	v258 = lda_u32(v165, v241);
																	v259 = i09903f49efc752b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
																	v261 = add_r(v251, (lo::<1, 2>(v259)));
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
															v282 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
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
															v304 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = id1dd0df613587eeb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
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
																		{ let a = l64(add64(v321, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v324); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
																v343 = i216721c8296e93f3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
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
																			{ let a = l64(add64(v350, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v353); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
																	{ let a = l64(add64(v371, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
										i1d9e4f1a0edee58d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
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
			v37 = ie495d48ab6ad67c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib096da6d5978a875(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v51: i64;
	let mut v61: i64;
	let mut v70: u32;
	let mut v71: i64;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i6888f44a272a16e2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v20.wrapping_add(a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i4b89d7d9074421e0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = ie551b4236eed92d2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = ib6d9e84d2bb02715(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, splat(v44 as u32), splat(v45 as u32));
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i4b89d7d9074421e0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = (v50 as i64);
					v42 = splat64(v51 as u64);
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v61 = (((v28.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v24.wrapping_mul(v32).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v42 = splat64(v61 as u64);
						break 'b3;
					} else {
						v70 = (((v28.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(v32.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = (v70 as i64);
						v42 = splat64(v71 as u64);
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `cand_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0c3084a42fc7fd3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = clt_r(a4, splat(v12 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i8319c9494b031d37(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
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
			v29 = i6c15ca34261ef5a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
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

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0c83f9ea14cab42(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla(cx.fp as u64 + 6656, 80);
				i00253b3875d9d246(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla(cx.fp as u64 + 18432, 80);
				cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v2, 80);
				{ let f = at((cx.fp as u64 + 6656), iota(0), 80); core::ptr::copy(f[first(&v2)] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0d12106249e8dae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v28 = lo::<1, 2>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<1, 2>(v26);
			v30 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<1, 2>(v30);
			(v37, v38, v39) = (v1, splat(1u32 as u32), v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(v38, v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i65110573a2de582d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, v28, v38, 1u32, 2u32, add_r(sub_r(a3, v29), v38));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v56 = bsl_r(v44, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v44, v56, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i76b8245ca0572265(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib11d3716a96e8f85(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v93: u32;
	let mut v134: u32;
	let mut v137: i64;
	let mut v140: i32;
	let mut v144: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v147: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v154: bool;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v131: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v156: R<1>;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: i64;
	let mut v281: i32;
	let mut v285: u32;
	let mut v286: u32;
	let mut v288: i64;
	let mut v291: i32;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v301: bool;
	let mut v122: u32;
	let mut v186: bool;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v303: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v188: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v345: u64;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v272: R<1>;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v382: u32;
	let mut v384: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v990: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v426: u32;
	let mut v428: u64;
	let mut v430: R<2>;
	let mut v431: u64;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v443: R<2>;
	let mut v447: R<2>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<2>;
	let mut v1013: u64;
	let mut v1014: u32;
	let mut v1016: u64;
	let mut v1018: R<2>;
	let mut v1019: u64;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: bool;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v450: R<2>;
	let mut v451: u64;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v982: R<1>;
	let mut v1027: R<2>;
	let mut v1031: R<2>;
	let mut v268: R<1>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v1034: R<2>;
	let mut v1035: u64;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: u64;
	let mut v487: u32;
	let mut v489: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v1042: R<2>;
	let mut v1046: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v539: R<1>;
	let mut v540: R<2>;
	let mut v541: u64;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v1049: R<2>;
	let mut v1051: R<2>;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v556: u32;
	let mut v557: u32;
	let mut v558: u32;
	let mut v560: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v565: u32;
	let mut v567: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v1063: R<1>;
	let mut v1064: R<2>;
	let mut v1066: R<1>;
	let mut v1069: R<1>;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1074: u64;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1081: R<1>;
	let mut v570: R<2>;
	let mut v571: u64;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v939: R<1>;
	let mut v943: R<1>;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: u32;
	let mut v951: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v1086: R<2>;
	let mut v1090: R<2>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v1093: u64;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1188: R<1>;
	let mut v585: R<2>;
	let mut v586: u64;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: u32;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1100: R<2>;
	let mut v1104: R<2>;
	let mut v593: R<2>;
	let mut v597: R<2>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v1108: R<2>;
	let mut v1110: u32;
	let mut v1111: u32;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v600: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v1120: R<1>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<1>;
	let mut v1131: R<2>;
	let mut v1132: R<1>;
	let mut v1138: R<1>;
	let mut v1139: u64;
	let mut v1140: u32;
	let mut v1143: u64;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: bool;
	let mut v619: u32;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v1151: R<2>;
	let mut v1155: R<2>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v1158: u64;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v631: bool;
	let mut v1165: R<2>;
	let mut v1169: R<2>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v633: R<1>;
	let mut v1173: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: u32;
	let mut v1180: u32;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v659: R<2>;
	let mut v661: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v672: bool;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v807: R<2>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v817: R<1>;
	let mut v818: u64;
	let mut v819: u32;
	let mut v822: u64;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v674: R<2>;
	let mut v773: R<1>;
	let mut v830: R<2>;
	let mut v834: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v697: R<1>;
	let mut v698: R<2>;
	let mut v699: u64;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v837: u64;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v709: u32;
	let mut v711: R<2>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v719: R<2>;
	let mut v844: R<2>;
	let mut v848: R<2>;
	let mut v722: R<2>;
	let mut v723: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v730: R<2>;
	let mut v734: R<2>;
	let mut v860: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v871: R<1>;
	let mut v872: u64;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v737: R<2>;
	let mut v738: u64;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v895: R<2>;
	let mut v899: R<2>;
	let mut v886: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v745: R<2>;
	let mut v749: R<2>;
	let mut v902: u64;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v936: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v909: R<2>;
	let mut v913: R<2>;
	let mut v769: R<1>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	v9 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v45 = (l64(a0)[first(&v9)] as u64);
	v47 = eq64(a0, splat64(v45 as u64));
	v48 = bic_r(v9, v47);
	v49 = any(&v48);
	if v49 {
		v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v9);
		v53 = add64(a0, splat64(248u64 as u64));
		v54 = lda_u64(v53, v9);
		v55 = add64(a0, splat64(308u64 as u64));
		v56 = lda_u32(v55, v9);
		sta_u32(add64(v54, cat_w(v56, R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
		v60 = lda_u64(v53, v9);
		v61 = lda_u32(v55, v9);
		sta_u32(add64(v60, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
		(v69, v70) = (v9, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v69);
				if v71 {
					v84 = lda_u32(add64(a0, splat64(324u64 as u64)), v69);
					v86 = clt_r(v70, v84);
					v87 = and_r(v69, v86);
					v88 = any(&v87);
					if v88 {
						'b14: {
							if v88 {
								v93 = 0u32;
								'l13: loop {
									'b25: {
										v94 = fla(cx.fp as u64 + 12800, 32);
										v95 = (l64(v53)[first(&v87)] as u64);
										v97 = eq64(v53, splat64(v95 as u64));
										v98 = bic_r(v87, v97);
										v99 = any(&v98);
										if v99 {
											ie07b93770e8faf7d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v53, v70, splat(v93 as u32));
											v105 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										} else {
											i6d7c0dfff0e949f3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v95, v70, v93);
											v109 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										}
									}
									v112 = fla(cx.fp as u64 + 57856, 104);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v87, 104);
									v114 = fla(cx.fp as u64 + 57904, 104);
									v115 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
									i54d9da26764e5450(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, a0, v94, add_r(v115, mul_r(add_r(mul_r(splat(2u32 as u32), v70), splat(v93 as u32)), splat(128u32 as u32))));
									if v88 {
										v122 = v93.wrapping_add(1u32);
										if v88 {
											if ((v122 < 2u32)) {
												v93 = v122;
												continue 'l13;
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
						}
						if v88 {
							v131 = bsl_r(v87, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70) = (v87, v131);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v74 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v75 = (v74 as u32);
				v76 = add64(a0, splat64(320u64 as u64));
				v77 = lda_u32(v76, v9);
				v79 = ceq_r(v77, splat(2u32 as u32));
				v80 = and_r(v9, v79);
				v81 = any(&v80);
				if v81 {
					v134 = v75.wrapping_add(8u32);
					v137 = (((v134 & ((!3u32)))) as i64);
					v140 = (((a1.wrapping_add(((v134 as u64))) as u64)) as *const i32).read_unaligned();
					v144 = (v137.wrapping_add((((v140 as i64)).wrapping_mul((4i64 as i64)))) as u32);
					(v151, v152, v153) = (v80, splat(0u32 as u32), v13);
					'l15: loop {
						'b28: {
							v154 = any(&v151);
							if v154 {
								v161 = lda_u32(add64(a0, splat64(316u64 as u64)), v151);
								v163 = clt_r(v152, v161);
								v164 = and_r(v151, v163);
								v165 = any(&v164);
								if v165 {
									v170 = add_r(add_r(splat(v144 as u32), mul_r(v152, splat(24u32 as u32))), splat(16u32 as u32));
									v173 = cat_w(and_r(v170, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
									v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v164, v170), 1);
									v180 = lo::<1, 2>(add64(v173, mul64(sx64(v176), splat64((8i64 as i64) as u64))));
									(v183, v184, v185) = (v164, splat(0u32 as u32), v153);
									'l32: loop {
										'b46: {
											v186 = any(&v183);
											if v186 {
												v193 = lda_u32(add64(a0, splat64(344u64 as u64)), v183);
												v195 = clt_r(v184, v193);
												v196 = and_r(v183, v195);
												v197 = any(&v196);
												if v197 {
													'b59: {
														v201 = add_r(v180, mul_r(v184, splat(64u32 as u32)));
														v202 = lda_u64(v53, v196);
														v203 = fla(cx.fp as u64 + 57856, 104);
														cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v196, 104);
														v205 = fla(cx.fp as u64 + 57896, 104);
														v206 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
														v207 = fla(cx.fp as u64 + 57952, 104);
														v208 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
														v214 = add_r(v206, mul_r(add_r(mul_r(add_r(mul_r(v152, v208), v184), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
														v215 = fla(cx.fp as u64 + 68352, 88);
														v216 = (l64(v202)[first(&v196)] as u64);
														v217 = (words1(v214)[first(&v196)] as u32);
														if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v216, v217);
														v219 = (cx.fp as u64 + 76800);
														cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v219 as u64); 8], &v196, 88);
														v221 = fla(cx.fp as u64 + 60416, 248);
														v222 = (l64(v215)[first(&v196)] as u64);
														v224 = eq64(v215, splat64(v222 as u64));
														v225 = bic_r(v196, v224);
														v226 = any(&v225);
														if v226 {
															iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v215, 4294967295u32);
															v230 = fla(cx.fp as u64 + 88576, 248);
															cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v196, 248);
															break 'b59;
														} else {
															i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v222, 4294967295u32);
															v234 = fla(cx.fp as u64 + 88576, 248);
															cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v196, 248);
															break 'b59;
														}
													}
													'b72: {
														v237 = fla(cx.fp as u64 + 58368, 64);
														v238 = (l64(v221)[first(&v196)] as u64);
														v240 = eq64(v221, splat64(v238 as u64));
														v241 = bic_r(v196, v240);
														v242 = any(&v241);
														if v242 {
															ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v221);
															v245 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														} else {
															ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v238);
															v249 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														}
													}
													v252 = fla(cx.fp as u64 + 71168, 64);
													cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v196, 64);
													v254 = fla(cx.fp as u64 + 13568, 64);
													cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v196, 64);
													v256 = (words1(v201)[first(&v196)] as u32);
													v257 = (words1(v152)[first(&v196)] as u32);
													v258 = (words1(v184)[first(&v196)] as u32);
													v259 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v196, a1, v53, v256, v254, 0u32, v257, 0u32, v258, a2);
													v261 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
													v262 = and_r(v196, v261);
													v263 = orr_r(v185, v262);
													v264 = bic_r(v196, v263);
													v265 = any(&v264);
													if v265 {
														v268 = bsl_r(v264, add_r(v184, splat(1u32 as u32)), v184);
														(v183, v184, v185) = (v264, v268, v263);
														continue 'l32;
													} else {
														v188 = v263;
														break 'b46;
													}
												} else {
													v188 = v185;
													break 'b46;
												}
											} else {
												v188 = v185;
												break 'b46;
											}
										}
										v189 = bic_r(v164, v188);
										v190 = any(&v189);
										if v190 {
											v272 = bsl_r(v189, add_r(v152, splat(1u32 as u32)), v152);
											(v151, v152, v153) = (v189, v272, v188);
											continue 'l15;
										} else {
											v156 = v188;
											break 'b28;
										}
									}
								} else {
									v156 = v153;
									break 'b28;
								}
							} else {
								v156 = v153;
								break 'b28;
							}
						}
						v157 = bic_r(v80, v156);
						v158 = orr_r(v156, v157);
						v147 = v158;
						break 'b16;
					}
				} else {
					v147 = v13;
					break 'b16;
				}
			}
			v148 = bic_r(v9, v147);
			v149 = any(&v148);
			if v149 {
				v275 = v75.wrapping_add(32u32);
				v276 = (!7u32);
				v278 = (((v275 & v276)) as i64);
				v281 = (((a1.wrapping_add(((v275 as u64))) as u64)) as *const i32).read_unaligned();
				v285 = (v278.wrapping_add((((v281 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v286 = v75.wrapping_add(40u32);
				v288 = (((v286 & v276)) as i64);
				v291 = (((a1.wrapping_add(((v286 as u64))) as u64)) as *const i32).read_unaligned();
				v295 = (v288.wrapping_add((((v291 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				(v298, v299, v300) = (v148, splat(0u32 as u32), v147);
				'l29: loop {
					'b41: {
						v301 = any(&v298);
						if v301 {
							v307 = add64(a0, splat64(316u64 as u64));
							v308 = lda_u32(v307, v298);
							v310 = clt_r(v299, v308);
							v311 = and_r(v298, v310);
							v312 = any(&v311);
							if v312 {
								'b57: {
									v316 = add_r(splat(v285 as u32), mul_r(v299, splat(136u32 as u32)));
									v317 = lda_u32(v76, v311);
									v319 = ceq_r(v317, splat(3u32 as u32));
									v320 = and_r(v311, v319);
									v321 = any(&v320);
									if v321 {
										'b60: {
											v325 = lda_u32(add64(a0, splat64(324u64 as u64)), v320);
											v326 = add_r(v325, v299);
											v327 = fla(cx.fp as u64 + 13824, 64);
											v328 = lda_u64(v53, v320);
											v329 = fla(cx.fp as u64 + 57856, 104);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v320, 104);
											v331 = fla(cx.fp as u64 + 57896, 104);
											v332 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v333 = fla(cx.fp as u64 + 57952, 104);
											v334 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v340 = add_r(v332, mul_r(add_r(mul_r(add_r(mul_r(v299, v334), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v341 = fla(cx.fp as u64 + 17920, 88);
											v342 = (l64(v328)[first(&v320)] as u64);
											v343 = (words1(v340)[first(&v320)] as u32);
											if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v342, v343);
											v345 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v345 as u64); 8], &v320, 88);
											v347 = lda_u64(v53, v320);
											v348 = lda_u32(v307, v320);
											v349 = add_r(v348, v326);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v320, 104);
											v351 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v352 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v362 = lda_u32(add64(v347, cat_w(add_r(add_r(v351, mul_r(add_r(mul_r(add_r(mul_r(v349, v352), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
											v363 = fla(cx.fp as u64 + 15872, 64);
											v364 = (l64(v341)[first(&v320)] as u64);
											v366 = eq64(v341, splat64(v364 as u64));
											v367 = bic_r(v320, v366);
											v368 = any(&v367);
											if v368 {
												v377 = (words1(v362)[first(&v320)] as u32);
												i5595bb20da853cc5(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v341, v377);
												v379 = fla(cx.fp as u64 + 81408, 64);
												cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v320, 64);
												break 'b60;
											} else {
												v382 = (words1(v362)[first(&v320)] as u32);
												i23424c6d851fe74a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v364, v382);
												v384 = fla(cx.fp as u64 + 81408, 64);
												cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v320, 64);
												break 'b60;
											}
										}
										cpy(at((cx.fp as u64 + 13824), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v320, 64);
										v388 = add_r(v316, splat(8u32 as u32));
										v389 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
										v391 = ceq_r(v389, splat(5u32 as u32));
										v392 = bic_r(v320, v391);
										v393 = bsl_r(v392, splat(0u32 as u32), splat(2u32 as u32));
										v394 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
										v396 = ceq_r(v394, splat(5u32 as u32));
										v397 = bic_r(v320, v396);
										v398 = bsl_r(v397, splat(0u32 as u32), v326);
										v399 = (words1(v388)[first(&v320)] as u32);
										v400 = (words1(v393)[first(&v320)] as u32);
										v401 = (words1(v299)[first(&v320)] as u32);
										v402 = (words1(v398)[first(&v320)] as u32);
										v403 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, a1, v53, v399, v327, v400, v401, v402, 0u32, a2);
										v405 = ceq_r(v403, R([vdupq_n_u32(0); 1]));
										v406 = and_r(v320, v405);
										v407 = orr_r(v300, v406);
										v408 = bic_r(v320, v407);
										(v371, v372) = (v408, v407);
										break 'b57;
									} else {
										(v371, v372) = (v13, v300);
										break 'b57;
									}
								}
								'b69: {
									v373 = bic_r(v311, v371);
									v374 = bic_r(v373, v372);
									v375 = any(&v374);
									if v375 {
										'b73: {
											v410 = fla(cx.fp as u64 + 13568, 64);
											v411 = lda_u64(v53, v374);
											v412 = fla(cx.fp as u64 + 57856, 104);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v374, 104);
											v414 = fla(cx.fp as u64 + 57896, 104);
											v415 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v416 = fla(cx.fp as u64 + 57952, 104);
											v417 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v423 = add_r(v415, mul_r(add_r(mul_r(add_r(mul_r(v299, v417), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v424 = fla(cx.fp as u64 + 68352, 88);
											v425 = (l64(v411)[first(&v374)] as u64);
											v426 = (words1(v423)[first(&v374)] as u32);
											if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v425, v426);
											v428 = (cx.fp as u64 + 76800);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v374, 88);
											v430 = fla(cx.fp as u64 + 60416, 248);
											v431 = (l64(v424)[first(&v374)] as u64);
											v433 = eq64(v424, splat64(v431 as u64));
											v434 = bic_r(v374, v433);
											v435 = any(&v434);
											if v435 {
												iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v424, 4294967295u32);
												v443 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v374, 248);
												break 'b73;
											} else {
												i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v431, 4294967295u32);
												v447 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v374, 248);
												break 'b73;
											}
										}
										'b83: {
											v450 = fla(cx.fp as u64 + 58368, 64);
											v451 = (l64(v430)[first(&v374)] as u64);
											v453 = eq64(v430, splat64(v451 as u64));
											v454 = bic_r(v374, v453);
											v455 = any(&v454);
											if v455 {
												ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v430);
												v458 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v374, 64);
												break 'b83;
											} else {
												ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v451);
												v462 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v374, 64);
												break 'b83;
											}
										}
										'b91: {
											v465 = fla(cx.fp as u64 + 71168, 64);
											cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v374, 64);
											v467 = fla(cx.fp as u64 + 15616, 64);
											cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v374, 64);
											cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v374, 64);
											v470 = fla(cx.fp as u64 + 17664, 64);
											cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v374, 64);
											v472 = fla(cx.fp as u64 + 19712, 64);
											cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v374, 64);
											v474 = fla(cx.fp as u64 + 22784, 88);
											v475 = lda_u64(v53, v374);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v374, 104);
											v477 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v478 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v484 = add_r(v477, mul_r(add_r(mul_r(add_r(mul_r(v299, v478), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v485 = fla(cx.fp as u64 + 25600, 88);
											v486 = (l64(v475)[first(&v374)] as u64);
											v487 = (words1(v484)[first(&v374)] as u32);
											if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v486, v487);
											v489 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v489 as u64); 8], &v374, 88);
											cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v374, 88);
											v493 = lda_u32(add64(a0, splat64(312u64 as u64)), v374);
											v494 = lda_u32(v307, v374);
											v495 = ie3886fec4bbdbb72(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v52, v494, v299);
											v496 = cgt_r(v493, splat(16u32 as u32));
											v497 = v496;
											v498 = and_r(v374, v497);
											v499 = fla(cx.fp as u64 + 22792, 88);
											v500 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v501 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
											v503 = and_r(v496, ge64s(v500, v501));
											v504 = v503;
											v505 = and_r(v374, v504);
											v506 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v507 = v506;
											v508 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
											v513 = and_r(v503, ge64(sub64(v507, v508), splat64(262144u64 as u64)));
											v514 = and_r(v374, v513);
											v515 = any(&v514);
											if v515 {
												'b94: {
													v517 = fla(cx.fp as u64 + 29184, 12);
													zro(at((cx.fp as u64 + 29184), iota(0), 12), &v514, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(1u32 as u32), |j| (((cx.fp as u64 + 29184)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v520 = fla(cx.fp as u64 + 29188, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29188)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v522 = fla(cx.fp as u64 + 29192, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29192)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v524 = fla(cx.fp as u64 + 29696, 12);
													zro(at((cx.fp as u64 + 29696), iota(0), 12), &v514, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v527 = fla(cx.fp as u64 + 29700, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29700)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v529 = fla(cx.fp as u64 + 29704, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(6u32 as u32), |j| (((cx.fp as u64 + 29704)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v514, 104);
													v532 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v533 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v539 = add_r(v532, mul_r(add_r(mul_r(add_r(mul_r(v299, v533), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
													v540 = fla(cx.fp as u64 + 40448, 88);
													v541 = (l64(a0)[first(&v514)] as u64);
													v543 = eq64(a0, splat64(v541 as u64));
													v544 = bic_r(v514, v543);
													v545 = any(&v544);
													if v545 {
														v556 = (words1(v299)[first(&v514)] as u32);
														v557 = (words1(v493)[first(&v514)] as u32);
														v558 = (words1(v539)[first(&v514)] as u32);
														i9f3d9986db145e8b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, a0, v556, 0u32, v557, v558);
														v560 = fla(cx.fp as u64 + 80896, 88);
														cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v514, 88);
														break 'b94;
													} else {
														v563 = (words1(v299)[first(&v514)] as u32);
														v564 = (words1(v493)[first(&v514)] as u32);
														v565 = (words1(v539)[first(&v514)] as u32);
														id29f8551faef393c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v541, v563, 0u32, v564, v565);
														v567 = fla(cx.fp as u64 + 80896, 88);
														cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v514, 88);
														break 'b94;
													}
												}
												'b107: {
													v570 = fla(cx.fp as u64 + 32512, 248);
													v571 = (l64(v540)[first(&v514)] as u64);
													v573 = eq64(v540, splat64(v571 as u64));
													v574 = bic_r(v514, v573);
													v575 = any(&v574);
													if v575 {
														iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v540, 4294967295u32);
														v578 = fla(cx.fp as u64 + 73216, 248);
														cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v514, 248);
														break 'b107;
													} else {
														i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v571, 4294967295u32);
														v582 = fla(cx.fp as u64 + 73216, 248);
														cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v514, 248);
														break 'b107;
													}
												}
												'b116: {
													v585 = fla(cx.fp as u64 + 30464, 64);
													v586 = (l64(v570)[first(&v514)] as u64);
													v588 = eq64(v570, splat64(v586 as u64));
													v589 = bic_r(v514, v588);
													v590 = any(&v589);
													if v590 {
														ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v570);
														v593 = fla(cx.fp as u64 + 70656, 64);
														cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v514, 64);
														break 'b116;
													} else {
														ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v586);
														v597 = fla(cx.fp as u64 + 70656, 64);
														cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v514, 64);
														break 'b116;
													}
												}
												'b123: {
													v600 = fla(cx.fp as u64 + 57856, 64);
													cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 30464), iota(0), 64), &v514, 64);
													v602 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
													v604 = ceq_r(v602, splat(0u32 as u32));
													v605 = bic_r(v514, v604);
													v606 = fla(cx.fp as u64 + 57904, 64);
													v607 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
													v608 = fla(cx.fp as u64 + 57912, 64);
													v609 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
													v613 = add64(bsl_w(v605, mul64(splat64(8u64 as u64), add64(v607, v609)), splat64(0u64 as u64)), splat64(128u64 as u64));
													v614 = cne_r(v495, splat(0u32 as u32));
													v615 = v614;
													v616 = and_r(v514, v615);
													v617 = any(&v616);
													if v617 {
														v619 = (words1(v299)[first(&v616)] as u32);
														v620 = (words1(v493)[first(&v616)] as u32);
														v621 = i3971fd29601f8dc8(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v616, a0, v619, v620);
														v622 = bsl_r(v616, v621, v614);
														v625 = v622;
														break 'b123;
													} else {
														v625 = v614;
														break 'b123;
													}
												}
												(v627, v628, v629, v630) = (v514, splat(0u32 as u32), v613, splat(3u32 as u32));
												'l125: loop {
													'b133: {
														v631 = any(&v627);
														if v631 {
															v638 = clt_r(v628, splat(3u32 as u32));
															v639 = and_r(v627, v638);
															v640 = any(&v639);
															if v640 {
																'b139: {
																	v643 = cgt_r(v628, splat(0u32 as u32));
																	v645 = and_r(v643, ceq_r(v495, splat(0u32 as u32)));
																	v646 = ceq_r(v628, splat(1u32 as u32));
																	v651 = orr_r(v645, and_r(and_r(v646, cne_r(v495, splat(2u32 as u32))), v625));
																	v652 = and_r(v639, v651);
																	v653 = bic_r(v639, v652);
																	v654 = bic_r(v653, v372);
																	v655 = any(&v654);
																	if v655 {
																		v659 = mul64(cat_w(v628, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																		v661 = lda_u32(add64(v517, v659), v654);
																		(v669, v670, v671) = (v654, v661, splat64(0u64 as u64));
																		'l138: loop {
																			'b150: {
																				v672 = any(&v669);
																				if v672 {
																					v682 = lda_u32(add64(v524, v659), v669);
																					v684 = clt_r(v670, v682);
																					v685 = and_r(v669, v684);
																					v686 = any(&v685);
																					if v686 {
																						'b156: {
																							cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v685, 104);
																							v690 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																							v691 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																							v697 = add_r(v690, mul_r(add_r(mul_r(add_r(mul_r(v299, v691), splat(0u32 as u32)), splat(6u32 as u32)), v670), splat(128u32 as u32)));
																							v698 = fla(cx.fp as u64 + 54272, 88);
																							v699 = (l64(a0)[first(&v685)] as u64);
																							v701 = eq64(a0, splat64(v699 as u64));
																							v702 = bic_r(v685, v701);
																							v703 = any(&v702);
																							if v703 {
																								v706 = (words1(v299)[first(&v685)] as u32);
																								v707 = (words1(v670)[first(&v685)] as u32);
																								v708 = (words1(v493)[first(&v685)] as u32);
																								v709 = (words1(v697)[first(&v685)] as u32);
																								i9f3d9986db145e8b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, a0, v706, v707, v708, v709);
																								v711 = fla(cx.fp as u64 + 80896, 88);
																								cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v685, 88);
																								break 'b156;
																							} else {
																								v714 = (words1(v299)[first(&v685)] as u32);
																								v715 = (words1(v670)[first(&v685)] as u32);
																								v716 = (words1(v493)[first(&v685)] as u32);
																								v717 = (words1(v697)[first(&v685)] as u32);
																								id29f8551faef393c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v699, v714, v715, v716, v717);
																								v719 = fla(cx.fp as u64 + 80896, 88);
																								cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v685, 88);
																								break 'b156;
																							}
																						}
																						'b162: {
																							v722 = fla(cx.fp as u64 + 46336, 248);
																							v723 = (l64(v698)[first(&v685)] as u64);
																							v725 = eq64(v698, splat64(v723 as u64));
																							v726 = bic_r(v685, v725);
																							v727 = any(&v726);
																							if v727 {
																								iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v698, 4294967295u32);
																								v730 = fla(cx.fp as u64 + 73216, 248);
																								cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v685, 248);
																								break 'b162;
																							} else {
																								i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v723, 4294967295u32);
																								v734 = fla(cx.fp as u64 + 73216, 248);
																								cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v685, 248);
																								break 'b162;
																							}
																						}
																						'b171: {
																							v737 = fla(cx.fp as u64 + 44288, 64);
																							v738 = (l64(v722)[first(&v685)] as u64);
																							v740 = eq64(v722, splat64(v738 as u64));
																							v741 = bic_r(v685, v740);
																							v742 = any(&v741);
																							if v742 {
																								ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v722);
																								v745 = fla(cx.fp as u64 + 70656, 64);
																								cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v685, 64);
																								break 'b171;
																							} else {
																								ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v738);
																								v749 = fla(cx.fp as u64 + 70656, 64);
																								cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v685, 64);
																								break 'b171;
																							}
																						}
																						cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 44288), iota(0), 64), &v685, 64);
																						v753 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
																						v755 = ceq_r(v753, splat(0u32 as u32));
																						v756 = bic_r(v685, v755);
																						v757 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
																						v758 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
																						v764 = bsl_w(v685, add64(v671, add64(bsl_w(v756, mul64(splat64(8u64 as u64), add64(v757, v758)), splat64(0u64 as u64)), splat64(128u64 as u64))), v671);
																						v765 = bic_r(v685, v372);
																						v766 = any(&v765);
																						if v766 {
																							v769 = bsl_r(v765, add_r(v670, splat(1u32 as u32)), v670);
																							(v669, v670, v671) = (v765, v769, v764);
																							continue 'l138;
																						} else {
																							v674 = v764;
																							break 'b150;
																						}
																					} else {
																						v674 = v671;
																						break 'b150;
																					}
																				} else {
																					v674 = v671;
																					break 'b150;
																				}
																			}
																			v676 = lt64(v674, v629);
																			v677 = and_r(v654, v676);
																			v678 = bsl_w(v677, v674, v629);
																			v679 = bsl_r(v677, v628, v630);
																			(v664, v665) = (v678, v679);
																			break 'b139;
																		}
																	} else {
																		(v664, v665) = (v629, v630);
																		break 'b139;
																	}
																}
																v666 = bic_r(v639, v372);
																v667 = any(&v666);
																if v667 {
																	v773 = bsl_r(v666, add_r(v628, splat(1u32 as u32)), v628);
																	(v627, v628, v629, v630) = (v666, v773, v664, v665);
																	continue 'l125;
																} else {
																	v633 = v665;
																	break 'b133;
																}
															} else {
																v633 = v630;
																break 'b133;
															}
														} else {
															v633 = v630;
															break 'b133;
														}
													}
													v634 = bic_r(v514, v372);
													v635 = any(&v634);
													if v635 {
														v776 = lda_u64(v53, v634);
														cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v634, 104);
														v778 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
														v779 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
														v789 = lda_u32(add64(v776, cat_w(add_r(add_r(v778, mul_r(add_r(mul_r(add_r(mul_r(v299, v779), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32)), R([vdupq_n_u32(0); 1]))), v634);
														v790 = cne_r(v789, splat(0u32 as u32));
														v791 = clt_r(v633, splat(3u32 as u32));
														v792 = ceq_r(v633, splat(1u32 as u32));
														v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v495, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 1])));
														v799 = and_r(v634, v798);
														v800 = any(&v799);
														if v800 {
															'b151: {
																v803 = fla(cx.fp as u64 + 43776, 64);
																v804 = lda_u64(v53, v799);
																v807 = add64(v517, mul64(cat_w(v633, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v808 = lda_u32(v807, v799);
																cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v799, 104);
																v810 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																v811 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																v817 = add_r(v810, mul_r(add_r(mul_r(add_r(mul_r(v299, v811), splat(0u32 as u32)), splat(6u32 as u32)), v808), splat(128u32 as u32)));
																v818 = (l64(v804)[first(&v799)] as u64);
																v819 = (words1(v817)[first(&v799)] as u32);
																if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v818, v819);
																cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v799, 88);
																v822 = (l64(v424)[first(&v799)] as u64);
																v824 = eq64(v424, splat64(v822 as u64));
																v825 = bic_r(v799, v824);
																v826 = any(&v825);
																if v826 {
																	iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v424, 4294967295u32);
																	v830 = fla(cx.fp as u64 + 88576, 248);
																	cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																	break 'b151;
																} else {
																	i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v822, 4294967295u32);
																	v834 = fla(cx.fp as u64 + 88576, 248);
																	cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																	break 'b151;
																}
															}
															'b157: {
																v837 = (l64(v430)[first(&v799)] as u64);
																v839 = eq64(v430, splat64(v837 as u64));
																v840 = bic_r(v799, v839);
																v841 = any(&v840);
																if v841 {
																	ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v430);
																	v844 = fla(cx.fp as u64 + 86016, 64);
																	cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																	break 'b157;
																} else {
																	ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v837);
																	v848 = fla(cx.fp as u64 + 86016, 64);
																	cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																	break 'b157;
																}
															}
															'b165: {
																cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v799, 64);
																v852 = fla(cx.fp as u64 + 45824, 64);
																cpy(at((cx.fp as u64 + 45824), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v799, 64);
																cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 45824), iota(0), 64), &v799, 64);
																v855 = fla(cx.fp as u64 + 47872, 64);
																v856 = v792;
																v857 = bic_r(v799, v856);
																v858 = any(&v857);
																if v858 {
																	'b168: {
																		v860 = lda_u64(v53, v857);
																		v861 = lda_u32(v807, v857);
																		v862 = add_r(v861, splat(1u32 as u32));
																		cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v857, 104);
																		v864 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																		v865 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																		v871 = add_r(v864, mul_r(add_r(mul_r(add_r(mul_r(v299, v865), splat(0u32 as u32)), splat(6u32 as u32)), v862), splat(128u32 as u32)));
																		v872 = (l64(v860)[first(&v857)] as u64);
																		v873 = (words1(v871)[first(&v857)] as u32);
																		if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v872, v873);
																		cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v857, 88);
																		v876 = (l64(v424)[first(&v857)] as u64);
																		v878 = eq64(v424, splat64(v876 as u64));
																		v879 = bic_r(v857, v878);
																		v880 = any(&v879);
																		if v880 {
																			iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v424, 4294967295u32);
																			v895 = fla(cx.fp as u64 + 88576, 248);
																			cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																			break 'b168;
																		} else {
																			i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v876, 4294967295u32);
																			v899 = fla(cx.fp as u64 + 88576, 248);
																			cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																			break 'b168;
																		}
																	}
																	'b176: {
																		v902 = (l64(v430)[first(&v857)] as u64);
																		v904 = eq64(v430, splat64(v902 as u64));
																		v905 = bic_r(v857, v904);
																		v906 = any(&v905);
																		if v906 {
																			ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v430);
																			v909 = fla(cx.fp as u64 + 86016, 64);
																			cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																			break 'b176;
																		} else {
																			ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v902);
																			v913 = fla(cx.fp as u64 + 86016, 64);
																			cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																			break 'b176;
																		}
																	}
																	cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v857, 64);
																	v917 = fla(cx.fp as u64 + 49920, 64);
																	cpy(at((cx.fp as u64 + 49920), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v857, 64);
																	v919 = bsl_w(v857, v917, v803);
																	v883 = v919;
																	break 'b165;
																} else {
																	v883 = v803;
																	break 'b165;
																}
															}
															cpy(at((cx.fp as u64 + 47872), iota(0), 64), l64(v883), &v799, 64);
															v886 = (words1(cne_r(v633, splat(1u32 as u32)))[first(&v799)] != 0);
															v887 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v803, v855, v886);
															v888 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v410, v410, false);
															v890 = lt64(v887, v888);
															v891 = and_r(v799, v890);
															v892 = any(&v891);
															if v892 {
																cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v891, 64);
																cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 47872), iota(0), 64), &v891, 64);
																v923 = bic_r(v891, v856);
																v925 = bsl_r(v891, bsl_r(v923, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
																v927 = ceq_r(v633, splat(0u32 as u32));
																v928 = bic_r(v891, v927);
																v930 = bsl_r(v891, bsl_r(v928, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
																v931 = lda_u32(v807, v891);
																v932 = bsl_r(v891, v931, splat(0u32 as u32));
																v933 = lda_u32(v807, v923);
																v936 = bsl_r(v891, bsl_r(v923, add_r(v933, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
																(v548, v549, v550, v551) = (v925, v930, v932, v936);
																break 'b91;
															} else {
																(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
																break 'b91;
															}
														} else {
															(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b91;
														}
													} else {
														(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b91;
													}
												}
											} else {
												(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b91;
											}
										}
										v552 = bic_r(v374, v371);
										v553 = bic_r(v552, v372);
										v554 = any(&v553);
										if v554 {
											v939 = add_r(v316, splat(0u32 as u32));
											{ let i = words1(v939); stj_u32(v553, v548, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v943 = add_r(v316, splat(4u32 as u32));
											{ let i = words1(v943); stj_u32(v553, v549, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v948 = (words1(add_r(v316, splat(8u32 as u32)))[first(&v553)] as u32);
											v949 = (words1(v299)[first(&v553)] as u32);
											v950 = (words1(v550)[first(&v553)] as u32);
											v951 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v553, a1, v53, v948, v470, 0u32, v949, v950, 0u32, a2);
											v953 = ceq_r(v951, R([vdupq_n_u32(0); 1]));
											v954 = and_r(v553, v953);
											v955 = orr_r(v372, v954);
											v956 = bic_r(v553, v371);
											v957 = bic_r(v956, v955);
											v958 = any(&v957);
											if v958 {
												'b114: {
													v961 = cne_r(v548, splat(0u32 as u32));
													v962 = v961;
													v963 = and_r(v957, v962);
													v964 = any(&v963);
													if v964 {
														v968 = (words1(add_r(v316, splat(72u32 as u32)))[first(&v963)] as u32);
														v969 = (words1(v299)[first(&v963)] as u32);
														v970 = (words1(v551)[first(&v963)] as u32);
														v971 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v963, a1, v53, v968, v472, 0u32, v969, v970, 0u32, a2);
														v973 = bsl_r(v963, ceq_r(v971, R([vdupq_n_u32(0); 1])), v961);
														v976 = v973;
														break 'b114;
													} else {
														v976 = v961;
														break 'b114;
													}
												}
												v977 = v976;
												v978 = and_r(v957, v977);
												v979 = orr_r(v955, v978);
												v438 = v979;
												break 'b69;
											} else {
												v438 = v955;
												break 'b69;
											}
										} else {
											v438 = v372;
											break 'b69;
										}
									} else {
										v438 = v372;
										break 'b69;
									}
								}
								v439 = bic_r(v311, v438);
								v440 = any(&v439);
								if v440 {
									v982 = bsl_r(v439, add_r(v299, splat(1u32 as u32)), v299);
									(v298, v299, v300) = (v439, v982, v438);
									continue 'l29;
								} else {
									v303 = v438;
									break 'b41;
								}
							} else {
								v303 = v300;
								break 'b41;
							}
						} else {
							v303 = v300;
							break 'b41;
						}
					}
					v304 = bic_r(v148, v303);
					v305 = any(&v304);
					if v305 {
						(v987, v988, v989) = (v304, splat(0u32 as u32), v303);
						'l58: loop {
							v990 = any(&v987);
							if v990 {
								v993 = lda_u32(add64(a0, splat64(324u64 as u64)), v987);
								v995 = clt_r(v988, v993);
								v996 = and_r(v987, v995);
								v997 = any(&v996);
								if v997 {
									'b82: {
										v1001 = add_r(splat(v295 as u32), mul_r(v988, splat(200u32 as u32)));
										v1002 = add_r(v1001, splat(8u32 as u32));
										v1003 = lda_u64(v53, v996);
										v1004 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v996, 104);
										v1006 = fla(cx.fp as u64 + 57904, 104);
										v1007 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
										v1008 = mul_r(splat(2u32 as u32), v988);
										v1011 = add_r(v1007, mul_r(add_r(v1008, splat(0u32 as u32)), splat(128u32 as u32)));
										v1012 = fla(cx.fp as u64 + 68352, 88);
										v1013 = (l64(v1003)[first(&v996)] as u64);
										v1014 = (words1(v1011)[first(&v996)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1013, v1014);
										v1016 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v996, 88);
										v1018 = fla(cx.fp as u64 + 60416, 248);
										v1019 = (l64(v1012)[first(&v996)] as u64);
										v1021 = eq64(v1012, splat64(v1019 as u64));
										v1022 = bic_r(v996, v1021);
										v1023 = any(&v1022);
										if v1023 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1012, 4294967295u32);
											v1027 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v996, 248);
											break 'b82;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1019, 4294967295u32);
											v1031 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v996, 248);
											break 'b82;
										}
									}
									'b88: {
										v1034 = fla(cx.fp as u64 + 58368, 64);
										v1035 = (l64(v1018)[first(&v996)] as u64);
										v1037 = eq64(v1018, splat64(v1035 as u64));
										v1038 = bic_r(v996, v1037);
										v1039 = any(&v1038);
										if v1039 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1018);
											v1042 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v996, 64);
											break 'b88;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1035);
											v1046 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v996, 64);
											break 'b88;
										}
									}
									'b99: {
										v1049 = fla(cx.fp as u64 + 71168, 64);
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v996, 64);
										v1051 = fla(cx.fp as u64 + 13568, 64);
										cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v996, 64);
										v1053 = (words1(v1002)[first(&v996)] as u32);
										v1054 = (words1(v988)[first(&v996)] as u32);
										v1055 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v996, a1, v53, v1053, v1051, 1u32, v1054, 0u32, 0u32, a2);
										v1057 = ceq_r(v1055, R([vdupq_n_u32(0); 1]));
										v1058 = and_r(v996, v1057);
										v1059 = orr_r(v989, v1058);
										v1060 = bic_r(v996, v1059);
										v1061 = any(&v1060);
										if v1061 {
											'b104: {
												v1063 = add_r(v1001, splat(72u32 as u32));
												v1064 = lda_u64(v53, v1060);
												cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v1060, 104);
												v1066 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
												v1069 = add_r(v1066, mul_r(add_r(v1008, splat(1u32 as u32)), splat(128u32 as u32)));
												v1070 = (l64(v1064)[first(&v1060)] as u64);
												v1071 = (words1(v1069)[first(&v1060)] as u32);
												if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1070, v1071);
												cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v1060, 88);
												v1074 = (l64(v1012)[first(&v1060)] as u64);
												v1076 = eq64(v1012, splat64(v1074 as u64));
												v1077 = bic_r(v1060, v1076);
												v1078 = any(&v1077);
												if v1078 {
													iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1012, 4294967295u32);
													v1086 = fla(cx.fp as u64 + 88576, 248);
													cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1060, 248);
													break 'b104;
												} else {
													i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1074, 4294967295u32);
													v1090 = fla(cx.fp as u64 + 88576, 248);
													cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1060, 248);
													break 'b104;
												}
											}
											'b115: {
												v1093 = (l64(v1018)[first(&v1060)] as u64);
												v1095 = eq64(v1018, splat64(v1093 as u64));
												v1096 = bic_r(v1060, v1095);
												v1097 = any(&v1096);
												if v1097 {
													ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1018);
													v1100 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												} else {
													ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1093);
													v1104 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												}
											}
											cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1060, 64);
											v1108 = fla(cx.fp as u64 + 15616, 64);
											cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1060, 64);
											v1110 = (words1(v1063)[first(&v1060)] as u32);
											v1111 = (words1(v988)[first(&v1060)] as u32);
											v1112 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1060, a1, v53, v1110, v1108, 1u32, v1111, 1u32, 0u32, a2);
											v1114 = ceq_r(v1112, R([vdupq_n_u32(0); 1]));
											v1115 = and_r(v1060, v1114);
											v1116 = orr_r(v1059, v1115);
											v1117 = bic_r(v1060, v1116);
											v1118 = any(&v1117);
											if v1118 {
												'b124: {
													v1120 = add_r(v1001, splat(136u32 as u32));
													v1121 = lda_u64(v53, v1117);
													v1122 = add64(a0, splat64(316u64 as u64));
													v1123 = lda_u32(v1122, v1117);
													v1124 = add64(a0, splat64(328u64 as u64));
													v1125 = lda_u32(v1124, v1117);
													v1127 = add_r(add_r(v1123, v1125), v988);
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v1117, 104);
													v1129 = fla(cx.fp as u64 + 57896, 104);
													v1130 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v1131 = fla(cx.fp as u64 + 57952, 104);
													v1132 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v1138 = add_r(v1130, mul_r(add_r(mul_r(add_r(mul_r(v1127, v1132), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
													v1139 = (l64(v1121)[first(&v1117)] as u64);
													v1140 = (words1(v1138)[first(&v1117)] as u32);
													if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1139, v1140);
													cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v1117, 88);
													v1143 = (l64(v1012)[first(&v1117)] as u64);
													v1145 = eq64(v1012, splat64(v1143 as u64));
													v1146 = bic_r(v1117, v1145);
													v1147 = any(&v1146);
													if v1147 {
														iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1012, 4294967295u32);
														v1151 = fla(cx.fp as u64 + 88576, 248);
														cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1117, 248);
														break 'b124;
													} else {
														i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1143, 4294967295u32);
														v1155 = fla(cx.fp as u64 + 88576, 248);
														cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1117, 248);
														break 'b124;
													}
												}
												'b130: {
													v1158 = (l64(v1018)[first(&v1117)] as u64);
													v1160 = eq64(v1018, splat64(v1158 as u64));
													v1161 = bic_r(v1117, v1160);
													v1162 = any(&v1161);
													if v1162 {
														ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1018);
														v1165 = fla(cx.fp as u64 + 86016, 64);
														cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1117, 64);
														break 'b130;
													} else {
														ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1158);
														v1169 = fla(cx.fp as u64 + 86016, 64);
														cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1117, 64);
														break 'b130;
													}
												}
												cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1117, 64);
												v1173 = fla(cx.fp as u64 + 17664, 64);
												cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1117, 64);
												v1175 = lda_u32(v1122, v1117);
												v1176 = lda_u32(v1124, v1117);
												v1178 = add_r(add_r(v1175, v1176), v988);
												v1179 = (words1(v1120)[first(&v1117)] as u32);
												v1180 = (words1(v1178)[first(&v1117)] as u32);
												v1181 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1117, a1, v53, v1179, v1173, 0u32, v1180, 0u32, 0u32, a2);
												v1183 = ceq_r(v1181, R([vdupq_n_u32(0); 1]));
												v1184 = and_r(v1117, v1183);
												v1185 = orr_r(v1116, v1184);
												v1081 = v1185;
												break 'b99;
											} else {
												v1081 = v1116;
												break 'b99;
											}
										} else {
											v1081 = v1059;
											break 'b99;
										}
									}
									v1082 = bic_r(v996, v1081);
									v1083 = any(&v1082);
									if v1083 {
										v1188 = bsl_r(v1082, add_r(v988, splat(1u32 as u32)), v988);
										(v987, v988, v989) = (v1082, v1188, v1081);
										continue 'l58;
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
		}
	} else {
		ifa8b6b01eea35eb4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v45, a1, a2);
		return ;
	}
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib14ce98506a4765e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<2>;
	let mut v290: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 107008);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 216);
				v114 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, true);
				v116 = fla(cx.fp as u64 + 110080, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 110080), iota(0), 216), &v101, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v101, 216);
				v119 = fla(cx.fp as u64 + 33792, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20180, 216);
				v124 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v125 = fla(cx.fp as u64 + 35840, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 93184, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 38144, 104);
				v145 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 90112, 64);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 41472, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 116224, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v101, 104);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					ia677884e07f88be6(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					ie73d18ca8aa35f1a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44800, 216);
				v186 = any(&v159);
				if v186 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v193 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51712, 216);
				if v186 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v156);
					v204 = fla(cx.fp as u64 + 105984, 216);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58624, 480);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, v221, v142);
							v248 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v217, 480);
							break 'b31;
						}
					}
					ieea620fbc8e48a76(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 216);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
			v234 = ia6639d595628d838(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v233);
			cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73984, 480);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						} else {
							ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v274, v142);
							v290 = fla(cx.fp as u64 + 127488, 480);
							cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v260, 480);
							break 'b42;
						}
					}
					i83dce6081366eeef(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

