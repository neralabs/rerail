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
pub(super) unsafe fn ic1ced8b7caa224dc(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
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
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 1])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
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
											v107 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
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
													v189 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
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
																	v259 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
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
															v282 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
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
															v304 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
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
																v343 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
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
										ibc5f519fc5b35faa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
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
			v37 = i64a19ad9bea5bb51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `po_close`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d2258289c4f43b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v164: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	(v18, v19, v20) = (v4, v10, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		(v22, v23, v24, v25, v26) = (v18, splat(0u32 as u32), v19, v20, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v27 = any(&v22);
				if v27 {
					v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v22);
					v44 = clt_r(v23, v42);
					v45 = and_r(v22, v44);
					v46 = any(&v45);
					if v46 {
						'b14: {
							v49 = lda_u64(a2, v45);
							v50 = cat_w(v23, R([vdupq_n_u32(0); 1]));
							v54 = ne64(and_r(shrv64(v49, and_r(lo::<1, 2>(v50), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
							v55 = and_r(v45, v54);
							v56 = bic_r(v45, v55);
							v57 = bic_r(v56, v24);
							v58 = any(&v57);
							if v58 {
								'b15: {
									v61 = lda_u64(a2, v57);
									v62 = fla((cx.fp as u64).wrapping_add(10240), 4);
									v63 = i4e3c1f994b6f5edf(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v57, a0, a1, v23, v61, v62);
									v64 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(8 * r))));
									v65 = ceq_r(v64, splat(0u32 as u32));
									v66 = v65;
									v67 = bic_r(v57, v66);
									v68 = any(&v67);
									if v68 {
										v77 = lda_u64(a2, v67);
										v78 = i4802d58a786b50be(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v67, a0, a1, v23, v77);
										v80 = bsl_r(v67, ceq_r(v78, R([vdupq_n_u32(0); 1])), v65);
										v83 = v80;
										break 'b15;
									} else {
										v83 = v65;
										break 'b15;
									}
								}
								v84 = v83;
								v85 = and_r(v57, v84);
								v86 = orr_r(v55, v85);
								v87 = bic_r(v57, v86);
								v88 = bic_r(v87, v24);
								v89 = any(&v88);
								if v89 {
									'b22: {
										v91 = fla((cx.fp as u64).wrapping_add(10496), 48);
										v92 = lda_u64(a2, v88);
										v93 = fla((cx.fp as u64).wrapping_add(12032), 48);
										v94 = (l64(a0)[first(&v88) & 7] as u64);
										v96 = eq64(a0, splat64(v94 as u64));
										v97 = bic_r(v88, v96);
										v98 = (l64(a1)[first(&v88) & 7] as u64);
										v100 = eq64(a1, splat64(v98 as u64));
										v101 = bic_r(v88, v100);
										v102 = orr_r(v97, v101);
										v103 = any(&v102);
										if v103 {
											i3e2175c166a9dbe9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v88, a0, a1, v23, v92);
											v107 = fla((cx.fp as u64).wrapping_add(28672), 48);
											cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(28672), &v88, 48);
											break 'b22;
										} else {
											ieedc9869f954eaaa(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v88, v94, v98, v23, v92);
											v111 = fla((cx.fp as u64).wrapping_add(28672), 48);
											cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(28672), &v88, 48);
											break 'b22;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(12032), &v88, 48);
									v115 = fla((cx.fp as u64).wrapping_add(10540), 48);
									v116 = ld_u32(((cx.fp as u64).wrapping_add(10540)) as *const u8, iota(0), 48);
									v118 = ceq_r(v116, splat(0u32 as u32));
									v119 = and_r(v88, v118);
									v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v25);
									v121 = orr_r(v24, v119);
									v122 = bic_r(v88, v86);
									v123 = bic_r(v122, v121);
									v124 = any(&v123);
									if v124 {
										'b27: {
											v126 = lda_u64(a3, v123);
											v127 = lda_u64(a4, v123);
											v128 = id8ae96e5d06482a4(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v123, v91, v126, v127);
											sta_u64(a3, v123, v128);
											v130 = lda_u64(a4, v123);
											v131 = fla((cx.fp as u64).wrapping_add(10504), 48);
											v132 = ld_u64(((cx.fp as u64).wrapping_add(10504)) as *const u8, iota(0), 48);
											v133 = ge64(splat64(4294967295u64 as u64), v130);
											v136 = and_r(v133, ge64(splat64(4294967295u64 as u64), v132));
											v137 = and_r(v123, v136);
											v139 = shr64(mul64(v130, v132), (16u64 as u32) % 64);
											v140 = bic_r(v123, v86);
											v141 = bic_r(v140, v137);
											v142 = any(&v141);
											if v142 {
												v146 = ge64(v130, v132);
												v147 = bic_r(v141, v146);
												v148 = bsl_w(v147, v132, v130);
												v149 = bsl_w(v147, v130, v132);
												v151 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v141, shr64(v148, (16u64 as u32) % 64), v149);
												v152 = bsl_w(v141, v151, v139);
												v155 = v152;
												break 'b27;
											} else {
												v155 = v139;
												break 'b27;
											}
										}
										sta_u64(a4, v123, v155);
										v157 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v50), splat(63)));
										v158 = lda_u64(a2, v123);
										sta_u64(a2, v123, orr_r(v158, v157));
										v161 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v26);
										(v71, v72, v73) = (v121, v120, v161);
										break 'b14;
									} else {
										(v71, v72, v73) = (v121, v120, v26);
										break 'b14;
									}
								} else {
									(v71, v72, v73) = (v24, v25, v26);
									break 'b14;
								}
							} else {
								(v71, v72, v73) = (v24, v25, v26);
								break 'b14;
							}
						}
						v74 = bic_r(v45, v71);
						v75 = any(&v74);
						if v75 {
							v164 = bsl_r(v74, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26) = (v74, v164, v71, v72, v73);
							continue 'l2;
						} else {
							(v29, v30, v31) = (v71, v73, v72);
							break 'b7;
						}
					} else {
						(v29, v30, v31) = (v24, v26, v25);
						break 'b7;
					}
				} else {
					(v29, v30, v31) = (v24, v26, v25);
					break 'b7;
				}
			}
			v32 = bic_r(v18, v29);
			v34 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v35 = and_r(v32, v34);
			v36 = bsl_r(v35, splat(if true { u32::MAX } else { 0 }), v31);
			v37 = orr_r(v29, v35);
			v38 = bic_r(v18, v37);
			v39 = any(&v38);
			if v39 {
				(v18, v19, v20) = (v38, v37, v36);
				continue 'l1;
			} else {
				return v36;
			}
		}
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1eed7a42b47107d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v104: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v362: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v318: bool;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: u64;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5) & 7] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5) & 7] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5) & 7] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
				v77 = fla((cx.fp as u64).wrapping_add(8960), 288);
				v78 = fla((cx.fp as u64).wrapping_add(18176), 288);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					i8ab2c1d9bb698ebe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v88 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				} else {
					if1e58b12a78778f8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, v31, v35, v40, v50, a5, v45);
					v92 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
			(v97, v98, v99, v100, v101) = (v5, splat(0u32 as u32), v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v102 = any(&v97);
					if v102 {
						v108 = clt_r(v98, v76);
						v109 = and_r(v97, v108);
						v110 = any(&v109);
						if v110 {
							'b17: {
								v113 = i036a6c2f0593755c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v109, a1, v65, v98);
								v115 = add64(a1, cat_w(v113, R([vdupq_n_u32(0); 1])));
								v116 = lda_u32(v115, v109);
								v117 = ceq_r(v116, splat(6u32 as u32));
								v120 = orr_r(v117, ceq_r(v116, splat(8u32 as u32)));
								v121 = and_r(v109, v120);
								v122 = orr_r(v99, v121);
								v123 = bic_r(v109, v122);
								v124 = any(&v123);
								if v124 {
									'b18: {
										v129 = add64(a1, cat_w(add_r(v113, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v130 = lda_u32(v129, v123);
										v131 = ceq_r(v130, splat(4294967295u32 as u32));
										v132 = v131;
										v133 = bic_r(v123, v132);
										v134 = any(&v133);
										if v134 {
											v143 = lda_u32(add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v133);
											v146 = bsl_r(v133, cne_r(and_r(v143, splat(255u32 as u32)), splat(255u32 as u32)), v131);
											v149 = v146;
											break 'b18;
										} else {
											v149 = v131;
											break 'b18;
										}
									}
									'b23: {
										v150 = v149;
										v151 = bic_r(v123, v150);
										v152 = any(&v151);
										if v152 {
											v154 = lda_u32(v115, v151);
											v156 = bsl_r(v151, ceq_r(v154, splat(7u32 as u32)), v149);
											v159 = v156;
											break 'b23;
										} else {
											v159 = v149;
											break 'b23;
										}
									}
									v160 = v159;
									v161 = and_r(v123, v160);
									v162 = bic_r(v123, v161);
									v163 = any(&v162);
									if v163 {
										'b28: {
											v168 = lda_u32(add64(a1, cat_w(add_r(v113, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
											v169 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v162, a2, v168);
											v170 = ceq_r(v169, splat(4294967295u32 as u32));
											v171 = v170;
											v172 = bic_r(v162, v171);
											v173 = any(&v172);
											if v173 {
												v182 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v172);
												v184 = bsl_r(v172, ceq_r(v182, splat(4294967295u32 as u32)), v170);
												v187 = v184;
												break 'b28;
											} else {
												v187 = v170;
												break 'b28;
											}
										}
										'b31: {
											v188 = v187;
											v189 = bic_r(v162, v188);
											v190 = any(&v189);
											if v190 {
												v198 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v189);
												v200 = lda_u32(add64(a2, splat64(324u64 as u64)), v189);
												v206 = lda_u32(add64(a2, cat_w(add_r(add_r(v200, mul_r(splat(128u32 as u32), v198)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
												v209 = bsl_r(v189, ceq_r(cne_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v187);
												v212 = v209;
												break 'b31;
											} else {
												v212 = v187;
												break 'b31;
											}
										}
										v213 = v212;
										v214 = and_r(v162, v213);
										v215 = orr_r(v161, v214);
										v216 = bic_r(v162, v122);
										v217 = bic_r(v216, v215);
										v218 = any(&v217);
										if v218 {
											'b36: {
												v220 = lda_u32(v129, v217);
												v221 = add_r(splat(4u32 as u32), v220);
												v222 = lda_u32(v57, v217);
												v229 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v222, a5), v221))), R([vdupq_n_u32(0); 1]))), v217);
												v232 = add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v233 = lda_u32(v232, v217);
												v237 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v238 = and_r(v217, v237);
												v239 = bic_r(v217, v237);
												v240 = any(&v238);
												if v240 {
													v243 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v238, a2, a3, v169);
													v246 = v243;
													break 'b36;
												} else {
													v246 = splat(v17 as u32);
													break 'b36;
												}
											}
											'b39: {
												v247 = bsl_r(v239, splat(4294967295u32 as u32), v246);
												v248 = ceq_r(v247, splat(4294967295u32 as u32));
												v251 = and_r(v248, cne_r(and_r(v229, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v252 = v251;
												v253 = and_r(v217, v252);
												v254 = any(&v253);
												if v254 {
													v256 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v253, a2, a3, v169);
													v258 = bsl_r(v253, cne_r(v256, splat(4294967295u32 as u32)), v251);
													v261 = v258;
													break 'b39;
												} else {
													v261 = v251;
													break 'b39;
												}
											}
											'b42: {
												v262 = v261;
												v263 = and_r(v217, v262);
												v264 = bic_r(v217, v262);
												v265 = any(&v263);
												if v265 {
													v267 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v268 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v269 = lda_u64(a3, v263);
													v271 = lda_u32(add64(a3, splat64(32u64 as u64)), v263);
													v276 = lda_u32(add64(v269, mul64(cat_w(add_r(v271, v268), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v263);
													v277 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v263, a0, v276);
													v279 = lda_u32(add64(v277, splat64(344u64 as u64)), v263);
													v281 = id5558701f04102ad(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a0, a3, v267, v229, sub_r(v279, splat(1u32 as u32)));
													v282 = bsl_w(v263, v281, v100);
													v285 = v282;
													break 'b42;
												} else {
													v285 = v100;
													break 'b42;
												}
											}
											'b47: {
												v286 = any(&v264);
												if v286 {
													'b48: {
														v289 = cne_r(v247, splat(4294967295u32 as u32));
														v290 = and_r(v264, v289);
														v291 = bic_r(v264, v289);
														v292 = any(&v290);
														if v292 {
															v301 = lda_u64(a3, v290);
															v303 = lda_u32(add64(a3, splat64(32u64 as u64)), v290);
															v308 = lda_u32(add64(v301, mul64(cat_w(add_r(v303, v247), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v290);
															v309 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v290, a0, v308);
															v311 = lda_u32(add64(v309, splat64(344u64 as u64)), v290);
															v313 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v290, v309, v229, sub_r(v311, splat(1u32 as u32)));
															v314 = bsl_w(v290, v313, v285);
															v317 = v314;
															break 'b48;
														} else {
															v317 = v285;
															break 'b48;
														}
													}
													v318 = any(&v291);
													if v318 {
														'b53: {
															v320 = lda_u32(v232, v291);
															v322 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
															v323 = lda_u32(v57, v291);
															v330 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v323, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
															v332 = i5ad7be2a598208ee(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v291, v77, v169, v322, v330);
															v339 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
															v340 = sub_r(v339, splat(1u32 as u32));
															v341 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v332, v229);
															v342 = fla((cx.fp as u64).wrapping_add(36608), 80);
															v343 = (l64(a0)[first(&v291) & 7] as u64);
															v345 = eq64(a0, splat64(v343 as u64));
															v346 = bic_r(v291, v345);
															v347 = any(&v346);
															if v347 {
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v341);
																v351 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															} else {
																ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v343, v341);
																v355 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															}
														}
														v358 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v342, v229, v340);
														v359 = bsl_w(v291, v358, v317);
														v295 = v359;
														break 'b47;
													} else {
														v295 = v317;
														break 'b47;
													}
												} else {
													v295 = v285;
													break 'b47;
												}
											}
											v297 = lt64s(v101, v295);
											v298 = and_r(v217, v297);
											v299 = bsl_w(v298, v295, v101);
											(v137, v138) = (v295, v299);
											break 'b17;
										} else {
											(v137, v138) = (v100, v101);
											break 'b17;
										}
									} else {
										(v137, v138) = (v100, v101);
										break 'b17;
									}
								} else {
									(v137, v138) = (v100, v101);
									break 'b17;
								}
							}
							if v124 {
								v362 = bsl_r(v123, add_r(v98, splat(1u32 as u32)), v98);
								(v97, v98, v99, v100, v101) = (v123, v362, v122, v137, v138);
								continue 'l7;
							} else {
								v104 = v138;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
				v105 = add64(v104, splat64((1i64 as i64) as u64));
				v85 = v105;
				break 'b5;
			}
		} else {
			v83 = iec4606c206b55a54(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic219161cb35ab5d6(cx: Cx) {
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
	id07524ba9ed45e18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic224624c2e52034d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = if9352e0f58893e3a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic24cbe7da3303a81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v145: R<1>;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v142: R<1>;
	let mut v169: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = a3.wrapping_add(40u32);
	v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = v26.wrapping_add(24u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
	v49 = (((v48 as u64)) as *const u32).read_unaligned();
	(v51, v52, v53, v54) = (v4, splat(v49 as u32), splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = (v30 as u64);
				v67 = shl64(v65, (v66 as u32) % 64);
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, splat(0u32 as u32), v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(v92, splat(v34 as u32));
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v109 = add_r(splat(v45 as u32), mul_r(v92, splat(776u32 as u32)));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v142 = bsl_r(v125, add_r(v92, splat(1u32 as u32)), v92);
										(v91, v92, v93, v94) = (v125, v142, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v145 = add_r(v52, splat(1u32 as u32));
								(((v48 as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v99)] as u32));
								v149 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shl64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v150, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), (v66 as u32) % 64);
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 1]));
								(((v149 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(splat(v30 as u32), v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))))[last(&v99)] as u32));
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v169 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
							(v51, v52, v53, v54) = (v99, v169, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v174 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v175.wrapping_add(a4));
				v178 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v181 = v178;
				break 'b12;
			} else {
				v181 = v58;
				break 'b12;
			}
		}
		return v181;
	}
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic272d063c7fe7ba5(cx: Cx) {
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
	ifbd17072cc13c1a5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2b76847e9a5c89a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = i3427928b95c84063(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = iff6918dac68d47e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f16_columns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2f2ba72931e128d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2f4055ba1b93b13(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v301: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v328: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v388: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: i64;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v627: bool;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v474: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: u32;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: i64;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: i64;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: i64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v546: bool;
	let mut v675: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u32;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v594: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v53 = i5139f1c27dc3efb8(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = id077f37781348d02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v55, a0, a1, a2, a3);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v63, a0, a2);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v83, v87, v88, v89, a2);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v108, a0, v94);
								v117 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = i7c24154ad217d4f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v126, a0, a2, v94);
									v131 = bsl_r(v126, v130, v94);
									(v93, v94, v95, v96) = (v126, v131, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v135 = bsl_r(v103, splat(5u32 as u32), v82);
							v136 = orr_r(v81, v103);
							(v139, v140) = (v136, v135);
							break 'b22;
						} else {
							(v139, v140) = (v81, v82);
							break 'b22;
						}
					}
					v141 = bic_r(v83, v139);
					v142 = any(&v141);
					if v142 {
						'b27: {
							v144 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v141, a0, v100, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v100);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b27;
							} else {
								(v156, v157) = (v139, v140);
								break 'b27;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b32: {
								v161 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b32;
								} else {
									(v173, v174) = (v156, v157);
									break 'b32;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v179 = idca5f9fdabb60408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v175, a0, v100, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b39: {
										v189 = add64(a0, splat64(176u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v192 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a1, 0u32, v190, v191, v192, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v185, a0, v100, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = ib7410bc40fb04d9d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b39;
										} else {
											(v209, v210) = (v184, v183);
											break 'b39;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b46: {
												v224 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v219, v218);
													break 'b46;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v86, v239);
												v243 = lda_u64(v86, v239);
												v244 = ibcf05bb87e44a26c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v239, v242, v88, v243, v214);
												(v247, v248, v249, v250, v251) = (v239, v244, v237, splat((0i64 as i32) as u32), v238);
												'l49: loop {
													'b54: {
														v252 = any(&v247);
														if v252 {
															v260 = cne_r(v248, splat(4294967295u32 as u32));
															v261 = and_r(v247, v260);
															v262 = any(&v261);
															if v262 {
																'b59: {
																	v265 = i91662018f09bf643(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v261, a0, v248);
																	v267 = ceq_r(v265, R([vdupq_n_u32(0); 1]));
																	v268 = and_r(v261, v267);
																	v269 = bic_r(v261, v268);
																	v270 = bic_r(v269, v249);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v270, a0, v248);
																			v275 = and_r(v274, splat(65535u32 as u32));
																			v277 = ceq_r(v275, splat(25u32 as u32));
																			v278 = and_r(v270, v277);
																			v279 = bic_r(v270, v277);
																			v280 = any(&v278);
																			if v280 {
																				v290 = lda_u64(add64(a0, splat64(184u64 as u64)), v278);
																				v291 = i8c0be06108400a2f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v278, a0, a1, a2, v250, v290, v248, a3);
																				v293 = cne_r(v291, splat(4294967295u32 as u32));
																				v294 = and_r(v278, v293);
																				v295 = bsl_r(v294, v291, v251);
																				v296 = orr_r(v249, v294);
																				(v299, v300) = (v295, v296);
																				break 'b60;
																			} else {
																				(v299, v300) = (v251, v249);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v301 = any(&v279);
																			if v301 {
																				'b70: {
																					v304 = ceq_r(v275, splat(26u32 as u32));
																					v305 = and_r(v279, v304);
																					v306 = bic_r(v279, v304);
																					v307 = any(&v305);
																					if v307 {
																						'b71: {
																							v319 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v305, a0, v248, 33u32);
																							v321 = ceq_r(v319, splat(4294967295u32 as u32));
																							v322 = and_r(v305, v321);
																							v323 = any(&v322);
																							if v323 {
																								sta_u32(a3, v322, v248);
																								v331 = bsl_r(v322, splat(9u32 as u32), v299);
																								v332 = orr_r(v300, v322);
																								(v335, v336) = (v332, v331);
																								break 'b71;
																							} else {
																								(v335, v336) = (v300, v299);
																								break 'b71;
																							}
																						}
																						v337 = bic_r(v305, v268);
																						v338 = bic_r(v337, v335);
																						v339 = any(&v338);
																						if v339 {
																							'b83: {
																								v341 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v338, a0, v319);
																								v344 = cne_r(and_r(v341, splat(65535u32 as u32)), splat(25u32 as u32));
																								v345 = and_r(v338, v344);
																								v346 = any(&v345);
																								if v346 {
																									sta_u32(a3, v345, v319);
																									v350 = bsl_r(v345, splat(10u32 as u32), v336);
																									v351 = orr_r(v335, v345);
																									(v354, v355) = (v351, v350);
																									break 'b83;
																								} else {
																									(v354, v355) = (v335, v336);
																									break 'b83;
																								}
																							}
																							v356 = bic_r(v338, v268);
																							v357 = bic_r(v356, v354);
																							v358 = any(&v357);
																							if v358 {
																								v361 = lda_u64(add64(a0, splat64(192u64 as u64)), v357);
																								v362 = i8c0be06108400a2f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v357, a0, a1, a2, v250, v361, v319, a3);
																								v364 = cne_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = bsl_r(v365, v362, v355);
																								v367 = orr_r(v354, v365);
																								(v326, v327) = (v366, v367);
																								break 'b70;
																							} else {
																								(v326, v327) = (v355, v354);
																								break 'b70;
																							}
																						} else {
																							(v326, v327) = (v336, v335);
																							break 'b70;
																						}
																					} else {
																						(v326, v327) = (v299, v300);
																						break 'b70;
																					}
																				}
																				v328 = any(&v306);
																				if v328 {
																					'b82: {
																						v371 = ceq_r(v275, splat(27u32 as u32));
																						v372 = and_r(v306, v371);
																						v373 = bic_r(v306, v371);
																						v374 = any(&v372);
																						if v374 {
																							'b84: {
																								v377 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v372, a0, v248, 35u32);
																								v379 = ceq_r(v377, splat(4294967295u32 as u32));
																								v380 = and_r(v372, v379);
																								v381 = any(&v380);
																								if v381 {
																									sta_u32(a3, v380, v248);
																									v391 = bsl_r(v380, splat(11u32 as u32), v326);
																									v392 = orr_r(v327, v380);
																									(v395, v396) = (v392, v391);
																									break 'b84;
																								} else {
																									(v395, v396) = (v327, v326);
																									break 'b84;
																								}
																							}
																							v397 = bic_r(v372, v268);
																							v398 = bic_r(v397, v395);
																							v399 = any(&v398);
																							if v399 {
																								'b93: {
																									v401 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v398, a0, v248, 36u32);
																									v403 = ceq_r(v401, splat(4294967295u32 as u32));
																									v404 = bic_r(v398, v403);
																									v405 = any(&v404);
																									if v405 {
																										v408 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v404, a0, v401);
																										v410 = bsl_r(v404, and_r(v408, splat(65535u32 as u32)), splat(0u32 as u32));
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v414 = ceq_r(v413, splat(31u32 as u32));
																									v416 = orr_r(v414, ceq_r(v413, splat(32u32 as u32)));
																									v417 = v416;
																									v418 = and_r(v398, v417);
																									v419 = any(&v418);
																									if v419 {
																										v421 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v418, a0, v377);
																										v423 = lda_u64(add64(a0, splat64(216u64 as u64)), v418);
																										v425 = bsl_r(v418, eq64(v421, v423), v416);
																										v428 = v425;
																										break 'b96;
																									} else {
																										v428 = v416;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v429 = v428;
																									v430 = and_r(v398, v429);
																									v431 = any(&v430);
																									if v431 {
																										'b102: {
																											v433 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v430, a0, v248, 34u32);
																											v435 = ceq_r(v433, splat(4294967295u32 as u32));
																											v436 = and_r(v430, v435);
																											v437 = any(&v436);
																											if v437 {
																												sta_u32(a3, v436, v248);
																												v449 = bsl_r(v436, splat(12u32 as u32), v396);
																												v450 = orr_r(v395, v436);
																												(v453, v454) = (v450, v449);
																												break 'b102;
																											} else {
																												(v453, v454) = (v395, v396);
																												break 'b102;
																											}
																										}
																										v455 = bic_r(v430, v268);
																										v456 = bic_r(v455, v453);
																										v457 = any(&v456);
																										if v457 {
																											'b114: {
																												v459 = v414;
																												v460 = and_r(v456, v459);
																												v461 = bic_r(v456, v459);
																												v462 = any(&v460);
																												if v462 {
																													'b117: {
																														v465 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v460, a0, v401, 39u32);
																														v467 = ceq_r(v465, splat(4294967295u32 as u32));
																														v468 = and_r(v460, v467);
																														v469 = any(&v468);
																														if v469 {
																															sta_u32(a3, v468, v401);
																															v477 = bsl_r(v468, splat(16u32 as u32), v454);
																															v478 = orr_r(v453, v468);
																															(v481, v482) = (v478, v477);
																															break 'b117;
																														} else {
																															(v481, v482) = (v453, v454);
																															break 'b117;
																														}
																													}
																													v483 = bic_r(v460, v268);
																													v484 = bic_r(v483, v481);
																													v485 = any(&v484);
																													if v485 {
																														v487 = lda_u64(v189, v484);
																														v488 = sx64(v250);
																														v489 = ((-1i64 as i32) as i64);
																														v491 = lda_u64(add64(a0, splat64(208u64 as u64)), v484);
																														v492 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v465);
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a1, 1u32, v487, v191, v488, splat64(v489 as u64), v491, v492);
																														v494 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v484, a0, v401, 30u32);
																														v496 = cne_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v484, v496);
																														v498 = any(&v497);
																														if v498 {
																															v501 = ib7410bc40fb04d9d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v497, a0, a1, a2, v250, v494, a3);
																															v503 = cne_r(v501, splat(4294967295u32 as u32));
																															v504 = and_r(v497, v503);
																															v505 = bsl_r(v504, v501, v482);
																															v506 = orr_r(v481, v504);
																															(v472, v473) = (v505, v506);
																															break 'b114;
																														} else {
																															(v472, v473) = (v482, v481);
																															break 'b114;
																														}
																													} else {
																														(v472, v473) = (v482, v481);
																														break 'b114;
																													}
																												} else {
																													(v472, v473) = (v454, v453);
																													break 'b114;
																												}
																											}
																											'b126: {
																												v474 = any(&v461);
																												if v474 {
																													'b130: {
																														v509 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v461, a0, v401, 35u32);
																														v511 = ceq_r(v509, splat(4294967295u32 as u32));
																														v512 = and_r(v461, v511);
																														v513 = any(&v512);
																														if v513 {
																															sta_u32(a3, v512, v401);
																															v523 = bsl_r(v512, splat(17u32 as u32), v472);
																															v524 = orr_r(v473, v512);
																															(v527, v528) = (v524, v523);
																															break 'b130;
																														} else {
																															(v527, v528) = (v473, v472);
																															break 'b130;
																														}
																													}
																													v529 = bic_r(v461, v268);
																													v530 = bic_r(v529, v527);
																													v531 = any(&v530);
																													if v531 {
																														v533 = lda_u64(v189, v530);
																														v534 = sx64(v250);
																														v535 = ((-1i64 as i32) as i64);
																														v537 = lda_u64(add64(a0, splat64(208u64 as u64)), v530);
																														v538 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a0, v509);
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v530, a1, 1u32, v533, v191, v534, splat64(v535 as u64), v537, v538);
																														(v542, v543, v544, v545) = (v530, splat(0u32 as u32), v528, v527);
																														'l138: loop {
																															v546 = any(&v542);
																															if v546 {
																																v549 = clt_r(v543, splat(2u32 as u32));
																																v550 = and_r(v542, v549);
																																v551 = any(&v550);
																																if v551 {
																																	'b147: {
																																		v555 = ceq_r(v543, splat(0u32 as u32));
																																		v556 = bic_r(v550, v555);
																																		v558 = (words1(bsl_r(v556, splat(36u32 as u32), splat(34u32 as u32)))[first(&v550) & 7] as u32);
																																		v559 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v550, a0, v401, v558);
																																		v561 = ceq_r(v559, splat(4294967295u32 as u32));
																																		v562 = and_r(v550, v561);
																																		v563 = any(&v562);
																																		if v563 {
																																			sta_u32(a3, v562, v401);
																																			v567 = bsl_r(v562, splat(18u32 as u32), v544);
																																			v568 = orr_r(v545, v562);
																																			(v571, v572) = (v568, v567);
																																			break 'b147;
																																		} else {
																																			(v571, v572) = (v545, v544);
																																			break 'b147;
																																		}
																																	}
																																	'b150: {
																																		v573 = bic_r(v550, v571);
																																		v574 = any(&v573);
																																		if v574 {
																																			v576 = lda_u64(v189, v573);
																																			v577 = cat_w(v543, R([vdupq_n_u32(0); 1]));
																																			ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a1, 2u32, v576, v191, v534, splat64(v535 as u64), v577, cat_w(v559, R([vdupq_n_u32(0); 1])));
																																			v580 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v573, a0, a1, v559, a3);
																																			v582 = cne_r(v580, splat(4294967295u32 as u32));
																																			v583 = and_r(v573, v582);
																																			v584 = bsl_r(v583, v580, v572);
																																			v585 = orr_r(v571, v583);
																																			(v588, v589) = (v585, v584);
																																			break 'b150;
																																		} else {
																																			(v588, v589) = (v571, v572);
																																			break 'b150;
																																		}
																																	}
																																	v590 = bic_r(v550, v588);
																																	v591 = any(&v590);
																																	if v591 {
																																		v594 = bsl_r(v590, add_r(v543, splat(1u32 as u32)), v543);
																																		(v542, v543, v544, v545) = (v590, v594, v589, v588);
																																		continue 'l138;
																																	} else {
																																		(v516, v517) = (v588, v589);
																																		break 'b126;
																																	}
																																} else {
																																	(v516, v517) = (v545, v544);
																																	break 'b126;
																																}
																															} else {
																																(v516, v517) = (v545, v544);
																																break 'b126;
																															}
																														}
																													} else {
																														(v516, v517) = (v527, v528);
																														break 'b126;
																													}
																												} else {
																													(v516, v517) = (v473, v472);
																													break 'b126;
																												}
																											}
																											v518 = bic_r(v456, v268);
																											v519 = bic_r(v518, v516);
																											v520 = any(&v519);
																											if v520 {
																												v597 = lda_u64(v189, v519);
																												v598 = sx64(v250);
																												v599 = ((-1i64 as i32) as i64);
																												ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a1, 2u32, v597, v191, v598, splat64(v599 as u64), splat64(v599 as u64), cat_w(v433, R([vdupq_n_u32(0); 1])));
																												v602 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v519, a0, a1, v433, a3);
																												v604 = cne_r(v602, splat(4294967295u32 as u32));
																												v605 = and_r(v519, v604);
																												v606 = bsl_r(v605, v602, v517);
																												v607 = orr_r(v516, v605);
																												v608 = bic_r(v519, v607);
																												v610 = bsl_r(v608, add_r(v250, splat((1i64 as i32) as u32)), v250);
																												v611 = orr_r(v268, v608);
																												(v440, v441, v442, v443) = (v611, v607, v610, v606);
																												break 'b101;
																											} else {
																												(v440, v441, v442, v443) = (v268, v516, v250, v517);
																												break 'b101;
																											}
																										} else {
																											(v440, v441, v442, v443) = (v268, v453, v250, v454);
																											break 'b101;
																										}
																									} else {
																										(v440, v441, v442, v443) = (v268, v395, v250, v396);
																										break 'b101;
																									}
																								}
																								v444 = bic_r(v398, v440);
																								v445 = bic_r(v444, v441);
																								v446 = any(&v445);
																								if v446 {
																									v614 = lda_u64(v189, v445);
																									v615 = sx64(v442);
																									v616 = ((-1i64 as i32) as i64);
																									v618 = lda_u64(add64(a0, splat64(200u64 as u64)), v445);
																									v619 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a0, v377);
																									ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v445, a1, 1u32, v614, v191, v615, splat64(v616 as u64), v618, v619);
																									(v623, v624, v625, v626) = (v445, splat(0u32 as u32), v443, v441);
																									'l107: loop {
																										v627 = any(&v623);
																										if v627 {
																											v630 = clt_r(v624, splat(2u32 as u32));
																											v631 = and_r(v623, v630);
																											v632 = any(&v631);
																											if v632 {
																												'b127: {
																													v636 = ceq_r(v624, splat(0u32 as u32));
																													v637 = bic_r(v631, v636);
																													v639 = (words1(bsl_r(v637, splat(36u32 as u32), splat(34u32 as u32)))[first(&v631) & 7] as u32);
																													v640 = ib31771db1759731f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v631, a0, v248, v639);
																													v642 = ceq_r(v640, splat(4294967295u32 as u32));
																													v643 = and_r(v631, v642);
																													v644 = any(&v643);
																													if v644 {
																														sta_u32(a3, v643, v248);
																														v648 = bsl_r(v643, splat(12u32 as u32), v625);
																														v649 = orr_r(v626, v643);
																														(v652, v653) = (v649, v648);
																														break 'b127;
																													} else {
																														(v652, v653) = (v626, v625);
																														break 'b127;
																													}
																												}
																												'b137: {
																													v654 = bic_r(v631, v652);
																													v655 = any(&v654);
																													if v655 {
																														v657 = lda_u64(v189, v654);
																														v658 = cat_w(v624, R([vdupq_n_u32(0); 1]));
																														ibb3870de94e2ba62(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a1, 2u32, v657, v191, v615, splat64(v616 as u64), v658, cat_w(v640, R([vdupq_n_u32(0); 1])));
																														v661 = i7530867c3237b9b0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v654, a0, a1, v640, a3);
																														v663 = cne_r(v661, splat(4294967295u32 as u32));
																														v664 = and_r(v654, v663);
																														v665 = bsl_r(v664, v661, v653);
																														v666 = orr_r(v652, v664);
																														(v669, v670) = (v666, v665);
																														break 'b137;
																													} else {
																														(v669, v670) = (v652, v653);
																														break 'b137;
																													}
																												}
																												v671 = bic_r(v631, v669);
																												v672 = any(&v671);
																												if v672 {
																													v675 = bsl_r(v671, add_r(v624, splat(1u32 as u32)), v624);
																													(v623, v624, v625, v626) = (v671, v675, v670, v669);
																													continue 'l107;
																												} else {
																													(v384, v385, v386, v387) = (v440, v670, v669, v442);
																													break 'b82;
																												}
																											} else {
																												(v384, v385, v386, v387) = (v440, v625, v626, v442);
																												break 'b82;
																											}
																										} else {
																											(v384, v385, v386, v387) = (v440, v625, v626, v442);
																											break 'b82;
																										}
																									}
																								} else {
																									(v384, v385, v386, v387) = (v440, v443, v441, v442);
																									break 'b82;
																								}
																							} else {
																								(v384, v385, v386, v387) = (v268, v396, v395, v250);
																								break 'b82;
																							}
																						} else {
																							(v384, v385, v386, v387) = (v268, v326, v327, v250);
																							break 'b82;
																						}
																					}
																					v388 = any(&v373);
																					if v388 {
																						sta_u32(a3, v373, v248);
																						v679 = bsl_r(v373, splat(13u32 as u32), v385);
																						v680 = orr_r(v386, v373);
																						(v310, v311, v312, v313) = (v384, v680, v387, v679);
																						break 'b67;
																					} else {
																						(v310, v311, v312, v313) = (v384, v386, v387, v385);
																						break 'b67;
																					}
																				} else {
																					(v310, v311, v312, v313) = (v268, v327, v250, v326);
																					break 'b67;
																				}
																			} else {
																				(v310, v311, v312, v313) = (v268, v300, v250, v299);
																				break 'b67;
																			}
																		}
																		v314 = bic_r(v270, v310);
																		v315 = bic_r(v314, v311);
																		v317 = bsl_r(v315, add_r(v312, splat((1i64 as i32) as u32)), v312);
																		(v283, v284, v285) = (v311, v317, v313);
																		break 'b59;
																	} else {
																		(v283, v284, v285) = (v249, v250, v251);
																		break 'b59;
																	}
																}
																v286 = bic_r(v261, v283);
																v287 = any(&v286);
																if v287 {
																	v683 = i7c24154ad217d4f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v286, a0, v214, v248);
																	v684 = bsl_r(v286, v683, v248);
																	(v247, v248, v249, v250, v251) = (v286, v684, v283, v284, v285);
																	continue 'l49;
																} else {
																	(v254, v255) = (v283, v285);
																	break 'b54;
																}
															} else {
																(v254, v255) = (v249, v251);
																break 'b54;
															}
														} else {
															(v254, v255) = (v249, v251);
															break 'b54;
														}
													}
													v256 = bic_r(v239, v254);
													v257 = bsl_r(v256, splat(4294967295u32 as u32), v255);
													v74 = v257;
													break 'b8;
												}
											} else {
												v74 = v238;
												break 'b8;
											}
										} else {
											v74 = v218;
											break 'b8;
										}
									} else {
										v74 = v210;
										break 'b8;
									}
								} else {
									v74 = v183;
									break 'b8;
								}
							} else {
								v74 = v174;
								break 'b8;
							}
						} else {
							v74 = v157;
							break 'b8;
						}
					} else {
						v74 = v140;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3472fd33ad5fce3(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v42: R<2>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

